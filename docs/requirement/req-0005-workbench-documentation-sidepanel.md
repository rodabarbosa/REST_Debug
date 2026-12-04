---
type: req
title: "REQ-0005 — Simultaneous workbench and documentation side panel"
description: "Business requirement for showing the address, the request and the response at the same time, with a side panel that holds documentation for the selected item."
resource: "./req-0005-workbench-documentation-sidepanel.md"
tags: [requirement, business, workbench, layout, documentation]

sources:
  - type: document
    label: "Documentation index — conventions and current set scope"
    url: "../README.md"
  - type: document
    label: "Repository governance rules — language and traceability"
    url: "../../AGENTS.md"
  - type: document
    label: "REQ-0001 — baseline workbench wireframe and execution result"
    url: "req-0001-rest-client-mvp.md"
  - type: document
    label: "Visual standard — grid, states, density and responsive behaviour"
    url: "../design-system/padrao-visual.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-03T12:15:00Z"

verified:
  by: "Pending user verification"
  timestamp: "2026-12-04T01:09:00Z"
  method: "Review corrections applied by the documentation agent; user verification pending (section 12)"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "req-0005"
  title_pt: "Bancada simultânea e painel lateral de documentação"
  version: 1.2.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "03/12/2026"
  updated: "03/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule."
  spec_ref: "spec/req-0005-workbench-documentation-sidepanel.spec"
  spec_status: "planned — out of scope of this documentation delivery"
  coverage_clarification: "8/8"
  cross_artifact_status: "PENDENTE — specification and executable contract to be produced before implementation"
  quality_checklist: "PENDENTE — checklist to be produced with the specification"
  risk_recorte: ["RSK-13", "RSK-14", "RSK-21"]
  apf: "N/A — function point counting was not requested"
---

# REQ-0005 — Simultaneous workbench and documentation side panel

> **Audience note:** this document states **what is delivered** and **why**, in business language, for review and approval. Implementation detail belongs to the technical specification and to the executable contract, produced in a later step.
>
> **Source basis:** the direct user request of 03/12/2026 — item 4, "URL, request and response must be visible at the same time", and item 5, "side panel for documentation" — cross-checked against the workbench wireframe of [REQ-0001](req-0001-rest-client-mvp.md) section 7.2 and the layout contract of the [visual standard](../design-system/padrao-visual.md).

## 1. Intent and Motivation (Why)

* **Problem or opportunity:** switching tabs to compare what was sent with what came back breaks the developer's concentration and hides one half of the exchange. Documentation kept in another window has the same effect.
* **Expected outcome:** the address, the request definition and the captured response stay on screen together, and a side panel gives immediate access to the documentation of the selected request or endpoint without leaving that view.
* **Success indicator:** a user sends a request, reads the address, the sent headers and the returned body in one view, opens the side panel to read the endpoint documentation, and closes it again without losing any of the three regions.

## 2. Scope

### 2.1 In scope

* A workbench layout that shows the address, the request definition and the captured response at the same time, without tab switching between them.
* A side panel for documentation, openable and closable from the workbench, showing the documentation associated with the selected request or endpoint.
* Independent resizing and collapsing of the navigation area, the work area and the side panel, with a defined behaviour on narrow windows.
* A clear selected-item context: the side panel follows the request or endpoint selected in the navigator.

### 2.2 Out of scope

* A new request editor or response model — `REQ-0001 · RF-003`, `RF-006`, `RN-015` and `RN-016` remain the source for what is edited, sent and displayed.
* Markdown authoring, rich text, collaborative editing or external documentation hosting. By the explicit product decision of 03/12/2026 the panel only displays, as read-only text, the documentation of the selected endpoint (`RF-019`); authoring is not provided by this requirement or by `REQ-0001`. The documentation is produced outside the application, for example by importing an OpenAPI document (roadmap issue #6) or by editing the collection file.
* Changing the activity trail of `REQ-0001 · RF-007` or the debugger console into a documentation surface.
* Mobile and web layouts; the visual standard defines this as a desktop client only (`REQ-0001 · RF-009`).

## 3. Actors and Profiles Involved

| Profile / Actor | Role in the process | Business permissions and restrictions |
| :--- | :--- | :--- |
| **API consumer (developer)** | Sends a request and reads all three regions plus the documentation panel | Can resize, collapse and reopen every region without losing the captured response |
| **Team lead** | Reads the documentation that travels with the shared collection | Sees the documentation text; never sees clear-text sensitive values in it |
| **Application itself** | Keeps the three regions and the panel in sync with the selected item | Never hides a region behind a tab and never lets one region overlap another |

## 4. Functional Flow (User View)

1. The user selects a request in the navigator. The address and the request definition appear in the work area.
2. The user sends the request. The response appears in the response region while the address and the request definition remain visible.
3. The user opens the documentation side panel. It shows the documentation of the selected request or endpoint; the address, request and response stay visible.
4. The user widens the panel, then narrows the window; the panel becomes an overlay and no region is clipped.
5. The user closes the panel. The three regions remain in their previous sizes.

## 5. Functional Requirements and Business Rules

### 5.1 Functional Requirements

* **RF-018 — Simultaneous address, request and response:** the workbench shows the address, the request definition and the captured response in separate visible regions at the same time; sending a request updates the response without hiding the address or the request.
* **RF-019 — Documentation side panel:** the documentation side panel displays, as read-only text, the documentation of the endpoint selected in the navigator. The documentation is text stored with the endpoint in the collection. It is produced outside this requirement, for example by importing an OpenAPI document (roadmap issue #6) or by editing the collection file. When the endpoint has no documentation, the panel shows an empty state that says so. The panel offers no editing control.

### 5.2 Business Rules

* **RN-039 — No tab switching for the core exchange:** the address, the request definition and the response are never placed in mutually exclusive tabs; secondary views inside a region are allowed when the three top-level regions stay visible.
* **RN-040 — Resizable and collapsible regions:** the navigation area, work area and side panel follow the grid and breakpoint rules of the visual standard; each split is resizable and collapsible. Below 1024px wide the documentation panel opens as a dismissible overlay. It does not clip the workbench, and closing it restores the previous layout.
* **RN-041 — Selection follows the navigator:** the documentation panel shows the item selected in the navigator; selecting another request or endpoint updates the panel without an extra action.
* **RN-042 — Token and catalog rule:** every colour, length, type size and state comes from the shared semantic tokens and every visible text from the translation catalogs (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).
* **RN-043 — No stale response as documentation:** the side panel shows documentation content only; the captured response stays in the response region and is never silently treated as documentation.
* **RN-052 — Region ownership:** every region of the workbench has exactly one owning requirement. This requirement defines only that the regions are visible at the same time and where the documentation panel sits; it does not define the arrangement of the other regions.

### 5.3 Traceability to the requested capability

| Requested capability | Covered by | Baseline |
| :--- | :--- | :--- |
| URL, request and response visible at the same time | `RF-018`, `RN-039`, `RN-040`, `CA-024` | `REQ-0001` section 7.2; `REQ-0001 · RF-006` |
| Side panel for documentation | `RF-019`, `RN-041`, `RN-042`, `RN-043`, `CA-025` | visual standard sections 7.4 and 7.5 |
| One owning requirement per workbench region | `RN-052` | Section 7 layout map |
| Workbench overloaded at the minimum window | `RSK-21` | Section 9; breakpoints and collapsible activity console of the visual standard |

### 5.4 Data impact (proposed, not assumed)

The description field exists on the workspace, collection and request documents only ([DID-REQ-0001](did/did-req-0001.md): `did-req-0001.md:88`, `:107`, `:113`); the workspace document has no description for its registered addresses (`endpoints[]`). Endpoints do not have a description field. [REQ-0001](req-0001-rest-client-mvp.md) defines no dedicated documentation body and no side-panel layout state. This requirement proposes that documentation be attached to the selected request or endpoint and travel with its collection, and that panel sizes and open state be treated as interface state.

`⏳ PENDENTE [specification] — dono: writer` — decide in the technical specification whether documentation reuses the existing description field or adds a new field, and whether panel sizes are persisted. Non-blocking: the user-visible behaviour of `RF-018` and `RF-019` does not depend on that choice.

## 6. Acceptance Criteria (Gherkin)

### CA-024 — Address, request and response are visible together
```gherkin
Given that a request has been sent and a response was captured
When the user looks at the workbench without switching tabs
Then the address, the request definition and the response status, headers and body are all visible at the same time
And editing the request does not clear the captured response
And a new send updates the response region while the address and request stay visible
```

### CA-025 — The documentation side panel follows the selection and does not clip the workbench
```gherkin
Given that a request is selected in the navigator and the window is at least 1024px wide
When the workbench is shown
Then the address bar, the request editor, the response viewer and the documentation panel are visible at the same time with no overlap and no clipping
When the window is narrower than 1024px
Then the documentation panel opens as a dismissible overlay that does not clip the workbench and restores the previous layout when closed
```

## 7. Visual Experience (Prototypes)

The prototypes below replace the ASCII wireframe for REQ-0005 and cover every documented variation in the [prototype manifest](../design-system/prototipos/req-0002-0006/manifest.json). The regions use the grid, gutters, radius, type scale and state inventory of the [visual standard](../design-system/padrao-visual.md); below 1024px the documentation panel becomes a dismissible overlay and every state carries a non-colour cue (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

### 7.1 Workbench — simultaneous regions

![Workbench — simultaneous regions](../design-system/prototipos/req-0002-0006/req-0005-workbench-simultaneous.png)

*Variation:* `workbench-simultaneous` — Covers `CA-024`; `RF-018`, `RN-039`, `RN-052`.

### 7.2 Documentation panel follows selection

![Documentation panel follows selection](../design-system/prototipos/req-0002-0006/req-0005-doc-panel-selection.png)

*Variation:* `doc-panel-selection` — Covers `CA-025`; `RF-019`, `RN-041`, `RN-042`, `RN-043`.

### 7.3 Narrow window — overlay

![Narrow window — overlay](../design-system/prototipos/req-0002-0006/req-0005-narrow-overlay.png)

*Variation:* `narrow-overlay` — Covers `CA-025`; `RN-040`.

### Layout map

| Region | Owning requirement(s) | Notes |
| :--- | :--- | :--- |
| Navigator | REQ-0003 | Workspace, collection and request selection |
| Address bar and request editor | REQ-0001 and REQ-0003 | Request definition and URL editing |
| Response viewer | REQ-0001 and REQ-0006 | Captured response display and response inspection |
| Documentation side panel | REQ-0005 | Read-only endpoint documentation |
| Collection variables area | REQ-0004 | Collection-scoped variables context |
| Activity console | REQ-0001 (`RF-007`; never converted into documentation) | Execution trail; collapsible |
| Persistence state indicator | REQ-0002 | Save and persistence state feedback |

### 7.4 Attribution and reproduction

Prototypes created in Google Stitch (project `17501169541575151351`, design system `assets/canvas_node_node_8465174660404502126`). Reproduction instructions for collaborators are in [Visual standard §19](../design-system/padrao-visual.md#19-protótipos-de-requisitos-req-0002req-0006--google-stitch). The prototype manifest is [manifest.json](../design-system/prototipos/req-0002-0006/manifest.json).

All REQ-0005 variations in the manifest have status `local-only`: local HTML prototypes were rendered via Playwright (1440×900) as evidence. The PNG files in `docs/design-system/prototipos/req-0002-0006/` are the authoritative local artifacts for this documentation set.

## 8. Quality Requirements (Business Language)

* **Density:** the three regions and the panel are readable at the supported desktop sizes without horizontal scrolling of the work area.
* **Responsiveness:** opening, closing or resizing the panel keeps the window usable and does not re-send a request.
* **Reliability:** a response already captured remains on screen when the panel is toggled or the selection changes.
* **Accessibility:** every text comes from the translation catalogs, every colour from the shared tokens, and focus and selected states follow the component state inventory in all four languages and three appearance modes.
* **Portability:** the layout and breakpoint behaviour hold on Windows and on Linux.

## 9. Business and Operational Risks (Local Slice)

| ID | Business / Operational Risk | Probability | Impact | Agreed Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| RSK-13 | A developer misreads a response because one of the three regions is hidden behind a tab | Medium | High | `RN-039` forbids mutually exclusive tabs for the core exchange and `CA-024` observes all three at once |
| RSK-14 | The side panel overlaps or clips the response on a narrow window | Medium | Medium | The grid and breakpoint rules of the visual standard are binding (`RN-040`, `CA-025`) |
| RSK-21 | The workbench becomes overloaded at the minimum supported window, reducing readability of the core exchange | Medium | Medium | `RN-040` and `RN-052` keep regions collapsible/resizable with clear ownership; the activity console remains collapsible and the documentation panel becomes an overlay below 1024px (`CA-025`) |

## 10. Function Point Analysis (APF) — Optional

*N/A — function point counting was not requested for this requirement.*

## 11. Related Artifacts

* **Baseline business requirement:** [REQ-0001 — REST Client MVP](req-0001-rest-client-mvp.md)
* **Documentation index:** [docs/README.md](../README.md)
* **Visual standard:** [padrao-visual.md](../design-system/padrao-visual.md)
* **Project constitution:** [constituicao.md](../constituicao.md)
* **Repository governance:** [AGENTS.md](../../AGENTS.md)
* **Planned technical specification:** `spec/req-0005-workbench-documentation-sidepanel.spec` — to be produced before implementation
* **Planned executable contract:** `contract/contract-0005-workbench-documentation-sidepanel.md` — to be produced before implementation

## 12. Client / Stakeholder Approval

| Name | Role | Decision | Date | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Rodrigo Araujo Barbosa | Repository owner / product owner | Pending | — | Approval pending; the documentation storage decision in section 5.4 needs a product answer before the specification |

## 13. Change History and Clarification Log

### 13.1 Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial business requirement for the simultaneous workbench and documentation side panel |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Made `RF-019` read-only per D2; updated `CA-025` with overlay semantics below 1024px; made layout arrangement-agnostic and added Layout map; added `RN-052` and `RSK-21`; aligned wireframe to the approved prototype; corrected the description fact in section 5.4; corrected the verified block metadata |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Integrated Google Stitch prototype PNGs for all documented variations; ASCII wireframes replaced; reproduction/attribution recorded |

### 13.2 Clarification Log (Scope and Business)

| Date | Question | Answer | Status (Resolved/Pending) | Origin (Creation/Implementation/Convergence) | Impact on the Requirement |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 03/12/2026 | Does this requirement replace the `REQ-0001` workbench wireframe? | No. It refines section 7.2 by making the three regions simultaneous and adding a side panel; no `REQ-0001` identifier or criterion is weakened. | Resolved | Creation | Section 2.2; `RF-018` |
| 03/12/2026 | Who opens the documentation panel and what does it show? | The API consumer opens it; it follows the request or endpoint selected in the navigator. | Resolved | Creation | Section 3; `RN-041` |
| 03/12/2026 | Are the three regions ever in mutually exclusive tabs? | No. Secondary tabs inside a region are fine, but the address, request and response stay visible together. | Resolved | Creation | `RN-039`; `CA-024` |
| 03/12/2026 | Is documentation persistence defined here? | No. Reusing the description field or adding a new field is deferred to the specification; the visible behaviour is already defined. | Pending (not blocking) | Creation | Section 5.4; Section 12 |
| 03/12/2026 | What happens on a narrow window? | Below 1024px the documentation panel opens as a dismissible overlay; it does not clip the workbench, and closing it restores the previous layout, as required by the visual standard. | Resolved | Creation | `RN-040`; `CA-025` |
| 03/12/2026 | Is the captured response treated as documentation? | No. It stays in the response region; the panel shows documentation content only. | Resolved | Creation | `RN-043` |
| 03/12/2026 | Which visual rules are binding? | The grid, gutters, type scale, state inventory and semantic tokens of the visual standard, with no hard-coded value and no colour-only state. | Resolved | Creation | Section 7; `REQ-0001 · RF-009`, `REQ-0001 · RN-022` |
| 03/12/2026 | How are the acceptance criteria verified? | By `CA-024` and `CA-025`, through a browser observation of simultaneous visibility, panel selection and overlap or clipping at supported sizes. | Resolved | Creation | Section 6 |
| 03/12/2026 | Are mobile or web layouts included? | No. The visual standard defines a desktop-only client; mobile and web stay out of scope. | Resolved | Creation | Section 2.2 |
| 03/12/2026 | Why does numbering start at `RF-018` / `RN-039` / `CA-024`? | To continue the identifiers of `REQ-0004` and keep them unique across the set; every tag still carries the `req-XXXX` prefix. | Resolved | Creation | Whole document; traceability only |
| 03/12/2026 | Should the documentation panel allow editing? | "minha ideia inicial seria só exibir, considere uma collection que foi criada a partir de um document openapi. então este painel seria exibido a documentação apenas de endpoint selecionado" | Resolved | Review of REQ-0002..REQ-0006 | `RF-019`; Section 2.2 |
| 03/12/2026 | How is the documentation panel defined below 1024px? | Below 1024px the documentation panel opens as a dismissible overlay; it does not clip the workbench, and closing it restores the previous layout. | Resolved | Review of REQ-0002..REQ-0006 | `RN-040`; `CA-025` |

**Clarification coverage (8/8):** scope → rows 1 and 9; actors and permissions → row 2; business rules → rows 3, 6, 11 and 12; data → row 4; integrations → row 1 and row 5; exceptions and edges → row 5; non-functional requirements → row 7; acceptance criteria → row 8. Row 10 records the numbering decision.
