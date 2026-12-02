---
type: index
title: "REST Debug — documentation index"
description: "Root table of contents of the REST Debug documentation set."
resource: "./README.md"
tags: [index, toc]
status: draft
stale_after: "2027-03-02"
domain:
  artifact_id: "docs-index"
  title_pt: "Documentation index — REST Debug"
  version: 1.4.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
---

# REST Debug — documentation index

Root table of contents for the documentation set of the REST Debug desktop client. Every artifact below lives under this folder; links are relative to this file.

## 1. Governance

| Artifact | Purpose |
| :--- | :--- |
| [Project README](../README.md) | Repository entry point: product vision, prerequisites, bootstrap commands, the workspace layout and the eight verification commands |
| [Contribution guide](../CONTRIBUTING.md) | Contribution rules: language, architecture, branching and commit conventions, development setup, verification, AI-assisted work and the recorded decision to defer `CODE_OF_CONDUCT.md` |
| [Test strategy and acceptance criteria](./quality/test-strategy.md) | Test layers and ownership, the `CA-#` and `req-0001 · RF/RN/CA` traceability conventions, the evidence convention, the current coverage state and the wave-4 CI enforcement proposal |
| [Project constitution](./constituicao.md) | Binding principles: one-way dependency, vertical slices, single owner per artifact, secret masking, versioned schema, deterministic ordering, evidence-based verification, English-language clause |
| [Architecture and technology stack](./architecture-tech-stack.md) | Layered architecture, pinned dependency versions with the verification command of each row, workspace layout, integration points and the eight continuous-integration commands — `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `npm run check`, `npm run build`, `npm run check:i18n`, `npm run check:tokens` and `npm run e2e` — plus the index of the six architecture decision records, the semantic token system, the `npm run tauri` launcher and the SHA-pinned CI actions |

## 2. Architecture decision records — `docs/decisions/`

The architectural decisions of the project are recorded one per file. Each record states the decision, its rationale and the requirement identifiers it serves.

| Artifact | Purpose |
| :--- | :--- |
| [ADR-0001 — Vertical slice organisation and one-way dependency direction](./decisions/0001-vertical-slice-organisation.md) | The codebase is organised as vertical slices and the dependency points in one direction only, from the interface to the desktop commands to the domain core |
| [ADR-0002 — TOML persistence under a user-chosen data root](./decisions/0002-toml-persistence.md) | The stored documents are plain-text TOML files, replaced atomically and carrying a `schema_version`, under a data root the user chooses during the first run |
| [ADR-0003 — Transport and TLS posture](./decisions/0003-transport-and-tls.md) | Plain HTTP over TLS provided by a pure-Rust stack; no native TLS dependency and no proxy support |
| [ADR-0004 — The desktop shell security model](./decisions/0004-desktop-shell-security-model.md) | The shell exposes no additional capability, restricts the content security policy, masks secrets only in the activity trail and confines every path to the data root |
| [ADR-0005 — Execution model: the runner controller and the activity trail](./decisions/0005-execution-model-runner-and-trail.md) | The request runs in the background under an asynchronous runner controller, and the trail records one outgoing and one incoming entry per request |
| [ADR-0006 — The frontend adapter boundary and the mock adapter](./decisions/0006-frontend-adapter-boundary.md) | The interface talks to a typed adapter that has a desktop-backed implementation and a stand-in one, so the same interface runs in a plain browser |

## 3. Visual standard — `docs/design-system/`

| Artifact | Purpose |
| :--- | :--- |
| [Visual standard — REST Debug](./design-system/padrao-visual.md) | Normative visual contract: semantic colour tokens with the measured contrast matrix, six-step type scale, 4px contiguous spacing scale, component and state inventory, motion rules and the 17 wave-0 deviations with their fixes |

## 4. Requirement set — REQ-0001 (REST Client MVP)

| Artifact | Purpose |
| :--- | :--- |
| [REQ-0001 — REST Client MVP](./requirement/req-0001-rest-client-mvp.md) | Business requirement: intent, scope, actors, functional requirements `RF-001`..`RF-009`, business rules `RN-001`..`RN-022`, acceptance criteria `CA-001`..`CA-014`, ASCII wireframes, non-functional requirements, local risk slice and clarification log |
| [SPEC REQ-0001 — REST Client MVP](./requirement/spec/req-0001-rest-client-mvp.spec) | Technical specification: layer and vertical-slice map, exact target file paths, class, sequence and flow diagrams, the adapter boundary, the persisted document model, the implementation order and the test plan |
| [CONTRACT-0001 — REST Client MVP](./requirement/contract/contract-0001-rest-client-mvp.md) | Executable contract: stable identifiers, candidate target files, dependencies, binary `PASS`/`FAIL` criteria and the Spec Readiness Gate verdict |
| [API-REQ-0001 — REST Debug command surface](./requirement/api/api-req-0001.md) | Command contract of the desktop shell: arguments, result shapes, the tagged error shape and the matching frontend adapter interface |
| [DID-REQ-0001 — Persisted documents](./requirement/did/did-req-0001.md) | Data dictionary of the four TOML document kinds, the ignore file and the per-user bootstrap file; the entity-relationship diagram is explicitly not applicable |
| [Cross-artifact analysis — REQ-0001](./requirement/analise/analise-req-0001.md) | Consistency analysis across the requirement triad and the correlated artifacts; verdict `APROVADO` |
| [Quality checklist — REQ-0001](./requirement/checklist/checklist-req-0001.md) | Final quality gate over the eight quality dimensions; verdict `APROVADO` |

## 5. Reading order

1. [Project README](../README.md) — the repository entry point: product vision, prerequisites and the eight verification commands.
2. [Constitution](./constituicao.md) and [architecture](./architecture-tech-stack.md) — the constraints every change must respect.
3. Architecture decision records (Section 2) — the six decisions that encode those constraints; each record names the requirement identifiers it serves.
4. [Visual standard](./design-system/padrao-visual.md) (Section 3) — the tokens, type scale and component states every screen must use.
5. [REQ-0001](./requirement/req-0001-rest-client-mvp.md) — what is delivered and why, in business language, for stakeholder approval.
6. [SPEC REQ-0001](./requirement/spec/req-0001-rest-client-mvp.spec) — how it is built.
7. [CONTRACT-0001](./requirement/contract/contract-0001-rest-client-mvp.md) — how it is executed and how it is verified.
8. [API-REQ-0001](./requirement/api/api-req-0001.md) and [DID-REQ-0001](./requirement/did/did-req-0001.md) — the two domain contracts referenced by the specification.
9. [Cross-artifact analysis](./requirement/analise/analise-req-0001.md) and [quality checklist](./requirement/checklist/checklist-req-0001.md) — the closing gates.

## 6. Scope of this set

The set covers the first usable version of the client: guided first run, workspaces, collections and requests, environments and variables, variable substitution, request execution, the activity trail, the version-control bridge, and appearance plus localization. gRPC, SOAP/WSDL, OpenAPI and WSDL import, request history, cookie jar, authentication helpers, the request builder from schema, and the packaging and release pipeline are explicitly out of scope.

## 7. Conventions

* All project documentation is written in English, as required by the repository governance rules.
* Traceability uses the `·` separator and the identifier only, for example `req-0001 · RF-005`.
* Every artifact carries an OKF v0.2 frontmatter block with `domain.author`, `domain.skill_version`, `status` and `stale_after`.
* Each artifact closes with a change history and a clarification log.
* Architectural decisions are recorded in the series of Section 2; each record names the requirement identifiers it serves, and the requirement repeats that mapping in its own traceability section.
* The visual standard of Section 3 is owned by the `designer`; the semantic tokens are the only place a colour literal is allowed.
* The `npm run tauri` launcher is the CLI entry point for issue #1; `npm run tauri -- --version` reports `tauri-cli 2.13.0`, and third-party CI actions are pinned to commit SHAs with `permissions: contents: read`.

## 8. Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Documentation index created for the REQ-0001 requirement set |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Synchronised with the foundation scaffold: the continuous-integration command set is now described as eight commands with their names, and the root `README.md` was added to the index and to the reading order |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Section 2 added: the six architecture decision records of issue #2 are indexed as a single group and inserted in the reading order between the architecture overview and the requirement |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Indexed the visual standard (`docs/design-system/padrao-visual.md`) as Section 3 and in the reading order; renumbered the following sections |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.3.0 | Synchronised the index descriptions with the wave-0 visual and infrastructure fixes: semantic token system, `tauri` launcher, SHA-pinned CI actions and the ADR series pointer; the visual standard entry is unchanged |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.4.0 | Indexed the contribution guide and the test strategy, and recorded the deferred code-of-conduct decision |
