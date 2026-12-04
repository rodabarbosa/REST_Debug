---
type: spec
title: "SPEC REQ-0006 — Saved response examples"
description: "Technical engineering specification for explicitly saved, named response examples attached to requests, with provenance snapshot, masking/confirmation rules, size/encoding limits, and deterministic collection persistence."
resource: "./req-0006-saved-response-examples.spec"
tags: [spec, engineering, responses, examples, persistence, privacy]

sources:
  - type: document
    label: "Business requirement (origin)"
    url: "../req-0006-saved-response-examples.md"
  - type: document
    label: "REQ-0001 — baseline execution result and activity trail"
    url: "../req-0001-rest-client-mvp.md"
  - type: document
    label: "REQ-0005 — simultaneous workbench where examples are reviewed"
    url: "../req-0005-workbench-documentation-sidepanel.md"
  - type: document
    label: "REQ-0001 technical specification"
    url: "./req-0001-rest-client-mvp.spec"
  - type: document
    label: "Data dictionary baseline"
    url: "../did/did-req-0001.md"
  - type: document
    label: "Architecture and technology stack"
    url: "../../architecture-tech-stack.md"
  - type: document
    label: "Project constitution"
    url: "../../constituicao.md"
  - type: document
    label: "Visual standard"
    url: "../design-system/padrao-visual.md"
  - type: document
    label: "Repository governance rules"
    url: "../../../AGENTS.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-04T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-04T00:00:00Z"
  method: "inspection of req-0006 business requirement, req-0001 execution/trail baseline, req-0005 workbench context, DID collection schema, and visual standard; user/client approval pending"

status: draft
stale_after: "2027-03-04"

domain:
  artifact_id: "req-0006.spec"
  title_pt: "Especificação técnica — Exemplos de resposta salvos"
  version: 1.0.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "04/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  req_origem: "../req-0006-saved-response-examples.md"
  contract_ref: "../contract/contract-0006-saved-response-examples.md"
  contract_status: "created — see contract_ref; readiness gate recorded in the contract"
  coverage_clarification: "8/8 (inherited from origin requirement clarification log; rows 11-14 remain Open in origin and are tracked as PENDENTE here)"
  tasks_status: "M — implementation backlog defined in Section 7"
  der: "N/A — no relational store; examples are persisted as collection-attached TOML data"
---

# SPEC REQ-0006 — Saved response examples

## 1. Business Requirement Summary

* **Origin:** `../req-0006-saved-response-examples.md` (version `1.2.0`, `req-0006-saved-response-examples.md:1-56`).
* **What:** allow users to explicitly save a captured response as a named example attached to the request, list/open/remove examples, and view status/headers/body with provenance snapshot and privacy safeguards. It covers `RF-020`, `RF-021`; `RN-044`..`RN-048`, `RN-050`, `RN-051`; and `CA-026`, `CA-027`, `CA-028`, `CA-034`, `CA-035` (`req-0006-saved-response-examples.md:105-117`, `:132-177`).
* **Why:** useful responses are lost after session end; the activity trail is diagnostic and in-memory, not a curated shareable artifact (`req-0006-saved-response-examples.md:64-67`).
* **Success condition (business):** user saves a captured response as "created order — 201", restarts, reopens example with same status/headers/body, and example is not an activity trail entry (`req-0006-saved-response-examples.md:67`, `:132-150`).
* **Critical boundary:** this does **not** reopen REQ-0001 out-of-scope request history; examples are explicit, named, curated artifacts (`RN-044`, `CA-027`; `req-0006-saved-response-examples.md:80`, `:110`, `:266`).

## 2. Architecture, Patterns and Applicable Decisions

### 2.1 Architectural and governance references

| Reference | Version / Date | Section / Decision | Application in this requirement |
| :--- | :--- | :--- | :--- |
| `docs/architecture-tech-stack.md` | 1.5.0 | TOML textual persistence, one-way UI->Tauri->core dependency | Examples persist as deterministic collection-attached data; no UI direct core access (`architecture-tech-stack.md:44-60`, `:104-113`). |
| `docs/constituicao.md` | 1.0.0 | No credentials in versioned files, deterministic ordering, versioned schema, evidence | Sensitive request values masked in stored/shared examples; deterministic save; explicit confirmation for response-only secrets (`constituicao.md:54-74`). |
| `REQ-0001` spec | 1.5.0 | Execution capture, debug trail, masking, formatting | Reuse captured response semantics (`status/headers/body/elapsed`) from `REQ-0001 · RF-006`/`RN-015`, trail redaction rule, and formatted structured content (`REQ-0001 · RN-016`) (`req-0001-rest-client-mvp.spec:358-425`, `:728-731`). |
| `REQ-0005` req/spec | 1.2.0 / 1.0.0 | Simultaneous workbench | Example viewer must coexist with address/request/response visibility rules (`req-0006-saved-response-examples.md:20`, `:98`). |
| `DID-REQ-0001` | 1.2.0 | Collection schema lacks example section | New example section is proposed additive data impact; no existing field redefined (`did-req-0001.md:100-123`; `req-0006-saved-response-examples.md:126-130`). |
| `docs/design-system/padrao-visual.md` | current | Tokens, component states, i18n, non-colour cues | Example list/view/save dialog and notices use standard states and catalogs, consistent with `REQ-0001 · RF-009` and `REQ-0001 · RN-022` (`req-0006-saved-response-examples.md:181-219`). |

### 2.2 Applied design patterns

* **Explicit curated artifact.** Examples are created only by user action with a chosen name; never auto-created per send (`RN-044`, `CA-027`).
* **Provenance snapshot.** Each example stores captured response and masked request snapshot (method, address with masked variable values, headers/body masked) for context (`RN-045`, `CA-028`).
* **Privacy by confirmation and masking.** Request-sensitive values masked by REQ-0001 RN-012; response-only secrets are not auto-masked but require explicit confirmation dialog showing exact body (`RN-046`, `RN-050`, `CA-034`, RSK-20).
* **Bounded persistence.** Max body size is configurable in application settings (limit value defined in spec - pending) and invalid UTF-8 body is stored as notice with content type/size (`RN-051`, `CA-035`).

### 2.3 Explicitly rejected alternatives

| Alternative | Why rejected | Evidence |
| :--- | :--- | :--- |
| Auto-save every response as history | Reopens out-of-scope history decision | `REQ-0001` section 2.2; `RN-044`, `CA-027` |
| Store response-only secrets without warning/confirmation | High privacy risk; conflicts with RN-050/RSK-20 | `req-0006-saved-response-examples.md:115`, `:228` |
| Persist unlimited binary/invalid UTF-8 bodies as text | Unreliable/noisy collection files; CA-035 requires notice behavior | `RN-051`, `CA-035` |
| Replace activity trail with examples | Trail remains in-memory diagnostic surface | `req-0006-saved-response-examples.md:81`, `:270` |

## 3. Structural Modelling: Modules, Documents and Data Flow

### 3.1 Affected components and layers

| Component / Layer | Exact path / identifier | Current responsibility | Change required by this requirement | Dependencies / contracts | IDs served |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Collection/request model | `crates/rest-debug-core/src/collection.rs` | Collection/request persistence (`req-0001-rest-client-mvp.spec:467`) | Add request-attached example section with deterministic ordering; remove/list/open semantics | `storage`, `serde`, `toml` | `RF-020`, `RF-021`, `RN-044`, `RN-048` |
| Execution capture integration | `crates/rest-debug-core/src/http.rs`, `src/debug.rs` | Captured response and trace (`req-0001-rest-client-mvp.spec:470-471`) | Provide saveable captured response snapshot; preserve trail behavior | existing execution result | `RF-020`, `RN-045`, `CA-026` |
| Masking/sanitization | `crates/rest-debug-core/src/interpolate.rs` / save pipeline | Secret masking in trail (`req-0001-rest-client-mvp.spec:469`) | Apply request-sensitive masking to stored example and snapshot; implement response-only confirmation flow | `REQ-0001 · RN-012` | `RN-046`, `RN-050`, `CA-028`, `CA-034` |
| Settings/config | `crates/rest-debug-core/src/config.rs`, `src-tauri/src/commands.rs` | App settings (`req-0001-rest-client-mvp.spec:465`) | Add max example body size setting (limit value pending spec decision) and expose read/write as needed | config persistence | `RN-051`, `CA-035` |
| Adapter/commands | `src/lib/api/*`, `src-tauri/src/commands.rs` | Adapter boundary (`req-0001-rest-client-mvp.spec:488`, `:493-496`) | Commands for save/list/open/remove example; return notices for oversized/non-UTF8 bodies | `RestDebugAdapter` | `RF-020`, `RF-021` |
| UI workbench | `src/lib/components/ResponseViewer.svelte` / examples components | Response display (`req-0001-rest-client-mvp.spec:504`) | Save-as-example action, confirmation dialog, examples list/view, notices; keep REQ-0005 simultaneity | i18n/tokens | `RF-020`, `RF-021`, `RN-047`, `RN-050`, `RN-051`, `CA-034`, `CA-035` |

### 3.2 Proposed domain model (target)

```mermaid
classDiagram
    class RequestDoc {
        +id: String
        +name: String
        +...existing fields...
        +examples: Vec~SavedExampleDoc~  %% proposed
    }
    class SavedExampleDoc {
        +id: String
        +name: String
        +created_at: String
        +request_snapshot: RequestSnapshotDoc
        +response: SavedResponseDoc
        +order: u32
    }
    class RequestSnapshotDoc {
        +method: String
        +url_masked: String
        +headers_masked: BTreeMap~String,String~
        +body_masked: String
    }
    class SavedResponseDoc {
        +status: u16
        +headers: BTreeMap~String,String~
        +body_text: Option~String~
        +body_notice: Option~String~
        +content_type: Option~String~
        +size_bytes: Option~u64~
        +elapsed_ms: u128
    }
    RequestDoc --> SavedExampleDoc
    SavedExampleDoc --> RequestSnapshotDoc
    SavedExampleDoc --> SavedResponseDoc
```

**Model note:** exact field names/defaults and storage layout are pending DID/spec finalization. Behavior is normative per RF/RN/CA.

### 3.3 Persistence model and data impact

**DER: N/A** — no relational store.

| Artifact | Current state | Proposed change | Rule / evidence |
| :--- | :--- | :--- | :--- |
| `collections/<slug>.toml` | Requests have no examples section (`did-req-0001.md:100-123`) | Add named examples attached to request with deterministic order and provenance/response fields | `RF-020`, `RF-021`, `RN-045`, `RN-048` |
| `config.toml` | Has app settings including timeout/mask flags (`req-0001-rest-client-mvp.spec:584-598`) | Add max example body size setting (value pending) | `RN-051` |
| Activity trail (in-memory) | Session-only trail (`REQ-0001 RF-007`) | Unchanged; examples are separate persisted artifacts | `RN-044`, `CA-027` |

**Compatibility decision:** adding examples to collection documents is a format change; schema version bump vs conditional write is pending per REQ-0001 compatibility rule (`req-0006-saved-response-examples.md:218`, `:279`).

### 3.4 Save example flow

```mermaid
flowchart TD
    A[User sends request and receives captured response] --> B[User clicks Save as example]
    B --> C[Show dialog with exact body to be stored + response-only warning]
    C --> D{User explicitly confirms?}
    D -- No --> E[Nothing saved]
    D -- Yes --> F{Body exceeds max size?}
    F -- Yes --> G[Store status/elapsed/headers + notice; no body text]
    F -- No --> H{Body valid UTF-8?}
    H -- No --> I[Store status/elapsed/headers/content-type/size + notice]
    H -- Yes --> J[Store formatted-readable body text as received]
    G --> K[Apply request-sensitive masking to snapshot/stored fields]
    I --> K
    J --> K
    K --> L[Atomic deterministic write to collection]
    L --> M[Example appears in request example list]
```

### 3.5 Sequence — open example in workbench

```mermaid
sequenceDiagram
    actor User
    participant UI as Workbench UI
    participant AD as RestDebugAdapter
    participant CMD as Tauri command
    participant COL as collection slice

    User->>UI: Open saved example
    UI->>AD: getSavedExample(requestId, exampleId)
    AD->>CMD: invoke command
    CMD->>COL: load example
    COL-->>CMD: example with masked snapshot + response/notice
    CMD-->>UI: example payload
    UI->>UI: Render status/headers/body or notice next to request snapshot
```

## 4. Target Files and Code Conventions

### 4.1 Exact target file matrix (proposed)

| Action | Exact relative path | Responsibility / content | Pattern / evidence | IDs served |
| :--- | :--- | :--- | :--- | :--- |
| Modify | `crates/rest-debug-core/src/collection.rs` | Add example structs, deterministic ordering, attach to request, remove/list/open | Existing collection deterministic model (`req-0001-rest-client-mvp.spec:467`) | `RF-020`, `RF-021`, `RN-044`, `RN-048` |
| Modify | `crates/rest-debug-core/src/config.rs` | Add max example body size setting; default/validation decided in spec | Config pattern (`req-0001-rest-client-mvp.spec:465`) | `RN-051` |
| Modify | `crates/rest-debug-core/src/http.rs` | Ensure captured response has data needed for example save | Execution result capture (`req-0001-rest-client-mvp.spec:470`) | `RF-020`, `RN-045` |
| Modify | `crates/rest-debug-core/src/interpolate.rs` or dedicated masking module | Mask request-sensitive values in snapshot/stored example; keep transmitted request unchanged | Trail-only redaction principle (`req-0001-rest-client-mvp.spec:728-731`) | `RN-046`, `RN-050`, `CA-028`, `CA-034` |
| Modify | `src-tauri/src/commands.rs` | Save/list/get/remove example commands | Command boundary (`req-0001-rest-client-mvp.spec:488`) | `RF-020`, `RF-021` |
| Modify | `src/lib/api/adapter.ts`, `tauri-adapter.ts`, `mock-adapter.ts` | Example operations and confirmation payloads | Adapter boundary (`req-0001-rest-client-mvp.spec:493-496`) | `RF-020`, `RF-021`, `CA-034`, `CA-035` |
| Create/Modify | `src/lib/components/*Example*` + `ResponseViewer.svelte` | Save action, confirmation dialog, examples list, snapshot+response view, notices | Visual standard and REQ-0005 layout | `RF-020`, `RF-021`, `RN-047`, `RN-050`, `RN-051` |
| Modify | `src/lib/i18n/*.json` | Save dialog warning/confirmation, notices, labels | `AGENTS.md:12` | `RN-050`, `RN-051` |
| Add tests | `crates/rest-debug-core/tests/saved_examples*.rs`, `tests/e2e/saved-examples.spec.ts` | Cover CA-026/027/028/034/035 | Deterministic evidence | all CA |

### 4.2 Naming and conventions

| Element | Convention | Required form / note | Evidence |
| :--- | :--- | :--- | :--- |
| Traceability | `req-0006 · RF/RN/CA` IDs in code/docs/tests | IDs only | `AGENTS.md:59-67` |
| Persistence | Deterministic ordering, atomic write, versioned textual doc | No diff on no-op save | `RN-048`, `constituicao.md:60-66` |
| Privacy | Mask request-sensitive values; explicit confirmation for response-only secrets | Never silently store response-only secret without warning/confirmation | `RN-046`, `RN-050` |
| UI | i18n catalogs and semantic tokens only | No hard-coded text/colour | `AGENTS.md:12,24` |

## 5. Technical Contracts, Information Flow and Examples

### 5.1 Command/adapter contract (proposed)

Executable contract is pending (`contract-0006-saved-response-examples.md`, not created). Minimum behavior:

| Operation | Input (proposed) | Output (proposed) | Notes | IDs |
| :--- | :--- | :--- | :--- | :--- |
| Save example | request id, example name, captured response ref/payload, explicit confirmation flag | saved example summary | Requires confirmation after warning; enforces size/UTF-8 rules | `RF-020`, `RN-044`, `RN-050`, `RN-051` |
| List examples | request id | ordered example summaries | No auto-created entries | `RF-021`, `RN-044`, `CA-027` |
| Get example | request id, example id | full example with masked snapshot, response or notice | Snapshot shown next to response | `RF-021`, `RN-045`, `CA-028` |
| Remove example | request id, example id | updated list | Remaining examples keep deterministic order | `RF-021`, `RN-048` |

### 5.2 Privacy, masking and confirmation rules

* **Request-sensitive values:** masked in stored/displayed example and snapshot per `REQ-0001 · RN-012` (`RN-046`, `CA-028`).
* **Response-only sensitive-looking values:** not automatically masked; save dialog shows exact body to be stored and warning "values present only in the response are not masked"; saving requires explicit confirmation (`RN-050`, `CA-034`).
* **Transmitted request:** unchanged by masking/saving (`RN-046`, `CA-028`).

### 5.3 Size/encoding rules

* Application settings define maximum body size for a saved example. Limit value is **pending specification decision**; behavior is normative (`RN-051`).
* Above limit: body not saved; example keeps status, elapsed time, headers and notice (`RN-051`, `CA-035`).
* Body not valid UTF-8: body not saved as text; example records content type and size with notice; collection remains reopenable without error (`RN-051`, `CA-035`).

### 5.4 Example (normative shape, illustrative)

```toml
[[requests.examples]]
id = "ex_created_order_201"
name = "created order — 201"
order = 1
elapsed_ms = 143

[requests.examples.request_snapshot]
method = "POST"
url_masked = "https://api.example.test/orders"
headers_masked.Authorization = "Bearer ***REDACTED***"
body_masked = '{"customer":"alice"}'

[requests.examples.response]
status = 201
content_type = "application/json"
size_bytes = 128
body_text = '''
{
  "id": "ord_123",
  "status": "created"
}
'''
```

## 6. Implementation Sequence, Practices and Tests

### 6.1 Implementation order

| Order | Action | Prerequisite | Verifiable result | IDs |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Finalize pending decisions: exact fields/defaults, max body size, compatibility/versioning, response-only confirmation UX details | REQ-0006 approval | Spec/DID/contract updated with testable decisions | `RN-051`, Section 10.2 |
| 2 | Implement collection example model and deterministic persistence | 1 | Save/list/remove round-trip; no-op save no diff | `RF-020`, `RF-021`, `RN-044`, `RN-048` |
| 3 | Implement masking/snapshot/confirmation and size/UTF-8 handling | 2 | CA-028/034/035 behavior passes | `RN-045`, `RN-046`, `RN-050`, `RN-051` |
| 4 | Implement UI list/view/save dialog in workbench | 2,3 | CA-026/027/028 observable in e2e | `RF-020`, `RF-021`, `RN-047` |
| 5 | Add tests and evidence | 2-4 | All CA pass; docs synced | all CA |

### 6.2 Practices, restrictions and points of attention

| Type | Instruction | Risk avoided | Evidence / ID |
| :--- | :--- | :--- | :--- |
| Follow | Save only by explicit user action with name. | Reintroducing history | `RN-044`, `CA-027` |
| Follow | Store masked request snapshot next to response. | Missing provenance/context | `RN-045`, `CA-028` |
| Follow | Mask request-sensitive values in stored/displayed example; never alter transmitted request. | Secret leak / behavior change | `RN-046`, `CA-028` |
| Follow | Show exact response body and warning before save; require explicit confirmation. | Response-only secret leak | `RN-050`, `CA-034`, `RSK-20` |
| Follow | Enforce max size and UTF-8 notice behavior; keep collection reopenable. | Corrupt/unusable collection files | `RN-051`, `CA-035` |
| Avoid | Auto-saving transport failures as successful examples. | Misleading examples | `RN-045`, Section 2.2 |
| Avoid | Using activity trail as persistence mechanism. | Session-loss/confused model | `RN-044`, `CA-027` |
| Attention | Compatibility/schema-version decision pending. | Reader/writer incompatibility | Section 3.3, 10.2 |

### 6.3 Test plan and verification

| ID | Type | Proposed test file / location | Scenario | Command (when implemented) |
| :--- | :--- | :--- | :--- | :--- |
| `CA-026` | Integration + e2e | `crates/rest-debug-core/tests/saved_examples_persistence.rs`, `tests/e2e/saved-examples.spec.ts` | Save named example, restart/reopen, same status/headers/body; stored with collection | `cargo test -p rest-debug-core --test saved_examples_persistence` |
| `CA-027` | Integration + e2e | `saved_examples_persistence.rs` | No auto example after sends; explicit save creates exactly one | same as above + e2e |
| `CA-028` | Integration | `crates/rest-debug-core/tests/saved_examples_masking.rs` | Request-sensitive masked in stored/displayed example and snapshot; transmitted unchanged; structured formatted | `cargo test -p rest-debug-core --test saved_examples_masking` |
| `CA-034` | Integration + e2e | `saved_examples_masking.rs`, `saved-examples.spec.ts` | Response-only secret warning shows exact body; no save without explicit confirmation | `cargo test -p rest-debug-core --test saved_examples_masking` |
| `CA-035` | Integration | `crates/rest-debug-core/tests/saved_examples_limits.rs` | Non-UTF8 body stored as notice with content type/size; collection reopens without error | `cargo test -p rest-debug-core --test saved_examples_limits` |

**Document validation (this delivery):** `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs`.

## 7. Implementation Tasks

| # | Task | Type | Effort | Dependencies | Definition of done | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Finalize pending decisions: fields/defaults, max body size value, schema compatibility, confirmation UX text/details | spec | S | REQ-0006 approval | DID/spec/contract decisions recorded | Backlog |
| 2 | Implement example persistence model attached to request with deterministic ordering | code | M | 1 | CA-026/027 persistence behavior passes | Backlog |
| 3 | Implement masking, snapshot, response-only confirmation, size/UTF-8 notices | code | M | 2 | CA-028/034/035 pass | Backlog |
| 4 | Implement UI save dialog/list/view/remove in workbench | code | M | 2,3 | CA-026/027/028/034 observable in e2e | Backlog |
| 5 | Add tests, i18n keys, docs sync | test/docs | S | 2-4 | All CA evidence captured | Backlog |

## 8. Mapping to GitHub Issues

No GitHub issue mapping is recorded in REQ-0006. `⏳ PENDENTE [planning] — dono: planner` — map tasks to issues when implementation is scheduled.

## 9. Technical Traceability

| Artifact / element | Reference |
| :--- | :--- |
| Business requirement | `../req-0006-saved-response-examples.md` |
| Technical specification | `./req-0006-saved-response-examples.spec` |
| Executable contract | `../contract/contract-0006-saved-response-examples.md` — **pending/future** (not created) |
| Related workbench requirement | `../req-0005-workbench-documentation-sidepanel.md` |
| REQ-0001 baseline spec | `./req-0001-rest-client-mvp.spec` |
| Data dictionary baseline | `../did/did-req-0001.md` (collection: `:100-123`) |
| Visual standard | `../design-system/padrao-visual.md` |
| Architecture and technology stack | `../../architecture-tech-stack.md` |
| Project constitution | `../../constituicao.md` |

### 9.1 RF/RN/CA coverage matrix

| Origin ID | Covered in sections | Verification / evidence |
| :--- | :--- | :--- |
| `RF-006` | 1, 2.1, 3.1, 3.4, 5.1, 6.1 | Baseline (REQ-0001): send request and capture response; REQ-0006 saves only a captured response produced by that flow and does not redefine send/capture semantics (`RF-020`, `RN-045`). |
| `RF-009` | 2.1, 4.1, 4.2, 6.2 | Baseline (REQ-0001): appearance/i18n catalogs and semantic tokens; REQ-0006 UI (save dialog, list/view, notices) uses i18n catalogs and semantic tokens with non-colour cues. |
| `RF-020` | 1, 3.1, 3.4, 4.1, 5.1, 6.1, 6.3, 7 | CA-026, CA-034 save flow |
| `RF-021` | 1, 3.1, 3.5, 4.1, 5.1, 6.1, 6.3, 7 | CA-026, CA-027, CA-028 list/open/remove |
| `RN-015` | 2.1, 3.1, 5.3, 6.2 | Baseline (REQ-0001): response captured as received with fidelity/size considerations; REQ-0006 preserves captured response semantics and adds bounded body/encoding notices for stored examples (`RN-051`, `CA-035`). |
| `RN-016` | 2.1, 4.1, 5.1, 6.2 | Baseline (REQ-0001): structured content shown formatted and other content as received; REQ-0006 applies the same readable formatting rule to saved examples (`RN-047`, `CA-028`). |
| `RN-022` | 2.1, 4.1, 4.2, 6.2 | Baseline (REQ-0001): every color from shared semantic definition, no hard-coded screen colors; REQ-0006 example UI follows token-only styling. |
| `RN-044` | 2.2, 3.4, 4.1, 5.1, 6.2 | CA-027 no auto-history |
| `RN-045` | 2.2, 3.1, 3.2, 5.1, 6.2 | CA-028 snapshot next to response |
| `RN-046` | 2.2, 5.2, 6.2 | CA-028 masking, transmitted unchanged |
| `RN-047` | 2.2, 4.1, 6.2 | CA-028 formatted/readable content |
| `RN-048` | 3.3, 4.1, 6.1, 6.2 | CA-026 deterministic persistence/reopen |
| `RN-050` | 2.2, 3.4, 5.2, 6.2 | CA-034 confirmation warning and no-save-without-confirm |
| `RN-051` | 2.2, 3.3, 3.4, 5.3, 6.2 | CA-035 size/UTF-8 notice behavior |
| `CA-026` | 3.4, 6.3 | Proposed persistence/restart tests |
| `CA-027` | 3.3, 6.3 | Proposed no-auto-history tests |
| `CA-028` | 3.5, 5.2, 6.3 | Proposed masking/snapshot/format tests |
| `CA-034` | 3.4, 5.2, 6.3 | Proposed confirmation dialog tests |
| `CA-035` | 3.4, 5.3, 6.3 | Proposed UTF-8/size notice tests |
| `RSK-15` | 2.2, 6.2, 9.1 | Origin risk: saved example mistaken for request history; mitigated by explicit named save, no auto-create, and trail separation (`RN-044`, `CA-027`). |
| `RSK-16` | 2.2, 5.2, 6.2, 9.1 | Origin risk: sensitive value committed inside shared example; mitigated by request-sensitive masking in stored/displayed example and snapshot (`RN-046`, `CA-028`). |
| `RSK-17` | 4.1, 5.1, 6.2, 9.1 | Origin risk: examples proliferate and make shared collection noisy; mitigated by explicit save, named examples, and explicit remove/list curation (`RF-020`, `RF-021`, `RN-044`). |

## 10. Change History and Clarification Log

### 10.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial technical specification for REQ-0006, covering RF-020/RF-021, RN-044..RN-048/RN-050/RN-051 and CA-026/CA-027/CA-028/CA-034/CA-035; recorded contract as future/pending and preserved open decisions from origin clarification log. |

### 10.2 Clarification Log (technical and cross-artifact)

| Date | Question | Answer | Status | Origin | Technical / business impact |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 04/12/2026 | Where is the executable contract? | `../contract/contract-0006-saved-response-examples.md` is the future canonical path; contract not created in this delivery. | Pending | Creation | Contract/readiness gate remains pending before implementation planning. |
| 03/12/2026 | Are saved examples request history? | No. Examples are explicit, named, curated artifacts; REQ-0001 history exclusion not reopened. | Resolved (inherited) | Req clarification | `RN-044`, `CA-027`. |
| 03/12/2026 | Is a secret present only in response masked? | Not automatically. Save dialog shows exact body and warning; explicit confirmation required. | Open (inherited) | Req clarification | `RN-050`, `CA-034`, RSK-20; implementer-owned behavior. |
| 03/12/2026 | Is request snapshot displayed? | Yes, per RN-045/CA-028 in req. | Open (inherited, behavior specified) | Req clarification | `RN-045`, `CA-028`; ensure UI places snapshot next to response. |
| 03/12/2026 | Is there size/encoding/binary body limit? | Behavior specified (max size setting, UTF-8 notice), but limit value defined in specification. | Open (inherited) | Req clarification | `RN-051`, `CA-035`; config key/default pending. |
| 03/12/2026 | Does adding examples raise collection schema version? | Not decided; format change decision per REQ-0001 compatibility rule. | Open (inherited) | Req clarification | Section 3.3; architecture/writer decision needed. |
| 04/12/2026 | Exact persisted field names/defaults for examples? | Not defined here; deferred to spec/DID finalization and contract. | Pending (not blocking for behavior) | Spec drafting | Section 3.2/3.3; DID update required before implementation. |
