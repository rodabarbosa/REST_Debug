---
type: decision
title: "ADR-0003 — Transport and TLS posture"
description: "Records the decision to use reqwest with rustls and no native TLS, with HTTP proxy support explicitly out of scope, and to limit the transport to plain HTTP."
resource: "./0003-transport-and-tls.md"
status: "Accepted"
stale_after: "2027-12-02"
tags: [adr, decision, transport, security, req-0001]

sources:
  - type: document
    label: "Business requirement — REST Client MVP"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Command contract — REST Client MVP"
    url: "../requirement/api/api-req-0001.md"
  - type: document
    label: "Executable contract — REST Client MVP"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"

generated:
  by: "Opencode — architecture agent"
  timestamp: "2026-12-02T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T00:00:00Z"
  method: "inspection of the workspace manifest and the command contract"

domain:
  artifact_id: "ADR-0003"
  title_pt: "Transport and TLS posture"
  version: 1.0.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  requirement_ref: "req-0001"
  spec_ref: "../requirement/spec/req-0001-rest-client-mvp.spec"
  traceability: "req-0001 · RF-006 · RN-013 · RN-014 · RN-015"
  issue: "#2"
---

# ADR-0003 — Transport and TLS posture

- **Status:** Accepted
- **Date:** 2026-12-02
- **Requirement traceability:** `req-0001 · RF-006 · RN-013 · RN-014 · RN-015`
- **Related:** `req-0001 · contract-0001-rest-client-mvp`
- **Issue:** #2

> **Wave note:** ADR-0004 to ADR-0006 are authored separately in the same wave. They are not reproduced in this file and their content is not assumed here.

## Context

The client sends HTTP requests in the background under a time limit, and the window must stay usable while they run (RN-014). The captured answer records the status, the elapsed time, the response headers and the response body (RN-015). An unresolved `{{PLACEHOLDER}}` stays exactly as written and is reported as a warning; it never prevents the request from being sent (RN-013).

The requirement's Clarification Log fixes the first delivery to plain web requests: gRPC and SOAP/WSDL are excluded and stay in the roadmap (`docs/requirement/req-0001-rest-client-mvp.md:389`). The client must build and run identically on the three target platforms, and the transport must therefore not depend on a per-platform TLS prerequisite.

The transport dependency is already pinned in the workspace manifest (`Cargo.toml:24-30`), so this decision records the posture that the manifest implements rather than introducing a new dependency.

## Decision

The transport is `reqwest` with `default-features = false` and the `rustls-tls` feature (`Cargo.toml:24-30`). Native TLS is not used: neither `default-tls` nor `native-tls` is enabled. The `system-proxy` feature is not enabled.

The client speaks plain HTTP and HTTPS only. A request runs in the background under a time limit, and the answer is captured as status, elapsed time, response headers and body. An unresolved `{{PLACEHOLDER}}` stays literal and is reported as a warning — it never prevents the request from being sent (RN-013).

## Consequences

### Positive

- The TLS implementation is a Rust dependency rather than a platform one, so the behaviour and the build are identical on Linux, macOS and Windows.
- The build needs no OpenSSL development package, which removes a common native-build failure.
- The certificate verification behaviour does not vary with the host's configuration.

### Negative / accepted costs

- A user behind a corporate proxy is not served, because the feature is not enabled — this is a deliberate omission that a later decision may add.
- The Rustls root store is used rather than the operating system's, so an enterprise root certificate installed only on the machine is not honoured until it is added to the store.
- Only HTTP and HTTPS are reachable, so gRPC and SOAP/WSDL clients remain roadmap items.

### Not yet implemented

- The transport module, the response capture and the request preparation do not exist yet — planned in a later wave.

## Alternatives considered

| Alternative | Why it was rejected |
| --- | --- |
| `reqwest` with its default features | The default set includes `default-tls`, which pulls the platform's native TLS stack. That reintroduces the per-platform build variation this decision exists to remove. |
| `native-tls` explicitly | Same objection, stated directly: it binds the client to the platform's TLS implementation and its build prerequisites. |
| Enabling `system-proxy` speculatively | The word "proxy" appears nowhere in the demand, the requirement or the specification (`docs/requirement/api/api-req-0001.md:48`, `:315`). A capability nobody asked for is not contracted, and it is not free — it changes how every request resolves its destination. |
| Implementing gRPC and SOAP/WSDL in the first delivery | Excluded by the requirement's Clarification Log (`docs/requirement/req-0001-rest-client-mvp.md:389`); each transport would multiply the preparation and capture surface before the core is proven. |
| Sending the request on the interface thread | The window would freeze for the duration of the request, breaking RN-014. |

## References

- `Cargo.toml:24-30` — `reqwest` with `default-features = false` plus `rustls-tls`; no `system-proxy`.
- `docs/requirement/api/api-req-0001.md:48`, `:315` — the proxy is explicitly out of scope.
- `docs/requirement/req-0001-rest-client-mvp.md:389` — plain HTTP only; gRPC and SOAP/WSDL excluded.
- `docs/requirement/contract/contract-0001-rest-client-mvp.md:57-70` — core module and symbol map.
- Requirement RN-013, RN-014, RN-015.
