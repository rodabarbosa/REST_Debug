---
type: decision
title: "ADR-0005 — Execution model: the runner controller and the activity trail"
description: "Records the execution model: the asynchronous runner controller that serialises requests, the activity trail of outgoing and incoming events, and the rule that secret masking is a diagnostic-view concern."
resource: "./0005-execution-model-runner-and-trail.md"
status: "Accepted"
stale_after: "2027-12-02"
tags: [adr, decision, execution, runner, req-0001]

sources:
  - type: document
    label: "Business requirement — REST Client MVP"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Executable contract — REST Client MVP"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"
  - type: document
    label: "Technical specification — REST Client MVP"
    url: "../requirement/spec/req-0001-rest-client-mvp.spec"

generated:
  by: "Opencode — architecture agent"
  timestamp: "2026-12-02T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T00:00:00Z"
  method: "inspection of the requirement, the executable contract and the project constitution"

domain:
  artifact_id: "ADR-0005"
  title_pt: "Execution model: the runner controller and the activity trail"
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
  traceability: "req-0001 · RF-006 · RF-007 · RN-013 · RN-014 · RN-015 · RN-017 · RN-018"
  issue: "#2"
---

# ADR-0005 — Execution model: the runner controller and the activity trail

- **Status:** Accepted
- **Date:** 2026-12-02
- **Requirement traceability:** `req-0001 · RF-006 · RF-007 · RN-013 · RN-014 · RN-015 · RN-017 · RN-018`
- **Related:** `req-0001 · contract-0001-rest-client-mvp` · ADR-0001 · ADR-0002 · ADR-0003 · ADR-0004
- **Issue:** #2

> **Wave context.** ADR-0001, ADR-0002, ADR-0003 and ADR-0004 are authored separately in the same wave and are not reproduced here; they are cross-referenced below by number, with the title given on first mention. ADR-0001 carries the one-way dependency direction that this ADR preserves, ADR-0004 carries the desktop shell security model, and ADR-0002 (TOML persistence under a user-chosen data root) and ADR-0003 (Transport and TLS posture) define their own subjects in their own files.

## Context

A request is sent in the background under a time limit; the window stays usable while it runs (RN-014, `docs/requirement/req-0001-rest-client-mvp.md:133`). The client must show what left and what came back: the captured answer records the status, the elapsed time, the response headers and the response body (RN-015, `:134`). The trail must survive a failed request — it records one outgoing entry before the request leaves and one incoming entry after the answer arrives, even when the request fails (RN-017, `:136`). The trail can be cleared, filtered and copied (RN-018, `:137`). An unresolved `{{PLACEHOLDER}}` stays exactly as written and is reported as a warning; it never prevents the request from being sent (RN-013, `:132`).

Two boundaries constrain the design. The core must stay free of any interface concern, and the constitution forbids blocking the interface thread on network work (`docs/constituicao.md:58`), while the dependency direction is one-way (`docs/constituicao.md:50`). The trail belongs to the current session only and is not persisted (`req-0001:390`). Masking is confined to diagnostics (`docs/constituicao.md:56`, `:57`), so the trail records the request as it was prepared and sent, and secret masking remains a diagnostic-view concern rather than a trail concern.

The trail model is specified as a `DebugEvent` with an `Out` and an `In` variant (`docs/requirement/contract/contract-0001-rest-client-mvp.md:69`), and the runner controller symbols are part of the same contract (`contract-0001-rest-client-mvp.md:71`).

## Decision

The core owns a **runner controller** built on `tokio::sync::mpsc`.

The interface triggers a request and **polls** for messages; it never blocks a thread on a channel receive. Polling, rather than a blocking receive, is what keeps the window usable while the request is in flight (RN-014).

The activity trail is a structured event stream whose entries carry an `Out` and an `In` variant (`contract-0001-rest-client-mvp.md:69`). Exactly one outgoing entry is recorded before the request leaves, and exactly one incoming entry after the answer arrives — **including when the request fails** (RN-017). The trail is session-scoped and is never written to disk (`req-0001:390`).

An unresolved `{{PLACEHOLDER}}` stays literal and is reported as a warning; it never prevents the request from being sent (RN-013). The captured answer carries the status, the elapsed time, the response headers and the response body (RN-015). The trail can be cleared, filtered and copied (RN-018).

The core module layout follows `T-002`: `crates/rest-debug-core/src/lib.rs:1-12` enumerates 11 slices, and `T-002` declares 12 modules, the twelfth being `error` — the shared shell-facing taxonomy created by `T-013`, which also carries the runner controller and the trail model of this ADR.

## Consequences

### Positive

- The interface never owns a blocking wait, so a slow or unreachable endpoint cannot freeze the window (RN-014, RSK-02).
- The trail has a deterministic shape — one entry out, one entry in, in every outcome — which makes it assertable and makes a failure visible instead of silent (RN-017).
- The core stays unaware of the interface, which is what keeps the one-way dependency of ADR-0001 intact.
- The trail costs nothing to persist because it is not persisted (`req-0001:390`).

### Negative / accepted costs

- Polling means the interface checks for messages on an interval, so there is a small latency between an event and its appearance.
- The trail lives in memory, so closing the application discards it; a history across sessions is not available in this delivery (`req-0001:390`).
- Producing a trail entry on failure means the failure path must be written with the same care as the success path, which is more code than a single success-only log.

### Not yet implemented

The trail model (`T-012`), the error taxonomy and the runner controller (`T-013`) and the transport module (`T-031`) do not exist yet — planned in later waves.

## Alternatives considered

| Alternative | Why it was rejected |
| --- | --- |
| Blocking the interface thread on a channel receive | The window would freeze for the duration of every request, breaking RN-014 and reproducing RSK-02. |
| The core pushing events straight through the command layer | Couples the core to the shell and breaks the one-way dependency of ADR-0001; the core would need to know the transport mechanism. |
| A shared global event bus | Hidden coupling between slices, and a slice cannot be tested in isolation. |
| Persisting the trail across sessions | Out of scope by the requirement's Clarification Log (`req-0001:390`); it would also put request metadata — possibly including an address — into the shared repository. |
| Recording the trail only on success | A failed request would leave no evidence, contradicting RN-017, which requires an incoming entry even when the request fails. |

## References

- `docs/constituicao.md:50`, `:56`, `:57`, `:58`
- `docs/requirement/contract/contract-0001-rest-client-mvp.md:69`, `:71`
- `docs/requirement/req-0001-rest-client-mvp.md:132`–`:137`, `:390`
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:287`–`:322`
- `crates/rest-debug-core/src/lib.rs:1-12`
