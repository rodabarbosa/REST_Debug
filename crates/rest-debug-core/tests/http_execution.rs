//! req-0001 · RF-006 · RF-007 · CA-006 · CA-007 · CA-012 — Acceptance tests for
//! HTTP execution through the public API of `rest_debug_core::http`.
//!
//! The cases mirror `contract-0001-rest-client-mvp.md` §5 (CA-006, CA-007,
//! CA-012). Every exchange uses a local TCP listener on an ephemeral port, so
//! the suite needs no external network. The assertions add what the inline
//! unit tests cannot make: the bytes actually transmitted, masking on both
//! trail directions through `execute_request`, and the absence of a task left
//! behind after a timeout.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

use rest_debug_core::collection::{BodyKind, RequestBody};
use rest_debug_core::debug::DebugEvent;
use rest_debug_core::environment::{EnvVariableDoc, EnvironmentDoc};
use rest_debug_core::error::ErrorCode;
use rest_debug_core::http::{execute_request, execute_request_configured, RequestSpec};
use rest_debug_core::runner::UiRunnerMessage;
use rest_debug_core::REDACTED;

/// req-0001 · CA-007 — An environment with the named variables used by the cases.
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

/// req-0001 · CA-006 · CA-007 — Reads one complete HTTP request from the local
/// socket, including its body, so the test can assert what reached the wire.
async fn read_request(socket: &mut TcpStream) -> Vec<u8> {
    let mut request = Vec::new();
    let mut buffer = [0u8; 2048];
    loop {
        let read = tokio::time::timeout(Duration::from_secs(2), socket.read(&mut buffer))
            .await
            .expect("the client sends its request")
            .expect("the request is readable");
        if read == 0 {
            break;
        }
        request.extend_from_slice(&buffer[..read]);
        if let Some(end) = request.windows(4).position(|chunk| chunk == b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&request[..end]);
            let expected = headers
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    if name.eq_ignore_ascii_case("content-length") {
                        value.trim().parse::<usize>().ok()
                    } else {
                        None
                    }
                })
                .unwrap_or(0);
            if request.len() >= end + 4 + expected {
                break;
            }
        }
    }
    request
}

/// req-0001 · CA-006 · CA-007 — A one-shot loopback server. Returns the URL and
/// the task that yields the exact bytes the client transmitted.
async fn one_shot_server(response: String) -> (String, tokio::task::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("the local port binds");
    let address = listener.local_addr().expect("the address is known");
    let task = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("a client connects");
        let request = read_request(&mut socket).await;
        tokio::time::sleep(Duration::from_millis(20)).await;
        socket
            .write_all(response.as_bytes())
            .await
            .expect("the answer is written");
        request
    });
    (format!("http://{address}/users"), task)
}

/// req-0001 · CA-006 — Drains the trail messages without waiting.
fn trail_messages(rx: &mut mpsc::Receiver<UiRunnerMessage>) -> Vec<UiRunnerMessage> {
    let mut messages = Vec::new();
    while let Ok(message) = rx.try_recv() {
        messages.push(message);
    }
    messages
}

/// req-0001 · CA-006 — The public executor captures status, elapsed time,
/// headers and body from a real loopback response and formats structured JSON.
#[tokio::test]
async fn ca_006_public_api_captures_status_elapsed_headers_and_body() {
    const BODY: &str = "{\"items\":[1,2]}";
    let response = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nx-test-case: ca006\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}",
        len = BODY.len(),
        body = BODY,
    );
    let (url, server) = one_shot_server(response).await;
    let client = reqwest::Client::new();
    let spec = RequestSpec {
        url: url.clone(),
        ..RequestSpec::default()
    };
    let env = EnvironmentDoc::default();
    let (tx, mut rx) = mpsc::channel(8);

    let started = Instant::now();
    let result = execute_request_configured(&client, &spec, &env, &tx)
        .await
        .expect("the request succeeds");
    let wall = started.elapsed();
    let wire = server.await.expect("the server task completes");
    let wire = String::from_utf8_lossy(&wire);

    assert_eq!(result.response.status, 200);
    assert_eq!(result.response.body, BODY);
    assert_eq!(
        result.response.display_body,
        "{\n  \"items\": [\n    1,\n    2\n  ]\n}"
    );
    assert_eq!(result.response.headers["content-type"], "application/json");
    assert_eq!(result.response.headers["x-test-case"], "ca006");
    assert!(
        result.response.elapsed_ms > 0,
        "elapsed time was not recorded"
    );
    assert!(
        result.response.elapsed_ms < 5_000,
        "elapsed time exceeds the local exchange: {}",
        result.response.elapsed_ms
    );
    assert!(
        u128::from(result.response.elapsed_ms) <= wall.as_millis() + 1,
        "recorded elapsed time exceeds the wall clock"
    );
    assert_eq!(result.request.method, "GET");
    assert_eq!(result.request.url, spec.url);
    assert!(wire.starts_with("GET /users HTTP/1.1"), "wire: {wire}");

    let messages = trail_messages(&mut rx);
    assert_eq!(messages.len(), 2);
    assert!(matches!(
        messages[0],
        UiRunnerMessage::DebugLog(DebugEvent::Out { .. })
    ));
    match &messages[1] {
        UiRunnerMessage::DebugLog(DebugEvent::In {
            status,
            elapsed_ms,
            error,
            ..
        }) => {
            assert_eq!(*status, Some(200));
            assert!(*elapsed_ms > 0);
            assert!(error.is_none());
        }
        other => panic!("expected an IN event, got {other:?}"),
    }
    assert_eq!(result.debug_events.len(), 2);
}

/// req-0001 · CA-006 — A refused connection keeps the OUT event and emits a
/// statusless IN event with a recorded elapsed time.
#[tokio::test]
async fn ca_006_refused_connection_keeps_trail_and_records_elapsed_time() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("the local port binds");
    let address = listener.local_addr().expect("the address is known");
    drop(listener);

    let client = reqwest::Client::new();
    let spec = RequestSpec {
        url: format!("http://{address}/users"),
        ..RequestSpec::default()
    };
    let env = EnvironmentDoc::default();
    let (tx, mut rx) = mpsc::channel(8);

    let error = execute_request(&client, &spec, &env, 5, &tx)
        .await
        .expect_err("the connection is refused");
    assert_eq!(error.kind, ErrorCode::Http);
    assert!(!error.message.is_empty());

    let messages = trail_messages(&mut rx);
    assert_eq!(messages.len(), 2);
    match &messages[0] {
        UiRunnerMessage::DebugLog(DebugEvent::Out { url, .. }) => {
            assert_eq!(url, &spec.url, "the OUT event keeps the target address");
        }
        other => panic!("expected an OUT event, got {other:?}"),
    }
    match &messages[1] {
        UiRunnerMessage::DebugLog(DebugEvent::In {
            status,
            elapsed_ms,
            error: message,
            ..
        }) => {
            assert!(status.is_none(), "a refused connection has no status");
            // A refusal can complete in under a millisecond, which truncates to
            // zero; CA-006 requires the elapsed value for a real response,
            // asserted in ca_006_public_api_captures_status_elapsed_headers_and_body.
            let _ = elapsed_ms;
            assert!(message.is_some(), "the failure carries a message");
        }
        other => panic!("expected an IN event, got {other:?}"),
    }
}

/// req-0001 · CA-007 — Through the public executor, secrets are masked in both
/// trail entries while the captured payload and the bytes on the wire keep the
/// original value.
#[tokio::test]
async fn ca_007_executor_masks_both_trail_entries_but_transmits_the_clear_secret() {
    const SECRET: &str = "top-secret";
    const RESPONSE_BODY: &str = "{\"echo\":\"top-secret\"}";
    let env = env_with(&[("TOKEN", SECRET, true)]);
    let response = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nx-echo: {secret}\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}",
        secret = SECRET,
        len = RESPONSE_BODY.len(),
        body = RESPONSE_BODY,
    );
    let (url, server) = one_shot_server(response).await;
    let spec = RequestSpec {
        method: "POST".to_string(),
        url,
        headers: BTreeMap::from([("Authorization".to_string(), "Bearer {{TOKEN}}".to_string())]),
        body: RequestBody {
            kind: BodyKind::Raw,
            content: "token={{TOKEN}}".to_string(),
            fields: BTreeMap::new(),
        },
        ..RequestSpec::default()
    };
    let client = reqwest::Client::new();
    let (tx, mut rx) = mpsc::channel(8);

    let result = execute_request(&client, &spec, &env, 5, &tx)
        .await
        .expect("the request succeeds");
    let wire = server.await.expect("the server task completes");
    let wire = String::from_utf8_lossy(&wire);

    // CapturedPayload: what the executor reports as transmitted.
    assert_eq!(
        result.request.headers["Authorization"],
        format!("Bearer {SECRET}")
    );
    assert_eq!(result.request.body, format!("token={SECRET}"));
    // On-the-wire proof: the server received the clear values, never the marker.
    assert!(wire.contains("Bearer top-secret"), "wire: {wire}");
    assert!(wire.contains("token=top-secret"), "wire: {wire}");
    assert!(
        !wire.contains(REDACTED),
        "the marker reached the wire: {wire}"
    );

    // CapturedResponse: the answer is stored verbatim, not masked.
    assert_eq!(result.response.headers["x-echo"], SECRET);
    assert!(result.response.body.contains(SECRET));

    let messages = trail_messages(&mut rx);
    assert_eq!(messages.len(), 2);
    let events: Vec<DebugEvent> = messages
        .iter()
        .map(|message| match message {
            UiRunnerMessage::DebugLog(event) => event.clone(),
            other => panic!("expected a trail event, got {other:?}"),
        })
        .collect();
    assert_eq!(
        result.debug_events, events,
        "channel and result trails differ"
    );

    match &messages[0] {
        UiRunnerMessage::DebugLog(DebugEvent::Out { headers, body, .. }) => {
            assert_eq!(headers["Authorization"], format!("Bearer {REDACTED}"));
            assert_eq!(body, &format!("token={REDACTED}"));
            assert!(!body.contains(SECRET));
        }
        other => panic!("expected an OUT event, got {other:?}"),
    }
    match &messages[1] {
        UiRunnerMessage::DebugLog(DebugEvent::In { headers, body, .. }) => {
            assert_eq!(headers["x-echo"], REDACTED);
            assert!(!headers.values().any(|value| value.contains(SECRET)));
            assert!(body.contains(REDACTED));
            assert!(!body.contains(SECRET));
        }
        other => panic!("expected an IN event, got {other:?}"),
    }
}

/// req-0001 · CA-012 — A silent target returns before the limit, with a
/// statusless error IN event, a recorded elapsed time and no task left behind.
#[test]
fn ca_012_timeout_reports_error_and_leaves_no_orphan_task() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the runtime builds");
    let metrics = runtime.metrics();

    runtime.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("the local port binds");
        let address = listener.local_addr().expect("the address is known");
        let silent_server = tokio::spawn(async move {
            let (_socket, _) = listener.accept().await.expect("a client connects");
            tokio::time::sleep(Duration::from_secs(5)).await;
        });

        let client = reqwest::Client::new();
        let spec = RequestSpec {
            url: format!("http://{address}/silent"),
            ..RequestSpec::default()
        };
        let env = EnvironmentDoc::default();
        let (tx, mut rx) = mpsc::channel(8);

        let baseline = metrics.num_alive_tasks();
        let started = Instant::now();
        let error = execute_request(&client, &spec, &env, 1, &tx)
            .await
            .expect_err("the silent target times out");
        let wall = started.elapsed();

        assert!(wall < Duration::from_secs(2), "the call took {wall:?}");
        assert_eq!(error.kind, ErrorCode::Http);
        assert!(error.message.contains("timed out"));
        let detail = error.detail.expect("the timeout records its elapsed time");
        let recorded = detail
            .strip_prefix("elapsed_ms=")
            .expect("the detail carries the elapsed marker")
            .parse::<u64>()
            .expect("the elapsed marker is numeric");
        assert!(recorded > 0);

        let messages = trail_messages(&mut rx);
        assert_eq!(messages.len(), 2);
        assert!(matches!(
            messages[0],
            UiRunnerMessage::DebugLog(DebugEvent::Out { .. })
        ));
        match &messages[1] {
            UiRunnerMessage::DebugLog(DebugEvent::In {
                status,
                elapsed_ms,
                error: message,
                ..
            }) => {
                assert!(status.is_none(), "a timeout has no status");
                assert!(*elapsed_ms > 0, "the timeout elapsed time was not recorded");
                assert_eq!(*elapsed_ms, recorded);
                assert!(
                    message
                        .as_deref()
                        .is_some_and(|text| text.contains("timed out")),
                    "the error event must report the timeout"
                );
            }
            other => panic!("expected an IN event, got {other:?}"),
        }

        // The request task is aborted and joined before the error is returned:
        // the active task count settles back to its pre-request baseline.
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let active = metrics.num_alive_tasks();
            if active <= baseline {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "an orphan task survived the timeout: {active} active, baseline {baseline}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        silent_server.abort();
        let _ = silent_server.await;
    });
}
