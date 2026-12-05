---
type: decision
title: "ADR-0002 — TOML persistence under a user-chosen data root"
description: "Records the decision to persist the configuration, the workspaces, the collections and the environments as TOML documents under a data root chosen during the first run."
resource: "./0002-toml-persistence.md"
status: "Accepted"
stale_after: "2027-12-02"
tags: [adr, decision, persistence, req-0001]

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
  method: "inspection of the data dictionary, the technical specification and the executable contract"

domain:
  artifact_id: "ADR-0002"
  title_pt: "TOML persistence under a user-chosen data root"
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
  traceability: "req-0001 · RF-001 · RF-002 · RN-002 · RN-005 · RN-006 · RN-009 · RN-020"
  issue: "#2"
---

# ADR-0002 — TOML persistence under a user-chosen data root

- **Status:** Accepted
- **Date:** 2026-12-02
- **Requirement traceability:** `req-0001 · RF-001 · RF-002 · RN-002 · RN-005 · RN-006 · RN-009 · RN-020`
- **Related:** `req-0001 · contract-0001-rest-client-mvp` · ADR-0004 (The desktop shell security model) — cross-reference to its path-containment and secret-handling directives
- **Issue:** #2

> **Wave note:** ADR-0004 to ADR-0006 are authored separately in the same wave. They are not reproduced in this file and their content is not assumed here.

## Context

The client stores workspaces, collections, environments and requests, and the version-control bridge (RF-008) exposes that store to the `git` program so two people can work on the same shared collection (RSK-04). The store must therefore be text that a human can read, diff and merge.

The data root is chosen by the user during the guided first run — the application never picks a location on its own (RN-002). Every workspace has an identifier and a folder of its own; adding a workspace never removes or alters the ones that already exist (RN-005). The selected workspace is remembered and restored on the next start (RN-006). A save must not damage the files it does not touch (RN-009). Machine-local overrides and sensitive values must stay out of the shared repository (RN-020, RSK-01).

The constitution fixes the properties the store must have: textual persistence, stable identifiers, deterministic ordering and a versioned schema (`docs/constituicao.md:62-66`). The data layout and the atomic replacement are detailed in the data inventory (`docs/requirement/did/did-req-0001.md:44-64`, `:67-79`) and the specification (`docs/requirement/spec/req-0001-rest-client-mvp.spec:255-266`, `:270-275`, `:281-286`).

## Decision

The persisted format is TOML, one file per document, under the user-chosen data root:

- `config.toml` — the per-user configuration. It only remembers which folder to use, so the data itself stays portable.
- `workspaces/<slug>/workspace.toml` — one workspace document per slug.
- `workspaces/<slug>/collections/<file>.toml` — one file per collection.
- `workspaces/<slug>/environments/<file>.toml` — one file per environment.

Every write is atomic: the new content is written to a uniquely named temporary file in the same directory and then renamed over the target. The previous valid file therefore survives a failed write, and no partial file is ever visible.

Maps are serialised through `BTreeMap`, so an unchanged document always produces byte-identical output. Each persisted document carries a schema version marker, so a format change can be migrated deliberately rather than silently reinterpreted.

The guided first run produces the ignore file — `*.local.toml` and `.env.local` — that keeps machine-local overrides and sensitive values out of the shared repository.

## Consequences

### Positive

- The store is human-reviewable and mergeable by hand, which is what the version-control bridge depends on.
- A save touches exactly one file, so an edit never rewrites a sibling (RN-009).
- The data root is portable because the application holds no hidden state outside it.
- Deterministic output means a document that did not change produces no diff noise.
- Workspace isolation is structural: each workspace owns a folder, so the collections and environments of one workspace cannot be reached from another (RN-007).

### Negative / accepted costs

- The file count grows with the number of collections and environments.
- The schema version marker must be migrated deliberately whenever the format changes.
- The atomic write needs a temporary file in the target directory, which means the directory must be writable.
- Textual storage is not suited to a very large store, which this product does not target.

### Not yet implemented

- The storage helpers, the configuration reader and writer, the workspace lifecycle and the wizard commit path do not exist yet — planned in a later wave (`T-020`, `T-021`, `T-022`, `T-024`).

## Alternatives considered

| Alternative | Why it was rejected |
| --- | --- |
| SQLite | Binary, so not diffable or mergeable by hand; heavier than the target volume; it would make the version-control bridge a conflict-resolution problem rather than a reviewable difference. |
| A single JSON document | No comments, weaker typing, and one document for everything defeats the per-collection file that RN-009 depends on. |
| One global document for all workspaces | No workspace isolation — it breaks RN-007 and CA-014, where the collections and environments of one workspace must never be visible from another. |
| Writing the file in place without a temporary file | A failure mid-write leaves a truncated document; the previous valid content is lost. |
| Serialisation relying on the default map ordering of the format library | Output would not be byte-stable across library versions, producing spurious diffs in the shared repository. |

## References

- `docs/requirement/did/did-req-0001.md:44-64` — storage layout, atomic replacement, `schema_version`.
- `docs/requirement/did/did-req-0001.md:67-79` — `config.toml`.
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:255-266` — persistence layout.
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:270-275` — per-document responsibility table.
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:281-286` — ordering rules.
- `docs/requirement/spec/req-0001-rest-client-mvp.spec:81-86` — patterns: vertical slices, atomic write, `BTreeMap`.
- `docs/constituicao.md:62-66` — textual persistence, stable identifiers, deterministic ordering, versioned schema.
- Requirement RN-002, RN-005, RN-006, RN-009, RN-020.
