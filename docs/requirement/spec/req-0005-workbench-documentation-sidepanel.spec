---
type: spec
title: "SPEC REQ-0005 — Simultaneous workbench and documentation side panel"
description: "Technical engineering specification for a simultaneous workbench layout showing address, request and response together, with a read-only documentation side panel that follows navigator selection."
resource: "./req-0005-workbench-documentation-sidepanel.spec"
tags: [spec, engineering, workbench, layout, documentation, ui]

sources:
  - type: document
    label: "Business requirement (origin)"
    url: "../req-0005-workbench-documentation-sidepanel.md"
  - type: document
    label: "REQ-0001 — baseline workbench and execution result"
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
  method: "inspection of req-0005 business requirement, req-0001 workbench/spec baseline, DID description fields, and visual standard; user/client approval pending"

status: draft
stale_after: "2027-03-04"

domain:
  artifact_id: "req-0005.spec"
  title_pt: "Especificação técnica — Bancada simultânea e painel lateral de documentação"
  version: 1.0.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "04/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  req_origem: "../req-0005-workbench-documentation-sidepanel.md"
  contract_ref: "../contract/contract-0005-workbench-documentation-sidepanel.md"
  contract_status: "created — see contract_ref; readiness gate recorded in the contract"
  coverage_clarification: "8/8 (inherited from origin requirement clarification log)"
  tasks_status: "M — implementation backlog defined in Section 7"
  der: "N/A — no relational store; documentation content is file-backed collection/request/endpoint data and panel state is UI state unless persisted by decision"
---

# SPEC REQ-0005 — Simultaneous workbench and documentation side panel

## 1. Business Requirement Summary

* **Origin:** `../req-0005-workbench-documentation-sidepanel.md` (version `1.2.0`, `req-0005-workbench-documentation-sidepanel.md:1-52`).
* **What:** refine the workbench so address, request definition and captured response are visible simultaneously, and add a read-only documentation side panel that follows the selected navigator item. It covers `RF-018`, `RF-019`; `RN-039`..`RN-043`, `RN-052`; and `CA-024`, `CA-025` (`req-0005-workbench-documentation-sidepanel.md:100-113`, `:130-148`).
* **Why:** tab switching between request/response and external documentation breaks concentration and hides half of the exchange (`req-0005-workbench-documentation-sidepanel.md:62-64`).
* **Success condition (business):** user sends a request, sees address/request/response in one view, opens documentation panel, reads endpoint documentation without losing the three regions, and closes it without losing captured response (`req-0005-workbench-documentation-sidepanel.md:64`, `:130-148`).
* **Key decisions already recorded:** documentation panel is read-only display of endpoint documentation; authoring/import is outside this requirement (`RF-019`, D2; `req-0005-workbench-documentation-sidepanel.md:78`, `:103`, `:249`).

## 2. Architecture, Patterns and Applicable Decisions

### 2.1 Architectural and governance references

| Reference | Version / Date | Section / Decision | Application in this requirement |
| :--- | :--- | :--- | :--- |
| `docs/architecture-tech-stack.md` | 1.5.0 | Svelte UI over adapter; no direct UI-to-core coupling | Layout and panel behavior live in frontend components/stores; data comes through adapter/commands (`architecture-tech-stack.md:44-60`). |
| `docs/constituicao.md` | 1.0.0 | One-way dependency, single owner, evidence, no hard-coded visual/text violations by governance | UI changes must respect adapter boundary and semantic token/i18n rules; no silent scope expansion (`constituicao.md:48-74`). |
| `REQ-0001` spec | 1.5.0 | Workbench baseline, response capture, adapter boundary, UI verification | REQ-0005 refines workbench layout without changing request execution semantics (`req-0001-rest-client-mvp.spec:320-356`, `:501-508`). |
| `REQ-0001` business req | 1.0.0 | Section 7.2 wireframe, RF-003/RF-006/RF-007/RN-015/RN-016 | Core exchange remains owned by REQ-0001 behavior; REQ-0005 changes visibility/layout only and does not redefine request composition (`RF-003`) (`req-0005-workbench-documentation-sidepanel.md:77`, `:239`). |
| `docs/requirement/did/did-req-0001.md` | 1.2.0 | Collection/request description fields; workspace endpoints have no description | Documentation source/storage needs explicit decision; no endpoint description field exists today (`did-req-0001.md:88`, `:107`, `:113`; `req-0005-workbench-documentation-sidepanel.md:125-127`). |
| `docs/design-system/padrao-visual.md` | current | Grid, breakpoints, density, component states, tokens | Panel resize/collapse/overlay behavior and non-colour cues are binding, consistent with `REQ-0001 · RF-009` and `REQ-0001 · RN-022` (`req-0005-workbench-documentation-sidepanel.md:108`, `:151`, `:194-196`). |

### 2.2 Applied design patterns

* **Layout composition, not domain rewrite.** REQ-0005 composes existing request/response capabilities into a simultaneous layout; it must not alter send/capture semantics (`RN-039`, `RF-018`).
* **Selection-driven read model.** Documentation panel content is derived from navigator selection (request or endpoint context) and rendered read-only (`RF-019`, `RN-041`).
* **Responsive containment.** Below 1024px, documentation panel becomes a dismissible overlay that preserves workbench usability and restores prior layout (`RN-040`, `CA-025`).
* **Single-owner regions.** Each workbench region has exactly one owning requirement for its behavior/content contract; REQ-0005 owns simultaneity and doc-panel placement only (`RN-052`).

### 2.3 Explicitly rejected alternatives

| Alternative | Why rejected | Evidence |
| :--- | :--- | :--- |
| Put address/request/response in mutually exclusive tabs | Directly violates core exchange simultaneity | `RN-039`, `CA-024` |
| Make documentation panel editable in this requirement | Explicitly out of scope; D2 decided read-only display | `req-0005-workbench-documentation-sidepanel.md:78`, `:249` |
| Use activity trail as documentation surface | Forbidden by scope | `req-0005-workbench-documentation-sidepanel.md:79` |
| Let panel clip/overlap workbench below 1024px | Violates responsive containment rule | `RN-040`, `CA-025` |

## 3. Structural Modelling: Modules, Documents and Data Flow

### 3.1 Affected components and layers

| Component / Layer | Exact path / identifier | Current responsibility | Change required by this requirement | Dependencies / contracts | IDs served |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Workbench layout | `src/App.svelte`, `src/lib/components/*Workbench*` (exact split implementation-defined) | Current UI shell over adapter (`req-0001-rest-client-mvp.spec:492`, `:501-508`) | Render address, request editor, response viewer and doc panel as simultaneously visible regions; maintain region ownership map | Svelte stores, tokens, i18n | `RF-018`, `RN-039`, `RN-052`, `CA-024` |
| Request editor / response viewer | `src/lib/components/RequestEditor.svelte`, `ResponseViewer.svelte` | Request definition and response display (`req-0001-rest-client-mvp.spec:503-504`) | Keep visible while sending/updating; no tab exclusivity for core exchange | Existing request/response contracts | `RF-018`, `RN-039`, `CA-024` |
| Documentation panel | `src/lib/components/DocumentationPanel.svelte` (proposed) | None currently | Read-only endpoint documentation view; empty state when absent; follows navigator selection | Adapter data model for selected item; i18n/tokens | `RF-019`, `RN-041`, `RN-043`, `CA-025` |
| Navigator selection state | `src/lib/stores/app.svelte.ts` or equivalent | Frontend state (`req-0001-rest-client-mvp.spec:508`) | Expose selected request/endpoint context and panel open/size state; update panel on selection change | selection contract | `RN-041`, `RN-040` |
| Adapter/commands | `src/lib/api/*`, `src-tauri/src/commands.rs` | Adapter boundary (`req-0001-rest-client-mvp.spec:488`, `:493-496`) | Provide read model for selected endpoint documentation; no edit command in this requirement | future doc source decision | `RF-019` |
| Persistence / data model | `docs/requirement/did/did-req-0001.md` + collection/request/endpoint model | Description exists for workspace/collection/request, not endpoint (`did-req-0001.md:88`, `:107`, `:113`) | Decide and document documentation field/source; do not assume endpoint description exists | writer/architecture decision | `RF-019`, Section 5.4 |

### 3.2 Workbench region model

```mermaid
flowchart LR
    NAV[Navigator\nREQ-0003 owner] --> SEL[Selected request/endpoint]
    SEL --> ADDR[Address bar\nREQ-0001/REQ-0003]
    SEL --> REQ[Request editor\nREQ-0001/REQ-0003]
    SEL --> RESP[Response viewer\nREQ-0001/REQ-0006]
    SEL --> DOC[Documentation panel\nREQ-0005]
    ACT[Activity console\nREQ-0001 RF-007] --- WORK[Workbench]
    PERS[Persistence indicator\nREQ-0002] --- WORK
    VARS[Collection variables area\nREQ-0004] --- WORK
```

**Ownership rule:** REQ-0005 defines simultaneity and doc-panel placement only; other regions keep their owning requirements (`RN-052`, `req-0005-workbench-documentation-sidepanel.md:112`, `:172-182`).

### 3.3 Layout and responsive behavior

| Condition | Required behavior | IDs |
| :--- | :--- | :--- |
| Desktop >= 1024px | Address, request, response and documentation panel visible at same time with no overlap/clipping | `CA-025`, `RN-040` |
| Desktop < 1024px | Documentation panel opens as dismissible overlay; no workbench clipping; closing restores previous layout | `RN-040`, `CA-025` |
| Send request | Response updates; address and request remain visible; captured response not cleared by editing request | `RF-018`, `CA-024` |
| Selection changes | Documentation panel updates to selected item without extra action | `RN-041`, `CA-025` |
| Panel toggle/resize | No request resend; captured response remains visible | `RN-040`, Section 8 reliability/responsiveness |

### 3.4 Documentation content flow

```mermaid
flowchart TD
    A[Navigator selection changes] --> B[Adapter fetches selected item context]
    B --> C{Documentation available?}
    C -- Yes --> D[Render read-only documentation text]
    C -- No --> E[Render empty state: no documentation]
    D --> F[Address/request/response remain visible]
    E --> F
```

## 4. Target Files and Code Conventions

### 4.1 Exact target file matrix (proposed)

| Action | Exact relative path | Responsibility / content | Pattern / evidence | IDs served |
| :--- | :--- | :--- | :--- | :--- |
| Modify | `src/App.svelte` | Compose simultaneous regions and panel container | Existing frontend shell (`req-0001-rest-client-mvp.spec:492`) | `RF-018`, `RN-039`, `RN-052` |
| Modify | `src/lib/components/RequestEditor.svelte` | Keep request definition visible during response updates | (`req-0001-rest-client-mvp.spec:503`) | `RF-018`, `CA-024` |
| Modify | `src/lib/components/ResponseViewer.svelte` | Keep captured response visible; update on new send only | (`req-0001-rest-client-mvp.spec:504`) | `RF-018`, `CA-024` |
| Create | `src/lib/components/DocumentationPanel.svelte` | Read-only documentation display, empty state, dismissible overlay behavior | Visual standard panel patterns (`req-0005-workbench-documentation-sidepanel.md:151-171`) | `RF-019`, `RN-040`, `RN-041`, `RN-043` |
| Modify | `src/lib/stores/app.svelte.ts` | Selection state, panel open/collapsed/size/overlay state | (`req-0001-rest-client-mvp.spec:508`) | `RN-040`, `RN-041` |
| Modify | `src/lib/api/adapter.ts` | Read-only documentation query by selected item | Adapter boundary (`req-0001-rest-client-mvp.spec:493`) | `RF-019` |
| Modify | `src/lib/api/tauri-adapter.ts`, `mock-adapter.ts` | Implement read model for desktop and browser tests | (`req-0001-rest-client-mvp.spec:494-495`) | `RF-019`, `CA-025` |
| Modify | `src-tauri/src/commands.rs` | Expose read-only documentation lookup if needed | (`req-0001-rest-client-mvp.spec:488`) | `RF-019` |
| Modify | `src/lib/i18n/*.json` | Panel labels, empty state, overlay dismiss text | `AGENTS.md:12`; `RN-042` | `RF-019`, `RN-042` |
| Modify | `src/lib/theme/tokens.css` / component styles | Use semantic tokens only; no hard-coded color/size literals outside token system | `AGENTS.md:24`; `RN-042` | `RN-042`, `CA-025` |
| Add tests | `tests/e2e/workbench-simultaneous.spec.ts` | Assert simultaneous visibility and overlay behavior | Playwright mock adapter pattern (`req-0001-rest-client-mvp.spec:511-512`) | `CA-024`, `CA-025` |

### 4.2 Naming and conventions

| Element | Convention | Required form / note | Evidence |
| :--- | :--- | :--- | :--- |
| Components | PascalCase Svelte components | `DocumentationPanel.svelte`, `RequestEditor.svelte` | `req-0001-rest-client-mvp.spec:556` |
| UI text | i18n keys in all catalogs | No inline user-facing text | `RN-042`, `AGENTS.md:12` |
| Visual styling | Semantic tokens and non-colour cues | No hard-coded colours; focus/selected states visible in all modes | `RN-042`, `req-0005-workbench-documentation-sidepanel.md:194` |
| Region ownership | Explicit mapping in docs/tests | Do not move behavior ownership silently | `RN-052` |

## 5. Technical Contracts, Information Flow and Examples

### 5.1 UI/adapter contract (proposed)

The executable contract is pending (`contract-0005-workbench-documentation-sidepanel.md`, not created). Minimum contract behavior:

| Operation | Input (proposed) | Output (proposed) | Notes | IDs |
| :--- | :--- | :--- | :--- | :--- |
| Get selected documentation | selected item kind/id (`request` or `endpoint`) | `{ content: string | null, sourceKind, sourceId }` | Read-only; no edit operation | `RF-019`, `RN-041`, `RN-043` |
| Get/set panel layout state | panel open/width/collapsed/overlay dismissed | current layout state | Persistence decision pending | `RN-040`, Section 5.4 |
| Send request | existing request spec | execution result | Must not hide address/request regions | `RF-018`, `CA-024` |

### 5.2 Documentation source rule

* The panel displays endpoint documentation as read-only text (`RF-019`).
* `REQ-0001`/DID currently has `description` for workspace/collection/request but no endpoint description field (`did-req-0001.md:88`, `:107`, `:113`; `req-0005-workbench-documentation-sidepanel.md:125`).
* Therefore the source mapping is **pending specification decision**: reuse existing description field where applicable, add a dedicated endpoint documentation field, or define a derived read model. This spec does not assume storage shape.

### 5.3 Examples

**Desktop >= 1024px (normative layout intent):**

```text
+-----------+---------------------------+---------------------------+------------------+
| Navigator | Address + Request Editor  | Response Viewer           | Documentation    |
|           | (always visible)          | (always visible)          | (read-only)      |
+-----------+---------------------------+---------------------------+------------------+
```

**Narrow < 1024px:**

```text
+-----------+-----------------------------------------------+
| Navigator | Address + Request + Response                  |
|           | Documentation opens as dismissible overlay     |
+-----------+-----------------------------------------------+
```

## 6. Implementation Sequence, Practices and Tests

### 6.1 Implementation order

| Order | Action | Prerequisite | Verifiable result | IDs |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Decide documentation source mapping and panel-state persistence | REQ-0005 approval | Spec/DID/contract updated; no storage ambiguity | `RF-019`, Section 10.2 |
| 2 | Implement simultaneous workbench layout and region ownership | — | Address/request/response visible together; no tab exclusivity | `RF-018`, `RN-039`, `RN-052`, `CA-024` |
| 3 | Implement read-only documentation panel with selection follow | 1,2 | Panel updates on selection; empty state shown; no edit controls | `RF-019`, `RN-041`, `RN-043`, `CA-025` |
| 4 | Implement responsive overlay/collapse/restore behavior | 2,3 | <1024px overlay dismiss/restore works without clipping | `RN-040`, `CA-025` |
| 5 | Add tests and i18n/token checks | 2-4 | CA-024/CA-025 pass; no hard-coded text/colour regressions | all CA |

### 6.2 Practices, restrictions and points of attention

| Type | Instruction | Risk avoided | Evidence / ID |
| :--- | :--- | :--- | :--- |
| Follow | Keep address/request/response visible as top-level regions. | Hidden core exchange | `RN-039`, `CA-024`, `RSK-13` |
| Follow | Make documentation panel read-only and selection-driven. | Scope creep into authoring | `RF-019`, `RN-041`, `RN-043` |
| Follow | Use dismissible overlay below 1024px and restore prior layout. | Clipped/overlapped workbench | `RN-040`, `CA-025`, `RSK-14` |
| Follow | Keep regions collapsible/resizable with clear ownership; keep activity console collapsible at minimum supported window. | Overloaded workbench reducing core exchange readability | `RN-040`, `RN-052`, `CA-025`, `RSK-21` |
| Follow | Use semantic tokens and i18n catalogs for all visible states/text. | Inaccessible/inconsistent UI | `RN-042` |
| Avoid | Treating captured response as documentation. | Stale/confusing content | `RN-043` |
| Avoid | Re-sending request on panel toggle/resize. | Unexpected side effects | Section 8 responsiveness |
| Attention | Documentation source/storage is unresolved; do not invent endpoint description persistence. | Incorrect data model | Section 5.4, 10.2 |

### 6.3 Test plan and verification

| ID | Type | Proposed test file / location | Scenario | Command (when implemented) |
| :--- | :--- | :--- | :--- | :--- |
| `CA-024` | Browser/e2e | `tests/e2e/workbench-simultaneous.spec.ts` | Address, request, response visible at same time; editing request does not clear captured response; new send updates response only | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` |
| `CA-025` | Browser/e2e | `tests/e2e/workbench-doc-panel.spec.ts` | Panel follows selection; >=1024px no overlap/clipping; <1024px dismissible overlay restores layout | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` |

**Document validation (this delivery):** `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs`.

## 7. Implementation Tasks

| # | Task | Type | Effort | Dependencies | Definition of done | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Decide documentation source mapping and panel state persistence | spec | S | REQ-0005 approval | Decision recorded in spec/DID/contract | Backlog |
| 2 | Implement simultaneous workbench layout with region ownership | code | M | — | CA-024 layout visibility passes | Backlog |
| 3 | Implement read-only documentation panel and selection follow | code | M | 1,2 | CA-025 selection/empty state passes | Backlog |
| 4 | Implement responsive overlay behavior below 1024px | code | S | 3 | CA-025 narrow-window behavior passes | Backlog |
| 5 | Add e2e tests, i18n keys, token checks | test | S | 2-4 | CA-024/CA-025 evidence captured | Backlog |

## 8. Mapping to GitHub Issues

No GitHub issue mapping is recorded in REQ-0005. `⏳ PENDENTE [planning] — dono: planner` — map tasks to issues when implementation is scheduled.

## 9. Technical Traceability

| Artifact / element | Reference |
| :--- | :--- |
| Business requirement | `../req-0005-workbench-documentation-sidepanel.md` |
| Technical specification | `./req-0005-workbench-documentation-sidepanel.spec` |
| Executable contract | `../contract/contract-0005-workbench-documentation-sidepanel.md` — **pending/future** (not created) |
| REQ-0001 baseline spec | `./req-0001-rest-client-mvp.spec` |
| Data dictionary baseline | `../did/did-req-0001.md` |
| Visual standard | `../design-system/padrao-visual.md` |
| Architecture and technology stack | `../../architecture-tech-stack.md` |
| Project constitution | `../../constituicao.md` |

### 9.1 RF/RN/CA coverage matrix

| Origin ID | Covered in sections | Verification / evidence |
| :--- | :--- | :--- |
| `RF-003` | 1, 2.1, 3.1, 6.2 | Baseline (REQ-0001): request composition/editor; REQ-0005 preserves request definition behavior and only changes simultaneous visibility/layout (`RF-018`, `RN-039`), no new request editor model. |
| `RF-009` | 2.1, 4.1, 4.2, 6.2 | Baseline (REQ-0001): appearance/i18n catalogs and semantic tokens; REQ-0005 layout, panel and states use i18n catalogs and semantic tokens with non-colour cues (`RN-042`). |
| `RF-018` | 1, 3.1, 3.3, 4.1, 5.1, 6.1, 6.3, 7 | CA-024 e2e layout/send behavior |
| `RF-019` | 1, 2.2, 3.1, 3.4, 4.1, 5.1, 5.2, 6.1, 6.3, 7 | CA-025 selection/read-only/empty state |
| `RN-022` | 2.1, 4.1, 4.2, 6.2 | Baseline (REQ-0001): every color from shared semantic definition, no hard-coded screen colors; REQ-0005 applies token-only styling in workbench and documentation panel (`RN-042`). |
| `RN-039` | 2.2, 3.1, 3.3, 6.2 | CA-024 no tab exclusivity |
| `RN-040` | 2.2, 3.3, 4.1, 6.2 | CA-025 overlay/restore/resize behavior |
| `RN-041` | 2.2, 3.4, 4.1, 6.2 | CA-025 selection follow |
| `RN-042` | 2.1, 4.1, 4.2, 6.2 | Token/i18n checks, visual review evidence |
| `RN-043` | 2.2, 3.4, 6.2 | CA-025 panel shows documentation only |
| `RN-052` | 2.2, 3.1, 3.2, 4.1 | Layout map and ownership assertions |
| `CA-024` | 3.3, 6.3 | Proposed workbench-simultaneous e2e |
| `CA-025` | 3.3, 6.3 | Proposed doc-panel/overlay e2e |
| `RSK-21` | 2.1, 3.3, 6.2, 9.1 | Origin risk: workbench overloaded at minimum supported window; mitigated by collapsible/resizable regions, clear ownership, and documentation panel overlay below 1024px (`RN-040`, `RN-052`, `CA-025`). |

## 10. Change History and Clarification Log

### 10.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial technical specification for REQ-0005, covering RF-018/RF-019, RN-039..RN-043/RN-052 and CA-024/CA-025; recorded contract as future/pending and kept documentation source/panel persistence as PENDENTE. |

### 10.2 Clarification Log (technical and cross-artifact)

| Date | Question | Answer | Status | Origin | Technical / business impact |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 04/12/2026 | Where is the executable contract? | `../contract/contract-0005-workbench-documentation-sidepanel.md` is the future canonical path; contract not created in this delivery. | Pending | Creation | Contract/readiness gate remains pending before implementation planning. |
| 03/12/2026 | Should documentation panel allow editing? | No. Read-only display of selected endpoint documentation (D2). | Resolved (inherited) | Req clarification | `RF-019`, no edit commands in scope. |
| 03/12/2026 | How is panel defined below 1024px? | Dismissible overlay; no clipping; restore previous layout on close. | Resolved (inherited) | Req clarification | `RN-040`, `CA-025`. |
| 03/12/2026 | Is documentation persistence defined here? | No. Reuse description field or add new field, and panel size persistence, deferred to technical specification decision. | Pending (not blocking for behavior) | Req clarification | Section 3.1/5.2/5.4; data model and adapter contract need decision. |
| 04/12/2026 | Does endpoint documentation map to existing DID fields? | Not directly. DID has description for workspace/collection/request, not endpoint; endpoint doc source remains unresolved. | Pending | Spec drafting | Requires data-model decision before implementation; avoid inventing fields. |
| 04/12/2026 | Are panel sizes/open state persisted? | Not decided. Treat as UI state unless explicitly persisted by later decision. | Pending | Spec drafting | May affect config/storage schema and UX continuity. |
