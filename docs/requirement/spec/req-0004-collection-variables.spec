---
type: spec
title: "SPEC REQ-0004 — Collection variables with enable and disable"
description: "Technical engineering specification for named collection-scoped variables with per-variable enable/disable, sensitive local-only storage, and interpolation restricted to the active collection."
resource: "./req-0004-collection-variables.spec"
tags: [spec, engineering, variables, collections, interpolation, persistence]

sources:
  - type: document
    label: "Business requirement (origin)"
    url: "../req-0004-collection-variables.md"
  - type: document
    label: "REQ-0001 — baseline environments, variables and interpolation"
    url: "../req-0001-rest-client-mvp.md"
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
  method: "inspection of req-0004 business requirement, req-0001 spec/DID baseline, storage/wizard/interpolate source references and visual standard; user/client approval pending"

status: draft
stale_after: "2027-03-04"

domain:
  artifact_id: "req-0004.spec"
  title_pt: "Especificação técnica — Variáveis por coleção com ativação e desativação"
  version: 1.0.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "04/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  req_origem: "../req-0004-collection-variables.md"
  contract_ref: "../contract/contract-0004-collection-variables.md"
  contract_status: "created — see contract_ref; readiness gate recorded in the contract"
  coverage_clarification: "8/8 (inherited from origin requirement clarification log)"
  tasks_status: "M — implementation backlog defined in Section 7"
  der: "N/A — no relational store; collection variables are persisted in TOML collection documents and optional local override files"
---

# SPEC REQ-0004 — Collection variables with enable and disable

## 1. Business Requirement Summary

* **Origin:** `../req-0004-collection-variables.md` (version `1.2.0`, `req-0004-collection-variables.md:1-56`).
* **What:** add several named variables per collection, each with an individual enable/disable switch, optional sensitive marking, and substitution in the same request locations as `REQ-0001 · RF-005`. It covers `RF-015`, `RF-016`, `RF-017`; business rules `RN-033`..`RN-038`; and acceptance criteria `CA-021`, `CA-022`, `CA-023`, `CA-032`, `CA-033` (`req-0004-collection-variables.md:104-118`, `:136-186`).
* **Why:** collection-specific values currently have no dedicated scope; users either pollute workspace environments or hand-edit request addresses (`req-0004-collection-variables.md:64-67`).
* **Success condition (business):** a user adds three collection variables, disables one, sends a request using all three names, sees two substituted and the disabled name reported as `disabled` without sending, and the values/switches survive restart (`req-0004-collection-variables.md:67`, `:136-159`).
* **Key product decisions already recorded:** collection variables are the only application variables and environments do not define variables (`RN-034`, D3; `req-0004-collection-variables.md:113`, `:276`); sensitive values use a local-file rule with committed metadata only (`RN-036`, D4; `req-0004-collection-variables.md:115`, `:266`).

## 2. Architecture, Patterns and Applicable Decisions

### 2.1 Architectural and governance references

| Reference | Version / Date | Section / Decision | Application in this requirement |
| :--- | :--- | :--- | :--- |
| `docs/architecture-tech-stack.md` | 1.5.0 | Layering, TOML persistence, Svelte/Tauri/Rust boundaries | Collection variables remain domain data in Rust core, exposed through Tauri commands/adapters; no UI-to-core shortcut (`architecture-tech-stack.md:44-60`, `:104-137`). |
| `docs/constituicao.md` | 1.0.0 | One-way dependency, no credentials in versioned files, deterministic ordering, versioned schema, evidence | Sensitive values must not be committed in shared collection files; storage remains deterministic and textual (`constituicao.md:48-74`). |
| `REQ-0001` spec | 1.5.0 | Sections 3.2/3.3/3.5/6.2/6.3 | Reuse atomic write, path containment, slug/stem rules, interpolation/masking patterns, and deterministic collection ordering (`req-0001-rest-client-mvp.spec:270-318`, `:358-425`, `:716-741`). |
| `docs/requirement/did/did-req-0001.md` | 1.2.0 | Section 4 collection document | Current collection schema has no variable field; this spec proposes an additive section (`did-req-0001.md:100-123`). |
| `docs/design-system/padrao-visual.md` | current | Semantic tokens, non-colour state cues, workbench layout | Variables area, switches, warnings and sensitive indicators must use tokens/catalogs and non-colour cues, consistent with `REQ-0001 · RF-009` and `REQ-0001 · RN-022` (`req-0004-collection-variables.md:189`, `:228`). |
| `AGENTS.md` (repo) | current | Vertical slices, i18n catalogs, semantic tokens, traceability | New behavior must be slice-owned and traceable; no hard-coded UI text/colour (`AGENTS.md:12,23,24,59-67`). |

### 2.2 Applied design patterns

* **Vertical slice extension.** Extend existing core slices rather than creating a parallel variable subsystem: collection model/persistence in `collection` slice, interpolation resolution in `interpolate`/`http`, UI in adapter + components. Follows repository vertical-slice rule (`AGENTS.md:23`).
* **Deterministic document mutation.** Collection variable writes use the same atomic write and deterministic ordering guarantees as REQ-0001 (`storage.rs:52` atomic write; `BTreeMap`/explicit ordering conventions in REQ-0001 spec §3.3; `req-0001-rest-client-mvp.spec:299-308`, `:310-314`).
* **Local-secret split storage.** Sensitive collection variable values are stored outside the committed collection file in a local override file ignored by wizard-generated `.gitignore` (`*.local.toml`) (`wizard.rs:255-259`; `req-0004-collection-variables.md:115`). This preserves shareability while avoiding secret commits.
* **Explicit resolution semantics.** Placeholder resolution for `{{NAME}}` uses only enabled variables of the active collection (`RN-034`). Disabled and missing names are distinct blocking diagnostics (`RN-035`, `CA-021`).
* **No deviation from baseline architecture.** No new persistence engine, no secret manager, no expression language, no global/request-scope variable system.

### 2.3 Explicitly rejected alternatives

| Alternative | Why rejected | Evidence |
| :--- | :--- | :--- |
| Reuse workspace environment variables for collection values | Contradicts D3: collection variables are the only application variables; environments do not define variables | `req-0004-collection-variables.md:113`, `:276` |
| Store sensitive values in committed collection TOML with only a UI mask | Violates "no credentials in versioned files" and RSK-12 mitigation | `req-0004-collection-variables.md:115`, `:235`; `constituicao.md:54-58` |
| Silently ignore disabled placeholders and send request | Conflicts with RN-035/CA-021: disabled is distinct from missing and request is not sent | `req-0004-collection-variables.md:114`, `:136-150` |
| Add computed/typed/imported variables | Explicitly out of scope | `req-0004-collection-variables.md:83-84` |

## 3. Structural Modelling: Modules, Documents and Data Flow

### 3.1 Affected components and layers

| Component / Layer | Exact path / identifier | Current responsibility | Change required by this requirement | Dependencies / contracts | IDs served |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Collection domain model | `crates/rest-debug-core/src/collection.rs` | Collection/request document model and save/load (`req-0001-rest-client-mvp.spec:467`) | Add collection variable model (name, value, enabled, sensitive, stable order) and deterministic serialization; preserve no-silent-loss behavior | `storage`, `serde`, `toml`; DID update pending | `RF-015`, `RF-016`, `RN-033`, `RN-037`, `RN-038` |
| Local sensitive override | `crates/rest-debug-core/src/collection.rs` or `crates/rest-debug-core/src/storage.rs` (exact split decided in implementation) | Storage helpers/atomic write (`req-0001-rest-client-mvp.spec:473`) | Read/write `collections/<slug>.local.toml` for sensitive values; merge on load; never write sensitive clear text to shared collection file | `storage` atomic write; wizard ignore file `*.local.toml` (`wizard.rs:255-259`) | `RN-036`, `CA-032`, `RSK-12`, `RSK-19` |
| Interpolation | `crates/rest-debug-core/src/interpolate.rs` | Resolve `{{NAME}}` from environment and mask secrets (`req-0001-rest-client-mvp.spec:469`) | Resolve only from enabled active-collection variables; classify disabled vs missing; keep placeholder syntax unchanged; mask sensitive values in trace only | `collection`, `debug`, `http` | `RF-017`, `RN-034`, `RN-035`, `RN-036`, `CA-021`, `CA-023` |
| HTTP execution | `crates/rest-debug-core/src/http.rs` | Builds/sends request and captures trace (`req-0001-rest-client-mvp.spec:470`) | Block send when disabled/missing collection variable is referenced; include diagnostic distinguishing `disabled` from `missing`; transmit real sensitive value | `interpolate`, `debug`, `runner` | `RF-017`, `RN-035`, `RN-036`, `CA-021`, `CA-032` |
| Tauri commands / adapter | `src-tauri/src/commands.rs`, `src/lib/api/*.ts` | Command and frontend adapter boundary (`req-0001-rest-client-mvp.spec:488`, `:493-496`) | Add commands/methods for listing/upserting/toggling collection variables; expose diagnostics and local-missing-sensitive state | `RestDebugAdapter` single boundary | `RF-015`, `RF-016`, `CA-033` |
| Frontend workbench | `src/lib/components/*` (collection variables area) | Workbench UI over adapter (`req-0001-rest-client-mvp.spec:501-508`) | Dedicated variables area visible without dialog; inline value edit; enable switch; sensitive/local-missing indicators; separate from any environment UI | i18n catalogs, semantic tokens | `RF-015`, `RF-016`, `RN-033`, `CA-033` |
| Data dictionary / contract | `docs/requirement/did/did-req-0001.md` (update by owner flow), `docs/requirement/contract/contract-0004-collection-variables.md` (future) | Baseline collection schema (`did-req-0001.md:100-123`) | Add collection variable fields and local override contract; produce executable contract before implementation | writer/architecture/spec readiness | `RN-037`, Section 5.4 |

### 3.2 Proposed domain model (target)

```mermaid
classDiagram
    class CollectionDoc {
        +schema_version: u32
        +id: String
        +name: String
        +description: String
        +requests: Vec~RequestDoc~
        +variables: Vec~CollectionVariableDoc~  %% proposed
    }
    class CollectionVariableDoc {
        +id_or_name_key: String  %% exact persisted key pending
        +name: String
        +value: String  %% empty when sensitive in shared file
        +enabled: bool
        +secret: bool
        +order: u32
    }
    class CollectionLocalSecretsDoc {
        +schema_version: u32
        +collection_id: String
        +secrets: BTreeMap~String,String~  %% name -> local value, proposed
    }
    class PlaceholderDiagnostic {
        +name: String
        +kind: disabled|missing
        +action: String
    }
    CollectionDoc --> CollectionVariableDoc
    CollectionLocalSecretsDoc ..> CollectionDoc : merges by variable name
```

**Model note:** field names and exact local-file shape are proposed, not assumed. The normative behavior is defined by REQ-0004 RF/RN/CA; persisted names/defaults are `⏳ PENDENTE` for spec/data-dictionary finalization (Section 10.2).

### 3.3 Persistence model and data impact

**DER: N/A** — no relational store.

| Artifact | Current state | Proposed change | Rule / evidence |
| :--- | :--- | :--- | :--- |
| `collections/<slug>.toml` | Contains collection metadata and `requests[]` only (`did-req-0001.md:100-123`) | Add a deterministic collection-variables section. For non-sensitive variables, store name/value/enabled/order/sensitive flag. For sensitive variables, store name/enabled/order/sensitive flag and empty value. | `RF-015`, `RF-016`, `RN-036`, `RN-037`; `req-0004-collection-variables.md:129-134` |
| `collections/<slug>.local.toml` | Not defined by REQ-0001 | Store sensitive variable clear-text values locally, next to collection; ignored by wizard `.gitignore` pattern `*.local.toml`. | `RN-036`, `CA-032`; `wizard.rs:255-259` |
| `environments/<slug>.toml` | Environment variables in REQ-0001 baseline (`did-req-0001.md:124-135`) | No new writes for this feature. With D3, environment variable semantics are constrained by REQ-0004; migration/compatibility impact is a pending cross-req decision. | `RN-033`, `RN-034`, `RN-038`; `req-0004-collection-variables.md:81`, `:276` |

**Determinism rules:** variable ordering must be stable; saving without edits produces no diff; no sibling environment document changes on enable/disable/edit (`RN-037`, `RN-038`, `CA-022`).

**Compatibility decision (pending):** adding variables to collection documents is a format change. Whether schema version is raised or variables are written only when present must follow REQ-0001 compatibility rule and be decided in spec/DID finalization (`req-0004-collection-variables.md:226`).

### 3.4 Execution and resolution flow

```mermaid
flowchart TD
    A[User edits collection variables in workbench] --> B[Save collection document atomically]
    B --> C[If sensitive, write local override file atomically]
    C --> D[User sends request using {{NAME}} placeholders]
    D --> E[Load active collection variables + local sensitive overrides]
    E --> F{Placeholder name found in active collection?}
    F -- No --> G[Diagnostic: missing; block send]
    F -- Yes --> H{Variable enabled?}
    H -- No --> I[Diagnostic: disabled, action enable; block send]
    H -- Yes --> J[Resolve value; mask secret in trace only]
    J --> K[Build request and send]
    K --> L[Record trail with masked sensitive values]
```

### 3.5 Sequence — save sensitive variable

```mermaid
sequenceDiagram
    actor User
    participant UI as Svelte UI
    participant AD as RestDebugAdapter
    participant CMD as Tauri command
    participant COL as collection/storage
    participant FS as Filesystem

    User->>UI: Set variable as sensitive and save
    UI->>AD: upsertCollectionVariable(...)
    AD->>CMD: invoke command
    CMD->>COL: validate name/order/enabled/secret
    COL->>FS: atomic write collections/<slug>.toml (value empty, secret=true)
    COL->>FS: atomic write collections/<slug>.local.toml (clear value)
    FS-->>CMD: ok
    CMD-->>UI: updated collection variables
```

## 4. Target Files and Code Conventions

### 4.1 Exact target file matrix (proposed)

| Action | Exact relative path | Responsibility / content | Pattern / evidence | IDs served |
| :--- | :--- | :--- | :--- | :--- |
| Modify | `crates/rest-debug-core/src/collection.rs` | Add collection variable structs/validation/order/save/load; merge local sensitive values | Existing collection slice and deterministic ordering (`req-0001-rest-client-mvp.spec:467`, `:299-308`) | `RF-015`, `RF-016`, `RN-033`, `RN-037`, `RN-038` |
| Modify | `crates/rest-debug-core/src/storage.rs` | Reuse/extend atomic write/path helpers for local override file; keep containment | `write_atomic_file`, `contained_path`, `is_safe_stem` (`req-0001-rest-client-mvp.spec:310-314`) | `RN-036`, `RN-037`, `RSK-12` |
| Modify | `crates/rest-debug-core/src/interpolate.rs` | Resolve from active collection variables only; return disabled/missing diagnostics | Existing interpolation/masking boundary (`req-0001-rest-client-mvp.spec:469`, `:728-731`) | `RF-017`, `RN-034`, `RN-035`, `RN-036` |
| Modify | `crates/rest-debug-core/src/http.rs` | Block send on disabled/missing; preserve real transmitted value; mask trace | Existing request execution and trail-only redaction (`req-0001-rest-client-mvp.spec:470`, `:728-731`) | `RF-017`, `RN-035`, `RN-036`, `CA-021`, `CA-032` |
| Modify | `src-tauri/src/commands.rs` | Expose collection-variable CRUD/toggle commands | Command surface pattern (`req-0001-rest-client-mvp.spec:488`) | `RF-015`, `RF-016` |
| Modify | `src/lib/api/adapter.ts` | Add typed adapter methods for collection variables and diagnostics | Adapter boundary is single UI surface (`req-0001-rest-client-mvp.spec:493`) | `RF-015`, `RF-016`, `RF-017` |
| Modify | `src/lib/api/tauri-adapter.ts` | Invoke new Tauri commands | (`req-0001-rest-client-mvp.spec:494`) | `RF-015`, `RF-016` |
| Modify | `src/lib/api/mock-adapter.ts` | Browser-testable in-memory fixture behavior | (`req-0001-rest-client-mvp.spec:495`, `:351-355`) | `CA-021`..`CA-033` |
| Create/Modify | `src/lib/components/CollectionVariablesPanel.svelte` (or equivalent) | Dedicated workbench variables area; inline edit; switch; sensitive/local-missing states | Visual standard tokens/states; no inline text/colour (`req-0004-collection-variables.md:189`, `:228`) | `RF-015`, `RF-016`, `CA-033`, `RSK-19` |
| Modify | `src/lib/i18n/*.json` | Add keys for disabled/missing/sensitive/local-missing states and actions | Four catalogs, identical keys (`AGENTS.md:12`) | `RN-035`, `RN-036`, `CA-033` |
| Modify/Add tests | `crates/rest-debug-core/tests/*collection*variables*`, `tests/e2e/*variables*` | Cover CA-021/022/023/032/033 | Deterministic evidence (`req-0004-collection-variables.md:281`) | `CA-021`..`CA-033` |
| Update | `docs/requirement/did/did-req-0001.md` (follow-up by writer/owner flow) | Define persisted field names/defaults for collection variables and local override | Current collection schema baseline (`did-req-0001.md:100-123`) | `RN-037`, Section 5.4 |

### 4.2 Naming and conventions

| Element | Convention | Required form / note | Evidence |
| :--- | :--- | :--- | :--- |
| Rust types/functions | snake_case / PascalCase, idiomatic Rust | `CollectionVariableDoc`, `save_collection_doc`, `resolve_collection_placeholders` (illustrative) | `req-0001-rest-client-mvp.spec:550-564` |
| Traceability | `req-0004 · RF-###` / `RN-###` / `CA-###` | IDs only, `·` separator | `AGENTS.md:59-67` |
| UI text/colour | i18n catalogs + semantic tokens only | No hard-coded user-facing strings/colours | `AGENTS.md:12,24`; `req-0004-collection-variables.md:228` |
| Persistence | Deterministic, atomic, versioned textual docs | Stable ordering; no diff on no-op save | `constituicao.md:60-66`; `RN-037` |
| Secrets | Never committed in shared files; masked in trail only | Sensitive value in local `*.local.toml`, masked in diagnostics/trail | `RN-036`, `RN-012` |

## 5. Technical Contracts, Information Flow and Examples

### 5.1 Command/adapter contract (proposed)

The executable command contract is pending (`contract-0004-collection-variables.md`, not created). The spec defines minimum behavior for that future contract:

| Operation | Input (proposed) | Output (proposed) | Errors / diagnostics | IDs |
| :--- | :--- | :--- | :--- | :--- |
| List collection variables | `collection_id` | ordered variables with `name`, `enabled`, `secret`, `has_local_value`, display value/masked indicator | structured load error | `RF-015`, `CA-033`, `RSK-19` |
| Upsert collection variable | `collection_id`, variable payload | updated ordered list | duplicate name, invalid name, path/storage error | `RF-015`, `RN-037` |
| Toggle variable enabled | `collection_id`, variable name/id, `enabled` | updated variable | not found, storage error | `RF-016`, `RN-038`, `CA-022` |
| Resolve/send diagnostics | request send context | success or blocked diagnostic | `disabled` with action `enable the variable`; `missing` | `RF-017`, `RN-035`, `CA-021` |

**Contract rule:** the frontend uses only `RestDebugAdapter`; components must not call Tauri `invoke` directly (`req-0001-rest-client-mvp.spec:350-355`).

### 5.2 Interpolation and masking rules

* Placeholder syntax remains `{{NAME}}` as in REQ-0001 (`RF-017`; `req-0004-collection-variables.md:108`).
* Resolution source is only enabled variables of the active collection (`RN-034`, `CA-023`).
* Disabled existing variable: report `disabled`, action "enable the variable", do not send (`RN-035`, `CA-021`).
* Missing name: report `missing`, do not send (`RN-035`, `CA-021`).
* Baseline cross-reference (`REQ-0001 · RN-013`): REQ-0001 reports an unresolved `{{PLACEHOLDER}}` as warning and never prevents send. REQ-0004 narrows behavior for collection-scoped placeholders: names known to the active collection but disabled, or names absent from the active collection, are blocking diagnostics (`RN-035`, `CA-021`). Placeholder syntax remains unchanged (`RF-017`).
* Sensitive value: transmitted as real value; masked in trail/diagnostic displays; never written to committed collection file (`RN-036`, `CA-032`, `REQ-0001 · RN-012`).

### 5.3 Examples

**Shared collection file (proposed shape, non-sensitive + sensitive metadata):**

```toml
schema_version = 1
id = "col_users"
name = "Users"

[[variables]]
name = "ALPHA"
value = "alpha"
enabled = true
secret = false
order = 1

[[variables]]
name = "BETA"
value = ""
enabled = false
secret = true
order = 2
```

**Local override file (`collections/users.local.toml`, proposed):**

```toml
schema_version = 1
collection_id = "col_users"

[secrets]
BETA = "local-secret-value"
```

**CA-021 resolution cases:**

| Case | Collection variables | Request text | Result |
| :--- | :--- | :--- | :--- |
| Disabled | ALPHA enabled, BETA disabled, GAMMA enabled | `{{ALPHA}}/{{BETA}}/{{GAMMA}}` | Blocked; BETA reported as `disabled` with action "enable the variable" |
| Missing | ALPHA enabled, GAMMA enabled, no BETA | `{{ALPHA}}/{{BETA}}/{{GAMMA}}` | Blocked; BETA reported as `missing` |

## 6. Implementation Sequence, Practices and Tests

### 6.1 Implementation order

| Order | Action | Prerequisite | Verifiable result | IDs |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Finalize data contract in DID/spec follow-up: field names/defaults, local override shape, compatibility decision | REQ-0004 approved for spec detail | DID/spec updated with no blocking ambiguity for persistence | `RN-037`, Section 10.2 |
| 2 | Extend collection model/storage for variables + local sensitive merge, atomic/deterministic | 1 | Collection save/load round-trip preserves order, enabled, secret metadata; no diff on no-op save | `RF-015`, `RF-016`, `RN-036`, `RN-037`, `RN-038` |
| 3 | Extend interpolation/HTTP diagnostics for disabled/missing and collection-only resolution | 2 | Disabled/missing cases block send with distinct diagnostics; enabled values resolve | `RF-017`, `RN-034`, `RN-035`, `CA-021`, `CA-023` |
| 4 | Add adapter/commands and workbench variables area | 2,3 | User can list/add/edit/toggle inline without dialog; sensitive local-missing state visible | `RF-015`, `RF-016`, `CA-033`, `RSK-19` |
| 5 | Add tests and evidence | 2-4 | CA-021/022/023/032/033 pass with command output captured | all CA |

### 6.2 Practices, restrictions and points of attention

| Type | Instruction | Risk avoided | Evidence / ID |
| :--- | :--- | :--- | :--- |
| Follow | Keep collection variables separate from environment concepts in UI and domain naming. | Confusing scopes and wrong value sent | `RN-033`, `RSK-10` |
| Follow | Resolve only enabled variables from active collection; no other source. | Hidden precedence/misresolution | `RN-034`, `CA-023` |
| Follow | Distinguish `disabled` from `missing`; block send in both cases. | Silent wrong request or ambiguous error / draft value exposure | `RN-035`, `CA-021`, `RSK-11` |
| Follow | Store sensitive clear text only in local `*.local.toml`; commit empty value + metadata in shared collection. | Secret committed to VCS | `RN-036`, `CA-032`, `RSK-12` |
| Follow | Mask sensitive values in trail/diagnostics only; transmit real value. | Leaking secret or breaking request | `RN-036`, `REQ-0001 · RN-012` |
| Follow | Use atomic writes and deterministic ordering for shared and local files. | Corruption/noisy diffs | `RN-037`, `req-0001-rest-client-mvp.spec:310-314` |
| Avoid | Deleting value on disable/toggle or mutating sibling environment docs. | Silent data loss | `RN-038`, `CA-022` |
| Attention | A clone may miss local sensitive values; UI must show local-missing sensitive state and fill guidance. | Broken request after clone | `RSK-19`, `RN-036` |
| Attention | D3 changes REQ-0001 environment-variable assumption; implementation/spec must reconcile cross-req behavior explicitly. | Contradictory runtime behavior | `RN-034`, Section 10.2 |

### 6.3 Test plan and verification

| ID | Type | Proposed test file / location | Scenario | Command (when implemented) |
| :--- | :--- | :--- | :--- | :--- |
| `CA-021` | Unit/integration | `crates/rest-debug-core/tests/collection_variables_resolution.rs` | Disabled variable reported as `disabled` with enable action; missing reported as `missing`; request not sent | `cargo test -p rest-debug-core --test collection_variables_resolution` |
| `CA-022` | Integration | `crates/rest-debug-core/tests/collection_variables_persistence.rs` | Values/switches survive restart; no sibling environment document changed | `cargo test -p rest-debug-core --test collection_variables_persistence` |
| `CA-023` | Integration | `crates/rest-debug-core/tests/collection_variables_resolution.rs` | Placeholder resolved only from active collection; trail contains collection value | `cargo test -p rest-debug-core --test collection_variables_resolution` |
| `CA-032` | Integration/security | `crates/rest-debug-core/tests/collection_variables_sensitive.rs` | Sensitive value absent from committed collection file and present in local file; request sends real value; trail masked | `cargo test -p rest-debug-core --test collection_variables_sensitive` |
| `CA-033` | Browser/e2e | `tests/e2e/collection-variables.spec.ts` | Variables area visible in workbench; locate/add/change by clicking value and typing | `npm run e2e -- tests/e2e/collection-variables.spec.ts` |

**Document validation (this delivery):** `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs`.

## 7. Implementation Tasks

| # | Task | Type | Effort | Dependencies | Definition of done | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Finalize DID/contract fields for collection variables and local sensitive override; record compatibility decision | spec | S | REQ-0004 approval | DID updated, contract created, compatibility decision recorded | Backlog |
| 2 | Implement collection variable model, validation, deterministic ordering, atomic persistence | code | M | 1 | Shared collection file round-trips; no-op save no diff | Backlog |
| 3 | Implement local sensitive override merge/write with `*.local.toml` and no secret in shared file | code | M | 2 | CA-032 storage assertions pass | Backlog |
| 4 | Implement collection-only interpolation and disabled/missing blocking diagnostics | code | M | 2 | CA-021, CA-023 pass | Backlog |
| 5 | Implement workbench variables area (list/add/edit/toggle/sensitive state) | code | M | 3,4 | CA-033 passes in browser test | Backlog |
| 6 | Add tests, i18n keys, and evidence capture | test/docs | S | 3-5 | All CA evidence recorded; docs synced | Backlog |

## 8. Mapping to GitHub Issues

No GitHub issue mapping is recorded in REQ-0004. `⏳ PENDENTE [planning] — dono: planner` — map tasks to issues when implementation is scheduled.

## 9. Technical Traceability

| Artifact / element | Reference |
| :--- | :--- |
| Business requirement | `../req-0004-collection-variables.md` |
| Technical specification | `./req-0004-collection-variables.spec` |
| Executable contract | `../contract/contract-0004-collection-variables.md` — **pending/future** (not created) |
| Data dictionary baseline | `../did/did-req-0001.md` (collection section: `:100-123`) |
| REQ-0001 baseline spec | `./req-0001-rest-client-mvp.spec` |
| Visual standard | `../design-system/padrao-visual.md` |
| Architecture and technology stack | `../../architecture-tech-stack.md` |
| Project constitution | `../../constituicao.md` |

### 9.1 RF/RN/CA coverage matrix

| Origin ID | Covered in sections | Verification / evidence |
| :--- | :--- | :--- |
| `RF-004` | 1, 2.1, 2.3, 9.1 | Baseline (REQ-0001): environments and variables scope boundary; REQ-0004 keeps collection variables distinct from workspace environment variables (`RN-033`) and does not change REQ-0001 environment model except as explicitly reconciled by D3/RN-034. |
| `RF-009` | 2.1, 4.1, 4.2, 6.2 | Baseline (REQ-0001): appearance/i18n/catalogs and semantic tokens; REQ-0004 UI states/text/colors follow catalogs and tokens (`RN-042` equivalent constraint carried by repo rules and visual standard). |
| `RF-015` | 3.1, 3.2, 3.3, 4.1, 5.1, 6.1, 6.3, 7 | CA-022, CA-033; proposed collection variable CRUD/list UI |
| `RF-016` | 3.1, 3.4, 4.1, 5.1, 6.1, 6.3, 7 | CA-021, CA-022; toggle behavior and persistence |
| `RF-017` | 3.4, 4.1, 5.2, 5.3, 6.1, 6.3, 7 | CA-021, CA-023; collection-only interpolation |
| `RN-013` | 2.3, 5.2, 6.2 | Baseline (REQ-0001): unresolved placeholder reported as warning and does not prevent send; REQ-0004 preserves placeholder syntax but defines distinct disabled/missing diagnostics for collection variables (`RN-035`, `CA-021`) — behavior difference is explicit and scoped. |
| `RN-020` | 2.1, 3.1, 3.3, 4.2, 6.2 | Baseline (REQ-0001): sensitive values/machine-local overrides excluded from version control by ignore file; REQ-0004 applies this via `*.local.toml` local override for sensitive collection variables (`RN-036`, `CA-032`). |
| `RN-022` | 2.1, 4.1, 4.2, 6.2 | Baseline (REQ-0001): every color from shared semantic definition, no hard-coded screen colors; REQ-0004 workbench states follow tokens/non-colour cues. |
| `RN-033` | 2.2, 3.1, 4.2, 6.2 | CA-023, UI separation requirement |
| `RN-034` | 1, 2.2, 3.4, 5.2, 6.2, 10.2 | CA-023; D3 decision recorded |
| `RN-035` | 3.4, 5.2, 5.3, 6.2, 6.3 | CA-021 disabled vs missing diagnostics |
| `RN-036` | 2.2, 3.1, 3.3, 3.5, 5.1, 5.2, 6.2, 6.3 | CA-032, RSK-12, RSK-19 |
| `RN-037` | 3.3, 4.1, 6.1, 6.2 | CA-022, deterministic no-diff rule |
| `RN-038` | 3.3, 4.1, 6.2 | CA-022 no sibling env change/no value loss |
| `CA-021` | 5.2, 5.3, 6.3 | Proposed resolution tests |
| `CA-022` | 3.3, 6.3 | Proposed persistence/restart tests |
| `CA-023` | 3.4, 5.2, 6.3 | Proposed collection-only resolution tests |
| `CA-032` | 3.3, 3.5, 5.2, 6.3 | Proposed sensitive storage tests |
| `CA-033` | 3.1, 4.1, 6.3 | Proposed workbench e2e test |
| `RSK-10` | 2.2, 4.2, 6.2, 9.1 | Origin risk: collection variable mistaken for environment variable and wrong value sent; mitigated by separate UI/domain naming and collection-only resolution (`RN-033`, `RN-034`, `CA-023`). |
| `RSK-11` | 2.3, 5.2, 6.2, 9.1 | Origin risk: disabled value still substituted and exposes draft value; mitigated by `RN-035`/`CA-021` (disabled reported as disabled, request not sent, value not substituted). |
| `RSK-12` | 2.2, 3.1, 3.3, 3.5, 4.2, 6.2, 9.1 | Origin risk: sensitive collection value committed with collection; mitigated by local `*.local.toml` split storage, empty committed value, and trail masking (`RN-036`, `CA-032`). |
| `RSK-19` | 3.1, 3.3, 5.1, 6.2, 9.1 | Origin risk: sensitive values absent after cloning; mitigated by `has_local_value`/local-missing sensitive state and fill guidance (`RN-036`, `CA-033`). |

## 10. Change History and Clarification Log

### 10.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial technical specification for REQ-0004, covering RF-015/RF-016/RF-017, RN-033..RN-038 and CA-021/CA-022/CA-023/CA-032/CA-033; recorded contract as future/pending and preserved open storage/compatibility decisions as PENDENTE. |

### 10.2 Clarification Log (technical and cross-artifact)

| Date | Question | Answer | Status | Origin | Technical / business impact |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 04/12/2026 | Where is the executable contract? | `../contract/contract-0004-collection-variables.md` is the future canonical path; contract not created in this delivery. | Pending | Creation | Contract/readiness gate remains pending before implementation planning. |
| 03/12/2026 | Are collection variables the only application variables? | Yes. D3 records collection variables as the only variables and environments do not define variables. | Resolved (inherited) | Req clarification | `RN-034`, `CA-023`; cross-req reconciliation with REQ-0001 env model required. |
| 03/12/2026 | How are sensitive collection variable values stored? | D4: committed collection stores name/flag/empty value; clear value stored in local `collections/<slug>.local.toml`, ignored by `*.local.toml`. | Resolved (inherited) | Req clarification | `RN-036`, `CA-032`, RSK-12/RSK-19; `wizard.rs:255-259`. |
| 03/12/2026 | Are persisted field names/defaults for non-sensitive variables defined? | No. To be defined with technical specification and DID update. | Pending (not blocking) | Req clarification | Section 3.3/4.1; data dictionary update required before implementation. |
| 04/12/2026 | Does adding collection variables raise collection schema version or write conditionally? | Not decided. Must follow REQ-0001 compatibility rule and be decided in spec/DID/architecture. | Pending | Spec drafting | Compatibility/migration behavior; impacts persistence and readers. |
| 04/12/2026 | How does D3 interact with REQ-0001 environment-variable behavior? | Not fully reconciled in this spec. Requires explicit cross-req revision decision before implementation. | Pending | Spec drafting | Potential behavior change in interpolation/environment UI/docs; must avoid silent regression. |
