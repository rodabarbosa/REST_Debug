//! req-0001 · RF-005 · RN-010 · RN-011 · RN-012 · RN-013 · CA-005 — Request preparation engine.
//!
//! Placeholders use the `{{NAME}}` form. A missing variable is reported, not
//! fatal: the placeholder stays literal so the request is still sent (RN-013).
//! Secret masking is applied only to copies used by the activity trail; the
//! value that goes on the wire is never modified (RN-012).

use std::collections::BTreeMap;

use url::form_urlencoded::byte_serialize;

pub use crate::error::BuildError;

use crate::collection::{BodyKind, QueryParam, RequestBody};
use crate::debug::REDACTED;
use crate::environment::EnvironmentDoc;

/// JSON payload content type.
pub const JSON_CONTENT_TYPE: &str = "application/json";
/// URL-encoded form content type.
pub const FORM_CONTENT_TYPE: &str = "application/x-www-form-urlencoded";

/// The payload after interpolation, ready for the transport (RN-011).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedBody {
    /// Selected payload kind.
    pub kind: BodyKind,
    /// Text of the payload actually transmitted.
    pub content: String,
    /// Content type to apply when the request does not set one.
    pub content_type: Option<String>,
}

/// Replaces every known `{{NAME}}` placeholder and reports the missing names.
///
/// Missing names are appended in order of first occurrence, without duplicates.
/// An unclosed or missing placeholder is left literal (RN-013).
pub fn interpolate(input: &str, env: &EnvironmentDoc, missing: &mut Vec<String>) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find("{{") {
        result.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];

        let Some(end) = after_open.find("}}") else {
            result.push_str(&rest[start..]);
            return result;
        };

        let key = after_open[..end].trim();
        let placeholder = &rest[start..start + end + 4];

        if let Some(variable) = env.variables.get(key) {
            result.push_str(&variable.value);
        } else {
            if !key.is_empty() && !missing.iter().any(|reported| reported == key) {
                missing.push(key.to_owned());
            }
            result.push_str(placeholder);
        }

        rest = &after_open[end + 2..];
    }

    result.push_str(rest);
    result
}

fn secret_values(env: &EnvironmentDoc) -> Vec<&str> {
    let mut values: Vec<&str> = env
        .variables
        .values()
        .filter(|variable| variable.secret && !variable.value.is_empty())
        .map(|variable| variable.value.as_str())
        .collect();
    values.sort_by_key(|left| std::cmp::Reverse(left.len()));
    values
}

fn mask_secrets(value: &str, secrets: &[&str]) -> String {
    let mut masked = value.to_owned();
    for secret in secrets {
        masked = masked.replace(secret, REDACTED);
    }
    masked
}

/// Masks the values of secret variables in a copy of the request headers (RN-012).
pub fn mask_secret_headers(
    headers: &BTreeMap<String, String>,
    env: &EnvironmentDoc,
) -> BTreeMap<String, String> {
    let secrets = secret_values(env);
    headers
        .iter()
        .map(|(name, value)| (name.clone(), mask_secrets(value, &secrets)))
        .collect()
}

/// Masks the values of secret variables in a copy of a payload (RN-012).
pub fn mask_secret_body(body: &str, env: &EnvironmentDoc) -> String {
    mask_secrets(body, &secret_values(env))
}

fn encode_component(value: &str) -> String {
    if value.contains("{{") {
        return value.to_owned();
    }
    byte_serialize(value.as_bytes()).collect()
}

/// Builds the final address from a base address and its enabled query parameters.
///
/// An address that still contains a placeholder is accepted so the request can
/// be sent and the missing variable reported (RN-013).
pub fn build_final_url(
    base_url: &str,
    params: &[QueryParam],
    env: &EnvironmentDoc,
    missing: &mut Vec<String>,
) -> Result<String, BuildError> {
    let mut final_url = interpolate(base_url, env, missing);
    let query: Vec<String> = params
        .iter()
        .filter(|param| param.enabled)
        .map(|param| {
            let key = interpolate(&param.key, env, missing);
            let value = interpolate(&param.value, env, missing);
            format!("{}={}", encode_component(&key), encode_component(&value))
        })
        .collect();

    if !query.is_empty() {
        let separator = if !final_url.contains('?') {
            "?"
        } else if final_url.ends_with('?') || final_url.ends_with('&') {
            ""
        } else {
            "&"
        };
        final_url.push_str(separator);
        final_url.push_str(&query.join("&"));
    }

    if final_url.contains("{{") {
        return Ok(final_url);
    }

    let parsed = url::Url::parse(&final_url).map_err(|_| BuildError::InvalidUrl {
        url: final_url.clone(),
    })?;
    match parsed.scheme() {
        "http" | "https" => Ok(final_url),
        _ => Err(BuildError::InvalidUrl { url: final_url }),
    }
}

/// Interpolates a payload and resolves its content type (RN-011).
pub fn resolve_body(
    body: &RequestBody,
    env: &EnvironmentDoc,
    missing: &mut Vec<String>,
) -> ResolvedBody {
    match body.kind {
        BodyKind::None => ResolvedBody {
            kind: BodyKind::None,
            content: String::new(),
            content_type: None,
        },
        BodyKind::Json | BodyKind::Raw => ResolvedBody {
            kind: body.kind,
            content: interpolate(&body.content, env, missing),
            content_type: (body.kind == BodyKind::Json).then_some(JSON_CONTENT_TYPE.to_owned()),
        },
        BodyKind::Form => {
            let fields: Vec<String> = body
                .fields
                .iter()
                .map(|(key, value)| {
                    let key = interpolate(key, env, missing);
                    let value = interpolate(value, env, missing);
                    format!("{}={}", encode_component(&key), encode_component(&value))
                })
                .collect();
            ResolvedBody {
                kind: BodyKind::Form,
                content: fields.join("&"),
                content_type: Some(FORM_CONTENT_TYPE.to_owned()),
            }
        }
    }
}

/// Applies the resolved content type unless the request set one, and returns the payload (RN-011).
pub fn apply_resolved_body(
    resolved: &ResolvedBody,
    headers: &mut BTreeMap<String, String>,
) -> String {
    if let Some(content_type) = &resolved.content_type {
        if !headers
            .keys()
            .any(|name| name.eq_ignore_ascii_case("content-type"))
        {
            headers.insert("Content-Type".to_string(), content_type.clone());
        }
    }
    resolved.content.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::EnvVariableDoc;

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

    #[test]
    fn ca_005_placeholder_is_replaced_and_the_missing_one_is_reported() {
        let env = env_with(&[("HOST", "example.test", false)]);
        let mut missing = Vec::new();

        let resolved = interpolate("{{HOST}}/{{MISSING}}", &env, &mut missing);

        assert_eq!(resolved, "example.test/{{MISSING}}");
        assert_eq!(missing, ["MISSING"]);
    }

    #[test]
    fn rn_013_unresolved_placeholder_stays_literal_and_is_reported() {
        let env = env_with(&[("HOST", "example.test", false)]);
        let mut missing = Vec::new();

        let resolved = interpolate(
            "{{ HOST }} {{MISSING}}/{{MISSING}} {{OPEN",
            &env,
            &mut missing,
        );

        assert_eq!(resolved, "example.test {{MISSING}}/{{MISSING}} {{OPEN");
        assert_eq!(missing, ["MISSING"]);
    }

    #[test]
    fn rn_010_disabled_query_parameter_never_reaches_the_url() {
        let env = EnvironmentDoc::default();
        let mut missing = Vec::new();
        let params = [
            QueryParam {
                key: "page".to_string(),
                value: "1".to_string(),
                enabled: true,
            },
            QueryParam {
                key: "token".to_string(),
                value: "secret-value".to_string(),
                enabled: false,
            },
        ];

        let url = build_final_url("http://localhost:8080/users", &params, &env, &mut missing)
            .expect("the address is valid");

        assert_eq!(url, "http://localhost:8080/users?page=1");
        assert!(missing.is_empty());
    }

    #[test]
    fn rn_012_secret_value_is_masked_in_the_trail_only() {
        let env = env_with(&[("TOKEN", "top-secret", true)]);
        let headers =
            BTreeMap::from([("Authorization".to_string(), "Bearer top-secret".to_string())]);

        let masked = mask_secret_headers(&headers, &env);

        assert_eq!(masked["Authorization"], "Bearer ***REDACTED***");
        assert_eq!(headers["Authorization"], "Bearer top-secret");
    }

    #[test]
    fn mask_secret_body_replaces_the_secret_value() {
        let env = env_with(&[("TOKEN", "top-secret", true)]);

        assert_eq!(
            mask_secret_body("token=top-secret", &env),
            "token=***REDACTED***"
        );
    }

    #[test]
    fn rn_011_body_kind_resolves_to_the_expected_payload() {
        let env = env_with(&[("NAME", "Ada", false)]);
        let mut missing = Vec::new();

        let json = resolve_body(
            &RequestBody {
                kind: BodyKind::Json,
                content: "{\"name\":\"{{NAME}}\"}".to_string(),
                fields: BTreeMap::new(),
            },
            &env,
            &mut missing,
        );
        assert_eq!(json.content, "{\"name\":\"Ada\"}");
        assert_eq!(json.content_type.as_deref(), Some(JSON_CONTENT_TYPE));

        let mut fields = BTreeMap::new();
        fields.insert("name".to_string(), "{{NAME}}".to_string());
        let form = resolve_body(
            &RequestBody {
                kind: BodyKind::Form,
                content: String::new(),
                fields,
            },
            &env,
            &mut missing,
        );
        assert_eq!(form.content, "name=Ada");
        assert_eq!(form.content_type.as_deref(), Some(FORM_CONTENT_TYPE));

        let raw = resolve_body(&RequestBody::default(), &env, &mut missing);
        assert_eq!(raw.kind, BodyKind::None);
        assert!(raw.content.is_empty());
        assert!(raw.content_type.is_none());
        assert!(missing.is_empty());
    }

    #[test]
    fn apply_resolved_body_keeps_an_explicit_content_type() {
        let resolved = ResolvedBody {
            kind: BodyKind::Json,
            content: "{}".to_string(),
            content_type: Some(JSON_CONTENT_TYPE.to_string()),
        };
        let mut headers = BTreeMap::from([("content-type".to_string(), "text/plain".to_string())]);

        let body = apply_resolved_body(&resolved, &mut headers);

        assert_eq!(body, "{}");
        assert_eq!(headers["content-type"], "text/plain");
        assert_eq!(headers.len(), 1);
    }

    #[test]
    fn build_final_url_refuses_an_invalid_address() {
        let env = EnvironmentDoc::default();
        let mut missing = Vec::new();

        assert!(build_final_url("ftp://example.test/file", &[], &env, &mut missing).is_err());
        assert!(build_final_url("not an address", &[], &env, &mut missing).is_err());
        assert!(build_final_url("{{HOST}}/path", &[], &env, &mut missing).is_ok());
        assert_eq!(missing, ["HOST"]);
    }
}
