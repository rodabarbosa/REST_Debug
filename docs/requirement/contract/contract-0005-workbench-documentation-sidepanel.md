---
type: contract
title: "CONTRACT-0005 — Simultaneous workbench and documentation side panel"
description: "Executable contract for the REQ-0005 workbench layout: simultaneous address/request/response regions and a read-only documentation side panel that follows navigator selection, with stable IDs, candidate target files, dependencies and binary PASS/FAIL criteria."
resource: "./contract-0005-workbench-documentation-sidepanel.md"
tags: [contract, executable, gate, workbench, layout, documentation]

sources:
  - type: document
    label: "Business requirement"
    url: "../req-0005-workbench-documentation-sidepanel.md"
  - type: document
    label: "Technical specification"
    url: "../spec/req-0005-workbench-documentation-sidepanel.spec"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-04T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-04T00:00:00Z"
  method: "inspection of REQ-0005 triad (req/spec), REQ-0001 baseline, and contract format alignment with CONTRACT-0001; stakeholder approval recorded on 04/12/2026 (user confirmed proceeding with pending documentation resolutions)"

status: draft
stale_after: "2027-03-04"

domain:
  artifact_id: "contract-0005"
  title_pt: "Contrato executável — Bancada simultânea e painel lateral de documentação"
  version: 1.0.1
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "04/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0005-workbench-documentation-sidepanel.md"
  source_spec: "req-0005-workbench-documentation-sidepanel.spec"
  readiness_gate: "PASS"
---

# CONTRACT-0005 — Simultaneous workbench and documentation side panel

## 1. Objective and Scope

Compact, verifiable brief for the execution and the validation of `REQ-0005`. It does not replace `../req-0005-workbench-documentation-sidepanel.md` (business) nor `../spec/req-0005-workbench-documentation-sidepanel.spec` (full engineering guide); where this contract is silent, the specification governs.

* **In scope:** the simultaneous workbench layout showing address, request definition and captured response at the same time (`RF-018`), and a read-only documentation side panel that follows the selected navigator item (`RF-019`), together with `RN-039`..`RN-043`, `RN-052` and `CA-024`..`CA-025`.
* **Out of scope:** request editor/response model changes (`REQ-0001 · RF-003`, `RF-006`, `RN-015`, `RN-016` remain authoritative), documentation authoring/rich text/collaborative editing/external hosting, turning the activity trail (`REQ-0001 · RF-007`) into a documentation surface, and mobile/web layouts.
* **Hard constraints carried from the requirement/spec:** the documentation panel is read-only (D2) and displays the existing `description` field of the selected workspace, collection, or request (DID-REQ-0001 §§88, 107, 113); no new documentation field and no authoring control. The user edits the description elsewhere; the panel only displays it. The layout is arrangement-agnostic but must keep the core exchange (address, request, response) visible as top-level regions with no mutually exclusive tabs; below 1024px the documentation panel opens as a dismissible overlay that does not clip the workbench and restores the previous layout on close. Panel open/closed state and width are persisted in `workspace.toml` as a UI preference (`documentation_panel: { open: bool, width: u32 }`, serde defaults) and restored on workspace reopen. All visible text comes from i18n catalogs and all visual values/states from semantic tokens with non-colour cues (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

## 2. Stable Identifiers and Candidate Target Files

### 2.1 Frontend — `src/` (proposed)

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src/App.svelte` | modify | compose simultaneous regions and documentation panel container; no tab exclusivity for core exchange | `req-0005 · RF-018 · RN-039 · RN-052 · CA-024` | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` passes |
| `src/lib/components/RequestEditor.svelte` | modify | keep request definition visible during response updates | `req-0005 · RF-018 · RN-039 · CA-024` | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` passes |
| `src/lib/components/ResponseViewer.svelte` | modify | keep captured response visible; update on new send only; editing request does not clear captured response | `req-0005 · RF-018 · RN-039 · CA-024` | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` passes |
| `src/lib/components/DocumentationPanel.svelte` | create | read-only display of existing `description` for selected workspace/collection/request; empty state; dismissible overlay behavior below 1024px; restore previous layout on close | `req-0005 · RF-019 · RN-040 · RN-041 · RN-043 · CA-025` | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` passes |
| `src/lib/stores/app.svelte.ts` | modify | expose selected item context and panel open/width/overlay state; update panel on selection change; load/save panel state from workspace UI preference | `req-0005 · RN-040 · RN-041 · CA-025` | `npm run check` passes; e2e selection/overlay/persistence scenarios pass |
| `src/lib/api/adapter.ts` | modify | expose read-only access to selected-item description from loaded workspace data; persist/restore `documentation_panel` workspace UI preference | `req-0005 · RF-019 · RN-040 · RN-041` | `npm run check` passes; no component imports Tauri directly |
| `src/lib/api/tauri-adapter.ts` | modify | desktop adapter implementation for workspace UI preference persistence and description lookup | `req-0005 · RF-019 · RN-040 · CA-025` | `npm run check` passes |
| `src/lib/api/mock-adapter.ts` | modify | mock adapter implementation for browser verification of description lookup and panel-state persistence | `req-0005 · RF-019 · RN-040 · CA-025` | `npm run e2e` passes against Vite dev server |
| `crates/rest-debug-core/src/workspace.rs` | modify | add `documentation_panel` UI preference to `WorkspaceDoc` (`open: bool`, `width: u32`, serde defaults) per DID-REQ-0001 | `req-0005 · RF-018 · RN-040 · CA-025` | `cargo test --workspace` passes; workspace round-trip preserves panel state |
| `src-tauri/src/commands.rs` | modify | expose workspace UI preference read/write only if needed by adapter (no documentation authoring command) | `req-0005 · RF-019 · RN-040` | `cargo test --workspace` passes; command registered in shell |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | modify | panel labels, empty state, overlay dismiss/restore text (same key set across catalogs) | `req-0005 · RF-019 · RN-042 · CA-025` — strict JSON, registered in Section 2.3 | `npm run check:i18n` passes |
| `src/lib/theme/tokens.css` / component styles | modify | semantic tokens only for panel/layout states; no hard-coded colour/size literals outside token system | `req-0005 · RN-042 · CA-025` | `npm run check:tokens` passes |

### 2.2 Verification harness (proposed)

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `tests/e2e/workbench-simultaneous.spec.ts` | create | address, request and response visible together; edit does not clear response; new send updates response only | `req-0005 · RF-018 · RN-039 · RN-052 · CA-024 · RSK-13` | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` passes |
| `tests/e2e/workbench-doc-panel.spec.ts` | create | panel follows selection; >=1024px no overlap/clipping; <1024px dismissible overlay restores layout; empty state when no documentation | `req-0005 · RF-019 · RN-040 · RN-041 · RN-042 · RN-043 · CA-025 · RSK-14 · RSK-21` | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` passes |

### 2.3 Traceability in strict-JSON files

| File group | Why the tag is impossible | Registered traceability | Acceptance observation |
| :--- | :--- | :--- | :--- |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` (Section 2.1) | JSON without comments | `req-0005 · RF-019 · RN-042 · CA-025` | `npm run check:i18n` passes |

**Rule.** For strict-JSON files, the `req-0005` reference is registered in this contract row and no sidecar file is created. All other changed files carry inline traceability tags in the native comment syntax of the language.

## 3. Inputs, Outputs and Dependencies

### 3.1 Dependencies

| Dependency / interface | Type | Reference | Observation |
| :--- | :--- | :--- | :--- |
| Business rules `RN-039`..`RN-043`, `RN-052` | `req` | `../req-0005-workbench-documentation-sidepanel.md` | every rule is implemented or explicitly waived before acceptance is declared met |
| Technical design | `spec` | `../spec/req-0005-workbench-documentation-sidepanel.spec` | implementation follows simultaneous-layout composition, selection-driven read model, responsive containment and single-owner regions |
| REQ-0001 baseline workbench/execution | `req` | `../req-0001-rest-client-mvp.md` | `RF-003`, `RF-006`, `RF-007`, `RN-015`, `RN-016`, `RF-009`, `RN-022` remain authoritative; REQ-0005 does not redefine request composition or response capture |
| Visual standard grid/breakpoints/tokens/states | `design-system` | `../design-system/padrao-visual.md` | panel resize/collapse/overlay behavior and non-colour cues follow the standard |
| Adapter boundary | `service` | `src/lib/api/adapter.ts`, `tauri-adapter.ts`, `mock-adapter.ts` | no component imports Tauri directly; browser verification runs with mock adapter |
| Documentation content source | `data` | Existing `description` field on workspace, collection, and request (`DID-REQ-0001` §§88, 107, 113) | Panel displays the selected item's existing `description` as read-only text; no new field and no authoring/edit command in REQ-0005 |
| Workspace UI preference persistence | `data` | `workspace.toml` `documentation_panel` field (`DID-REQ-0001` §3) | Panel open/closed state and width are persisted as workspace UI preference and restored on reopen; serde defaults apply when absent |

### 3.2 Inputs and outputs of the contract

* **Inputs:** selected navigator item (workspace, collection, or request context), existing request definition and captured response state, the selected item's existing `description` field (read-only), and persisted workspace UI preference `documentation_panel` (`open`, `width`) when present.
* **Outputs:** a workbench layout where address/request/response are simultaneously visible; a read-only documentation panel showing the selected item's `description` or an empty state; overlay open/dismiss/restore behavior below 1024px; panel open/closed state and width persisted in `workspace.toml` and restored on reopen.
* **Never an output:** an edited/saved documentation body authored through this panel, a new documentation field/schema, or a captured response treated as documentation content.

### 3.3 Governing architecture decisions

| ADR | Governed section of this contract | Identifiers served |
| :--- | :--- | :--- |
| [ADR-0001 — Vertical slice organisation](../../decisions/0001-vertical-slice-organisation.md) | §2.1 — frontend components/stores/commands remain within slice boundaries | `req-0005 · RF-018 · RF-019` |
| [ADR-0006 — Frontend adapter boundary](../../decisions/0006-frontend-adapter-boundary.md) | §2.1, §2.2 — adapter/mock adapter support browser verification | `req-0005 · RF-019 · CA-025` |

No identifier, rule, criterion, command or failure condition is changed by this cross-reference.

## 4. Binary Verification Criteria (`PASS` / `FAIL`)

### 4.1 Per-criterion table

| ID | Binary criterion | Command / verification | Expected observation | Fails when |
| :--- | :--- | :--- | :--- | :--- |
| `CA-024` | Address, request and response are visible together | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` | The browser test reports that after a captured response the address, request definition and response status/headers/body are visible at the same time without tab switching; editing the request does not clear the captured response; a new send updates the response region while address and request remain visible | Any of the three regions is hidden behind a mutually exclusive tab, editing clears the captured response, or a new send hides address/request |
| `CA-025` | Documentation side panel follows selection and does not clip the workbench | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` | The browser test reports that at >=1024px width the address bar, request editor, response viewer and documentation panel are visible with no overlap/clipping; selecting another item updates the panel without extra action; below 1024px the panel opens as a dismissible overlay that does not clip the workbench and closing restores the previous layout; when no documentation exists the panel shows the empty state | Panel does not follow selection, overlap/clipping occurs at supported size, below 1024px panel clips or does not restore layout on close, or missing-documentation state is absent/incorrect |

### 4.2 Whole-suite / supporting commands

```bash
npm run check
npm run build
npm run check:i18n
npm run check:tokens
npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts tests/e2e/workbench-doc-panel.spec.ts
```

## 5. Readiness Gate

Subject to `prontidao.md` (`R-01`..`R-07`). Implementation planning and code execution are only permitted after `domain.readiness_gate: "PASS"`.

### Veredito — Spec Readiness Gate (`REQ-0005`)

* **Result:** PASS
* **Artifacts evaluated:** `req-0005-workbench-documentation-sidepanel.md` (v1.2.0), `req-0005-workbench-documentation-sidepanel.spec` (v1.0.0), `contract-0005-workbench-documentation-sidepanel.md` (v1.0.1)
* **Checks:** R-01 PASS | R-02 PASS | R-03 PASS | R-04 PASS | R-05 PASS | R-06 PASS | R-07 PASS
* **Evidence per rule:**

| Rule | Verdict | Evidence |
| :--- | :--- | :--- |
| `R-01` | PASS | No unfilled template marker, open task marker or deferred-decision marker remains as an unresolved placeholder in the evaluated artifacts; formerly pending decisions are explicitly resolved in this contract and DID-REQ-0001 with owner/date/evidence. |
| `R-02` | PASS | Blocking decisions resolved on 04/12/2026 with user confirmation ("sim" to proceed with pending documentation resolutions): (1) documentation source reuses the existing `description` field on workspace, collection, and request (DID-REQ-0001 §§88, 107, 113), no new field, panel read-only; (2) panel open/closed state and width persisted in `workspace.toml` as `documentation_panel: { open: bool, width: u32 }` with serde defaults. Stakeholder approval for these resolutions recorded in clarification log. |
| `R-03` | PASS | `CA-024` and `CA-025` are defined in the requirement and mirrored in Section 4.1 with command, expected observation and objective failure condition. |
| `R-04` | PASS | `RF-018`, `RF-019`, `RN-039`..`RN-043`, `RN-052`, `CA-024`, `CA-025`, `RSK-13`, `RSK-14`, `RSK-21` are used consistently across req/spec/contract. |
| `R-05` | PASS | Frontmatter is present with `domain.author`, `domain.skill_version`, `status`, `stale_after`; no `## Metadados` body section. |
| `R-06` | PASS | Clarification log covers scope, actors/permissions, business rules, data, integrations, exceptions/edges, NFR/visual, and acceptance; previously pending data item is resolved with date, answer, status and impact. |
| `R-07` | PASS | Requirement remains business-readable; spec provides structural/flow/modeling and target files; contract provides candidate paths, dependencies and binary criteria. |

* **Action required (if FAIL):** None. Documentation source mapping and panel-state persistence are resolved and recorded; stakeholder approval for the pending-resolution pass is recorded.

## 6. Risks (local slice)

| ID | Risk | Probability | Impact | Mitigation | Covered by |
| :--- | :--- | :--- | :--- | :--- | :--- |
| RSK-13 | A developer misreads a response because one of the three regions is hidden behind a tab | Medium | High | `RN-039` forbids mutually exclusive tabs for the core exchange; `CA-024` observes all three at once | `RF-018`, `RN-039`, `CA-024` |
| RSK-14 | The side panel overlaps or clips the response on a narrow window | Medium | Medium | Visual-standard grid/breakpoint rules binding; panel becomes dismissible overlay below 1024px and restores layout | `RN-040`, `CA-025` |
| RSK-21 | The workbench becomes overloaded at the minimum supported window, reducing readability of the core exchange | Medium | Medium | Regions are collapsible/resizable with clear ownership; activity console remains collapsible; documentation panel becomes overlay below 1024px | `RN-040`, `RN-052`, `CA-025` |

## 7. Change History and Clarification Log

### 7.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial executable contract created for REQ-0005 with honest FAIL readiness gate due pending source/storage and panel-state decisions. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.1 | Resolved pending documentation decisions and stakeholder approval: documentation panel reuses existing `description` field on workspace/collection/request (no new field); panel open/width persisted in `workspace.toml` as `documentation_panel` UI preference with serde defaults; readiness gate promoted to PASS. |

### 7.2 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the contract |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 03/12/2026 | Should the documentation panel allow editing? | No. The panel displays endpoint documentation as read-only text; content comes from outside (e.g. imported OpenAPI or collection file). | Resolved | Review of REQ-0002..REQ-0006 (D2) | `RF-019`, Section 1, Section 3.2 |
| 03/12/2026 | Is the workbench layout tabbed/fixed? | No. Layout is arrangement-agnostic; only the simultaneity/no-tab-core-exchange constraint is normative. | Resolved | Review of REQ-0002..REQ-0006 | `RN-039`, `RN-052`, Section 1 |
| 04/12/2026 | Where does documentation content come from and is panel size persisted? | Reuse existing `description` field on workspace, collection, and request (DID-REQ-0001 §§88, 107, 113); no new field; panel is read-only display. Panel open/closed state and width are persisted in `workspace.toml` as `documentation_panel: { open: bool, width: u32 }` with serde defaults, restored on reopen. | Resolved | User decision 04/12/2026 ("Reusar campo description"; "Persistido no workspace") | Sections 1, 2.1, 3.1, 3.2, 5 |
| 04/12/2026 | Can the pending product/architecture documentation resolutions be applied? | Yes. User confirmed "sim" to proceeding with pending documentation resolutions. | Resolved | User approval 04/12/2026 | Section 5 (readiness gate PASS), frontmatter `verified.method`, clarification closure |
