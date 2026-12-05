---
type: contract
title: "CONTRACT-0003 — Collection navigator, endpoint selection and new items"
description: "Executable contract for REQ-0003: workspace-scoped collection/request navigator, base endpoint selection, and creation of new requests and endpoints with stable RF/RN/CA traceability and binary PASS/FAIL criteria."
resource: "./contract-0003-collection-navigator-endpoints.md"
tags: [contract, executable, gate, navigator, collections, endpoints]

sources:
  - type: document
    label: "Business requirement"
    url: "../req-0003-collection-navigator-endpoints.md"
  - type: document
    label: "Technical specification"
    url: "../spec/req-0003-collection-navigator-endpoints.spec"
  - type: document
    label: "Baseline requirement (REQ-0001)"
    url: "../req-0001-rest-client-mvp.md"
  - type: document
    label: "Design intent baseline"
    url: "../did/did-req-0001.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-04T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-04T00:00:00Z"
  method: "inspection of req-0003, req-0003.spec, req-0001 baseline, and contract-0001 format; blocking decisions resolved by user (endpoint selection persisted in workspace.toml; endpoint = relative path terminology)"

status: draft
stale_after: "2027-03-04"

domain:
  artifact_id: "contract-0003"
  title_pt: "Contrato executável — Navegador de coleções, seleção de endpoint e novos itens"
  version: 1.0.2
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "04/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0003-collection-navigator-endpoints.md"
  source_spec: "req-0003-collection-navigator-endpoints.spec"
  readiness_gate: "PASS"
---

# CONTRACT-0003 — Collection navigator, endpoint selection and new items

## 1. Objective and Scope

Compact, verifiable brief for execution and validation of `REQ-0003`. It does not replace `../req-0003-collection-navigator-endpoints.md` (business) nor `../spec/req-0003-collection-navigator-endpoints.spec` (technical); where this contract is silent, the specification governs.

* **In scope:** the workspace-scoped navigator for collections/requests/endpoints (`RF-012`), creation of a new request in the selected collection (`RF-013`), creation of a new base endpoint in the active workspace (`RF-014`), rules `RN-028`..`RN-032`, `RN-049`, and acceptance criteria `CA-018`..`CA-020`.
* **Referenced baseline (REQ-0001, not redefined here):** `RF-002`, `RF-003`, `RF-009`, `RN-004`, `RN-007`, `RN-008`, `RN-009`, `RN-011`, `RN-022`, `CA-003`, `CA-014`. REQ-0001 remains authoritative for the request/collection model, absolute-endpoint validation baseline, workspace isolation, deterministic persistence, and visual/i18n constraints.
* **Out of scope:** a second request/collection model (REQ-0001 `RF-003`, `RN-008`..`RN-011` remain source), request history/cookies/auth helpers/OpenAPI import (REQ-0001 section 2.2), endpoint deletion, collection import, per-collection variables/saved response examples (REQ-0004/REQ-0006), and rename/reorder behavior beyond REQ-0001 baseline.
* **Hard constraints carried from REQ-0003/spec:** endpoint addresses are stored relative to `{{base_url}}` (`RN-031`, `RN-049`); selecting an endpoint MUST NOT change `{{base_url}}`, any variable value, or any stored address of another endpoint (`RF-012`, `CA-018`, `RSK-09`); navigator shows only active-workspace items (`RN-028`, `RN-007`, `CA-014`, `RSK-08`); the selected endpoint is persisted in `workspace.toml` as `selected_endpoint_id` and restored on reopen (`RF-012`, `RN-031`, `CA-018`, `RSK-10`).

**Terminology (resolved 04/12/2026, user decision "Endpoint = caminho relativo"):**

| Term | Definition |
| :--- | :--- |
| **Endpoint** | A stored request address of a collection, written as a relative path combined with the base address (for example `/orders`, `/auth/login`, or `{{base_url}}/orders` in stored/request form as defined by REQ-0003). |
| **Base address** | The root URL used to resolve endpoints, represented by the `{{base_url}}` value (for example `https://api.example.com`). |
| **Workspace endpoint entries (`workspace.toml` `endpoints[]`)** | Initial base-address entries registered by workspace setup (REQ-0001 baseline); they are not REQ-0003 endpoints. |

## 2. Stable Identifiers and Candidate Target Files

### 2.1 Core crate — `crates/rest-debug-core` (candidate)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/src/collection.rs` | alter | create request with stable ID, name, method, URL/address, user-chosen position; keep deterministic order | `req-0003 · RF-013 · RN-029 · RN-032 · CA-019`; baseline `req-0001 · RF-003 · RN-008 · RN-009 · RN-011 · CA-003` | `cargo test -p rest-debug-core --test collection_persistence` (regression) plus REQ-0003 request-creation test |
| `crates/rest-debug-core/src/workspace.rs` | alter | create/list/select base endpoint for active workspace; validate absolute `http://`/`https://` base address; persist/restore `selected_endpoint_id` in workspace document | `req-0003 · RF-012 · RF-014 · RN-030 · RN-031 · RN-032 · CA-018 · CA-019 · CA-020`; baseline `req-0001 · RF-002 · RN-004 · RN-007` | workspace/endpoint validation tests pass; invalid address writes no file; selected endpoint persists in `workspace.toml` and restores on reopen |
| `crates/rest-debug-core/src/storage.rs` | review/alter if needed | atomic write and path containment for target-only saves | `req-0003 · RN-032 · CA-019`; baseline `req-0001 · RN-009` | sibling files keep identical bytes; no `.tmp` residue |
| `crates/rest-debug-core/src/interpolate.rs` | review | case-sensitive `{{base_url}}` handling remains exact (no case normalization) | `req-0003 · RF-012 · RN-049 · CA-018` | interpolation/selection tests confirm exact match only |

### 2.2 Desktop shell — `src-tauri` (candidate)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src-tauri/src/commands.rs` | alter | expose commands for navigator load, endpoint selection context, create request, create endpoint; structured validation errors | `req-0003 · RF-012 · RF-013 · RF-014 · RN-028 · RN-030 · CA-018 · CA-019 · CA-020` | command returns structured error for invalid endpoint and does not mutate workspace on failure |
| `src-tauri/src/lib.rs` | alter | register new commands | `req-0003 · RF-012 · RF-013 · RF-014` | `cargo build -p rest-debug-shell` succeeds |
| `src-tauri/src/state.rs` | review/alter if needed | active workspace scoping; load/publish selected endpoint from workspace document (`selected_endpoint_id`) after reopen | `req-0003 · RF-012 · RN-028 · RN-031 · CA-018 · RSK-10` | no cross-workspace data leakage; selected endpoint restored from persisted workspace state and not silently rewritten |

### 2.3 Frontend — `src/` (candidate)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src/lib/components/CollectionNavigator.svelte` (or equivalent) | create/alter | workspace-scoped collections/requests/endpoints list; accessible selected state (not color-only) | `req-0003 · RF-012 · RN-028 · RN-022 · CA-018 · RSK-08`; baseline `req-0001 · RF-009` | UI shows only active workspace items; selected state has non-color cue |
| `src/lib/stores/app.svelte.ts` | alter | load navigator data, track selected endpoint/request, create request/endpoint actions; persist selected endpoint after each selection (no batch); no mutation of stored addresses/base_url on selection | `req-0003 · RF-012 · RF-013 · RF-014 · RN-028 · RN-031 · RN-049 · CA-018 · CA-019 · RSK-09 · RSK-10` | selecting endpoint changes workbench selection and persists `selected_endpoint_id` in workspace document after each selection; no base/address rewrite |
| `src/lib/components/RequestEditor.svelte` / workbench | alter | open selected endpoint/request context in workbench | `req-0003 · RF-012 · CA-018` | selected endpoint opens with address/request/response context |
| `src/lib/api/adapter.ts` | alter | adapter methods for navigator load/create request/create endpoint | `req-0003 · RF-012 · RF-013 · RF-014` | `npm run check` passes; components do not call Tauri directly |
| `src/lib/api/tauri-adapter.ts` | alter | Tauri adapter implementation for new methods | `req-0003 · RF-012 · RF-013 · RF-014` | `npm run check` passes |
| `src/lib/api/mock-adapter.ts` | alter | mock adapter parity for browser tests | `req-0003 · RF-012 · RF-013 · RF-014 · CA-018 · CA-019 · CA-020` | `npm run e2e` passes against mock adapter |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | alter | labels/messages for navigator, add request/endpoint, invalid endpoint | `req-0003 · RF-012 · RF-013 · RF-014 · CA-020`; baseline `req-0001 · RF-009 · RN-022` | key parity passes; no hard-coded UI strings |

### 2.4 Verification artifacts (candidate)

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/tests/collection_persistence.rs` | alter | new request keeps stable ID and user-chosen position; siblings unchanged | `req-0003 · RF-013 · RN-029 · RN-032 · CA-019`; baseline `CA-003` | `cargo test -p rest-debug-core --test collection_persistence` |
| `crates/rest-debug-core/tests/workspace_session.rs` | alter | workspace scoping and endpoint creation/listing behavior (active workspace only) | `req-0003 · RF-014 · RN-028 · RN-030 · CA-018 · CA-019 · RSK-08`; baseline `CA-014` | `cargo test -p rest-debug-core --test workspace_session` |
| `tests/e2e/workspace.spec.ts` or `tests/e2e/navigator.spec.ts` | create/alter | navigator selection, add request/endpoint, invalid endpoint refusal | `req-0003 · CA-018 · CA-019 · CA-020` | `npm run e2e` passes |

**Candidate-path note:** exact file names/component split MUST be confirmed by the implementer before edit (AGENTS.md §2.1/§8). Existing files may be `alter`; missing files may be `create`. No file outside the confirmed slice may be changed without contract/plan update.

## 3. Inputs, Outputs and Dependencies

### 3.1 Dependencies

| Dependency / interface | Type | Reference | Observation |
| :--- | :--- | :--- | :--- |
| REQ-0003 business rules and CAs | `req` | `../req-0003-collection-navigator-endpoints.md` | `RF-012`..`RF-014`, `RN-028`..`RN-032`, `RN-049`, `CA-018`..`CA-020` implemented as stated |
| REQ-0003 technical spec | `spec` | `../spec/req-0003-collection-navigator-endpoints.spec` | candidate files/flows followed; pending items resolved or explicitly tracked |
| REQ-0001 baseline model | `req` | `../req-0001-rest-client-mvp.md` | no second request/collection definition; baseline IDs remain authoritative |
| REQ-0001 API/data contracts | `api` / `data` | `../api/api-req-0001.md`, `../did/did-req-0001.md` | adapter/command/data shapes stay consistent; endpoint terminology ambiguity resolved before implementation |
| Core persistence/atomic write | `service` | `crates/rest-debug-core/src/storage.rs` | target-only atomic save; siblings unchanged |
| Frontend adapter boundary | `service` | `src/lib/api/adapter.ts` | UI uses adapter only; mock mirrors Tauri |
| Visual standard / i18n | `doc` | `../design-system/padrao-visual.md`, `src/lib/i18n/*` | selected state not color-only; labels from catalogs; semantic tokens only |

### 3.2 Inputs and outputs

* **Inputs:** active workspace context; stored workspace/collection/request/endpoint documents; persisted `workspace.selected_endpoint_id` (when present); user actions (select endpoint, select request, add request, add endpoint/base-address entry).
* **Outputs:** updated collection document (new request) or workspace endpoint/base-address store (new endpoint entry) written atomically; updated navigator/workbench selection state; `workspace.toml` updated with `selected_endpoint_id` after each endpoint selection (save-on-selection, not batch); structured validation error for invalid base-address/endpoint address.
* **Never an output:** rewritten `{{base_url}}` value, rewritten stored addresses of other endpoints, or cross-workspace collection/endpoint data.
* **Terminology note (resolved):** "endpoint" means the relative path used by a request (for example `/orders`) combined with the base address (`{{base_url}}`, root URL). The workspace `endpoints[]` entries remain REQ-0001 baseline base-address records; naming in implementation must follow this glossary and avoid model drift.

### 3.3 Governing ADRs / baseline decisions

| ADR / decision | Governed section | Identifiers served |
| :--- | :--- | :--- |
| [ADR-0001 — Vertical slice organisation](../../decisions/0001-vertical-slice-organisation.md) | §2.1, §2.2, §2.3 | `req-0003 · RF-012 · RF-013 · RF-014`; baseline `RF-003` |
| [ADR-0002 — TOML persistence](../../decisions/0002-toml-persistence.md) | §2.1, §2.4 | `req-0003 · RN-029 · RN-032 · CA-019`; baseline `RN-009` |
| [ADR-0006 — Frontend adapter boundary](../../decisions/0006-frontend-adapter-boundary.md) | §2.3, §2.4 | `req-0003 · RF-012 · CA-018 · CA-019 · CA-020`; baseline `RF-009` |
| REQ-0001 RN-004/RN-007/RN-008/RN-009/RN-022 | §2, §4 | baseline constraints referenced by REQ-0003 |

## 4. Binary Verification Criteria (`PASS` / `FAIL`)

### 4.1 Per-criterion table

| ID | Binary criterion | Command / verification | Expected observation | Fails when |
| :--- | :--- | :--- | :--- | :--- |
| `CA-018` | Collections/endpoints are listed for active workspace; endpoint selection opens endpoint without mutating base/addresses and is persisted/restored on reopen | `cargo test -p rest-debug-core --test workspace_session` (isolation/regression) + REQ-0003 navigator/selection test (Rust or e2e, to be named in implementation) | Navigator shows both collections and their endpoints for active workspace; selecting `{{base_url}}/orders` (endpoint relative path resolved against base address) opens selected endpoint with address/request/response; `{{base_url}}` value unchanged; no other stored endpoint address rewritten; no other-workspace item shown; `workspace.toml` records `selected_endpoint_id` after each selection and the same endpoint is restored on reopen/restart | Cross-workspace item appears, selection rewrites base/address, selected endpoint not opened correctly, selection not persisted after each change, or selected endpoint not restored on reopen |
| `CA-019` | New request and new endpoint are created, persisted, and survive restart with target-only writes | `cargo test -p rest-debug-core --test collection_persistence` + workspace endpoint persistence test + restart/reload assertion | New request appears in collection list and new endpoint in endpoint list; both survive reload/restart; new request has stable ID and position; sibling collections/environments keep previous content | ID/position missing or unstable, item not persisted after restart, or sibling file changes |
| `CA-020` | Invalid endpoint is refused with reason and no file write | endpoint validation test (`cargo test -p rest-debug-core` targeted test) + e2e invalid-input assertion | Address not starting with `http://` or `https://` is refused; reason identified; no file written | invalid address accepted or any file written despite refusal |

### 4.2 Whole-suite / regression commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
npm run check
npm run build
npm run check:i18n
npm run check:tokens
npm run e2e
```

Command applicability is subject to existing project manifests/scripts. If a command is unavailable in the current scaffold, record evidence as `N/A` with command/output in the execution ledger; do not claim PASS.

### 4.3 Execution order

| Order | Target | Verification | Depends on |
| :--- | :--- | :--- | :--- |
| 1 | Confirm candidate paths and pending decisions (`⏳ PENDENTE`) | path confirmation evidence in AD-6/ledger | — |
| 2 | Core request/endpoint create + validation + workspace scoping | targeted Rust tests | 1 |
| 3 | Commands/adapter wiring | `cargo build -p rest-debug-shell` / `npm run check` | 2 |
| 4 | Navigator UI + i18n/tokens | `npm run check:i18n && npm run check:tokens && npm run build` | 3 |
| 5 | CA-018/019/020 e2e/regression | `npm run e2e` + targeted cargo tests | 4 |

## 5. Readiness Gate

Subject to `docs/requirement/skills/prontidao.md` when available (fallback: AGENTS.md §2.5 checklist).

### Veredito — Spec Readiness Gate (`REQ-0003`)

* **Result:** PASS
* **Artifacts evaluated:** `req-0003-collection-navigator-endpoints.md` (v1.2.0), `req-0003-collection-navigator-endpoints.spec` (v1.1.0), `contract-0003-collection-navigator-endpoints.md` (v1.0.2, this artifact)
* **Resolved blocking decisions:**
  * Endpoint selection on reopen: **persisted in `workspace.toml`** as `selected_endpoint_id` (`Option<String>`), restored on reopen. User decision recorded 04/12/2026. Save-on-selection required after each selection (not batch), recorded as `RSK-10`.
  * Terminology/model: **endpoint = relative path** (for example `/orders`, `/auth/login`) combined with the **base address** (`{{base_url}}`, root URL). User decision "Endpoint = caminho relativo (Recomendado)" recorded 04/12/2026. Workspace `endpoints[]` remain REQ-0001 baseline base-address entries.
* **Non-blocking pending items:**
  * `⏳ PENDENTE [verification naming] — dono: implementer/tester-quality` — exact new test file/command names for CA-018/019/020 are candidate until implementation creates them.
* **D3 impact (acknowledged 04/12/2026):** D3 (collection variables are the only variables, user-approved decision) means REQ-0001 `RF-004`/`RN-007` will be revised in a future wave to remove variable support from environments; REQ-0003 is consistent with D3. This is a known consequence of an already-approved decision, not a new decision. Navigator/layout and `{{base_url}}` collection-variable terminology remain consistent with this consequence.
* **Action required (if FAIL):** None. Non-blocking verification naming remains tracked.

## 6. Risks, Open Items, and Clarification

### 6.1 Risks and open items

| ID | Type | Description | Owner | Status | Blocking |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `RSK-08` | Risk | Cross-workspace data appears in navigator | `implementer` / `tester-quality` | Open — mitigate with active-workspace scoping (`RN-028`, `CA-018`) | No |
| `RSK-09` | Risk | Selecting an endpoint silently rewrites stored request/base addresses | `implementer` / `tester-quality` | Open — mitigate with selection-only state and no address rewrite (`RF-012`, `RN-031`, `CA-018`) | No |
| `RSK-10` | Risk | Selected endpoint is lost or inconsistently restored because selection is not persisted immediately | `implementer` / `tester-quality` | Open — mitigate by persisting `workspace.selected_endpoint_id` after each selection (save-on-selection, not batch) and restoring on reopen (`RF-012`, `RN-031`, `CA-018`) | No |

**Pending (non-blocking):**
- `⏳ PENDENTE [verification naming] — dono: implementer/tester-quality` — exact new test file/command names for CA-018/019/020 are candidate until implementation creates them.

**Resolved items (evidence-based):**
- **Endpoint selection on reopen (resolved 04/12/2026):** user chose "Persistido no workspace.toml". `selected_endpoint_id` (`Option<String>`) is stored in the workspace document and restored on reopen; save occurs after each selection (not batch).
- **Terminology/model (resolved 04/12/2026):** user chose "Endpoint = caminho relativo (Recomendado)". Endpoint = relative path (for example `/orders`, `/auth/login`) combined with the base address; base address = root URL (`{{base_url}}`). Workspace `endpoints[]` remain REQ-0001 baseline base-address entries.

### 6.2 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial executable contract for REQ-0003 covering RF-012/RF-013/RF-014, RN-028..RN-032, RN-049, CA-018..CA-020, RSK-08/RSK-09, with referenced REQ-0001 baselines and honest FAIL readiness due to pending decisions. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.1 | Acknowledged D3 impact as known consequence of approved decision (REQ-0001 RF-004/RN-007 revision pending in future wave; REQ-0003 consistent with D3). Readiness remains FAIL due genuine blocking terminology/model decision. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.2 | Resolved blocking decisions: endpoint selection persisted in `workspace.toml` (`selected_endpoint_id`, restored on reopen; save after each selection, `RSK-10`); terminology fixed as endpoint = relative path and base address = root URL (`{{base_url}}`). Readiness gate promoted to PASS. |

### 6.3 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the contract |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 04/12/2026 | Which IDs must this contract cover? | REQ-0003 RF-012,RF-013,RF-014,RN-028..RN-032,RN-049,CA-018..CA-020,RSK-08,RSK-09; referenced REQ-0001 baselines included where appropriate. | Resolved | Task input | Sections 1,2,4,5 |
| 04/12/2026 | Which endpoint is selected when workbench reopens? | Persisted in `workspace.toml` as `selected_endpoint_id` (`Option<String>`); restored on reopen. Save occurs after each selection (not batch). | Resolved (persisted) | User decision 04/12/2026 | §1, §2.1, §2.2, §2.3, §3.2, §4.1, §5, §6.1 |
| 04/12/2026 | What is the endpoint/base-address terminology for REQ-0003? | Endpoint = relative path (for example `/orders`, `/auth/login`) combined with the base address; base address = root URL (`{{base_url}}`). Workspace `endpoints[]` remain REQ-0001 baseline base-address entries. | Resolved (endpoint = relative path) | User decision 04/12/2026 | §1, §3.2, §4.1, §5, §6.1 |
| 04/12/2026 | What is the D3 impact on REQ-0003? | Acknowledged. D3 (collection variables are the only variables, user-approved decision) means REQ-0001 `RF-004`/`RN-007` will be revised in a future wave to remove variable support from environments; REQ-0003 is consistent with D3. This is a known consequence of an already-approved decision, not a new decision. | Resolved (acknowledged) | REQ-0004 D3 / cross-req | §1, §3.1, §5 |
| 03/12/2026 | Does selecting endpoint rewrite stored addresses? | No; selection changes workbench context only. | Resolved | REQ-0003 CA-018/RN-031 | §1, §4.1 |
| 03/12/2026 | How is invalid endpoint handled? | Refuse absolute non-http/https address, identify reason, write no file. | Resolved | REQ-0003 RN-030/CA-020 | §4.1 |
