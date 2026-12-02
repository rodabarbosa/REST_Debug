---
type: decision
title: "ADR-0006 — The frontend adapter boundary and the mock adapter"
description: "Records the boundary between the interface and the desktop shell: a typed adapter contract with a Tauri-backed implementation and a mock implementation that lets the interface run in a plain browser."
resource: "./0006-frontend-adapter-boundary.md"
status: "Accepted"
stale_after: "2027-12-02"
tags: [adr, decision, frontend, adapter, req-0001]

sources:
  - type: document
    label: "Business requirement — REST Client MVP"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Command contract — REST Client MVP"
    url: "../requirement/api/api-req-0001.md"
  - type: document
    label: "Technical specification — REST Client MVP"
    url: "../requirement/spec/req-0001-rest-client-mvp.spec"

generated:
  by: "Opencode — architecture agent"
  timestamp: "2026-12-02T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T00:00:00Z"
  method: "inspection of the command contract and of the adapter boundary section of the technical specification"

domain:
  artifact_id: "ADR-0006"
  title_pt: "The frontend adapter boundary and the mock adapter"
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
  traceability: "req-0001 · RF-009 · RN-021 · RN-022"
  issue: "#2"
---

# ADR-0006 — The frontend adapter boundary and the mock adapter

- **Status:** Accepted
- **Date:** 2026-12-02
- **Requirement traceability:** `req-0001 · RF-009 · RN-021 · RN-022`
- **Related:** `req-0001 · contract-0001-rest-client-mvp` · ADR-0001 · ADR-0002 · ADR-0003 · ADR-0004
- **Issue:** #2

> **Wave context.** ADR-0001, ADR-0002, ADR-0003 and ADR-0004 are authored separately in the same wave and are not reproduced here; they are cross-referenced below by number, with the title given on first mention. ADR-0001 carries the one-way dependency direction this ADR relies on, ADR-0004 carries the desktop shell security model that the Tauri adapter sits inside, and ADR-0002 (TOML persistence under a user-chosen data root) and ADR-0003 (Transport and TLS posture) define their own subjects in their own files.

## Context

The interface is Svelte and must not know how the data is reached. The requirement records a browser-runnable interface as a **verification condition**: the interface must be runnable in a plain browser against a stand-in data source, so that the interface can be verified in a browser and in continuous integration without a display server or the desktop shell (`docs/requirement/req-0001-rest-client-mvp.md:392`).

The visible text must come from the translation catalogs with an English fallback — every visible text comes from the translation catalogs; a missing translation falls back to English (RN-021, `:140`) — and every colour comes from a shared semantic definition; no screen hard-codes a colour (RN-022, `:141`).

The command surface is fixed at 23 commands (`docs/requirement/api/api-req-0001.md:47`, enumeration at `:76`–`:102`), each with a matching interface method (§5.1, `:241`–`:267`). The adapter boundary itself is specified in §3.4 of the specification (`docs/requirement/spec/req-0001-rest-client-mvp.spec:287`–`:322`).

## Decision

The interface never talks to the transport directly. It calls an **adapter** — one method per contracted command, 23 methods in total, mirroring `api-req-0001.md` §5.1 exactly (`api-req-0001.md:241`–`:267`).

Two implementations exist:

- the **Tauri adapter**, which invokes the shell commands;
- the **mock adapter**, which serves canned data.

The mock adapter is not a test double bolted on afterwards — it is a **verification condition** of the requirement (`req-0001:392`). The specification states it plainly: the mock adapter is a test double, **not a second implementation of the domain** (`spec:320`). The rule logic lives in the core, so the mock does not re-implement it.

Visible text comes only from the catalogs, and a missing key falls back to English (RN-021); colours come only from the shared token file (RN-022).

## Consequences

### Positive

- The end-to-end suite runs in a browser against the mock, so the continuous-integration loop needs no display server and no desktop shell (`req-0001:392`).
- The shell becomes replaceable, because the interface only knows the adapter.
- Adding a command means adding exactly one adapter method, and the command contract's §5.1 map keeps that explicit (`api-req-0001.md:241`–`:267`).
- The theme and the translation rules can be verified in the same browser run, which is how the appearance and the fallback rules become testable rather than aspirational (RN-021, RN-022).

### Negative / accepted costs

- The adapter is one more layer to maintain, and a command change touches the contract, the shell and the adapter.
- The mock's canned data can drift from the real behaviour, which is why the mock is explicitly not allowed to re-implement the domain (`spec:320`); the substitution rules stay in the core.
- The mock must be maintained alongside the real contract as the command surface grows.

### Not yet implemented

The adapter layer does not exist yet — planned in `T-041`. The theme tokens and the translation catalogs with their parity check exist (`T-006`); the interface components that consume the adapter are planned in later waves.

## Alternatives considered

| Alternative | Why it was rejected |
| --- | --- |
| The interface calling the shell's `invoke` directly | Couples the interface to the desktop host and makes the browser verification condition impossible — the interface could not run outside the shell (`req-0001:392`). |
| Duplicating the request and preparation logic inside the mock | Two implementations of the same rules that drift apart; the mock would then be a second source of truth for behaviour that the requirement places in the core (`spec:320`). |
| Stubbing at the network level instead of at the command level | Cannot model the 23-command surface, the structured error shape or the command-specific result shapes (`api-req-0001.md:47`, `:76`–`:102`). |
| Embedding the catalog keys in the components | Inline strings break the fallback rule of RN-021 and make the catalogs decorative instead of authoritative. |
| A single adapter that branches on the runtime | Puts the environment check in the request path; a separate implementation per environment keeps the production path free of test branches. |

## References

- `docs/requirement/spec/req-0001-rest-client-mvp.spec:287`–`:322`, `:320`
- `docs/requirement/api/api-req-0001.md:47`, `:76`–`:102`, `:241`–`:267`
- `docs/requirement/req-0001-rest-client-mvp.md:140`, `:141`, `:392`
- `docs/requirement/contract/contract-0001-rest-client-mvp.md:104-107`
