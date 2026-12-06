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
  version: 1.8.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "05/12/2026"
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

### 4.1 Workbench extension requirements — REQ-0002 to REQ-0006

These five business requirements detail the capabilities requested on 03/12/2026. They refine the REQ-0001 baseline and do not weaken any of its identifiers or acceptance criteria. All five are in draft state, pending stakeholder approval; their technical specifications, executable contracts and data-dictionary updates are produced before implementation.

| Artifact | Capability | Purpose |
| :--- | :--- | :--- |
| [REQ-0002 — Workspace and collection setup](./requirement/req-0002-workspace-collection-setup.md) | Guided workspace and git binding | Business detail of the setup result and of the visible persistence state: functional requirements `RF-010`..`RF-011`, rules `RN-023`..`RN-027`, criteria `CA-015`..`CA-017` |
| [REQ-0003 — Collection navigator and endpoints](./requirement/req-0003-collection-navigator-endpoints.md) | Collection navigator, endpoint selection, new request and new endpoint | Business rules for listing and selecting, and for creating a request or endpoint: `RF-012`..`RF-014`, `RN-028`..`RN-032`, `CA-018`..`CA-020` |
| [REQ-0004 — Collection variables](./requirement/req-0004-collection-variables.md) | Several variables per collection with individual enable/disable | Distinct from the workspace environment variables of REQ-0001: `RF-015`..`RF-017`, `RN-033`..`RN-038`, `CA-021`..`CA-023` |
| [REQ-0005 — Workbench and documentation side panel](./requirement/req-0005-workbench-documentation-sidepanel.md) | Address, request and response visible together; documentation side panel | Simultaneous workbench regions and the inspector panel, bound to the visual standard: `RF-018`..`RF-019`, `RN-039`..`RN-043`, `RN-052`, `CA-024`..`CA-025` |
| [REQ-0006 — Saved response examples](./requirement/req-0006-saved-response-examples.md) | Saving obtained responses as named examples | Explicitly curated, persisted examples, distinct from the out-of-scope request history: `RF-020`..`RF-021`, `RN-044`..`RN-048`, `CA-026`..`CA-028` |

### 4.2 Workbench extension specifications and contracts — REQ-0002 to REQ-0006

| Artifact | Purpose |
| :--- | :--- |
| [SPEC REQ-0002 — Workspace and collection setup](./requirement/spec/req-0002-workspace-collection-setup.spec) | Technical specification for REQ-0002 (`RF-010`..`RF-011`, `RN-023`..`RN-027`, `CA-015`..`CA-017`) |
| [SPEC REQ-0003 — Collection navigator and endpoints](./requirement/spec/req-0003-collection-navigator-endpoints.spec) | Technical specification for REQ-0003 (`RF-012`..`RF-014`, `RN-028`..`RN-032`, `CA-018`..`CA-020`) |
| [SPEC REQ-0004 — Collection variables](./requirement/spec/req-0004-collection-variables.spec) | Technical specification for REQ-0004 (`RF-015`..`RF-017`, `RN-033`..`RN-038`, `CA-021`..`CA-023`) |
| [SPEC REQ-0005 — Workbench and documentation side panel](./requirement/spec/req-0005-workbench-documentation-sidepanel.spec) | Technical specification for REQ-0005 (`RF-018`..`RF-019`, `RN-039`..`RN-043`, `RN-052`, `CA-024`..`CA-025`) |
| [SPEC REQ-0006 — Saved response examples](./requirement/spec/req-0006-saved-response-examples.spec) | Technical specification for REQ-0006 (`RF-020`..`RF-021`, `RN-044`..`RN-048`, `RN-050`, `RN-051`, `CA-026`..`CA-028`, `CA-034`..`CA-035`) |
| [CONTRACT-0002 — Workspace and collection setup](./requirement/contract/contract-0002-workspace-collection-setup.md) | Executable contract for REQ-0002; readiness gate PASS (v1.0.2, T-204 SSH/SCP credential-free remote clarification recorded) |
| [CONTRACT-0003 — Collection navigator and endpoints](./requirement/contract/contract-0003-collection-navigator-endpoints.md) | Executable contract for REQ-0003; readiness gate FAIL (pending D3 impact, reopen-selection decision and endpoint/base-address terminology confirmation) |
| [CONTRACT-0004 — Collection variables](./requirement/contract/contract-0004-collection-variables.md) | Executable contract for REQ-0004; readiness gate FAIL (pending D3 cross-req revision, persisted field/local-shape and schema compatibility decisions) |
| [CONTRACT-0005 — Workbench and documentation side panel](./requirement/contract/contract-0005-workbench-documentation-sidepanel.md) | Executable contract for REQ-0005; readiness gate FAIL (pending source/storage and panel-state decisions) |
| [CONTRACT-0006 — Saved response examples](./requirement/contract/contract-0006-saved-response-examples.md) | Executable contract for REQ-0006; readiness gate FAIL (pending field names/defaults, max body size, schema/compatibility, snapshot display, confirmation behavior) |

## 5. Prototypes (REQ-0001 to REQ-0006)

Prototype images are stored under `docs/design-system/prototipos/` and are embedded in the requirement documents.

### REQ-0001
- [Guided first run](./design-system/prototipos/req-0001/req-0001-guided-first-run.png)
- [Workbench](./design-system/prototipos/req-0001/req-0001-workbench.png)
- [Setup summary](./design-system/prototipos/req-0001/req-0001-setup-summary.png)

### REQ-0002 to REQ-0006
- Manifest: [manifest.json](./design-system/prototipos/req-0002-0006/manifest.json)
- REQ-0002: [Step 1](./design-system/prototipos/req-0002-0006/req-0002-step1-storage-directory.png), [Step 2 existing](./design-system/prototipos/req-0002-0006/req-0002-step2-git-setup-existing-repo.png), [Step 2 new](./design-system/prototipos/req-0002-0006/req-0002-step2-git-setup-create-new-repo.png), [Step 2 invalid remote](./design-system/prototipos/req-0002-0006/req-0002-step2-git-setup-invalid-remote.png), [Step 3](./design-system/prototipos/req-0002-0006/req-0002-step3-endpoints.png), [Step 4](./design-system/prototipos/req-0002-0006/req-0002-step4-workspace-details.png), [Step 5](./design-system/prototipos/req-0002-0006/req-0002-step5-review-and-create.png), [RF-011 states](./design-system/prototipos/req-0002-0006/req-0002-rf011-persistence-indicator-states.png)
- REQ-0003: [Selected endpoint](./design-system/prototipos/req-0002-0006/req-0003-navigator-selected-endpoint.png), [Add request/endpoint](./design-system/prototipos/req-0002-0006/req-0003-add-request-endpoint.png), [Invalid endpoint](./design-system/prototipos/req-0002-0006/req-0003-invalid-endpoint.png), [Empty navigator](./design-system/prototipos/req-0002-0006/req-0003-empty-navigator.png)
- REQ-0004: [Variables workbench](./design-system/prototipos/req-0002-0006/req-0004-variables-workbench.png), [Disabled/missing](./design-system/prototipos/req-0002-0006/req-0004-disabled-missing-blocked.png), [Persistence/resolution](./design-system/prototipos/req-0002-0006/req-0004-persistence-resolution.png), [Sensitive](./design-system/prototipos/req-0002-0006/req-0004-sensitive-variable.png)
- REQ-0005: [Workbench simultaneous](./design-system/prototipos/req-0002-0006/req-0005-workbench-simultaneous.png), [Doc panel selection](./design-system/prototipos/req-0002-0006/req-0005-doc-panel-selection.png), [Narrow overlay](./design-system/prototipos/req-0002-0006/req-0005-narrow-overlay.png)
- REQ-0006: [Save example](./design-system/prototipos/req-0002-0006/req-0006-save-example.png), [Examples list/view](./design-system/prototipos/req-0002-0006/req-0006-examples-list-view.png), [Masking/confirmation](./design-system/prototipos/req-0002-0006/req-0006-masking-confirmation.png), [Body notices](./design-system/prototipos/req-0002-0006/req-0006-body-notices.png)

## 6. Reading order

1. [Project README](../README.md) — the repository entry point: product vision, prerequisites and the eight verification commands.
2. [Constitution](./constituicao.md) and [architecture](./architecture-tech-stack.md) — the constraints every change must respect.
3. Architecture decision records (Section 2) — the six decisions that encode those constraints; each record names the requirement identifiers it serves.
4. [Visual standard](./design-system/padrao-visual.md) (Section 3) — the tokens, type scale and component states every screen must use.
5. [REQ-0001](./requirement/req-0001-rest-client-mvp.md) — what is delivered and why, in business language, for stakeholder approval.
6. [SPEC REQ-0001](./requirement/spec/req-0001-rest-client-mvp.spec) — how it is built.
7. [CONTRACT-0001](./requirement/contract/contract-0001-rest-client-mvp.md) — how it is executed and how it is verified.
8. [API-REQ-0001](./requirement/api/api-req-0001.md) and [DID-REQ-0001](./requirement/did/did-req-0001.md) — the two domain contracts referenced by the specification.
9. [Cross-artifact analysis](./requirement/analise/analise-req-0001.md) and [quality checklist](./requirement/checklist/checklist-req-0001.md) — the closing gates.
10. [REQ-0002](./requirement/req-0002-workspace-collection-setup.md) — the visible result of workspace and version-control binding.
11. [REQ-0003](./requirement/req-0003-collection-navigator-endpoints.md) — the collection navigator, endpoint selection and creation of a request or endpoint.
12. [REQ-0004](./requirement/req-0004-collection-variables.md) — per-collection variables and their individual switches, separate from environment variables.
13. [REQ-0005](./requirement/req-0005-workbench-documentation-sidepanel.md) — the simultaneous workbench regions and the documentation side panel.
14. [REQ-0006](./requirement/req-0006-saved-response-examples.md) — saving obtained responses as named examples, not as history.

## 7. Scope of this set

The set covers the first usable version of the client: guided first run, workspaces, collections and requests, environments and variables, variable substitution, request execution, the activity trail, the version-control bridge, and appearance plus localization. REQ-0002 to REQ-0006 detail the workbench extensions requested on 03/12/2026: the visible workspace and version-control state, the collection navigator with endpoint selection and creation, per-collection variables with individual switches, simultaneous address/request/response regions, a documentation side panel, and user-curated saved response examples. These five requirements refine the REQ-0001 baseline without weakening it. Collection variables are the only place of variables of the application (decision of 03/12/2026); environments stop defining variables and REQ-0001 will be revised. gRPC, SOAP/WSDL, OpenAPI and WSDL import, request history, cookie jar, authentication helpers, the request builder from schema, and the packaging and release pipeline are explicitly out of scope; request history remains excluded despite the addition of saved examples.

## 8. Conventions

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
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.5.0 | Indexed REQ-0002 to REQ-0006 |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.6.0 | Review corrections applied to REQ-0002 to REQ-0006; decisions on endpoints and base address, documentation panel, collection variables, sensitive values and repository address recorded |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.7.0 | Indexed specs REQ-0002..REQ-0006 and added executable contracts CONTRACT-0005 and CONTRACT-0006 (CONTRACT-0002..0004 listed as pending); README index synchronized. |
| 05/12/2026 | Rodrigo Araujo Barbosa | 1.8.0 | Updated CONTRACT-0002 index status to PASS (v1.0.2, T-204 SSH/SCP credential-free remote clarification); Wave 1 REQ-0002 doc sync reflected. |
