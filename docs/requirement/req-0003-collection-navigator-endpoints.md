---
type: req
title: "REQ-0003 — Collection navigator, endpoint selection and new items"
description: "Business requirement for the area that lists collections and requests, selects a base endpoint, and creates new requests and endpoints."
resource: "./req-0003-collection-navigator-endpoints.md"
tags: [requirement, business, collections, navigator, endpoints]

sources:
  - type: document
    label: "Documentation index — conventions and current set scope"
    url: "../README.md"
  - type: document
    label: "Repository governance rules — language and traceability"
    url: "../../AGENTS.md"
  - type: document
    label: "REQ-0001 — baseline collections, requests and endpoints"
    url: "req-0001-rest-client-mvp.md"
  - type: document
    label: "Visual standard — semantic tokens and component states"
    url: "../design-system/padrao-visual.md"
  - type: document
    label: "Project constitution"
    url: "../constituicao.md"
  - type: document
    label: "DID REQ-0001 — design intent baseline"
    url: "did/did-req-0001.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-03T12:05:00Z"

verified:
  by: "Pending user verification"
  at: "2026-12-04T01:09:00Z"
  method: "Review corrections applied by the documentation agent; user verification pending (section 12)"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "req-0003"
  title_pt: "Navegador de coleções, seleção de endpoint e novos itens"
  version: 1.2.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "03/12/2026"
  updated: "03/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule."
  spec_ref: "spec/req-0003-collection-navigator-endpoints.spec"
  spec_status: "planned — out of scope of this documentation delivery"
  coverage_clarification: "9/9"
  cross_artifact_status: "PENDENTE — specification and executable contract to be produced before implementation"
  quality_checklist: "PENDENTE — checklist to be produced with the specification"
  risk_recorte: ["RSK-08", "RSK-09"]
  apf: "N/A — function point counting was not requested"
---

# REQ-0003 — Collection navigator, endpoint selection and new items

> **Audience note:** this document states **what is delivered** and **why**, in business language, for review and approval. Implementation detail belongs to the technical specification and to the executable contract, produced in a later step.
>
> **Source basis:** the direct user request of 03/12/2026 — item 2, "an area to see the collections and select the endpoint", and the confirmed part of item 6, "inclusion of a new request/endpoint" — cross-checked against [REQ-0001](req-0001-rest-client-mvp.md) `RF-003` and `RF-002`.

## 1. Intent and Motivation (Why)

* **Problem or opportunity:** the first usable version defines collections and requests, but the user needs a dedicated place to browse them, choose the base address for the work at hand, and add new items without leaving the workbench.
* **Expected outcome:** one navigation area lists the collections of the active workspace, their requests and the registered endpoints; selecting an item updates the workbench, and adding a request or an endpoint is a short visible action.
* **Success indicator:** a user opens the application, picks an endpoint, selects a collection, adds a new request, and sees the new request in the list and in the stored collection after a restart.

## 2. Scope

### 2.1 In scope

* A navigation area that lists the collections of the active workspace and the requests inside each collection.
* A list of the base endpoints registered for the workspace, with one endpoint selectable as the current base address.
* Selection of a request that opens it in the workbench.
* Creation of a new request inside the selected collection.
* Creation of a new base endpoint for the active workspace.

### 2.2 Out of scope

* A second definition of a request or a collection — `REQ-0001 · RF-003`, `RN-008`..`RN-011` remain the source for identifiers, order, query parameters, headers and bodies.
* Request history, cookies, authentication helpers and OpenAPI import, as in `REQ-0001` section 2.2.
* Deleting an endpoint is out of scope; this can be added later and does not change the acceptance criteria here. Renaming and reordering requests remain governed by REQ-0001 (RN-008 `req-0001:127`, CA-003 `:165`). Importing collections from files is out of scope.
* Per-collection variables and saved response examples, covered by [REQ-0004](req-0004-collection-variables.md) and [REQ-0006](req-0006-saved-response-examples.md).

### 2.3 Terminology

* **Endpoint:** a stored request address of a collection, written relative to the base address variable (`{{base_url}}/path`).
* **Base address:** the value of the `{{base_url}}` variable defined in the collection.
* The entries registered by the workspace setup (key `endpoints[]` of the workspace document) are initial base addresses and are not endpoints in this sense.

## 3. Actors and Profiles Involved

| Profile / Actor | Role in the process | Business permissions and restrictions |
| :--- | :--- | :--- |
| **API consumer (developer)** | Browses collections, selects an endpoint and a request, and adds new items | Works only inside the active workspace; cannot see another workspace's collection in the list |
| **Team lead** | Reviews the collection structure shared through version control | Sees names, order and endpoint labels; never sees clear-text secret values |
| **Application itself** | Keeps the list in sync with the stored documents | Assigns a stable identifier and an order to every new item; never reuses an identifier |

## 4. Functional Flow (User View)

1. The user opens the workbench. The navigation area shows the collections of the active workspace and the registered endpoints.
2. The user selects an endpoint; the workbench uses it as the base address for the work in progress.
3. The user expands a collection and selects a request; the request opens in the workbench.
4. The user chooses to add a request. The new request appears in the collection and is saved with a stable identifier.
5. The user adds a new endpoint with a label and an address. It appears in the endpoint list and can be selected.

## 5. Functional Requirements and Business Rules

### 5.1 Functional Requirements

* **RF-012 — Collection and request navigator:** Selecting an endpoint in the navigator opens it in the workbench with its address, request and response. An endpoint's address is stored relative to the base address variable, for example `{{base_url}}/auth` or `{{base_url}}/products`. Selecting an endpoint never changes the base address, any variable value or the stored address of another endpoint.
* **RF-013 — New request:** the user can add a new request to the selected collection; the request receives a name, a method, an address and a stable position, and is persisted with the collection.
* **RF-014 — New endpoint:** the user can add a new base endpoint to the active workspace with a label and an absolute address; the endpoint appears in the list and can be selected immediately.

### 5.2 Business Rules

* **RN-028:** the navigator shows only the collections, requests and endpoints of the active workspace; a collection never appears in two workspaces at once (`REQ-0001 · RN-007`).
* **RN-029:** a new request keeps its identifier when it is renamed or reordered and is written in the order chosen by the user (`REQ-0001 · RN-008`).
* **RN-030:** a new endpoint address must be absolute and start with `http://` or `https://`; an invalid address is refused and no file is written (`REQ-0001 · RN-004`).
* **RN-031:** The base address is the value of the variable `{{base_url}}`, which the user creates and changes in the collection (REQ-0004). Changing that value changes the base address of every endpoint that uses the variable, without editing each endpoint; stored addresses are never rewritten.
* **RN-049:** Variable names in endpoint addresses are matched exactly (case-sensitive). The examples in this document use `{{base_url}}`.
* **RN-032:** saving a new request or endpoint rewrites only its own stored document; the sibling collections and environments keep their exact content (`REQ-0001 · RN-009`).

### 5.3 Traceability to the requested capability

| Requested capability | Covered by | Baseline in REQ-0001 |
| :--- | :--- | :--- |
| Area to see the collections and select the endpoint | `RF-012`, `RN-028`, `RN-031`, `RN-049`, `CA-018` | `RF-002`, `RF-003`, `RN-007` |
| Inclusion of a new request/endpoint (confirmed by the user) | `RF-013`, `RF-014`, `RN-029`, `RN-030`, `RN-032`, `CA-019` | `RF-003`, `RF-002`, `RN-004`, `RN-008`, `RN-009` |

### 5.4 Data impact (proposed, not assumed)

Collections, requests and endpoints are already persisted by [REQ-0001](req-0001-rest-client-mvp.md). This requirement adds no new stored field: a new request and a new endpoint are instances of the existing documents. The only new element is the **selected endpoint** as a session state.

`⏳ PENDENTE [specification] — dono: writer` — confirm in the technical specification which endpoint is selected when the workbench reopens, whether restored from session state or from the workspace document. Non-blocking: the user-visible behaviour of `RF-012` and `RN-031` is defined here and does not depend on that choice.

## 6. Acceptance Criteria (Gherkin)

### CA-018 — Collections are listed and an endpoint can be selected
```gherkin
Given that the active workspace has two collections and the collection defines the variable base_url
When the user opens the workbench and selects an endpoint whose address is {{base_url}}/orders
Then the navigator shows both collections and their endpoints
And the workbench opens the selected endpoint with its address, request and response
And the base address value of {{base_url}} is unchanged
And no stored address of another endpoint is rewritten
And no collection or endpoint of another workspace is shown
```

### CA-019 — A new request and a new endpoint are created and persisted
```gherkin
Given that a collection and a workspace are open
When the user adds a request to the collection and adds an endpoint with a valid absolute address
Then the new request appears in the collection list and the new endpoint appears in the endpoint list
And both survive a restart of the application
And the stored collection contains the new request with a stable identifier and its position
And the sibling collections and environments keep their previous content
```

### CA-020 — An invalid endpoint is refused
```gherkin
Given that the user is adding a new endpoint
When the user enters an address that does not start with http:// or https://
Then the endpoint is refused, the reason is identified and no file is written
```

## 7. Visual Experience (Prototypes)

The prototypes below replace the ASCII wireframe for REQ-0003 and cover every documented variation in the [prototype manifest](../design-system/prototipos/req-0002-0006/manifest.json). The navigator, the selected state and the add controls use only the semantic tokens, the type scale, the spacing scale and the state inventory of the [visual standard](../design-system/padrao-visual.md); the selected state is never carried by colour alone (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

### 7.1 Navigator — selected endpoint

![Navigator — selected endpoint](../design-system/prototipos/req-0002-0006/req-0003-navigator-selected-endpoint.png)

*Variation:* `navigator-selected-endpoint` — Covers `CA-018`; `RF-012`, `RN-028`, `RN-031`, `RN-049`.

### 7.2 Add request and endpoint

![Add request and endpoint](../design-system/prototipos/req-0002-0006/req-0003-add-request-endpoint.png)

*Variation:* `add-request-endpoint` — Covers `CA-019`; `RF-013`, `RF-014`, `RN-029`, `RN-030`, `RN-032`.

### 7.3 Invalid endpoint

![Invalid endpoint](../design-system/prototipos/req-0002-0006/req-0003-invalid-endpoint.png)

*Variation:* `invalid-endpoint` — Covers `CA-020`; `RF-014`, `RN-030`.

### 7.4 Empty navigator

![Empty navigator](../design-system/prototipos/req-0002-0006/req-0003-empty-navigator.png)

*Variation:* `empty-navigator` — Covers `CA-018`; `RF-012`, `RN-028`.

### 7.5 Attribution and reproduction

Prototypes created in Google Stitch (project `17501169541575151351`, design system `assets/canvas_node_node_8465174660404502126`). Reproduction instructions for collaborators are in [Visual standard §19](../design-system/padrao-visual.md#19-protótipos-de-requisitos-req-0002req-0006--google-stitch). The prototype manifest is [manifest.json](../design-system/prototipos/req-0002-0006/manifest.json).

All REQ-0003 variations in the manifest have status `local-only`: local HTML prototypes were rendered via Playwright (1440×900) as evidence; Stitch MCP generation was not attempted in that pass to prioritize reliable delivery, and the known Stitch download issue (404/401) is documented in the manifest. The PNG files in `docs/design-system/prototipos/req-0002-0006/` are the authoritative local artifacts for this documentation set.

## 8. Quality Requirements (Business Language)

* **Responsiveness:** expanding a collection or switching the selected endpoint updates the navigator without a noticeable wait.
* **Determinism:** opening and saving the navigator state without edits leaves stored files unchanged; new items are written in a stable order.
* **Portability:** the same list, selection and creation behaviour holds on Windows and on Linux.
* **Reliability:** a refused new item leaves the previous list intact and writes no partial file.
* **Accessibility:** every label comes from the translation catalogs and every colour from the shared definitions, in all four languages and three appearance modes (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

## 9. Business and Operational Risks (Local Slice)

| ID | Business / Operational Risk | Probability | Impact | Agreed Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| RSK-08 | A new item is created in the wrong workspace and becomes invisible to the user | Medium | Medium | The navigator is bound to the active workspace and shows only its items (`RN-028`, `REQ-0001 · CA-014`) |
| RSK-09 | Selecting an endpoint silently rewrites stored request addresses | Low | High | Selection changes only the working base address for new work (`RN-031`) |

## 10. Function Point Analysis (APF) — Optional

*N/A — function point counting was not requested for this requirement.*

## 11. Related Artifacts

* **Baseline business requirement:** [REQ-0001 — REST Client MVP](req-0001-rest-client-mvp.md)
* **Documentation index:** [docs/README.md](../README.md)
* **Project constitution:** [constituicao.md](../constituicao.md)
* **Design intent baseline:** [DID REQ-0001](did/did-req-0001.md)
* **Visual standard:** [padrao-visual.md](../design-system/padrao-visual.md)
* **Repository governance:** [AGENTS.md](../../AGENTS.md)
* **Planned technical specification:** `spec/req-0003-collection-navigator-endpoints.spec` — to be produced before implementation
* **Planned executable contract:** `contract/contract-0003-collection-navigator-endpoints.md` — to be produced before implementation

## 12. Client / Stakeholder Approval

| Name | Role | Decision | Date | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Rodrigo Araujo Barbosa | Repository owner / product owner | Pending | — | Approval pending; scope derived from the direct user request and the REQ-0001 baseline |

## 13. Change History and Clarification Log

### 13.1 Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial business requirement for the navigator, endpoint selection and new items |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Applied review corrections: `{{base_url}}` as the base address variable, endpoint addresses relative to it, RN-049 case-sensitive variable matching, terminology, wireframe and out-of-scope alignment, and clarification of the reopen-selection pending point |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Integrated Google Stitch prototype PNGs for all documented variations; ASCII wireframes replaced; reproduction/attribution recorded |

### 13.2 Clarification Log (Scope and Business)

| Date | Question | Answer | Status (Resolved/Pending) | Origin (Creation/Implementation/Convergence) | Impact on the Requirement |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 03/12/2026 | Does this requirement define a new request model? | No. `REQ-0001 · RF-003` remains the source; this requirement only makes adding a request and an endpoint visible in the navigator. | Resolved | Creation | Section 2.2; `RF-013`, `RF-014` |
| 03/12/2026 | Who can see and add items in the navigator? | The API consumer inside the active workspace only; no cross-workspace visibility. | Resolved | Creation | Section 3; `RN-028` |
| 03/12/2026 | Does selecting an endpoint change stored requests? | No. It changes the working base address for new work and leaves stored addresses untouched. | Resolved | Creation | `RN-031`; `CA-018` |
| 03/12/2026 | Which endpoint is selected when the workbench reopens? | Not assumed here. The specification decides whether the selected endpoint is restored from session state or from the workspace document; the visible selection behaviour is already defined. | Pending (not blocking) | Creation | Section 5.4 |
| 03/12/2026 | What validates a new endpoint address? | The absolute `http://` or `https://` rule of `REQ-0001 · RN-004`; invalid input writes no file. | Resolved | Creation | `RN-030`; `CA-020` |
| 03/12/2026 | What happens to sibling files when an item is added? | Only the target document changes; siblings keep their exact content, as in `REQ-0001 · RN-009`. | Resolved | Creation | `RN-032`; `CA-019` |
| 03/12/2026 | Are rename, delete and reorder in scope? | Deleting an endpoint is out of scope. Renaming and reordering requests remain governed by REQ-0001 (RN-008 `req-0001:127`, CA-003 `:165`); this requirement does not redefine them. | Resolved | Creation | Section 2.2 |
| 03/12/2026 | Which quality constraints apply to the navigator? | Four translation catalogs, semantic tokens and component states; no hard-coded colour or inline text. | Resolved | Creation | Section 8; `REQ-0001 · RF-009`, `REQ-0001 · RN-022` |
| 03/12/2026 | How are the acceptance criteria verified? | By `CA-018`..`CA-020`, exercised in the specification through workspace and collection tests plus a browser observation of the navigator. | Resolved | Creation | Section 6 |
| 03/12/2026 | Why does numbering start at `RF-012` / `RN-028` / `CA-018`? | To continue the identifiers of `REQ-0002` and keep them unique across the set; every tag still carries the `req-XXXX` prefix. | Resolved | Creation | Whole document; traceability only |
| 03/12/2026 | How is `base_url` used for endpoints? | "o base_url é o endereço base do endpoint. como pode existir api em diferentes ambiente, staging e production como exemplo, o usuário pode apenas definir uma variavel para tal alteração. então teria um endpoint {{base_url}}/auth ou {{base_url}}/products" | Resolved | Review of REQ-0002..REQ-0006 | `RF-012`, `RN-031`, `RN-049`, Section 2.3, Section 7 |

**Clarification coverage (9/9):** scope → rows 1, 7 and 11; actors and permissions → row 2; business rules → rows 3, 5 and 11; data → rows 4 and 11; integrations → rows 1 and 6; exceptions and edges → row 5; non-functional requirements → row 8; acceptance criteria → row 9. Row 10 records the numbering decision.
