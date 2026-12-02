//! req-0001 · RF-006 · RN-010 · RN-011 · RN-014 · RN-015 · RN-016 · RN-017 · CA-006 · CA-012 — HTTP preparation, execution and answer formatting.
//!
//! A `RequestSpec` is prepared by reusing the interpolation helpers: only
//! enabled query parameters reach the final address, exactly one body kind is
//! resolved and the JSON content type is supplied when the request omits it.
//! The executor sends on the async runtime under a hard time limit, captures
//! the exchange and emits one `OUT` and one `IN` trail event even when the
//! transport fails. Secret masking happens on copies used by the trail; the
//! transmitted request is never altered.

use std::collections::BTreeMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::collection::{BodyKind, QueryParam, RequestBody};
use crate::config::DEFAULT_REQUEST_TIMEOUT_SECS;
use crate::debug::DebugEvent;
use crate::environment::EnvironmentDoc;
use crate::error::{CoreError, ErrorCode, ErrorPayload};
use crate::interpolate::{
    apply_resolved_body, build_final_url, interpolate, mask_secret_body, mask_secret_headers,
    resolve_body,
};
use crate::runner::UiRunnerMessage;

pub use crate::error::RunnerError;

/// req-0001 · RF-006 · RN-010 · RN-011 — The request as supplied by the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestSpec {
    /// HTTP method to send.
    pub method: String,
    /// Base address, which may contain placeholders (RN-013).
    pub url: String,
    /// Query parameters; only the enabled ones reach the address (RN-010).
    #[serde(default)]
    pub query_params: Vec<QueryParam>,
    /// Headers to send; values may contain placeholders.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Payload of exactly one kind (RN-011).
    #[serde(default)]
    pub body: RequestBody,
}

impl Default for RequestSpec {
    fn default() -> Self {
        Self {
            method: "GET".to_string(),
            url: String::new(),
            query_params: Vec::new(),
            headers: BTreeMap::new(),
            body: RequestBody::default(),
        }
    }
}

/// req-0001 · RF-006 · RN-010 · RN-011 — A validated request ready for transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedRequest {
    /// Validated HTTP method.
    pub method: reqwest::Method,
    /// Final address with the enabled parameters.
    pub url: String,
    /// Headers actually transmitted, including the content type fallback.
    pub headers: BTreeMap<String, String>,
    /// Payload actually transmitted.
    pub body: String,
    /// Selected payload kind.
    pub body_kind: BodyKind,
    /// Placeholders that could not be resolved (RN-013).
    pub missing_vars: Vec<String>,
}

/// req-0001 · RF-006 · RN-014 · RN-015 · RN-016 · CA-006 · CA-012 — The request that was actually sent (RN-015).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedPayload {
    /// HTTP method.
    pub method: String,
    /// Final address, after interpolation and query parameters.
    pub url: String,
    /// Headers actually sent; sensitive values are masked only in the trail.
    pub headers: BTreeMap<String, String>,
    /// Payload actually sent.
    pub body: String,
}

/// req-0001 · RF-006 · RN-015 · RN-016 · CA-006 — The answer that came back, including its timing (RN-015).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedResponse {
    /// HTTP status of the answer.
    pub status: u16,
    /// Headers of the answer.
    pub headers: BTreeMap<String, String>,
    /// Body exactly as received.
    pub body: String,
    /// Body prepared for display; structured answers are indented (RN-016).
    pub display_body: String,
    /// Elapsed time in milliseconds.
    pub elapsed_ms: u64,
}

/// req-0001 · RF-006 · RN-015 · RN-017 · CA-006 — The successful result of one request, tagged for the command contract.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct ExecutionResult {
    /// Request that was sent.
    pub request: CapturedPayload,
    /// Answer that was received.
    pub response: CapturedResponse,
    /// Activity trail collected around the exchange (RN-017).
    pub debug_events: Vec<DebugEvent>,
    /// Placeholders that could not be resolved (RN-013).
    pub missing_vars: Vec<String>,
}

impl Serialize for ExecutionResult {
    /// req-0001 · RF-006 · RN-015 · CA-006 — Tags the result with its contract discriminator.
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(Serialize)]
        struct Tagged<'a> {
            kind: &'static str,
            request: &'a CapturedPayload,
            response: &'a CapturedResponse,
            debug_events: &'a [DebugEvent],
            missing_vars: &'a [String],
        }

        Tagged {
            kind: "ExecutionResult",
            request: &self.request,
            response: &self.response,
            debug_events: &self.debug_events,
            missing_vars: &self.missing_vars,
        }
        .serialize(serializer)
    }
}

/// req-0001 · RF-006 · RN-014 · RN-015 · RN-016 · CA-006 · CA-012 — Formats a structured answer for display; every other body is returned byte-identical (PD-010, RN-016).
#[must_use]
pub fn pretty_print_json(body: &str) -> String {
    match serde_json::from_str::<serde_json::Value>(body) {
        Ok(value) => serde_json::to_string_pretty(&value).unwrap_or_else(|_| body.to_owned()),
        Err(_) => body.to_owned(),
    }
}

/// req-0001 · RF-006 · RN-010 · RN-011 · RN-014 — Builds the outgoing request without sending anything (RN-010, RN-011).
pub fn prepare_request(
    spec: &RequestSpec,
    env: &EnvironmentDoc,
) -> Result<PreparedRequest, ErrorPayload> {
    const SUPPORTED_METHODS: [&str; 7] =
        ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

    let mut missing_vars = Vec::new();
    let method = spec.method.trim().to_ascii_uppercase();
    if !SUPPORTED_METHODS.contains(&method.as_str()) {
        return Err(failure(
            ErrorCode::InvalidMethod,
            format!("the HTTP method {method} is not supported"),
            None,
        ));
    }
    let method = reqwest::Method::from_bytes(method.as_bytes()).map_err(|source| {
        failure(
            ErrorCode::InvalidMethod,
            format!("the HTTP method {} is not supported", spec.method),
            Some(source.to_string()),
        )
    })?;

    let url = build_final_url(&spec.url, &spec.query_params, env, &mut missing_vars)
        .map_err(|error| error.payload())?;

    let mut headers = BTreeMap::new();
    for (name, value) in &spec.headers {
        let name = name.trim();
        reqwest::header::HeaderName::from_bytes(name.as_bytes()).map_err(|source| {
            failure(
                ErrorCode::InvalidHeader,
                format!("the header {name} is not acceptable"),
                Some(source.to_string()),
            )
        })?;
        let value = interpolate(value, env, &mut missing_vars);
        reqwest::header::HeaderValue::from_str(&value).map_err(|source| {
            failure(
                ErrorCode::InvalidHeader,
                format!("the header {name} is not acceptable"),
                Some(source.to_string()),
            )
        })?;
        headers.insert(name.to_owned(), value);
    }

    let resolved = resolve_body(&spec.body, env, &mut missing_vars);
    let body_kind = resolved.kind;
    let body = apply_resolved_body(&resolved, &mut headers);

    Ok(PreparedRequest {
        method,
        url,
        headers,
        body,
        body_kind,
        missing_vars,
    })
}

/// req-0001 · RF-006 · RN-014 · RN-015 · RN-017 · CA-006 · CA-012 — Sends a prepared request on the async runtime, under a hard time limit, and leaves a complete trail (RN-014, RN-015, RN-017).
///
/// The request is run in a spawned task. A timeout aborts that task and joins
/// it before returning, so no task survives the limit, and an `IN` event with
/// no status reports the failure. Redaction is applied only to the trail
/// copies; `CapturedPayload` keeps the values that went on the wire.
pub async fn execute_request(
    client: &reqwest::Client,
    spec: &RequestSpec,
    env: &EnvironmentDoc,
    timeout_secs: u64,
    tx: &mpsc::Sender<UiRunnerMessage>,
) -> Result<ExecutionResult, ErrorPayload> {
    let started = Instant::now();
    let prepared = prepare_request(spec, env)?;

    let outgoing = DebugEvent::Out {
        timestamp_ms: timestamp_ms(),
        method: prepared.method.as_str().to_owned(),
        url: prepared.url.clone(),
        headers: mask_secret_headers(&prepared.headers, env),
        body: mask_secret_body(&prepared.body, env),
    };
    let _ = tx.send(UiRunnerMessage::DebugLog(outgoing.clone())).await;

    let mut request = client.request(prepared.method.clone(), &prepared.url);
    for (name, value) in &prepared.headers {
        request = request.header(name, value);
    }
    if prepared.body_kind != BodyKind::None {
        request = request.body(prepared.body.clone());
    }

    // The aborted handle is joined below, so no task outlives the time limit.
    let mut in_flight = tokio::spawn(async move { request.send().await });
    let outcome = tokio::select! {
        result = &mut in_flight => result,
        _ = tokio::time::sleep(Duration::from_secs(timeout_secs)) => {
            in_flight.abort();
            let _ = in_flight.await;
            let elapsed_ms = elapsed_ms(started);
            let message = format!("the request timed out after {timeout_secs} seconds");
            emit_in(
                tx,
                env,
                None,
                &BTreeMap::new(),
                "",
                elapsed_ms,
                Some(message.clone()),
            )
            .await;
            return Err(ErrorPayload {
                kind: ErrorCode::Http,
                message,
                path: None,
                detail: Some(format!("elapsed_ms={elapsed_ms}")),
            });
        }
    };

    let response = match outcome {
        Ok(Ok(response)) => response,
        Ok(Err(error)) => {
            return Err(
                failed_transport(tx, env, started, RunnerError::Http(error).payload()).await,
            );
        }
        Err(error) => {
            return Err(failed_transport(
                tx,
                env,
                started,
                ErrorPayload {
                    kind: ErrorCode::Http,
                    message: error.to_string(),
                    path: None,
                    detail: None,
                },
            )
            .await);
        }
    };

    let status = response.status().as_u16();
    let headers: BTreeMap<String, String> = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_owned(),
                value.to_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    let body = match response.text().await {
        Ok(body) => body,
        Err(error) => {
            return Err(
                failed_transport(tx, env, started, RunnerError::Http(error).payload()).await,
            );
        }
    };
    let display_body = pretty_print_json(&body);
    let elapsed = elapsed_ms(started);

    let incoming = DebugEvent::In {
        timestamp_ms: timestamp_ms(),
        status: Some(status),
        headers: mask_secret_headers(&headers, env),
        body: mask_secret_body(&body, env),
        elapsed_ms: elapsed,
        error: None,
    };
    let _ = tx.send(UiRunnerMessage::DebugLog(incoming.clone())).await;

    Ok(ExecutionResult {
        request: CapturedPayload {
            method: prepared.method.as_str().to_owned(),
            url: prepared.url,
            headers: prepared.headers,
            body: prepared.body,
        },
        response: CapturedResponse {
            status,
            headers,
            body,
            display_body,
            elapsed_ms: elapsed,
        },
        debug_events: vec![outgoing, incoming],
        missing_vars: prepared.missing_vars,
    })
}

/// req-0001 · RF-006 · RN-014 · CA-006 — Uses the configured default time limit (RN-014).
pub async fn execute_request_configured(
    client: &reqwest::Client,
    spec: &RequestSpec,
    env: &EnvironmentDoc,
    tx: &mpsc::Sender<UiRunnerMessage>,
) -> Result<ExecutionResult, ErrorPayload> {
    execute_request(client, spec, env, DEFAULT_REQUEST_TIMEOUT_SECS, tx).await
}

async fn failed_transport(
    tx: &mpsc::Sender<UiRunnerMessage>,
    env: &EnvironmentDoc,
    started: Instant,
    payload: ErrorPayload,
) -> ErrorPayload {
    emit_in(
        tx,
        env,
        None,
        &BTreeMap::new(),
        "",
        elapsed_ms(started),
        Some(payload.message.clone()),
    )
    .await;
    payload
}

async fn emit_in(
    tx: &mpsc::Sender<UiRunnerMessage>,
    env: &EnvironmentDoc,
    status: Option<u16>,
    headers: &BTreeMap<String, String>,
    body: &str,
    elapsed: u64,
    error: Option<String>,
) {
    let _ = tx
        .send(UiRunnerMessage::DebugLog(DebugEvent::In {
            timestamp_ms: timestamp_ms(),
            status,
            headers: mask_secret_headers(headers, env),
            body: mask_secret_body(body, env),
            elapsed_ms: elapsed,
            error,
        }))
        .await;
}

fn failure(code: ErrorCode, message: String, detail: Option<String>) -> ErrorPayload {
    ErrorPayload {
        kind: code,
        message,
        path: None,
        detail,
    }
}

fn timestamp_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default()
}

fn elapsed_ms(started: Instant) -> u64 {
    started.elapsed().as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::EnvVariableDoc;
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn env_with(variables: &[(&str, &str, bool)]) -> EnvironmentDoc {
        let mut environment = EnvironmentDoc::default();
        for (key, value, secret) in variables {
            environment.variables.insert(
                (*key).to_string(),
                EnvVariableDoc {
                    value: (*value).to_string(),
                    secret: *secret,
                },
            );
        }
        environment
    }

    fn spec_with_url(url: String) -> RequestSpec {
        RequestSpec {
            url,
            ..RequestSpec::default()
        }
    }

    async fn one_shot_server(body: &'static str) -> (String, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("the server binds a local port");
        let address = listener.local_addr().expect("the address is known");
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("a connection arrives");
            let mut buffer = [0u8; 2048];
            let _ = socket.read(&mut buffer).await;
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = socket.write_all(response.as_bytes()).await;
        });
        (format!("http://{address}/users"), task)
    }

    async fn trail_messages(rx: &mut mpsc::Receiver<UiRunnerMessage>) -> Vec<UiRunnerMessage> {
        let mut messages = Vec::new();
        while let Ok(message) = rx.try_recv() {
            messages.push(message);
        }
        messages
    }

    #[test]
    fn rn_010_prepare_request_drops_disabled_query_parameters() {
        let spec = RequestSpec {
            url: "http://localhost:8080/users".to_string(),
            query_params: vec![
                QueryParam {
                    key: "page".to_string(),
                    value: "1".to_string(),
                    enabled: true,
                },
                QueryParam {
                    key: "debug".to_string(),
                    value: "1".to_string(),
                    enabled: false,
                },
            ],
            ..RequestSpec::default()
        };

        let prepared =
            prepare_request(&spec, &EnvironmentDoc::default()).expect("the request is valid");

        assert_eq!(prepared.url, "http://localhost:8080/users?page=1");
        assert!(!prepared.url.contains("debug"));
    }

    #[test]
    fn rn_011_prepare_request_resolves_the_body_and_defaults_json_content_type() {
        let env = env_with(&[("NAME", "Ada", false)]);
        let spec = RequestSpec {
            url: "http://localhost:8080/users".to_string(),
            body: RequestBody {
                kind: BodyKind::Json,
                content: "{\"name\":\"{{NAME}}\"}".to_string(),
                fields: BTreeMap::new(),
            },
            ..RequestSpec::default()
        };

        let prepared = prepare_request(&spec, &env).expect("the request is valid");

        assert_eq!(prepared.body, "{\"name\":\"Ada\"}");
        assert_eq!(prepared.body_kind, BodyKind::Json);
        assert_eq!(prepared.headers["Content-Type"], "application/json");
        assert!(prepared.missing_vars.is_empty());

        let explicit = RequestSpec {
            headers: BTreeMap::from([("content-type".to_string(), "text/plain".to_string())]),
            ..spec
        };
        let prepared = prepare_request(&explicit, &env).expect("the request is valid");
        assert_eq!(prepared.headers["content-type"], "text/plain");
        assert_eq!(prepared.headers.len(), 1);
    }

    #[test]
    fn rn_014_prepare_request_refuses_invalid_method_url_and_header() {
        let env = EnvironmentDoc::default();
        let base = spec_with_url("http://localhost:8080/users".to_string());

        let method = RequestSpec {
            method: "BREW".to_string(),
            ..base.clone()
        };
        assert_eq!(
            prepare_request(&method, &env)
                .expect_err("the method is refused")
                .kind,
            ErrorCode::InvalidMethod
        );

        let url = spec_with_url("not an address".to_string());
        assert_eq!(
            prepare_request(&url, &env)
                .expect_err("the address is refused")
                .kind,
            ErrorCode::InvalidUrl
        );

        let header = RequestSpec {
            headers: BTreeMap::from([("bad header".to_string(), "value".to_string())]),
            ..base
        };
        assert_eq!(
            prepare_request(&header, &env)
                .expect_err("the header is refused")
                .kind,
            ErrorCode::InvalidHeader
        );
    }

    #[test]
    fn pd_010_pretty_print_json_formats_json_and_keeps_other_bytes() {
        let formatted = pretty_print_json("{\"items\":[1,2]}");
        assert_eq!(formatted, "{\n  \"items\": [\n    1,\n    2\n  ]\n}");
        assert_eq!(formatted, pretty_print_json("{\"items\":[1,2]}"));

        let plain = "  not json\nwith spaces  ";
        assert_eq!(pretty_print_json(plain), plain);
    }

    #[test]
    fn ca_007_the_trail_masks_the_secret_header_but_the_transmitted_value_is_untouched() {
        let env = env_with(&[("TOKEN", "top-secret", true)]);
        let spec = RequestSpec {
            url: "http://localhost:8080/users".to_string(),
            headers: BTreeMap::from([(
                "Authorization".to_string(),
                "Bearer {{TOKEN}}".to_string(),
            )]),
            body: RequestBody {
                kind: BodyKind::Raw,
                content: "token={{TOKEN}}".to_string(),
                fields: BTreeMap::new(),
            },
            ..RequestSpec::default()
        };

        let prepared = prepare_request(&spec, &env).expect("the request is valid");
        let trail_headers = mask_secret_headers(&prepared.headers, &env);
        let trail_body = mask_secret_body(&prepared.body, &env);

        assert_eq!(prepared.headers["Authorization"], "Bearer top-secret");
        assert_eq!(prepared.body, "token=top-secret");
        assert_eq!(trail_headers["Authorization"], "Bearer ***REDACTED***");
        assert_eq!(trail_body, "token=***REDACTED***");
    }

    #[tokio::test]
    async fn ca_006_execute_request_captures_status_elapsed_headers_and_body() {
        let (url, server) = one_shot_server("{\"items\":[1,2]}").await;
        let client = reqwest::Client::new();
        let spec = spec_with_url(url);
        let env = EnvironmentDoc::default();
        let (tx, mut rx) = mpsc::channel(8);

        let result = execute_request(&client, &spec, &env, 5, &tx)
            .await
            .expect("the request succeeds");
        server.await.expect("the server finishes");

        assert_eq!(result.response.status, 200);
        assert_eq!(result.response.body, "{\"items\":[1,2]}");
        assert_eq!(
            result.response.display_body,
            "{\n  \"items\": [\n    1,\n    2\n  ]\n}"
        );
        assert_eq!(result.response.headers["content-type"], "application/json");
        assert_eq!(result.request.method, "GET");
        assert!(result.response.elapsed_ms < 5_000);

        let messages = trail_messages(&mut rx).await;
        assert_eq!(messages.len(), 2);
        assert!(matches!(
            messages[0],
            UiRunnerMessage::DebugLog(DebugEvent::Out { .. })
        ));
        assert!(matches!(
            messages[1],
            UiRunnerMessage::DebugLog(DebugEvent::In {
                status: Some(200),
                error: None,
                ..
            })
        ));
        assert_eq!(result.debug_events.len(), 2);
    }

    #[tokio::test]
    async fn ca_006_refused_connection_keeps_the_out_event_and_emits_a_statusless_in_event() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a local port is bound");
        let address = listener.local_addr().expect("the address is known");
        drop(listener);
        let spec = spec_with_url(format!("http://{address}/users"));
        let client = reqwest::Client::new();
        let env = EnvironmentDoc::default();
        let (tx, mut rx) = mpsc::channel(8);

        let error = execute_request(&client, &spec, &env, 5, &tx)
            .await
            .expect_err("the connection is refused");
        assert_eq!(error.kind, ErrorCode::Http);

        let messages = trail_messages(&mut rx).await;
        assert_eq!(messages.len(), 2);
        assert!(matches!(
            messages[0],
            UiRunnerMessage::DebugLog(DebugEvent::Out { .. })
        ));
        assert!(matches!(
            messages[1],
            UiRunnerMessage::DebugLog(DebugEvent::In {
                status: None,
                error: Some(_),
                ..
            })
        ));
    }

    #[tokio::test]
    async fn ca_012_timeout_emits_an_error_event_records_elapsed_time_and_aborts_the_task() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a local port is bound");
        let address = listener.local_addr().expect("the address is known");
        let silent_server = tokio::spawn(async move {
            let (_socket, _) = listener.accept().await.expect("a connection arrives");
            tokio::time::sleep(Duration::from_secs(3)).await;
        });
        let spec = spec_with_url(format!("http://{address}/silent"));
        let client = reqwest::Client::new();
        let env = EnvironmentDoc::default();
        let (tx, mut rx) = mpsc::channel(8);

        let started = Instant::now();
        let error = execute_request(&client, &spec, &env, 1, &tx)
            .await
            .expect_err("the silent target times out");
        assert!(started.elapsed() < Duration::from_secs(2));
        assert_eq!(error.kind, ErrorCode::Http);
        assert!(error.message.contains("timed out"));

        let messages = trail_messages(&mut rx).await;
        assert_eq!(messages.len(), 2);
        match &messages[1] {
            UiRunnerMessage::DebugLog(DebugEvent::In {
                status,
                elapsed_ms,
                error: Some(message),
                ..
            }) => {
                assert!(status.is_none());
                assert!(*elapsed_ms > 0);
                assert!(message.contains("timed out"));
            }
            other => panic!("expected a statusless error event, got {other:?}"),
        }
        silent_server.abort();
        let _ = silent_server.await;
    }
}
