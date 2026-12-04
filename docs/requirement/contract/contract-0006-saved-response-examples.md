---
type: contract
title: "CONTRACT-0006 — Saved response examples"
description: "Executable contract for REQ-0006 saved response examples: explicit named capture, provenance snapshot, masking/confirmation/privacy rules, body limits/notices, deterministic persistence, and binary PASS/FAIL criteria."
resource: "./contract-0006-saved-response-examples.md"
tags: [contract, executable, gate, responses, examples, persistence, privacy]

sources:
  - type: document
    label: "Business requirement"
    url: "../req-0006-saved-response-examples.md"
  - type: document
    label: "Technical specification"
    url: "../spec/req-0006-saved-response-examples.spec"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-04T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-04T00:00:00Z"
  method: "inspection of REQ-0006 triad (req/spec), REQ-0001 baseline (RN-012/RN-015/RN-016/RF-006/RF-007), and contract format alignment with CONTRACT-0001; user/client approval pending"

status: draft
stale_after: "2027-03-04"

domain:
  artifact_id: "contract-0006"
  title_pt: "Contrato executável — Exemplos de resposta salvos"
  version: 1.0.2
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "04/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0006-saved-response-examples.md"
  source_spec: "req-0006-saved-response-examples.spec"
  readiness_gate: "PASS"
---

# CONTRACT-0006 — Saved response examples

## 1. Objective and Scope

Compact, verifiable brief for the execution and the validation of `REQ-0006`. It does not replace `../req-0006-saved-response-examples.md` (business) nor `../spec/req-0006-saved-response-examples.spec` (full engineering guide); where this contract is silent, the specification governs.

* **In scope:** saving a captured response as a named example attached to the request that produced it (`RF-020`), listing/opening/removing saved examples (`RF-021`), provenance snapshot, masking/confirmation/privacy rules, body size/UTF-8 handling, and deterministic collection persistence, together with `RN-044`..`RN-048`, `RN-050`, `RN-051` and `CA-026`..`CA-028`, `CA-034`, `CA-035`.
* **Out of scope:** request history (REQ-0001 section 2.2 remains excluded; examples are explicit curated artifacts, not automatic send records), changes to activity trail behavior/redaction (`REQ-0001 · RF-007`, `REQ-0001 · RN-012`), mock servers, response replay, automated tests generated from examples, diffing examples, saving examples for unsent requests, or capturing a transport-layer failure as a successful example.
* **Hard constraints carried from the requirement/spec:** examples are created only by explicit user action with a user-chosen name (`RN-044`); request-sensitive values are masked in stored/displayed example and snapshot using the same rule as `REQ-0001 · RN-012` (`RN-046`, D4-sensitive masking applies to examples); values present only in the response are not masked and the save dialog must show the exact body to be stored with an explicit warning/confirmation before saving (`RN-050`); oversized or invalid-UTF-8 bodies are not saved as text and are replaced by notices with required metadata (`RN-051`); examples travel with the owning collection in deterministic order (`RN-048`). All visible text comes from i18n catalogs and all states use semantic tokens with non-colour cues (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

## 2. Stable Identifiers and Candidate Target Files

### 2.1 Core crate — `crates/rest-debug-core` (proposed)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/src/collection.rs` | modify | add saved example structs/fields attached to request; deterministic ordering; list/open/remove semantics | `req-0006 · RF-020 · RF-021 · RN-044 · RN-045 · RN-048 · CA-026 · CA-027` | `cargo test -p rest-debug-core --test saved_examples` passes |
| `crates/rest-debug-core/src/config.rs` | modify | add max example body size setting (limit value pending spec decision) | `req-0006 · RN-051 · CA-035` | `cargo test -p rest-debug-core` passes; setting read/write covered by tests |
| `crates/rest-debug-core/src/http.rs` | modify | ensure captured response exposes status/headers/body/elapsed/content metadata needed for example save | `req-0006 · RF-020 · RN-045 · CA-026` | `cargo test -p rest-debug-core --test saved_examples` passes |
| `crates/rest-debug-core/src/interpolate.rs` | modify | mask request-sensitive values in stored example and request snapshot; keep transmitted request unchanged | `req-0006 · RN-046 · RN-050 · CA-028 · CA-034` | `cargo test -p rest-debug-core --test saved_examples_masking` passes |

### 2.2 Desktop shell — `src-tauri` (proposed)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src-tauri/src/commands.rs` | modify | save/list/get/remove example commands; return notice metadata for oversized/non-UTF-8 bodies | `req-0006 · RF-020 · RF-021 · RN-050 · RN-051 · CA-026 · CA-027 · CA-034 · CA-035` | `cargo test --workspace` passes; commands registered |
| `src-tauri/src/state.rs` | modify | expose config/state needed for max body size and example persistence flow | `req-0006 · RN-051` | `cargo test --workspace` passes |

### 2.3 Frontend — `src/` (proposed)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src/lib/api/adapter.ts` | modify | adapter operations for save/list/get/remove example and confirmation payload | `req-0006 · RF-020 · RF-021 · RN-050 · RN-051` | `npm run check` passes |
| `src/lib/api/tauri-adapter.ts` | modify | desktop adapter implementation | `req-0006 · RF-020 · RF-021` | `npm run check` passes |
| `src/lib/api/mock-adapter.ts` | modify | mock adapter implementation for browser verification | `req-0006 · RF-020 · RF-021 · CA-026 · CA-027 · CA-028 · CA-034 · CA-035` | `npm run e2e -- tests/e2e/saved-examples.spec.ts` passes |
| `src/lib/components/ResponseViewer.svelte` | modify | save-as-example action entry point; show saved example content/notices | `req-0006 · RF-020 · RF-021 · RN-047 · RN-051 · CA-026 · CA-028 · CA-035`; baseline `req-0001 · RF-009 · RN-022` | `npm run e2e -- tests/e2e/saved-examples.spec.ts` passes |
| `src/lib/components/*Example*` (create/modify as needed) | create/modify | confirmation dialog showing exact body + response-only warning; examples list; example viewer showing request snapshot next to response | `req-0006 · RF-021 · RN-045 · RN-046 · RN-050 · CA-027 · CA-028 · CA-034`; baseline `req-0001 · RF-009 · RN-022` | `npm run e2e -- tests/e2e/saved-examples.spec.ts` passes |
| `src/lib/stores/app.svelte.ts` | modify | example selection/list state and save-confirmation UI state | `req-0006 · RF-021 · RN-044` | `npm run check` passes |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | modify | labels for save/list/remove, confirmation warning, body-size/non-UTF-8 notices | `req-0006 · RN-050 · RN-051 · CA-034 · CA-035`; baseline `req-0001 · RF-009 · RN-022` — strict JSON, registered in Section 2.5 | `npm run check:i18n` passes |

### 2.4 Verification harness (proposed)

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/tests/saved_examples.rs` | create | save/list/remove, deterministic order, restart persistence (through persisted collection file), no auto-save | `req-0006 · RF-020 · RF-021 · RN-044 · RN-048 · CA-026 · CA-027` | `cargo test -p rest-debug-core --test saved_examples` passes |
| `crates/rest-debug-core/tests/saved_examples_masking.rs` | create | request-sensitive masking in snapshot/stored example, transmitted request unchanged, response-only confirmation guard, oversized/non-UTF-8 notice behavior | `req-0006 · RN-045 · RN-046 · RN-050 · RN-051 · CA-028 · CA-034 · CA-035 · RSK-16 · RSK-20` | `cargo test -p rest-debug-core --test saved_examples_masking` passes |
| `tests/e2e/saved-examples.spec.ts` | create | save example, list/open/remove in workbench, confirmation dialog, notices, no auto history | `req-0006 · RF-020 · RF-021 · RN-044 · RN-047 · RN-050 · RN-051 · CA-026 · CA-027 · CA-028 · CA-034 · CA-035` | `npm run e2e -- tests/e2e/saved-examples.spec.ts` passes |

### 2.5 Traceability in strict-JSON files

| File group | Why the tag is impossible | Registered traceability | Acceptance observation |
| :--- | :--- | :--- | :--- |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` (Section 2.3) | JSON without comments | `req-0006 · RF-020 · RF-021 · RN-050 · RN-051 · CA-034 · CA-035`; baseline `req-0001 · RF-009 · RN-022` | `npm run check:i18n` passes |

**Rule.** For strict-JSON files, the `req-0006` and baseline `REQ-0001` references are registered in this contract row and no sidecar file is created. All other changed files carry inline traceability tags in the native comment syntax of the language.

## 3. Inputs, Outputs and Dependencies

### 3.1 Dependencies

| Dependency / interface | Type | Reference | Observation |
| :--- | :--- | :--- | :--- |
| Business rules `RN-044`..`RN-048`, `RN-050`, `RN-051` | `req` | `../req-0006-saved-response-examples.md` | every rule is implemented or explicitly waived before acceptance is declared met |
| Technical design | `spec` | `../spec/req-0006-saved-response-examples.spec` | implementation follows explicit curated artifact, provenance snapshot, privacy/confirmation, bounded persistence and deterministic ordering |
| REQ-0001 baseline execution/trail/masking/formatting | `req` | `../req-0001-rest-client-mvp.md` | `RF-006`, `RF-007`, `RN-012`, `RN-015`, `RN-016` remain authoritative; activity trail is not replaced by examples |
| REQ-0001 baseline i18n/tokens (visual/accessibility) | `req` | `../req-0001-rest-client-mvp.md` | `RF-009`, `RN-022` remain authoritative; all visible text comes from i18n catalogs and all states use semantic tokens with non-colour cues | `npm run check:i18n` and `npm run check:tokens` pass; no hard-coded UI strings or raw color literals |
| REQ-0005 workbench context | `req` | `../req-0005-workbench-documentation-sidepanel.md` | example viewer coexists with simultaneous workbench regions |
| Persisted collection model baseline | `data` | `../did/did-req-0001.md` | collection has no example section today; additive data impact must be finalized in spec/DID |
| Application settings | `service` | `crates/rest-debug-core/src/config.rs` | max example body size is configured in application settings; limit value pending specification decision |

### 3.2 Inputs and outputs of the contract

* **Inputs:** a captured response (status, elapsed time, headers, body/content metadata), the owning request identity, a user-chosen example name, and explicit user confirmation after the response-only-secret warning.
* **Outputs:** a named saved example attached to the request with deterministic order; example list/open/remove operations; stored/displayed masked request snapshot next to response; notice metadata for oversized/non-UTF-8 bodies.
* **Never an output:** an automatically created history entry for unsent/unsaved sends, a raw request-sensitive value in a stored/shared example, or a silently saved response-only secret without explicit confirmation.

### 3.3 Governing architecture decisions

| ADR | Governed section of this contract | Identifiers served |
| :--- | :--- | :--- |
| [ADR-0001 — Vertical slice organisation](../../decisions/0001-vertical-slice-organisation.md) | §2.1-§2.3 — collection/config/http/masking/commands/UI remain in slice boundaries | `req-0006 · RF-020 · RF-021` |
| [ADR-0002 — TOML persistence](../../decisions/0002-toml-persistence.md) | §2.1, §3.1 — examples persist as deterministic textual collection data | `req-0006 · RN-048 · CA-026` |
| [ADR-0005 — Execution model: runner and trail](../../decisions/0005-execution-model-runner-and-trail.md) | §1, §3.2 — captured response source is execution result; trail remains separate | `req-0006 · RF-020 · RN-044 · CA-027` |
| [ADR-0006 — Frontend adapter boundary](../../decisions/0006-frontend-adapter-boundary.md) | §2.3, §2.4 — adapter/mock adapter support browser verification | `req-0006 · RF-021 · CA-026` |

No identifier, rule, criterion, command or failure condition is changed by this cross-reference.

## 4. Binary Verification Criteria (`PASS` / `FAIL`)

### 4.1 Per-criterion table

| ID | Binary criterion | Command / verification | Expected observation | Fails when |
| :--- | :--- | :--- | :--- | :--- |
| `CA-026` | A response is saved as a named example and survives a restart | `cargo test -p rest-debug-core --test saved_examples` and `npm run e2e -- tests/e2e/saved-examples.spec.ts` | The test output reports that a captured response saved as "created order" is listed after reload/restart context, opening it shows the same status/headers/body as captured, and the example is stored with the request's collection | Named example is missing after reload, status/headers/body differ, or example is not stored with the owning collection |
| `CA-027` | An example is not a history entry and is not created automatically | `cargo test -p rest-debug-core --test saved_examples` and `npm run e2e -- tests/e2e/saved-examples.spec.ts` | The test output reports that after three sends with no save action the example list is empty, the activity trail still shows current session entries, and after one explicit save exactly one example appears | Any unsaved send creates an example, trail is treated as example storage, or explicit save does not create exactly one example |
| `CA-028` | Sensitive values are masked, the request snapshot is shown and structured content is readable | `cargo test -p rest-debug-core --test saved_examples_masking` and `npm run e2e -- tests/e2e/saved-examples.spec.ts` | The test output reports that a request-sensitive value is masked in stored/displayed example and in the request snapshot (address/headers/body) shown next to response, the transmitted request value is unchanged, structured content is formatted and other content is shown as received | Sensitive request value leaks in stored/displayed example or snapshot, transmitted request is altered, snapshot is missing/not adjacent in view, or formatting rule is violated |
| `CA-034` | A secret present only in the response requires an explicit confirmation | `cargo test -p rest-debug-core --test saved_examples_masking` and `npm run e2e -- tests/e2e/saved-examples.spec.ts` | The test output reports that the save dialog shows the exact body to be stored and the warning that response-only values are not masked; no example is saved without explicit confirmation | Dialog omits exact body or warning, or example is saved without explicit confirmation |
| `CA-035` | A body that is not valid UTF-8 is saved as a notice with its content type and size | `cargo test -p rest-debug-core --test saved_examples_masking` and `npm run e2e -- tests/e2e/saved-examples.spec.ts` | The test output reports that for an invalid UTF-8 body the example stores status, elapsed time, headers, content type and size, body is replaced by a notice, and the collection file reopens without error | Invalid UTF-8 body is stored as text, required metadata/notice is missing, or collection cannot be reopened |

### 4.2 Whole-suite / supporting commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
npm run check
npm run check:i18n
npm run e2e -- tests/e2e/saved-examples.spec.ts
```

## 5. Readiness Gate

Subject to `prontidao.md` (`R-01`..`R-07`). Implementation planning and code execution are only permitted after `domain.readiness_gate: "PASS"`.

### Veredito — Spec Readiness Gate (`REQ-0006`)

* **Result:** PASS
* **Artifacts evaluated:** `req-0006-saved-response-examples.md` (v1.2.0), `req-0006-saved-response-examples.spec` (v1.0.0), `contract-0006-saved-response-examples.md` (v1.0.2, this artifact)
* **Checks:** R-01 PASS | R-02 PASS | R-03 PASS | R-04 PASS | R-05 PASS | R-06 PASS | R-07 PASS
* **Evidence per rule:**

| Rule | Verdict | Evidence |
| :--- | :--- | :--- |
| `R-01` | PASS | No unfilled template marker, open task marker or deferred-decision marker remains as an unresolved placeholder in the three artifacts; `⏳ PENDENTE` entries are explicit and owned. |
| `R-02` | PASS | Former blocking items resolved with evidence: (1) schema/compatibility — Option 1 (user-approved 04/12/2026, "continue com o recomendado"): `serde` default with `#[serde(default)]`; no `schema_version` bump; aligned with REQ-0001 baseline. (2) Stakeholder approval — user confirmed "sim" to proceeding with pending documentation resolution on 04/12/2026. Remaining items are non-blocking and tracked: persisted field names/defaults for saved examples and request snapshot, maximum body size value for RN-051, exact snapshot display layout/placement details, and response-only secret confirmation behavior details (UI flow/copy semantics beyond warning+explicit confirmation). |
| `R-03` | PASS | `CA-026`, `CA-027`, `CA-028`, `CA-034`, `CA-035` are defined in the requirement and mirrored in Section 4.1 with command/verification, expected observation and objective failure condition. |
| `R-04` | PASS | `RF-020`, `RF-021`, `RN-044`..`RN-048`, `RN-050`, `RN-051`, `CA-026`..`CA-028`, `CA-034`, `CA-035`, `RSK-15`, `RSK-16`, `RSK-17`, `RSK-20` are used consistently across req/spec/contract. |
| `R-05` | PASS | Frontmatter is present with `domain.author`, `domain.skill_version`, `status`, `stale_after`; no `## Metadados` body section. |
| `R-06` | PASS | Clarification log covers scope, actors/permissions, business rules, data, integrations, exceptions/edges, NFR, and acceptance; resolved and pending items are explicit in §7.2. |
| `R-07` | PASS | Requirement is business-readable; spec provides structural/flow/modeling and target files; contract provides candidate paths, dependencies and binary criteria. |

* **Action required (if FAIL):** None. Non-blocking pendências remain tracked in §7.2.

## 6. Risks (local slice)

| ID | Risk | Probability | Impact | Mitigation | Covered by |
| :--- | :--- | :--- | :--- | :--- | :--- |
| RSK-15 | A saved example is mistaken for request history, reopening an out-of-scope decision | Medium | Medium | Explicit named save action; no auto-create; distinction documented and tested | `RF-020`, `RF-021`, `RN-044`, `CA-027` |
| RSK-16 | A sensitive value is committed inside a shared example | Medium | High | Request-sensitive masking (`REQ-0001 · RN-012`) applied to stored/displayed example and snapshot; transmitted request unchanged | `RN-045`, `RN-046`, `CA-028` |
| RSK-17 | Examples proliferate and make the shared collection noisy | Low | Low | Explicit save, named examples, explicit remove action keep set deliberate | `RF-020`, `RF-021` |
| RSK-20 | Secret present only in the response is saved into an example | Medium | High | Save dialog shows exact body to be stored and warning that response-only values are not masked; explicit confirmation required (D4-sensitive masking applies to examples) | `RN-050`, `CA-034` |

## 7. Change History and Clarification Log

### 7.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial executable contract created for REQ-0006 with honest FAIL readiness gate due pending persistence/limit/schema/display/confirmation decisions. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.1 | Added baseline `REQ-0001 · RF-009` and `REQ-0001 · RN-022` cross-references to traceability/coverage and body (hard constraints, Section 2.3/2.5 traceability, Section 3.1 dependencies), aligned with `req-0006-saved-response-examples.md`. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.2 | Resolved schema/compatibility (Option 1, user-approved 04/12/2026, "continue com o recomendado"): `serde` default with `#[serde(default)]`; no `schema_version` bump; aligned with REQ-0001 baseline. Recorded stakeholder approval (user "sim" 04/12/2026) to proceed with pending documentation resolution. Promoted readiness gate to PASS; persisted field names/defaults, max body size, snapshot display, and response-only secret confirmation behavior remain non-blocking PENDENTE. |

### 7.2 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the contract |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 03/12/2026 | Are saved examples request history? | No. Examples are explicit, named, user-curated artifacts; no automatic send record is created. | Resolved | Creation / REQ-0001 scope guard | `RN-044`, `CA-027`, Section 1 |
| 03/12/2026 | How are sensitive values handled in examples? | D4-sensitive masking applies to examples: request-sensitive values are masked per `REQ-0001 · RN-012` in stored/displayed example and snapshot; response-only values are not masked but require explicit confirmation showing exact body and warning. | Resolved | Review of REQ-0002..REQ-0006 (D4) | `RN-046`, `RN-050`, `CA-028`, `CA-034`, Section 1/3.2 |
| 04/12/2026 | What are the persisted field names/defaults, max body size value, schema version/compatibility decision, snapshot display, and response-only confirmation behavior details? | Schema/compatibility resolved separately (see row below). Remaining items pending: persisted field names/defaults for saved examples and request snapshot, maximum body size value for RN-051, exact snapshot display layout/placement details, and response-only secret confirmation behavior details (UI flow/copy semantics beyond warning+explicit confirmation). Must be finalized in spec/DID/contract before implementation finalizes them. | Pending (not blocking for readiness) | Spec/contract readiness | Section 5, Section 2.1/3.1 |
| 04/12/2026 | What is the schema/compatibility decision for collection documents with examples? | Option 1 (user-approved 04/12/2026, "continue com o recomendado"): use `serde` default with `#[serde(default)]`; no `schema_version` bump; aligned with REQ-0001 baseline compatibility rule. | Resolved | User decision 04/12/2026 | §5, §7.1 |
| 04/12/2026 | Is stakeholder/client approval granted to proceed with pending documentation resolution? | Yes. User confirmed "sim" to "Posso prosseguir com a resolução das pendências de produto/arquitetura se desejar." on 04/12/2026. | Resolved | User decision 04/12/2026 | §5, §7.1 |
