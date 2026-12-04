---
type: spec
title: "REQ-0003 - Collection navigator, endpoint selection and new items — Technical Specification"
description: "Technical specification for the collection/request navigator, base endpoint selection, and creation of new requests and endpoints in REST Debug."
resource: ./docs/requirement/spec/req-0003-collection-navigator-endpoints.spec
tags:
  - spec
  - requirement
  - rest-debug
  - collections
  - navigator
  - endpoints
  - requests
sources:
  - ../req-0003-collection-navigator-endpoints.md
  - ../req-0002-workspace-collection-setup.md
  - ./req-0001-rest-client-mvp.spec
  - ../../architecture-tech-stack.md
  - ../../constituicao.md
  - ../../design-system/padrao-visual.md
  - ../../decisions/ADR-0002.md
  - ../../decisions/ADR-0003.md
generated: 2026-12-04T00:00:00Z
verified:
  status: generated
  by: Rodrigo Araujo Barbosa
  verified_at: 2026-12-04T00:00:00Z
  notes: "Rewritten to align traceability with REQ-0003 origin IDs. Pending contract artifact, endpoint reopen selection decision, and client verification. Not client-approved."
status: draft
stale_after: 2026-06-04T00:00:00Z
domain:
  artifact_id: SPEC-0003
  title_pt: "Especificação Técnica — Navegador de coleções, seleção de endpoint e novos itens"
  version: "1.1.0"
  skill_version: "2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "2026-12-04"
  updated: "2026-12-04"
  bundle: null
  language: en
  req_origem: "../req-0003-collection-navigator-endpoints.md"
  contract_ref: "../contract/contract-0003-collection-navigator-endpoints.md"
  tasks_status: "Backlog"
---

# REQ-0003 — Collection navigator, endpoint selection and new items — Technical Specification

> **Artifact ID:** `SPEC-0003`
> **Origin requirement:** [`req-0003-collection-navigator-endpoints.md`](../req-0003-collection-navigator-endpoints.md)
> **Executable contract:** `../contract/contract-0003-collection-navigator-endpoints.md` — **not yet created**; contract authoring is owned by `writer` and is a prerequisite for the implementation readiness gate (`AGENTS.md` §2.5, AD-207).
> **Constitution:** [`docs/constituicao.md`](../../constituicao.md)
> **Architecture / stack:** [`docs/architecture-tech-stack.md`](../../architecture-tech-stack.md)

## 1. Business Requirement Summary

REQ-0003 defines the navigation area where users browse collections and requests of the active workspace, select a base endpoint for the work in progress, and create new requests and endpoints without leaving the workbench. The requirement preserves REQ-0001 baselines for collections/requests/endpoints (`RF-002`, `RF-003`) and strengthens workspace isolation, stable identifiers, deterministic persistence, and visual/i18n rules.

This specification translates the approved business requirement into implementation-ready technical guidance. It does not invent requirements. Open decisions from REQ-0003 are recorded as `⏳ PENDENTE`.

## 2. Scope and Traceability

### 2.1 In scope

- Navigator listing collections and requests of the active workspace (`RF-012`, `RN-028`, `CA-018`).
- Endpoint selection that opens the endpoint in the workbench with its address/request/response and does not rewrite stored addresses or base variable values (`RF-012`, `RN-031`, `RN-049`, `CA-018`).
- Creation of a new request inside the selected collection (`RF-013`, `RN-029`, `RN-032`, `CA-019`).
- Creation of a new base endpoint for the active workspace (`RF-014`, `RN-030`, `RN-032`, `CA-019`, `CA-020`).
- Preservation of REQ-0001 baseline constraints: endpoint/request model, identifier/order rules, absolute endpoint validation, isolation, deterministic storage, i18n and semantic tokens (`RF-002`, `RF-003`, `RF-009`, `RN-004`, `RN-007`, `RN-008`, `RN-009`, `RN-011`, `RN-022`, `CA-003`, `CA-014`).

### 2.2 Out of scope

- A second definition of request/collection model; REQ-0001 `RF-003`, `RN-008`..`RN-011` remain authoritative.
- Request history, cookies, authentication helpers, OpenAPI import (REQ-0001 section 2.2).
- Endpoint deletion, collection import from files, per-collection variables, saved response examples (REQ-0004/REQ-0006).
- Rename/reorder behavior beyond REQ-0001 baseline (`RN-008`, `CA-003`).

### 2.3 Terminology

| Term | Meaning | IDs |
| :--- | :--- | :--- |
| **Endpoint** | Stored request address of a collection, written relative to base address variable (`{{base_url}}/path`) | `RF-012`, `RN-031`, `RN-049` |
| **Base address** | Value of the `{{base_url}}` variable defined in the collection (REQ-0004) | `RN-031` |
| **Workspace setup endpoints** | Initial base addresses registered in workspace document; not endpoints in the collection sense above | `RF-014` scope note |

### 2.4 Requirement coverage matrix

| Origin ID | Type | Requirement summary | Spec sections | Verification / evidence target |
| :--- | :--- | :--- | :--- | :--- |
| `RF-002` | Baseline (REQ-0001) | Workspace/endpoints baseline; endpoint registration and base address rules remain authoritative | 3.1, 4.4, 6.2 | REQ-0001 workspace/endpoint regression |
| `RF-003` | Baseline (REQ-0001) | Collections/requests baseline; request model, identifiers, ordering remain authoritative | 3.1, 4.2, 6.2 | REQ-0001 collection/request regression |
| `RF-009` | Baseline (REQ-0001) | Theming/localization use semantic tokens and i18n catalogs | 3.5, 4.5, 6.2 | i18n/token checks; UI review |
| `RF-012` | REQ-0003 | Navigator selects endpoint and opens it in workbench; address is relative to `{{base_url}}`; selection does not change base variable or other endpoint addresses | 3.2, 3.3, 4.1, 4.3, 5.1, 6.1 | Navigator selection integration/e2e; `CA-018` |
| `RF-013` | REQ-0003 | User can add a new request to selected collection; request has name, method, address, stable position and is persisted | 3.4, 4.2, 5.2, 6.1 | Request creation persistence test; `CA-019` |
| `RF-014` | REQ-0003 | User can add a new base endpoint to active workspace with label and absolute address; appears and selectable immediately | 3.4, 4.4, 5.2, 5.3, 6.1 | Endpoint creation/validation tests; `CA-019`, `CA-020` |
| `RN-004` | Baseline (REQ-0001) | Invalid/missing required input refused and writes no file | 4.4, 5.3, 6.2 | Validation regression; `CA-020` |
| `RN-007` | Baseline (REQ-0001) | Collections belong to one workspace; switching swaps visible set | 3.2, 4.1, 5.1, 6.2 | Workspace isolation regression; `CA-014`, `CA-018` |
| `RN-008` | Baseline (REQ-0001) | Request keeps stable identifier when renamed/reordered; written in user-chosen order | 3.4, 4.2, 5.2, 6.2 | Collection persistence regression; `CA-003`, `CA-019` |
| `RN-009` | Baseline (REQ-0001) | Save rewrites only target document; siblings keep exact content | 3.4, 4.2, 4.4, 5.2, 6.2 | Atomic save/sibling isolation regression; `CA-019` |
| `RN-011` | Baseline (REQ-0001) | Request/query/header/body model baseline remains authoritative | 3.4, 4.2, 6.2 | Request model regression |
| `RN-022` | Baseline (REQ-0001) | Visual standard semantic tokens/component states; no hard-coded color; selected state not color-only | 3.5, 4.5, 6.2 | Token/lint/UI review |
| `RN-028` | REQ-0003 | Navigator shows only collections, requests and endpoints of active workspace | 3.2, 4.1, 5.1, 6.1 | Workspace-scoped navigator test; `CA-018` |
| `RN-029` | REQ-0003 | New request keeps identifier on rename/reorder and is written in user-chosen order | 3.4, 4.2, 5.2, 6.1 | Request creation/order/id stability test; `CA-019` |
| `RN-030` | REQ-0003 | New endpoint address must be absolute and start with `http://` or `https://`; invalid refused, no file written | 4.4, 5.3, 6.1 | Endpoint validation test; `CA-020` |
| `RN-031` | REQ-0003 | Base address is `{{base_url}}` variable value in collection; changing it affects endpoints using variable without rewriting stored addresses | 3.3, 4.3, 5.1, 6.1 | Selection/base-address behavior test; `CA-018` |
| `RN-032` | REQ-0003 | Saving new request or endpoint rewrites only its own stored document; siblings keep exact content | 3.4, 4.2, 4.4, 5.2, 6.1 | Sibling byte-identical test; `CA-019` |
| `RN-049` | REQ-0003 | Variable names in endpoint addresses are matched exactly (case-sensitive); examples use `{{base_url}}` | 3.3, 4.3, 5.1, 6.1 | Interpolation/selection tests; `CA-018` |
| `CA-003` | Baseline (REQ-0001) | Request keeps stable identifier and stored order | 4.2, 6.2 | `crates/rest-debug-core/tests/collection_persistence.rs` regression |
| `CA-014` | Baseline (REQ-0001) | Collections/environments of one workspace invisible from another | 4.1, 6.2 | `crates/rest-debug-core/tests/workspace_session.rs` regression |
| `CA-018` | REQ-0003 | Navigator lists workspace collections/endpoints; selecting endpoint opens it; base_url unchanged; no other stored address rewritten; no cross-workspace items | 5.1, 6.1 | Navigator integration/e2e |
| `CA-019` | REQ-0003 | New request and new endpoint created/persisted; survive restart; request has stable identifier and position; siblings unchanged | 5.2, 6.1 | Persistence/restart integration test |
| `CA-020` | REQ-0003 | Invalid endpoint address refused; reason identified; no file written | 5.3, 6.1 | Validation test |
| `RSK-08` | REQ-0003 risk | New item created in wrong workspace becomes invisible to user | 3.2, 4.1, 7 | Workspace-bound navigator/command tests |
| `RSK-09` | REQ-0003 risk | Selecting endpoint silently rewrites stored request addresses | 3.3, 4.3, 7 | Selection non-mutation tests |

## 3. Architecture and Structural Modelling

### 3.1 Architectural alignment

The implementation MUST preserve the vertical-slice boundary: Svelte UI → Tauri commands → Rust core; the core never imports UI. REQ-0003 extends existing collection/workspace/UI slices and must not duplicate REQ-0001 request/endpoint models.

| Concern | Existing slice / evidence | REQ-0003 impact | IDs |
| :--- | :--- | :--- | :--- |
| Collection/request model | `crates/rest-debug-core/src/collection.rs` (`CollectionDoc`, `RequestDoc`) | Add request creation and endpoint-relative address handling without redefining model | `RF-003`, `RF-012`, `RF-013`, `RN-008`, `RN-011`, `RN-029`, `CA-003`, `CA-019` |
| Workspace/endpoints | `crates/rest-debug-core/src/workspace.rs`, `src-tauri/src/commands.rs` | Add base endpoint creation/listing/selection in active workspace | `RF-002`, `RF-014`, `RN-030`, `CA-019`, `CA-020` |
| Persistence | `crates/rest-debug-core/src/storage.rs` atomic writes | Save only target document; no partial writes; siblings byte-identical | `RN-009`, `RN-032`, `CA-019` |
| UI navigator | `src/lib/components/*`, `src/lib/stores/app.svelte.ts` | Navigator lists workspace collections/requests/endpoints; selection and create actions | `RF-012`, `RF-013`, `RF-014`, `RN-028`, `CA-018`, `CA-019` |
| Visual/i18n | `src/lib/i18n/*.json`, visual standard | Semantic tokens, catalogs, selected state not color-only | `RF-009`, `RN-022` |

### 3.2 Navigator data flow

```mermaid
flowchart LR
    UI[Collection Navigator] --> STORE[app.svelte.ts]
    STORE --> AD[RestDebugAdapter]
    AD --> CMD[Tauri commands]
    CMD --> WS[workspace.rs]
    CMD --> COL[collection.rs]
    WS --> FS1[workspace.toml / workspace endpoints]
    COL --> FS2[collections/<slug>.toml]
    UI --> EDIT[RequestEditor / Workbench]
```

The navigator is scoped to the active workspace (`RN-028`, `RN-007`, `CA-014`). It must not show collections or endpoints from another workspace.

### 3.3 Endpoint selection and base_url semantics

`RF-012` and `RN-031` require endpoint addresses to be stored relative to `{{base_url}}`. Selecting an endpoint opens it in the workbench but MUST NOT change the `{{base_url}}` value, any other variable value, or the stored address of another endpoint. Variable matching is case-sensitive (`RN-049`); examples use `{{base_url}}`.

| Scenario | Expected behavior | IDs |
| :--- | :--- | :--- |
| Select `{{base_url}}/orders` | Workbench opens selected endpoint with address/request/response; base_url unchanged | `RF-012`, `RN-031`, `RN-049`, `CA-018` |
| Change selected endpoint | Working selection changes; stored request/endpoint documents unchanged | `RF-012`, `RN-031`, `RSK-09` |
| Endpoint uses different case variable | No case-insensitive match assumed; follow exact match rule | `RN-049` |

`⏳ PENDENTE [specification] — dono: writer` — confirm in the technical specification which endpoint is selected when the workbench reopens, whether restored from session state or from workspace document. Non-blocking for `RF-012` and `RN-031`.

### 3.4 Creation and persistence

| Action | Persistence target | Rules | IDs |
| :--- | :--- | :--- | :--- |
| Add request to selected collection | `collections/<slug>.toml` of that collection | Stable ID, user-chosen position, only target document rewritten | `RF-013`, `RN-008`, `RN-009`, `RN-029`, `RN-032`, `CA-003`, `CA-019` |
| Add base endpoint to active workspace | Workspace endpoint storage defined by REQ-0001/workspace contract | Absolute `http://`/`https://` address; appears immediately; invalid writes no file | `RF-014`, `RN-004`, `RN-030`, `RN-032`, `CA-019`, `CA-020` |

### 3.5 UI, i18n and visual standard

Navigator, selected state, and add controls MUST use semantic tokens, type/spacing scales, and state inventory from the visual standard. Selected state is never carried by colour alone (`RF-009`, `RN-022`). All labels/messages come from i18n catalogs.

## 4. Target Files and Interfaces

> Candidate paths; implementer must confirm before editing and record evidence in AD-6/ledger.

### 4.1 Navigator UI

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Create/Modify | `src/lib/components/CollectionNavigator.svelte` or equivalent | Render collections, requests, endpoints; workspace-scoped; selection state accessible | `RF-012`, `RN-028`, `RN-022`, `CA-018`, `RSK-08` |
| Modify | `src/App.svelte` | Mount navigator in workbench layout | `RF-012`, `CA-018` |
| Modify | `src/lib/stores/app.svelte.ts` | Active workspace items, selected endpoint/request, create actions, reload state | `RF-012`, `RF-013`, `RF-014`, `RN-028`, `RN-031` |

### 4.2 Request creation

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Modify | `crates/rest-debug-core/src/collection.rs` | Create request with stable ID, name, method, address, position; persist in user-chosen order | `RF-003`, `RF-013`, `RN-008`, `RN-009`, `RN-011`, `RN-029`, `RN-032`, `CA-003`, `CA-019` |
| Modify | `src-tauri/src/commands.rs` | Expose create-request command; thin adapter over core | `RF-013` |
| Modify | `src/lib/api/adapter.ts`, `tauri-adapter.ts`, `mock-adapter.ts` | Create-request contract; mock mirrors Tauri | `RF-013`, `CA-019` |

### 4.3 Endpoint selection

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Modify | `src/lib/stores/app.svelte.ts` | Track selected endpoint; open in workbench without mutating stored addresses/base_url | `RF-012`, `RN-031`, `RN-049`, `CA-018`, `RSK-09` |
| Modify | `src/lib/components/RequestEditor.svelte` / workbench | Load selected endpoint/request/response context | `RF-012`, `CA-018` |
| Review | `crates/rest-debug-core/src/interpolate.rs` | Case-sensitive `{{base_url}}` handling consistent with RN-049 | `RN-049`, `CA-018` |

### 4.4 Endpoint creation and validation

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Modify | `crates/rest-debug-core/src/workspace.rs` or endpoint-owning slice | Create base endpoint with label and absolute http/https address | `RF-002`, `RF-014`, `RN-030`, `CA-019`, `CA-020` |
| Modify | `src-tauri/src/commands.rs` | Expose create-endpoint command with structured validation errors | `RF-014`, `RN-004`, `RN-030` |
| Modify | `src/lib/api/*` | Create-endpoint contract; mock mirrors Tauri | `RF-014`, `CA-019`, `CA-020` |

### 4.5 i18n and visual tokens

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Modify | `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | Navigator/add/validation labels and messages | `RF-009`, `RN-022`, `CA-020` |
| Reuse | `scripts/check-i18n-keys.mjs`, `scripts/check-design-tokens.mjs` | Guard catalog parity and semantic token usage | `RF-009`, `RN-022` |

## 5. Contracts, Flows, and Validation

### 5.1 Navigator selection contract (target)

| Input | Expected output/behavior | IDs |
| :--- | :--- | :--- |
| Load workbench in active workspace | Show only collections/requests/endpoints of active workspace | `RF-012`, `RN-007`, `RN-028`, `CA-014`, `CA-018` |
| Select endpoint with address `{{base_url}}/orders` | Open endpoint in workbench; base_url value unchanged; no other stored address rewritten | `RF-012`, `RN-031`, `RN-049`, `CA-018`, `RSK-09` |
| Reopen workbench | Selected endpoint restored per contract decision | `RF-012`, pending decision |

### 5.2 Creation contract (target)

**New request (candidate):**

| Field | Type | Validation | IDs |
| :--- | :--- | :--- | :--- |
| `collection_id` / `file_stem` | string | Required; existing collection in active workspace | `RF-013`, `RN-028` |
| `name` | string | Required, trimmed, non-empty | `RF-013` |
| `method` | string | Valid HTTP method supported by REQ-0001 | `RF-013`, `RF-003` |
| `url` | string | Relative to `{{base_url}}` when endpoint-address semantics apply; exact contract finalized later | `RF-012`, `RN-031` |
| `position/order` | number/strategy | Stable position in user-chosen order | `RF-013`, `RN-008`, `RN-029`, `CA-003` |

**New endpoint (candidate):**

| Field | Type | Validation | IDs |
| :--- | :--- | :--- | :--- |
| `workspace_id` / active workspace | string | Required; active workspace only | `RF-014`, `RN-028` |
| `label` | string | Required, trimmed, non-empty | `RF-014` |
| `address` | string | Absolute; must start with `http://` or `https://` | `RF-014`, `RN-004`, `RN-030`, `CA-020` |

### 5.3 Validation and error handling

- Invalid endpoint address: refuse, identify reason, write no file (`RN-004`, `RN-030`, `CA-020`).
- Create in wrong workspace/context: prevent by scoping commands and navigator to active workspace (`RN-028`, `RSK-08`).
- Save failure: no partial file; target document unchanged or atomically replaced per storage rule (`RN-009`, `RN-032`).

## 6. Implementation, Tests, and Gates

### 6.1 Suggested implementation order

1. **Contract + pending decisions** — create `contract-0003`; confirm reopen-selection behavior and endpoint/request field details.
2. **Core commands** — create request in selected collection; create base endpoint in active workspace; enforce validation and workspace scoping.
3. **Navigator/store** — load workspace-scoped items; selected endpoint state; non-mutating selection.
4. **UI/i18n/tokens** — navigator, add request/endpoint controls, invalid endpoint feedback, accessible selected state.
5. **Tests/gates** — CA-018/019/020 plus regressions for CA-003/CA-014/RN-009/RN-022.

### 6.2 Test plan (minimum)

| ID | Type | Target | Scenario | Related IDs |
| :--- | :--- | :--- | :--- | :--- |
| `T-CA-018` | Integration/e2e | navigator selection | Active workspace shows two collections; selecting `{{base_url}}/orders` opens endpoint; base_url unchanged; no other stored address rewritten; no cross-workspace item | `RF-012`, `RN-007`, `RN-028`, `RN-031`, `RN-049`, `CA-014`, `CA-018`, `RSK-08`, `RSK-09` |
| `T-CA-019` | Integration | create request/endpoint | New request and endpoint appear, survive restart, request has stable identifier and position, siblings unchanged | `RF-013`, `RF-014`, `RN-008`, `RN-009`, `RN-029`, `RN-032`, `CA-003`, `CA-019` |
| `T-CA-020` | Unit/integration | endpoint validation | Address not starting with http/https refused; reason identified; no file written | `RF-014`, `RN-004`, `RN-030`, `CA-020` |
| `T-RN-022` | UI/static review | visual standard | Selected state not color-only; labels from i18n; semantic tokens only | `RF-009`, `RN-022` |

## 7. Risks, Open Items, and Pending Decisions

| ID | Type | Description | Owner | Status |
| :--- | :--- | :--- | :--- | :--- |
| `RSK-08` | Risk | New item created in wrong workspace and becomes invisible to user | Frontend / Core / QA | Open — mitigate with `RN-028`, active-workspace scoping, `CA-014` |
| `RSK-09` | Risk | Selecting endpoint silently rewrites stored request addresses | Core / Frontend / QA | Open — mitigate with `RN-031`, non-mutation tests, `CA-018` |

### 7.1 Pending items

- ⏳ PENDENTE [specification] — Confirm which endpoint is selected when workbench reopens (session state or workspace document). Owner: Writer/Architecture.
- ⏳ PENDENTE [contract] — Create `docs/requirement/contract/contract-0003-collection-navigator-endpoints.md` before implementation readiness gate. Owner: Writer.
- ⏳ PENDENTE [REQ-0001 D3 impact] — Confirm REQ-0001 D3 resolution and its effect on navigator layout. Owner: UX/Architecture/Writer.
- ⏳ PENDENTE [terminology] — Confirm contract-level naming for "endpoint" in workspace list vs collection request address relative to `{{base_url}}` to avoid model drift. Owner: Writer/Architecture.

## 8. Technical Traceability

| Artifact / element | Reference |
| :--- | :--- |
| Origin requirement | `../req-0003-collection-navigator-endpoints.md` |
| Dependency requirement | `../req-0002-workspace-collection-setup.md` |
| Executable contract | `../contract/contract-0003-collection-navigator-endpoints.md` (pending, not yet created) |
| REQ-0001 baseline spec | `./req-0001-rest-client-mvp.spec` |
| Architecture / stack | `../../architecture-tech-stack.md` |
| Constitution | `../../constituicao.md` |
| Visual standard | `../../design-system/padrao-visual.md` |
| ADR-0002 Workspace TOML storage | `../../decisions/ADR-0002.md` |
| ADR-0003 Svelte 5 runes | `../../decisions/ADR-0003.md` |
| Code evidence (candidate) | `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/src/storage.rs:52-90`, `src/lib/api/adapter.ts`, `src/lib/stores/app.svelte.ts`, `src/lib/components/RequestEditor.svelte` |

## 9. Change History and Clarification Log

### 9.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 2026-12-04 | Rodrigo Araujo Barbosa | 1.0.0 | Initial technical specification created from approved REQ-0003. |
| 2026-12-04 | Rodrigo Araujo Barbosa | 1.1.0 | Rewritten traceability to align with REQ-0003 origin IDs; added explicit baseline coverage for REQ-0001 RF/RN/CA references and REQ-0003 RSK IDs; preserved pending decisions. |

### 9.2 Clarification Log

| Date | Question | Answer | Status | Origin | Technical / business impact |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-12-04 | Does selecting an endpoint rewrite stored request addresses or base_url? | No. Selection opens endpoint in workbench; `{{base_url}}` and other stored addresses remain unchanged. | Resolved | REQ-0003 RN-031/CA-018 | Requires non-mutation tests; mitigates `RSK-09`. |
| 2026-12-04 | Are variable names in endpoint addresses case-sensitive? | Yes. `RN-049` requires exact case-sensitive match; examples use `{{base_url}}`. | Resolved | REQ-0003 RN-049 | Interpolation/selection logic must not normalize case. |
| 2026-12-04 | Which endpoint is selected when the workbench reopens? | Not assumed. Contract/spec must decide session-state or workspace-document restoration. | Pending | REQ-0003 Section 5.4 | Non-blocking for CA-018 behavior but required for implementation detail. |
| 2026-12-04 | Where is the executable contract? | `contract-0003-collection-navigator-endpoints.md` is not yet created. | Pending | AD-207 | Implementation readiness gate cannot PASS without contract. |
