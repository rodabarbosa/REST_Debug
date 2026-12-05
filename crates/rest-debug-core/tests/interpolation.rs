//! req-0001 · RF-005 · RN-010 · RN-012 · RN-013 · CA-005 — Acceptance tests for
//! request preparation through the public API of `rest_debug_core::interpolate`.
//!
//! The cases mirror `contract-0001-rest-client-mvp.md` §4.1 (CA-005) and the
//! adversarial clauses of T-014: a missing placeholder stays literal and is
//! reported, a disabled query parameter never reaches the URL, and secret
//! masking touches only the trail copy — never the transmitted value.

use std::collections::BTreeMap;

use rest_debug_core::collection::{BodyKind, QueryParam, RequestBody};
use rest_debug_core::environment::{EnvVariableDoc, EnvironmentDoc};
use rest_debug_core::interpolate::{
    apply_resolved_body, build_final_url, interpolate, mask_secret_body, mask_secret_headers,
    resolve_body,
};

/// req-0001 · CA-005 — An environment with the named variables used by the cases.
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

/// req-0001 · CA-005 · RN-013 — `{{A}}/{{B}}` resolves A, keeps `{{B}}` literal,
/// reports B once and still builds a sendable address (it does not refuse).
#[test]
fn ca_005_missing_placeholder_stays_literal_is_reported_and_request_is_still_built() {
    let env = env_with(&[("A", "resolved-value", false)]);
    let mut missing = Vec::new();

    let resolved = interpolate("{{A}}/{{B}}", &env, &mut missing);
    assert_eq!(resolved, "resolved-value/{{B}}");
    assert_eq!(missing, ["B"]);

    let mut build_missing = Vec::new();
    let url = build_final_url(
        "http://localhost:8080/{{A}}/{{B}}",
        &[],
        &env,
        &mut build_missing,
    )
    .expect("an unresolved placeholder must not refuse the request");
    assert_eq!(url, "http://localhost:8080/resolved-value/{{B}}");
    assert_eq!(build_missing, ["B"]);
}

/// req-0001 · CA-005 · RN-010 — A disabled query parameter is absent from the
/// final URL even though it remains in the request definition.
#[test]
fn ca_005_rn_010_disabled_query_parameter_never_reaches_the_final_url() {
    let env = env_with(&[("HOST", "localhost", false)]);
    let mut missing = Vec::new();
    let params = [
        QueryParam {
            key: "page".to_string(),
            value: "1".to_string(),
            enabled: true,
        },
        QueryParam {
            key: "token".to_string(),
            value: "super-secret".to_string(),
            enabled: false,
        },
    ];

    let url = build_final_url("http://{{HOST}}:8080/users", &params, &env, &mut missing)
        .expect("the address is valid");

    assert_eq!(url, "http://localhost:8080/users?page=1");
    assert!(!url.contains("token"), "disabled key leaked: {url}");
    assert!(
        !url.contains("super-secret"),
        "disabled value leaked: {url}"
    );
    assert!(missing.is_empty());
}

/// req-0001 · CA-005 · RN-012 — Masking applies to the trail copy only: the
/// headers and the payload actually transmitted keep the clear-text value.
#[test]
fn ca_005_rn_012_secret_values_are_masked_in_the_trail_only() {
    let env = env_with(&[("TOKEN", "top-secret", true)]);
    let headers = BTreeMap::from([("Authorization".to_string(), "Bearer top-secret".to_string())]);

    let masked_headers = mask_secret_headers(&headers, &env);
    assert_eq!(masked_headers["Authorization"], "Bearer ***REDACTED***");
    assert_eq!(headers["Authorization"], "Bearer top-secret");
    assert_eq!(
        mask_secret_body("{\"token\":\"top-secret\"}", &env),
        "{\"token\":\"***REDACTED***\"}"
    );

    let mut missing = Vec::new();
    let resolved = resolve_body(
        &RequestBody {
            kind: BodyKind::Json,
            content: "{\"token\":\"top-secret\"}".to_string(),
            fields: BTreeMap::new(),
        },
        &env,
        &mut missing,
    );
    let mut transmitted_headers = headers.clone();
    let transmitted = apply_resolved_body(&resolved, &mut transmitted_headers);
    assert!(transmitted.contains("top-secret"));
    assert_eq!(transmitted_headers["Authorization"], "Bearer top-secret");
    assert!(missing.is_empty());
}

/// req-0001 · CA-005 — Placeholders in a body resolve like those in the URL:
/// known names are substituted and missing ones stay literal and are reported.
#[test]
fn ca_005_body_placeholders_resolve_and_report_missing() {
    let env = env_with(&[("NAME", "Ada", false)]);
    let mut missing = Vec::new();

    let resolved = resolve_body(
        &RequestBody {
            kind: BodyKind::Json,
            content: "{\"name\":\"{{NAME}}\",\"token\":\"{{TOKEN}}\"}".to_string(),
            fields: BTreeMap::new(),
        },
        &env,
        &mut missing,
    );

    assert_eq!(
        resolved.content,
        "{\"name\":\"Ada\",\"token\":\"{{TOKEN}}\"}"
    );
    assert_eq!(missing, ["TOKEN"]);
}
