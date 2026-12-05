---
type: decision
title: "ADR-0001 — Vertical slice organisation and one-way dependency direction"
description: "Records the decision to organise the codebase as vertical slices with a one-way dependency direction (Svelte → Tauri commands → Rust core)."
resource: "./0001-vertical-slice-organisation.md"
status: "Accepted"
stale_after: "2027-12-02"
tags: [adr, decision, architecture, req-0001]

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
  method: "inspection of the requirement, the executable contract and the workspace manifests"

domain:
  artifact_id: "ADR-0001"
  title_pt: "Vertical slice organisation and one-way dependency direction"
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
  traceability: "req-0001 · RF-003 · RN-007 · RN-009"
  issue: "#2"
---

# ADR-0001 — Vertical slice organisation and one-way dependency direction

- **Status:** Accepted
- **Date:** 2026-12-02
- **Requirement traceability:** `req-0001 · RF-003 · RN-007 · RN-009`
- **Related:** `req-0001 · contract-0001-rest-client-mvp` · ADR-0004
- **Issue:** #2

> **Wave note:** ADR-0004 to ADR-0006 are authored separately in the same wave. They are not reproduced in this file and their content is not assumed here.

## Context

The product is a desktop REST client with a growing number of feature areas: workspaces, collections, environments, the activity trail and the version-control bridge. The repository rules require that a feature owns its own model, transport binding, Tauri command and interface, and that dependencies flow one way — Svelte → Tauri commands → Rust core. The core must never import the interface.

A second constraint comes from the requirement itself: the interface must run in a plain browser against a stand-in data source (`docs/requirement/req-0001-rest-client-mvp.md:392`). That condition is only satisfiable if the rules of the domain live outside the desktop shell and the interface talks to them through a replaceable boundary.

The requirement also fixes isolation rules that a layer-first layout tends to blur: collections, environments and requests belong to exactly one workspace and are never visible from another (RN-007), and saving one collection rewrites only that collection's file — every other file of the workspace keeps its exact content (RN-009). Both are properties of the code structure, not of a single function.

## Decision

The code base is split by feature, not by technical layer.

The Rust core is a separate crate, `crates/rest-debug-core`, that carries no dependency on `tauri` and no knowledge of the interface. The shell, `src-tauri`, is the only layer that knows both: it owns the Tauri commands and the glue that binds a slice to the interface. The core's public surface is expressed in terms of the domain only.

The rule is mechanically checkable, not a convention. `crates/rest-debug-core/Cargo.toml:12-20` lists the core's dependencies — `directories`, `reqwest`, `serde`, `serde_json`, `thiserror`, `tokio`, `toml`, `url` — and no `tauri`. `Cargo.lock:2753-2764` shows the `rest-debug-core` stanza with no `tauri` entry, so the dependency direction cannot be broken without failing the lock file. The workspace layout in `Cargo.toml:10-11` names the two members.

Within the core, each feature area becomes a vertical slice that owns its model, its persistence and its transport binding. The slice map in the specification (`docs/requirement/spec/req-0001-rest-client-mvp.spec:105-118`) is the unit of work and the unit of review; the contract fixes the core module and symbol map (`docs/requirement/contract/contract-0001-rest-client-mvp.md:57-70`). The slice boundaries are what make RN-007 and RN-009 enforceable — a slice reaches only its own documents.

The shell side carries a thin layer of glue per slice, and the shell's shared state module is planned in `T-040` (`planning/001-rest-client-mvp.md:493-498`).

## Consequences

### Positive

- The core compiles and its tests run without a display server or a webview.
- Adding a transport or a storage engine later does not touch the interface.
- The slice map is the unit of work and the unit of review, so a feature's change stays inside its own boundary.
- The interface stays replaceable, which is what makes the browser verification against a stand-in data source possible.
- The dependency direction is verifiable mechanically (`Cargo.lock:2753-2764`), not merely asserted in review.

### Negative / accepted costs

- A slice that needs the interface must reach it through the shell, so the shell holds a thin layer of glue per slice.
- The interface and the core are released together, because the contract between them is the adapter.
- A change that crosses slices touches more than one crate.

### Not yet implemented

- The 12 core modules do not exist yet — planned in `T-002` (`planning/001-rest-client-mvp.md:237-244`). The crate documentation names 11 slices (`crates/rest-debug-core/src/lib.rs:11-12`); the twelfth module is `error`, the shared shell-facing taxonomy.
- The frontend adapter layer `src/lib/api/` does not exist yet — planned in `T-041` (`planning/001-rest-client-mvp.md:502-507`).
- The shell-side state module `src-tauri/src/state.rs` does not exist yet — planned in `T-040` (`planning/001-rest-client-mvp.md:493-498`).

## Alternatives considered

| Alternative | Why it was rejected |
| --- | --- |
| A single crate holding the core and the shell | Blurs the boundary between the domain and the desktop host, and destroys the `Cargo.lock` proof of the dependency direction. The repository rules require the core to be importable without the interface. |
| `core/` and `adapters/` split by technical layer | The repository `AGENTS.md` requires a feature to own its slice. A layer split makes one feature's change span several directories and puts the review boundary in the wrong place. |
| Protocol and request preparation logic in the interface | Breaks the one-way dependency, duplicates the rule logic that the requirement places in the core, and makes the browser verification condition meaningless — the stand-in data source could not honour the same rules. |
| The interface calling the transport directly | Puts the credential and the environment resolution in the webview, which the shell's security model (ADR-0004) forbids. |

## References

- Repository `AGENTS.md` — vertical slices; dependency direction Svelte → Tauri commands → Rust core; the core never imports the UI; all artifacts in English.
- `docs/constituicao.md:62-66` — textual persistence, stable identifiers, deterministic ordering, versioned schema.
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:105-118` — slice map.
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:81-86` — patterns: vertical slices, atomic write, `BTreeMap`.
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:287` — adapter boundary.
- `docs/requirement/contract/contract-0001-rest-client-mvp.md:57-70` — core module and symbol map.
- `docs/requirement/req-0001-rest-client-mvp.md:392` — the interface must run in a plain browser against a stand-in data source.
- `Cargo.toml:10-11` — workspace members `crates/rest-debug-core` and `src-tauri`.
- `Cargo.lock:2753-2764` — the `rest-debug-core` stanza has no `tauri` entry.
- `crates/rest-debug-core/Cargo.toml:12-20` — core dependencies; no `tauri`.
- `crates/rest-debug-core/src/lib.rs:11-12` — the slice names.
- Requirement RN-007, RN-009.
