---
type: req
title: "REQ-0006 — Saved response examples"
description: "Business requirement for capturing an obtained response as a named, user-curated example attached to a request, distinct from request history."
resource: "./req-0006-saved-response-examples.md"
tags: [requirement, business, responses, examples, collection]

sources:
  - type: document
    label: "Documentation index — conventions and current set scope"
    url: "../README.md"
  - type: document
    label: "Repository governance rules — language and traceability"
    url: "../../AGENTS.md"
  - type: document
    label: "REQ-0001 — baseline execution result, activity trail and out-of-scope history"
    url: "req-0001-rest-client-mvp.md"
  - type: document
    label: "REQ-0005 — simultaneous workbench where examples are reviewed"
    url: "req-0005-workbench-documentation-sidepanel.md"
  - type: document
    label: "Visual standard — semantic tokens and component states"
    url: "../design-system/padrao-visual.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-03T12:20:00Z"

verified:
  by: "Pending user verification"
  timestamp: "2026-12-04T01:09:00Z"
  method: "Review corrections applied by the documentation agent; user verification pending (section 12)"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "req-0006"
  title_pt: "Exemplos de resposta salvos"
  version: 1.2.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "03/12/2026"
  updated: "03/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule."
  spec_ref: "spec/req-0006-saved-response-examples.spec"
  spec_status: "planned — out of scope of this documentation delivery"
  coverage_clarification: "8/8"
  cross_artifact_status: "PENDENTE — specification, data dictionary and executable contract to be produced before implementation"
  quality_checklist: "PENDENTE — checklist to be produced with the specification"
  risk_recorte: ["RSK-15", "RSK-16", "RSK-17", "RSK-20"]
  apf: "N/A — function point counting was not requested"
---

# REQ-0006 — Saved response examples

> **Audience note:** this document states **what is delivered** and **why**, in business language, for review and approval. Implementation detail belongs to the technical specification and to the executable contract, produced in a later step.
>
> **Source basis:** the direct user request of 03/12/2026 — the confirmed part of item 6, "the possibility of saving the responses obtained as examples" — cross-checked against [REQ-0001](req-0001-rest-client-mvp.md), whose section 2.2 explicitly places request history out of scope.

## 1. Intent and Motivation (Why)

* **Problem or opportunity:** a useful response is lost as soon as the session ends. The activity trail records the current exchange for diagnosis, but it is not a place to keep a known-good answer that a teammate should see.
* **Expected outcome:** the user deliberately saves a captured response as a named example attached to its request; the example stays with the collection, can be opened later and can be shared through version control.
* **Success indicator:** a user sends a request, saves the answer as "created order — 201", restarts the application, reopens the example and sees the same status, headers and body; the example is not an entry in the activity trail.

## 2. Scope

### 2.1 In scope

* Saving a captured response as a named example attached to the request that produced it.
* Listing, opening and removing saved examples for a request.
* Showing the saved status, headers and body in a readable form, formatted when the content is structured, as in `REQ-0001 · RN-016`.
* Keeping examples with the collection so they travel through version control.

### 2.2 Out of scope

* **Request history.** `REQ-0001` section 2.2 states that "a history of previously sent requests" is not part of the delivery; saved examples are user-curated, named and persisted by an explicit action, not an automatic record of every send. This requirement does not reopen that decision.
* Changing the activity trail of `REQ-0001 · RF-007` or its redaction rule `REQ-0001 · RN-012`; the trail remains in memory for the current session.
* Mock servers, response replay, automated tests generated from examples, or diffing two examples.
* Saving examples for a request that has never been sent, and capturing a response that failed at the transport layer as a successful example.

## 3. Actors and Profiles Involved

| Profile / Actor | Role in the process | Business permissions and restrictions |
| :--- | :--- | :--- |
| **API consumer (developer)** | Chooses which response to keep, names the example and opens it later | May save only a response that was actually captured; sees the real content of his own example |
| **Team lead** | Uses shared examples as a reference for the expected API answer | Sees the example content through version control; never sees a clear-text sensitive value |
| **Application itself** | Attaches the example to its request and keeps it in deterministic order | Never saves an example automatically and never writes a raw sensitive value into a shared example |

## 4. Functional Flow (User View)

1. The user selects a request in the workbench and sends it.
2. After the answer arrives, the user chooses to save it as an example and gives it a name.
3. The example appears in the request's example list.
4. In a later session, the user opens the example and reads its status, headers and body; the three workbench regions of [REQ-0005](req-0005-workbench-documentation-sidepanel.md) remain visible.
5. The user removes an example that is no longer useful; the remaining examples keep their order.

## 5. Functional Requirements and Business Rules

### 5.1 Functional Requirements

* **RF-020 — Save a captured response as an example:** after a response is captured, the user can save it with a name as an example attached to the request that produced it.
* **RF-021 — Review and remove examples:** the user can list the examples of a request, open one to read its status, headers and body in the workbench, and remove one explicitly.

### 5.2 Business Rules

* **RN-044 — Explicit curation, not history:** an example exists only after the user saves it and carries a name chosen by the user; the application never creates one automatically for a send (`REQ-0001` section 2.2).
* **RN-045 — Provenance:** an example records the request snapshot and the captured status, headers, body and elapsed time; it never claims a response that was not received. The request snapshot contains the method, the address with masked variable values, the headers with masked values and the body with masked values, and the example viewer shows the snapshot next to the response.
* **RN-046 — No raw secrets in a shared example:** a value flagged sensitive is masked in the stored example with the same rule as `REQ-0001 · RN-012`; the value actually transmitted is unchanged.
* **RN-047 — Formatted reading:** structured content is shown formatted and other content exactly as received, as in `REQ-0001 · RN-016`.
* **RN-048 — Travel with the collection:** examples are stored with the owning collection in a deterministic order, so they can be shared through version control and opening and saving without edits produces no difference (project constitution).
* **RN-050 — Response-only values are not masked:** Values that appear only in the response are not masked. Before saving, the dialog shows the exact response body that will be stored and states that values present only in the response are not masked; saving requires an explicit confirmation.
* **RN-051 — Limits of a stored body:** The application settings define a maximum body size for a saved example. Above the limit the body is not saved; the example keeps the status, the elapsed time and the headers and shows a notice. A body that is not valid UTF-8 is not saved as text; the example records the content type and the size with a notice. The limit value is defined in the specification.

### 5.3 Traceability to the requested capability

| Requested capability | Covered by | Baseline |
| :--- | :--- | :--- |
| Possibility of saving the responses obtained as examples | `RF-020`, `RF-021`, `RN-044`..`RN-048`, `CA-026`..`CA-028` | `REQ-0001 · RF-006`, `RF-007`, `RN-016`; `REQ-0001` section 2.2 |
| Values present only in the response are not masked and saving requires a confirmation | `RN-050`, `CA-034`, `RSK-20` | `RN-012` |
| Maximum body size and bodies that are not valid UTF-8 | `RN-051`, `CA-035` | `RN-015`, `RN-016` |

### 5.4 Data impact (proposed, not assumed)

[REQ-0001](req-0001-rest-client-mvp.md) persists requests in a collection document and keeps the activity trail in memory only; it has **no** example field. This requirement proposes a new section in the collection document for named examples attached to a request, with a status, headers, a body, an elapsed time and a request snapshot. No existing field is redefined.

`⏳ PENDENTE [specification/data dictionary] — dono: writer` — define the exact field names, defaults and masking behaviour with the technical specification and [DID-REQ-0001](did/did-req-0001.md). Non-blocking: the user-visible behaviour and the distinction from history are fully defined here and do not depend on the field names.

## 6. Acceptance Criteria (Gherkin)

### CA-026 — A response is saved as a named example and survives a restart
```gherkin
Given that a request was sent to a local test server and a response with status, headers and body was captured
When the user saves it as an example named "created order" and restarts the application
Then the request lists the named example
And opening it shows the same status, headers and body as the captured response
And the example is stored with the request's collection
```

### CA-027 — An example is not a history entry and is not created automatically
```gherkin
Given that the user sent three requests without saving anything
When the user opens the example list of the request
Then no example is present for those sends
And the activity trail still shows the current session's outgoing and incoming entries
And after the user explicitly saves one response, exactly one example appears
```

### CA-028 — Sensitive values are masked, the request snapshot is shown and structured content is readable
```gherkin
Given that the captured response contains a value that was flagged sensitive in the request
When the user saves the example and opens it
Then the sensitive value appears masked in the stored and displayed example
And the value actually transmitted by the request is unchanged
And the request snapshot is displayed next to the response with its address, headers and body showing the sensitive value masked
And structured content is shown formatted while other content is shown as received
```

### CA-034 — A secret present only in the response requires an explicit confirmation
```gherkin
Given a response whose body contains a token that is not present in the request
When the user opens the save dialog
Then the dialog shows the body to be stored and the warning that response-only values are not masked
And nothing is saved without an explicit confirmation
```

### CA-035 — A body that is not valid UTF-8 is saved as a notice with its content type and size
```gherkin
Given a response with a body that is not valid UTF-8
When the user saves it as an example
Then the example stores the status, the elapsed time, the headers, the content type and the size
And the body is replaced by a notice
And the collection file reopens without an error
```

## 7. Visual Experience (Prototypes)

The prototypes below replace the ASCII wireframe for REQ-0006 and cover every documented variation in the [prototype manifest](../design-system/prototipos/req-0002-0006/manifest.json). The example list and viewer use the list, chip and code-block states of the [visual standard](../design-system/padrao-visual.md); no colour is written directly and the selected state carries a non-colour cue (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

### 7.1 Save example

![Save example](../design-system/prototipos/req-0002-0006/req-0006-save-example.png)

*Variation:* `save-example` — Covers `CA-026`, `CA-034`; `RF-020`, `RN-044`, `RN-050`, `RSK-20`.

### 7.2 Examples list and view

![Examples list and view](../design-system/prototipos/req-0002-0006/req-0006-examples-list-view.png)

*Variation:* `examples-list-view` — Covers `CA-027`, `CA-028`; `RF-021`, `RN-044`, `RN-045`, `RN-046`, `RN-047`.

### 7.3 Masking and confirmation

![Masking and confirmation](../design-system/prototipos/req-0002-0006/req-0006-masking-confirmation.png)

*Variation:* `masking-confirmation` — Covers `CA-028`, `CA-034`; `RN-045`, `RN-046`, `RN-050`, `RSK-20`.

### 7.4 Body notices

![Body notices](../design-system/prototipos/req-0002-0006/req-0006-body-notices.png)

*Variation:* `body-notices` — Covers `CA-035`; `RN-051`.

### 7.5 Attribution and reproduction

Prototypes created in Google Stitch (project `17501169541575151351`, design system `assets/canvas_node_node_8465174660404502126`). Reproduction instructions for collaborators are in [Visual standard §19](../design-system/padrao-visual.md#19-protótipos-de-requisitos-req-0002req-0006--google-stitch). The prototype manifest is [manifest.json](../design-system/prototipos/req-0002-0006/manifest.json).

All REQ-0006 variations in the manifest have status `local-only`: local HTML prototypes were rendered via Playwright (1440×900) as evidence. The PNG files in `docs/design-system/prototipos/req-0002-0006/` are the authoritative local artifacts for this documentation set.

## 8. Quality Requirements (Business Language)

* **Determinism:** examples are written in a stable order so opening and saving a collection without edits leaves the stored file unchanged.
* **Privacy:** sensitive values are masked in the stored and displayed example and excluded from shared output in the same way as environment secrets.
* **Reliability:** an interrupted save leaves the previous valid example intact and never writes a partial file.
* **Compatibility:** Adding examples to a collection document is a format change. Whether it raises the collection schema version or is written only when examples exist is decided in the specification and the data dictionary, following the compatibility rule of REQ-0001 (`req-0001:342`).
* **Accessibility:** every label comes from the translation catalogs and every state uses a token and a non-colour cue, in all four languages and three appearance modes.

## 9. Business and Operational Risks (Local Slice)

| ID | Business / Operational Risk | Probability | Impact | Agreed Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| RSK-15 | A saved example is mistaken for request history, reopening an out-of-scope decision | Medium | Medium | `RN-044` requires an explicit named action and section 2.2 states the distinction; `CA-027` observes it |
| RSK-16 | A sensitive value is committed inside a shared example | Medium | High | Masking with `REQ-0001 · RN-012` is applied to the stored example (`RN-046`, `CA-028`) |
| RSK-17 | Examples proliferate and make the shared collection noisy | Low | Low | Explicit save, named examples and an explicit remove action keep the set deliberate (`RF-020`, `RF-021`) |
| RSK-20 | Secret present only in the response is saved into an example | Medium | High | Confirmation dialog showing the exact body that will be stored, with the warning that response-only values are not masked (`RN-050`, `CA-034`; owner `implementer`) |

## 10. Function Point Analysis (APF) — Optional

*N/A — function point counting was not requested for this requirement.*

## 11. Related Artifacts

* **Baseline business requirement:** [REQ-0001 — REST Client MVP](req-0001-rest-client-mvp.md)
* **Related workbench requirement:** [REQ-0005 — Simultaneous workbench and documentation side panel](req-0005-workbench-documentation-sidepanel.md)
* **Baseline data dictionary:** [DID-REQ-0001 — Persisted documents](did/did-req-0001.md)
* **Documentation index:** [docs/README.md](../README.md)
* **Project constitution:** [constituicao.md](../constituicao.md)
* **Visual standard:** [padrao-visual.md](../design-system/padrao-visual.md)
* **Repository governance:** [AGENTS.md](../../AGENTS.md)
* **Planned technical specification:** `spec/req-0006-saved-response-examples.spec` — to be produced before implementation
* **Planned executable contract:** `contract/contract-0006-saved-response-examples.md` — to be produced before implementation

## 12. Client / Stakeholder Approval

| Name | Role | Decision | Date | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Rodrigo Araujo Barbosa | Repository owner / product owner | Pending | — | Approval pending; the confirmation that examples are distinct from history is recorded in the Clarification Log |

## 13. Change History and Clarification Log

### 13.1 Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial business requirement for saving captured responses as named examples |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Review corrections (review of REQ-0002..REQ-0006): `RN-050` states that values present only in the response are not masked and requires a confirmation dialog that shows the exact body, with the new `CA-034` and `RSK-20`; `RN-045` defines the masked request snapshot and `CA-028` asserts that it is displayed next to the response; `RN-051` and the new `CA-035` define the maximum body size and the handling of bodies that are not valid UTF-8; the compatibility statement of section 8 is opened as a decision for the specification; `verified` block corrected to pending user verification |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Integrated Google Stitch prototype PNGs for all documented variations; ASCII wireframes replaced; reproduction/attribution recorded |

### 13.2 Clarification Log (Scope and Business)

| Date | Question | Answer | Status (Resolved/Pending) | Origin (Creation/Implementation/Convergence) | Impact on the Requirement |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 03/12/2026 | Are saved examples the request history excluded from `REQ-0001`? | No. `REQ-0001` section 2.2 excludes an automatic history of sends; an example is a user-curated, named, persisted artifact created by an explicit action. That exclusion is not reopened. | Resolved | Creation | Section 2.2; `RN-044`; `CA-027` |
| 03/12/2026 | Who may save and remove an example? | The API consumer who owns the response; the team lead reads shared examples through version control. | Resolved | Creation | Section 3 |
| 03/12/2026 | What does an example contain? | The captured status, headers, body, elapsed time and the request snapshot; no transport failure is saved as a successful example. | Resolved | Creation | `RN-045`; Section 2.2 |
| 03/12/2026 | Are the stored fields defined here? | No. A new section in the collection document is proposed; exact fields and masking behaviour are deferred to the specification and the data dictionary. | Pending (not blocking) | Creation | Section 5.4 |
| 03/12/2026 | Does the activity trail change? | No. It remains in memory for the current session with its existing redaction rule; the example is a separate, persisted artifact. | Resolved | Creation | Section 2.2; `CA-027` |
| 03/12/2026 | Are sensitive values masked in a stored example? | Yes, with the same rule as `REQ-0001 · RN-012`; the transmitted value is unchanged. | Resolved | Creation | `RN-046`; `CA-028` |
| 03/12/2026 | Are structured bodies formatted? | Yes, as in `REQ-0001 · RN-016`; other content is shown exactly as received. | Resolved | Creation | `RN-047` |
| 03/12/2026 | Which quality constraints apply? | Deterministic order, versioned schema, translation catalogs and semantic tokens; no hard-coded colour or inline text. | Resolved | Creation | Section 8; `REQ-0001 · RF-009`, `REQ-0001 · RN-022` |
| 03/12/2026 | How are the acceptance criteria verified? | By `CA-026`..`CA-028`, through collection persistence tests plus a browser observation of the example list and masking. | Resolved | Creation | Section 6 |
| 03/12/2026 | Why does numbering start at `RF-020` / `RN-044` / `CA-026`? | To continue the identifiers of `REQ-0005` and keep them unique across the set; every tag still carries the `req-XXXX` prefix. | Resolved | Creation | Whole document; traceability only |
| 03/12/2026 | Is a secret that appears only in the response masked in a saved example? | No. Masking covers the values flagged sensitive in the request. `RN-050` requires that the save dialog shows the exact response body that will be stored, with the warning that response-only values are not masked, and that saving requires an explicit confirmation (`CA-034`, `RSK-20`). Owner: `implementer`. | Open | Review of REQ-0002..REQ-0006 | `RN-050`; `CA-034`; `RSK-20` |
| 03/12/2026 | Is the request snapshot of an example displayed? | Yes. `RN-045` defines the snapshot (method, address with masked variable values, headers with masked values, body with masked values) and requires the example viewer to show it next to the response; `CA-028` asserts that the snapshot is displayed and masked. Owner: `implementer`. | Open | Review of REQ-0002..REQ-0006 | `RN-045`; `CA-028` |
| 03/12/2026 | Is there a limit for the size, the encoding or a binary body stored in the collection file? | Yes. `RN-051`: the application settings define a maximum body size for a saved example; above the limit the body is not saved and the example keeps the status, the elapsed time and the headers with a notice; a body that is not valid UTF-8 is not saved as text and the example records the content type and the size with a notice (`CA-035`). The limit value is defined in the specification (owner `writer`); the behaviour is implemented by `implementer`. | Open | Review of REQ-0002..REQ-0006 | `RN-051`; `CA-035`; Section 5.4 |
| 03/12/2026 | Does adding examples to a collection document raise the collection schema version? | Not decided here. It is a format change; whether it raises the collection schema version or is written only when examples exist is decided in the specification and the data dictionary, following the compatibility rule of REQ-0001 (`req-0001:342`). Owner: `architecture`. | Open | Review of REQ-0002..REQ-0006 | Section 8 (Compatibility) |

**Clarification coverage (8/8):** scope → rows 1 and 5; actors and permissions → row 2; business rules → rows 3 and 6; data → row 4; integrations → row 5 and row 9; exceptions and edges → row 3; non-functional requirements → row 8; acceptance criteria → row 9. Row 10 records the numbering decision.
