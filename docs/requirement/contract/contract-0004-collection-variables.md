---
type: contract
title: "CONTRACT-0004 — Collection variables with enable and disable"
description: "Executable contract for REQ-0004: collection-scoped variables with per-variable enable/disable, collection-only interpolation, and sensitive local-only storage, with binary PASS/FAIL criteria."
resource: "./contract-0004-collection-variables.md"
tags: [contract, executable, gate, variables, collections, interpolation, security]

sources:
  - type: document
    label: "Business requirement"
    url: "../req-0004-collection-variables.md"
  - type: document
    label: "Technical specification"
    url: "../spec/req-0004-collection-variables.spec"
  - type: document
    label: "Baseline requirement (REQ-0001)"
    url: "../req-0001-rest-client-mvp.md"
  - type: document
    label: "Data dictionary baseline"
    url: "../did/did-req-0001.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-04T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-04T00:00:00Z"
  method: "inspection of req-0004, req-0004.spec, req-0001 baseline, DID baseline, and contract-0001 format; no implementation evidence exists yet"

status: draft
stale_after: "2027-03-04"

domain:
  artifact_id: "contract-0004"
  title_pt: "Contrato executável — Variáveis por coleção com ativação e desativação"
  version: 1.0.2
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "04/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0004-collection-variables.md"
  source_spec: "req-0004-collection-variables.spec"
  readiness_gate: "PASS"
---

# CONTRACT-0004 — Collection variables with enable and disable

## 1. Objective and Scope

Compact, verifiable brief for execution and validation of `REQ-0004`. It does not replace `../req-0004-collection-variables.md` (business) nor `../spec/req-0004-collection-variables.spec` (technical); where this contract is silent, the specification governs.

* **In scope:** several named variables per collection with stable order (`RF-015`), per-variable enable/disable (`RF-016`), substitution of enabled collection variables in URL/query params/headers/body using `{{NAME}}` (`RF-017`), rules `RN-033`..`RN-038`, and acceptance criteria `CA-021`, `CA-022`, `CA-023`, `CA-032`, `CA-033`.
* **Referenced baseline (REQ-0001, not redefined here):** `RF-004` (environment/variable baseline context), `RF-005` (interpolation and `{{NAME}}` placeholder substitution baseline), `RF-009` (i18n/tokens), `RN-013` (placeholder syntax/warning baseline — narrowed explicitly by `RN-035` for collection-variable disabled/missing cases), `RN-020` (local override/gitignore discipline), `RN-022` (semantic tokens, no hard-coded colors), `RN-012` (mask in trail, never in transmitted request) as referenced by REQ-0004/RN-036.
* **Out of scope:** changing placeholder syntax; new variable types/expressions/computed values/imports/secret manager; request-scope or application-scope variables; and environment-model changes beyond the D3 decision recorded by REQ-0004 (see §3.3 pending cross-req dependency).
* **Hard constraints carried from REQ-0004/spec:** collection variables are the only application variables and environments do not define variables (`RN-034`, D3); sensitive clear-text value is stored only in local `collections/<slug>.local.toml` (gitignored by `*.local.toml`, wizard baseline), while shared collection file stores name/sensitive flag/empty value metadata (`RN-036`, D4, `CA-032`); disabled is distinct from missing and both block send (`RN-035`, `CA-021`); no sibling environment document changes (`RN-038`, `CA-022`).

## 2. Stable Identifiers and Candidate Target Files

### 2.1 Core crate — `crates/rest-debug-core` (candidate)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/src/collection.rs` | alter | add collection-variable model/validation/stable ordering; load/save shared collection variable metadata; merge local sensitive override on load | `req-0004 · RF-015 · RF-016 · RN-033 · RN-036 · RN-037 · RN-038 · CA-022 · CA-032 · RSK-12 · RSK-19` | round-trip preserves names/order/enabled/sensitive metadata; no-op save produces no diff |
| `crates/rest-debug-core/src/storage.rs` | review/alter if needed | atomic write/path containment for shared collection and local `*.local.toml` override | `req-0004 · RN-036 · RN-037 · CA-032`; baseline `req-0001 · RN-009 · RN-020` | local override written atomically; no `.tmp` residue; path remains contained |
| `crates/rest-debug-core/src/interpolate.rs` | alter | resolve `{{NAME}}` only from enabled variables of active collection; classify disabled vs missing; keep placeholder syntax unchanged; mask sensitive values in trace only | `req-0004 · RF-017 · RN-034 · RN-035 · RN-036 · CA-021 · CA-023 · RSK-10 · RSK-11`; baseline `req-0001 · RF-005 · RN-013 · RN-012` | disabled/missing reported distinctly; no other source consulted; transmitted value real |
| `crates/rest-debug-core/src/http.rs` | alter | block send on disabled/missing collection-variable diagnostic; preserve real transmitted value; mask trace | `req-0004 · RF-017 · RN-035 · RN-036 · CA-021 · CA-032 · RSK-11` | request not sent for disabled/missing; trail masked for sensitive |
| `crates/rest-debug-core/src/environment.rs` | review | confirm no collection-variable behavior is implemented here; D3 cross-req impact tracked | `req-0004 · RN-033 · RN-034` | no merge of env variables into collection resolution path |

### 2.2 Desktop shell — `src-tauri` (candidate)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src-tauri/src/commands.rs` | alter | expose commands for list/upsert/toggle collection variables and return structured diagnostics/state (`has_local_value`/masked indicator as needed) | `req-0004 · RF-015 · RF-016 · RF-017 · RN-035 · RN-036 · CA-021 · CA-033 · RSK-19` | command surface supports workbench edit/toggle and blocked-send diagnostics |
| `src-tauri/src/lib.rs` | alter | register new commands | `req-0004 · RF-015 · RF-016` | `cargo build -p rest-debug-shell` succeeds |

### 2.3 Frontend — `src/` (candidate)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src/lib/components/CollectionVariablesPanel.svelte` (or equivalent) | create/alter | dedicated workbench variables area; list/add/edit by click-and-type; enable/disable switch; sensitive/local-missing indicators | `req-0004 · RF-015 · RF-016 · RN-033 · RN-036 · CA-033 · RSK-10 · RSK-19`; baseline `req-0001 · RF-009 · RN-022` | area visible without dialog; selected state/cues not color-only |
| `src/lib/stores/app.svelte.ts` | alter | load/save/toggle collection variables for active collection; expose diagnostics | `req-0004 · RF-015 · RF-016 · RF-017 · RN-034 · RN-035 · CA-021 · CA-023` | active collection is the only resolution source |
| `src/lib/api/adapter.ts` | alter | typed adapter methods for collection variables and diagnostics | `req-0004 · RF-015 · RF-016 · RF-017` | `npm run check` passes; UI uses adapter only |
| `src/lib/api/tauri-adapter.ts` | alter | Tauri adapter implementation | `req-0004 · RF-015 · RF-016 · RF-017` | `npm run check` passes |
| `src/lib/api/mock-adapter.ts` | alter | mock adapter parity for browser tests | `req-0004 · CA-021 · CA-022 · CA-023 · CA-032 · CA-033` | `npm run e2e` passes against mock adapter |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | alter | labels/messages for variables area, disabled/missing/sensitive/local-missing states and actions | `req-0004 · RN-035 · RN-036 · CA-021 · CA-033`; baseline `req-0001 · RF-009` | key parity passes; no hard-coded UI strings |

### 2.4 Verification artifacts (candidate)

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/tests/collection_variables_resolution.rs` | create | disabled/missing diagnostics; collection-only resolution; no send on blocked case | `req-0004 · RF-017 · RN-034 · RN-035 · CA-021 · CA-023 · RSK-10 · RSK-11` | `cargo test -p rest-debug-core --test collection_variables_resolution` |
| `crates/rest-debug-core/tests/collection_variables_persistence.rs` | create | values/switches survive restart; stable order; no sibling env change | `req-0004 · RF-015 · RF-016 · RN-037 · RN-038 · CA-022` | `cargo test -p rest-debug-core --test collection_variables_persistence` |
| `crates/rest-debug-core/tests/collection_variables_sensitive.rs` | create | sensitive value not in committed collection file; local override holds value; request sends real value; trail masked | `req-0004 · RN-036 · CA-032 · RSK-12`; baseline `req-0001 · RN-012 · RN-020` | `cargo test -p rest-debug-core --test collection_variables_sensitive` |
| `tests/e2e/collection-variables.spec.ts` | create | variables area visible; locate/add/change/toggle in workbench | `req-0004 · RF-015 · RF-016 · CA-033 · RSK-19` | `npm run e2e -- tests/e2e/collection-variables.spec.ts` |

**Candidate-path note:** exact file names/symbols MUST be confirmed by the implementer before edit. Persisted field names and local override document shape are **PENDENTE** (see §5) and MUST NOT be invented in code/docs.

## 3. Inputs, Outputs and Dependencies

### 3.1 Dependencies

| Dependency / interface | Type | Reference | Observation |
| :--- | :--- | :--- | :--- |
| REQ-0004 business rules and CAs | `req` | `../req-0004-collection-variables.md` | `RF-015`..`RF-017`, `RN-033`..`RN-038`, `CA-021`..`CA-023`, `CA-032`, `CA-033` implemented as stated |
| REQ-0004 technical spec | `spec` | `../spec/req-0004-collection-variables.spec` | candidate flows/constraints followed; pending items resolved or tracked |
| REQ-0001 baseline | `req` | `../req-0001-rest-client-mvp.md` | interpolation/placeholder syntax and masking baseline referenced (`RF-005`, `RN-013`, `RN-012`); D3 revision impact tracked |
| Data dictionary baseline | `data` | `../did/did-req-0001.md` | collection schema currently has no variables; DID update required before implementation finalizes field names |
| Atomic storage / path containment | `service` | `crates/rest-debug-core/src/storage.rs` | shared collection and local override writes are atomic and contained |
| Wizard ignore baseline | `service` | `crates/rest-debug-core/src/wizard.rs` (`*.local.toml` already ignored) | D4 depends on existing ignore rule; do not remove/regress |
| Frontend adapter boundary | `service` | `src/lib/api/adapter.ts` | UI uses adapter only; mock mirrors Tauri |
| Visual standard / i18n | `doc` | `../design-system/padrao-visual.md`, `src/lib/i18n/*` | no hard-coded text/color; non-color state cues |

### 3.2 Inputs and outputs

* **Inputs:** active collection document; local sensitive override file (`collections/<slug>.local.toml`, when present); user actions (add/edit/toggle variable, send request).
* **Outputs:** updated shared collection document (non-sensitive values and sensitive metadata with empty value), updated local sensitive override file for sensitive values, structured disabled/missing diagnostics, and request trail with masked sensitive values.
* **Never an output:** sensitive clear-text value in committed/shared collection file, sensitive clear-text value in activity trail, or substitution from any source other than enabled variables of the active collection.

### 3.3 Governing decisions / cross-req dependencies

| ADR / decision | Governed section | Identifiers served |
| :--- | :--- | :--- |
| D3 (REQ-0004, user-confirmed 03/12/2026) | §1, §2.1, §3.2, §4.1 | `req-0004 · RN-034 · CA-023 · RSK-10` |
| D4 (REQ-0004, user-confirmed 03/12/2026) | §1, §2.1, §3.2, §4.1 | `req-0004 · RN-036 · CA-032 · RSK-12 · RSK-19` |
| [ADR-0002 — TOML persistence](../../decisions/0002-toml-persistence.md) | §2.1, §2.4 | `req-0004 · RN-037 · RN-038` |
| [ADR-0004 — Desktop shell security model](../../decisions/0004-desktop-shell-security-model.md) | §2.1, §3.2 | baseline masking/path safety context for `RN-036` |
| [ADR-0006 — Frontend adapter boundary](../../decisions/0006-frontend-adapter-boundary.md) | §2.3 | `req-0004 · RF-015 · RF-016 · CA-033` |

## 4. Binary Verification Criteria (`PASS` / `FAIL`)

### 4.1 Per-criterion table

| ID | Binary criterion | Command / verification | Expected observation | Fails when |
| :--- | :--- | :--- | :--- | :--- |
| `CA-021` | Disabled and missing variables are reported distinctly and block send | `cargo test -p rest-debug-core --test collection_variables_resolution` | Case 1: existing disabled `BETA` reported as `disabled` with action "enable the variable"; request not sent. Case 2: absent `BETA` reported as `missing`; request not sent | disabled treated as missing (or vice versa), request sent, or no actionable disabled diagnostic |
| `CA-022` | Variables and switches survive restart and siblings unchanged | `cargo test -p rest-debug-core --test collection_variables_persistence` | after save+reload, all variables present with values; `BETA` disabled and `GAMMA` enabled; no environment document changed content | value/switch lost, order unstable, or sibling env file changed |
| `CA-023` | Placeholder resolves only from active collection | `cargo test -p rest-debug-core --test collection_variables_resolution` | outgoing address recorded in activity trail contains collection value for `{{base_url}}`; no other source consulted | value resolved from env/other source or wrong value used |
| `CA-032` | Sensitive value is kept out of committed collection file but used for send | `cargo test -p rest-debug-core --test collection_variables_sensitive` | shared collection file contains name+flag but not value (byte search finds no match); local `collections/<slug>.local.toml` contains value; request sent with real value; trail masked | secret written to shared collection, local file missing, sent value missing, or trail leaks secret |
| `CA-033` | Variables of active collection are located and changed in workbench | `npm run e2e -- tests/e2e/collection-variables.spec.ts` | variables area visible without opening dialog; lists `base_url` with value; value changed by clicking value and typing | area hidden behind dialog, variable not listed, or inline edit unavailable |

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
| 1 | Confirm D3/D4 cross-req impact and DID field-name/local-shape decision (`⏳ PENDENTE`) | recorded decision evidence | — |
| 2 | Collection model/storage/local override (`*.local.toml`) | persistence/sensitive Rust tests | 1 |
| 3 | Interpolation/HTTP collection-only + disabled/missing diagnostics | resolution Rust tests | 2 |
| 4 | Commands/adapters/UI/i18n | `cargo build -p rest-debug-shell`, `npm run check`, `npm run check:i18n` | 3 |
| 5 | CA-033 e2e + regressions | `npm run e2e` + full Rust suite | 4 |

## 5. Readiness Gate

Subject to `docs/requirement/skills/prontidao.md` when available (fallback: AGENTS.md §2.5 checklist).

### Veredito — Spec Readiness Gate (`REQ-0004`)

* **Result:** PASS
* **Artifacts evaluated:** `req-0004-collection-variables.md` (v1.2.0), `req-0004-collection-variables.spec` (v1.0.0), `contract-0004-collection-variables.md` (v1.0.2, this artifact)
* **Resolved former blocking items:**
  * **Schema/compatibility (resolved 04/12/2026):** user chose Option 1 ("continue com o recomendado") — collection variables use `serde` default with `#[serde(default)]`; no `schema_version` bump; aligned with REQ-0001 baseline compatibility rule. Evidence: user decision recorded in task context (04/12/2026).
  * **D3 impact (acknowledged 04/12/2026):** D3 (collection variables are the only variables, user-approved decision) means REQ-0001 `RF-004`/`RN-007` will be revised in a future wave to remove variable support from environments; REQ-0004 is consistent with D3. This is a known consequence of an already-approved decision, not a new decision. Implementation must not silently regress REQ-0001 environment behavior without the explicit approved REQ-0001 revision.
* **Non-blocking pending items (tracked, do not block readiness):**
  * `⏳ PENDENTE [persisted shape] — dono: writer/spec` — persisted field names/defaults for non-sensitive variables and the exact local override document shape are not defined; do not invent field names. DID-REQ-0001 update required before implementation finalizes field names.
  * `⏳ PENDENTE [verification naming] — dono: implementer/tester-quality` — exact new test file/command names for CA-021/022/023/032/033 are candidate until implementation creates them.
* **Action required (if FAIL):** None. Non-blocking pendências remain tracked above and in §6.2.

## 6. Change History and Clarification Log

### 6.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial executable contract for REQ-0004 covering RF-015/RF-016/RF-017, RN-033..RN-038, CA-021..CA-023/CA-032/CA-033, RSK-10/RSK-11/RSK-12/RSK-19, with D3/D4 constraints and honest FAIL readiness due to pending cross-req/schema decisions. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.1 | Added missing REQ-0001 baseline reference `RF-005` (interpolation/`{{NAME}}` substitution) to traceability/coverage where relevant; no requirements invented. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.2 | Resolved schema/compatibility (Option 1, user-approved 04/12/2026): collection variables use `serde` default with `#[serde(default)]`; no `schema_version` bump; aligned with REQ-0001 baseline. Acknowledged D3 impact as known consequence of approved decision (REQ-0001 `RF-004`/`RN-007` revision pending in future wave; REQ-0004 consistent with D3). Promoted readiness gate to PASS; persisted shape/field names and verification naming remain non-blocking PENDENTE. |

### 6.2 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the contract |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 04/12/2026 | Which IDs must this contract cover? | REQ-0004 RF-015,RF-016,RF-017,RN-033..RN-038,CA-021..CA-023,CA-032,CA-033,RSK-10,RSK-11,RSK-12,RSK-19; referenced baselines included where appropriate. | Resolved | Task input | Sections 1,2,4,5 |
| 03/12/2026 | Are collection variables the only variables (D3)? | Yes. Collection variables are the only application variables; environments do not define variables. REQ-0001 `RF-004`/`RN-007` will be revised in a future wave to remove variable support from environments; REQ-0004 is consistent with D3. | Resolved (acknowledged; known consequence of approved decision) | REQ-0004 clarification D3 | §1, §3.3, §5 |
| 03/12/2026 | Where are sensitive values stored (D4)? | Shared collection stores name/flag/empty value; clear value stored in local `collections/<slug>.local.toml`, gitignored by `*.local.toml`; trail masked. | Resolved | REQ-0004 clarification D4 | §1, §2.1, §3.1, §4.1 |
| 03/12/2026 | Are persisted field names/defaults defined? | No. Do not invent field names; define in spec/DID update before implementation finalizes field names. | Pending (not blocking for readiness) | REQ-0004 clarification | §2.4, §5 |
| 04/12/2026 | How does D3 interact with REQ-0001 env variables? | Acknowledged as known consequence of approved D3 decision: REQ-0001 `RF-004`/`RN-007` will be revised in a future wave to remove variable support from environments; REQ-0004 is consistent with D3. Not a new decision. | Resolved (acknowledged) | REQ-0004 spec clarification | §3.3, §5 |
| 04/12/2026 | What is the schema/compatibility decision for collection variables? | Option 1 (user-approved 04/12/2026, "continue com o recomendado"): use `serde` default with `#[serde(default)]`; no `schema_version` bump; aligned with REQ-0001 baseline compatibility rule. | Resolved | User decision 04/12/2026 | §5, §6.1 |
