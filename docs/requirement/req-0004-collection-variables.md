---
type: req
title: "REQ-0004 — Collection variables with enable and disable"
description: "Business requirement for several named variables per collection, each individually enableable or disableable, kept distinct from workspace environment variables."
resource: "./req-0004-collection-variables.md"
tags: [requirement, business, variables, collections, interpolation]

sources:
  - type: document
    label: "Documentation index — conventions and current set scope"
    url: "../README.md"
  - type: document
    label: "Repository governance rules — language and traceability"
    url: "../../AGENTS.md"
  - type: document
    label: "REQ-0001 — baseline environments, variables and interpolation"
    url: "req-0001-rest-client-mvp.md"
  - type: document
    label: "Visual standard — semantic tokens and component states"
    url: "../design-system/padrao-visual.md"
  - type: document
    label: "Project constitution — deterministic ordering and secret masking"
    url: "../constituicao.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-03T12:10:00Z"

verified:
  by: "Pending user verification"
  timestamp: "2026-12-04T01:09:00Z"
  method: "Review corrections applied by the documentation agent; user verification pending (section 12)"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "req-0004"
  title_pt: "Variáveis por coleção com ativação e desativação"
  version: 1.2.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "03/12/2026"
  updated: "03/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule."
  spec_ref: "spec/req-0004-collection-variables.spec"
  spec_status: "planned — out of scope of this documentation delivery"
  coverage_clarification: "8/8"
  cross_artifact_status: "PENDENTE — specification, data dictionary and executable contract to be produced before implementation"
  quality_checklist: "PENDENTE — checklist to be produced with the specification"
  risk_recorte: ["RSK-10", "RSK-11", "RSK-12", "RSK-19"]
  apf: "N/A — function point counting was not requested"
---

# REQ-0004 — Collection variables with enable and disable

> **Audience note:** this document states **what is delivered** and **why**, in business language, for review and approval. Implementation detail belongs to the technical specification and to the executable contract, produced in a later step.
>
> **Source basis:** the direct user request of 03/12/2026 — item 3, "variables per collection, possibly several, with the option to enable and disable the variables" — cross-checked against [REQ-0001](req-0001-rest-client-mvp.md) `RF-004` and `RF-005`.

## 1. Intent and Motivation (Why)

* **Problem or opportunity:** a collection often needs its own small set of values — an identifier, a fixture key, a page size — that do not belong to the shared workspace environments. Today the only named values live in the active environment, so a user either pollutes the environment or edits the request address by hand.
* **Expected outcome:** a collection holds several named values that travel with it, and each value has an on/off switch so a user can try a variant without deleting it.
* **Success indicator:** a user adds three variables to a collection, disables one, sends a request that uses all three names, and observes that two are substituted while the disabled name stays literal as a warning; the settings survive a restart.

## 2. Scope

### 2.1 In scope

* Several named variables attached to one collection, each with a value.
* An individual enable/disable switch per collection variable; disabled values are not substituted.
* Substitution of enabled collection variables in the same places as `REQ-0001 · RF-005`: address, query parameters, headers and body.
* A visible indicator that distinguishes collection variables from environment variables.
* Optional sensitive marking with the same masking rule as `REQ-0001 · RN-012`.

### 2.2 Out of scope

* Changing the environment model of `REQ-0001 · RF-004`: environments remain per workspace, with one active at a time, and keep their own sensitive flag.
* Changing the placeholder syntax, the unresolved-placeholder warning or the send behaviour of `REQ-0001 · RF-005` and `RN-013`.
* A new variable type, expressions, computed values, imports from files or a secret manager.
* Variable scopes for a single request or for the whole application; the new scope is exactly one collection.

## 3. Actors and Profiles Involved

| Profile / Actor | Role in the process | Business permissions and restrictions |
| :--- | :--- | :--- |
| **API consumer (developer)** | Adds, edits, enables and disables collection variables | Sees the real value of a variable he owns; a sensitive value is masked in the trail only |
| **Team lead** | Reviews the collection variables shared through version control | Sees names, order and enable state; never sees the clear text of a value flagged sensitive |
| **Application itself** | Stores the variables with the collection and applies them during a send | Keeps names unique inside the collection and preserves the enable state on save |

## 4. Functional Flow (User View)

1. The user opens a collection and its variable area.
2. The user adds a named value, repeats the action for further values, and turns one off.
3. In a request, the user writes a placeholder with that name.
4. The user sends the request. Enabled values are substituted; the disabled name stays literal and is reported as a warning.
5. The user saves the collection. After a restart the variables, their values and their switches are unchanged.

## 5. Functional Requirements and Business Rules

### 5.1 Functional Requirements

* **RF-015 — Several variables per collection:** a collection holds multiple named variables; each variable has a name, a value and a stable order, and the set travels with the collection. The workbench has a dedicated variables area, reachable without leaving the workbench, where the user locates, adds and changes the variables of the active collection.
* **RF-016 — Enable and disable per variable:** each collection variable has an individual switch; when it is off the value is not substituted, while the variable and its value remain stored and visible.
* **RF-017 — Substitution of enabled collection variables:** enabled collection variables are substituted for `{{NAME}}` placeholders in the address, query parameters, headers and body, using the same placeholder rule as `REQ-0001 · RF-005`.

### 5.2 Business Rules

* **RN-033 — Distinction from environment variables:** collection variables belong to exactly one collection, while environment variables belong to a workspace environment (`REQ-0001 · RF-004`). The two sets are shown separately and are never merged into one list.
* **RN-034 — Collection variables as the only variables:** Collection variables are the only variables of the application. Every `{{name}}` placeholder is resolved from the variables of the active collection. Environments do not define variables, so no precedence rule exists.
* **RN-035 — Disabled is distinct from missing:** a collection variable that exists and is disabled is reported as `disabled`, with the action "enable the variable"; its value stays stored and visible and the request that uses its placeholder is not sent. A placeholder whose name belongs to no variable of the active collection is reported as `missing` and the request is not sent. The two reports are distinct (`CA-021`).
* **RN-036 — Sensitive handling:** a collection variable may carry the sensitive flag. For a sensitive variable the shared collection file stores only the name, the sensitive flag and an empty value. The value is stored in a local file next to the collection (`collections/<slug>.local.toml`), which the ignore file written by the workspace setup already excludes through `*.local.toml` (`wizard.rs:255-259`). The activity trail masks the value. A user who clones the repository must fill the value locally. The value is never masked in what is transmitted (`REQ-0001 · RN-012`).
* **RN-037 — Deterministic storage:** variables are written in a stable order, and saving without edits leaves the collection file unchanged (project constitution).
* **RN-038 — No silent loss:** disabling or enabling a variable never deletes its value and never changes a sibling environment document.

### 5.3 Traceability to the requested capability

| Requested capability | Covered by | Baseline in REQ-0001 |
| :--- | :--- | :--- |
| Several variables per collection with enable/disable | `RF-015`, `RF-016`, `RF-017`, `RN-033`..`RN-038`, `CA-021`, `CA-022` | `RF-004`, `RF-005`, `RN-012`, `RN-013` |
| Variables of the active collection located, added and changed in a dedicated workbench area | `RF-015`, `CA-033` | None; introduced by this requirement |
| Sensitive values kept out of the committed collection file | `RN-036`, `CA-032`, `RSK-19` | `RN-012`, `RN-020` |

### 5.4 Data impact (proposed, not assumed)

[REQ-0001](req-0001-rest-client-mvp.md) persists environment variables in an environment document and requests in a collection document; it has **no** per-collection variable field. This requirement therefore proposes a new section inside the collection document: a name, a value, an `enabled` switch and an optional sensitive flag per variable.

Sensitive values follow a decided rule: for a sensitive variable the shared collection file stores only the name, the sensitive flag and an empty value. The value is stored in a local file next to the collection (`collections/<slug>.local.toml`), which the ignore file written by the workspace setup already excludes through `*.local.toml` (`wizard.rs:255-259`). A user who clones the repository must fill the value locally (`RN-036`, `CA-032`).

`⏳ PENDENTE [specification/data dictionary] — dono: writer` — the persisted field names, defaults and the data dictionary entry for the non-sensitive variables (name, value, `enabled` switch and order) are to be defined with the technical specification and [DID-REQ-0001](did/did-req-0001.md). Non-blocking: the user-visible behaviour and rules are fully defined here and do not depend on the field names.

## 6. Acceptance Criteria (Gherkin)

### CA-021 — Several variables are created, toggled and a disabled or missing variable is reported
```gherkin
# Case 1 — the variable exists and is disabled
Given that a collection has three variables named ALPHA, BETA and GAMMA and ALPHA and GAMMA are enabled
When a request uses the text {{ALPHA}}/{{BETA}}/{{GAMMA}} and the user sends it
Then BETA is reported as a disabled variable with the action "enable the variable"
And the request is not sent

# Case 2 — no variable of the collection has that name
Given that a collection has the variables ALPHA and GAMMA and no variable named BETA
When a request uses the text {{ALPHA}}/{{BETA}}/{{GAMMA}} and the user sends it
Then BETA is reported as a missing variable
And the request is not sent
```

### CA-022 — The variables and their switches survive a restart
```gherkin
Given that the user disabled BETA and enabled GAMMA and saved the collection
When the application is restarted and the collection is reopened
Then all three variables are listed with their values
And BETA is disabled and GAMMA is enabled
And no environment document changed content
```

### CA-023 — A placeholder is resolved from the active collection only
```gherkin
Given a collection with an enabled variable `base_url`
When a request that uses `{{base_url}}` is sent
Then the outgoing address recorded in the activity trail contains the collection value
And no other source is consulted
```

### CA-032 — A sensitive value is kept out of the committed collection file
```gherkin
Given a sensitive variable with a value
When the collection is saved and committed
Then the committed collection file contains the name and the flag but not the value (a byte search of the value finds no match)
And the local file contains the value
And the request is sent with the real value
```

### CA-033 — The variables of the active collection are located and changed in the workbench
```gherkin
Given the workbench with an active collection
When the user looks for the variable `base_url`
Then the variables area is visible without opening a dialog
And the variables area lists the variable with its value
And the variables area lets the user change the value by clicking the value and typing
```

## 7. Visual Experience (Prototypes)

The prototypes below replace the ASCII wireframe for REQ-0004 and cover every documented variation in the [prototype manifest](../design-system/prototipos/req-0002-0006/manifest.json). The two areas are visibly separate, the switch state is carried by the control position and not by colour alone, and every label comes from the translation catalogs; the tokens and states follow the [visual standard](../design-system/padrao-visual.md) (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

### 7.1 Variables workbench

![Variables workbench](../design-system/prototipos/req-0002-0006/req-0004-variables-workbench.png)

*Variation:* `variables-workbench` — Covers `CA-033`, `CA-023`; `RF-015`, `RF-017`, `RN-033`, `RN-034`.

### 7.2 Disabled and missing variable blocked

![Disabled and missing variable blocked](../design-system/prototipos/req-0002-0006/req-0004-disabled-missing-blocked.png)

*Variation:* `disabled-missing-blocked` — Covers `CA-021`; `RF-016`, `RN-035`.

### 7.3 Persistence and resolution

![Persistence and resolution](../design-system/prototipos/req-0002-0006/req-0004-persistence-resolution.png)

*Variation:* `persistence-resolution` — Covers `CA-022`, `CA-023`; `RF-015`, `RF-016`, `RF-017`, `RN-034`, `RN-037`, `RN-038`.

### 7.4 Sensitive variable

![Sensitive variable](../design-system/prototipos/req-0002-0006/req-0004-sensitive-variable.png)

*Variation:* `sensitive-variable` — Covers `CA-032`, `CA-033`; `RF-015`, `RN-036`.

### 7.5 Attribution and reproduction

Prototypes created in Google Stitch (project `17501169541575151351`, design system `assets/canvas_node_node_8465174660404502126`). Reproduction instructions for collaborators are in [Visual standard §19](../design-system/padrao-visual.md#19-protótipos-de-requisitos-req-0002req-0006--google-stitch). The prototype manifest is [manifest.json](../design-system/prototipos/req-0002-0006/manifest.json).

All REQ-0004 variations in the manifest have status `local-only`: local HTML prototypes were rendered via Playwright (1440×900) as evidence. The PNG files in `docs/design-system/prototipos/req-0002-0006/` are the authoritative local artifacts for this documentation set.

## 8. Quality Requirements (Business Language)

* **Determinism:** variables are written in a stable order so opening and saving without edits produces no difference in the stored collection.
* **Privacy:** for a sensitive variable the shared collection file stores only the name, the sensitive flag and an empty value. The value is stored in a local file next to the collection (`collections/<slug>.local.toml`), which the ignore file written by the workspace setup already excludes through `*.local.toml` (`wizard.rs:255-259`). The activity trail masks the value. A user who clones the repository must fill the value locally.
* **Reliability:** disabling or editing a variable never leaves a half-written collection file; the previous valid set survives a failed write.
* **Compatibility:** Adding variables to a collection document is a format change. Whether it raises the collection schema version or is written only when variables exist is decided in the specification and the data dictionary, following the compatibility rule of REQ-0001 (`req-0001:342`).
* **Accessibility:** every label and warning comes from the translation catalogs and every state uses a token and a non-colour cue, in all four languages and three appearance modes.

## 9. Business and Operational Risks (Local Slice)

| ID | Business / Operational Risk | Probability | Impact | Agreed Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| RSK-10 | A collection variable is mistaken for an environment variable and the wrong value is sent | Medium | High | The variables of the active collection are shown in their own area and the resolution rule is explicit (`RN-033`, `RN-034`, `CA-023`) |
| RSK-11 | A disabled value is still substituted and exposes a draft value in a shared request | Medium | Medium | Disabled variables are treated as absent and reported as missing (`RN-035`, `CA-021`) |
| RSK-12 | A sensitive collection value is committed with the collection | Medium | High | For a sensitive variable the shared collection file stores only the name, the sensitive flag and an empty value; the value is stored in the local file next to the collection (`collections/<slug>.local.toml`), which the ignore file written by the workspace setup already excludes through `*.local.toml` (`wizard.rs:255-259`); the activity trail masks the value (`RN-036`, `CA-032`) |
| RSK-19 | Sensitive values are absent after cloning | High | Medium | The variables area marks sensitive variables that have no local value and explains how to fill them (`RN-036`; owner `implementer`) |

## 10. Function Point Analysis (APF) — Optional

*N/A — function point counting was not requested for this requirement.*

## 11. Related Artifacts

* **Baseline business requirement:** [REQ-0001 — REST Client MVP](req-0001-rest-client-mvp.md)
* **Baseline data dictionary:** [DID-REQ-0001 — Persisted documents](did/did-req-0001.md)
* **Documentation index:** [docs/README.md](../README.md)
* **Project constitution:** [constituicao.md](../constituicao.md)
* **Visual standard:** [padrao-visual.md](../design-system/padrao-visual.md)
* **Repository governance:** [AGENTS.md](../../AGENTS.md)
* **Planned technical specification:** `spec/req-0004-collection-variables.spec` — to be produced before implementation
* **Planned executable contract:** `contract/contract-0004-collection-variables.md` — to be produced before implementation

## 12. Client / Stakeholder Approval

| Name | Role | Decision | Date | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Rodrigo Araujo Barbosa | Repository owner / product owner | Pending | — | Approval pending; the variable model of `RN-034` was confirmed by the user on 03/12/2026 and is recorded in the Clarification Log |

## 13. Change History and Clarification Log

### 13.1 Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial business requirement for collection variables with an individual enable and disable switch |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Review corrections (review of REQ-0002..REQ-0006): `RN-034` states that collection variables are the only variables of the application and that environments do not define variables (user decision D3); `CA-023` rewritten for the single variable source; `RN-035` and `CA-021` report a disabled variable as `disabled`, distinct from `missing`; `RN-036`, section 5.4, section 8 and `RSK-12` follow the local-file rule for sensitive values (user decision D4), with the new `CA-032`; `RF-015` extended with the dedicated variables area of the workbench, with the new `CA-033`; the compatibility statement of section 8 is opened as a decision for the specification; `RSK-19` added; `verified` block corrected to pending user verification |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Integrated Google Stitch prototype PNGs for all documented variations; ASCII wireframes replaced; reproduction/attribution recorded |

### 13.2 Clarification Log (Scope and Business)

| Date | Question | Answer | Status (Resolved/Pending) | Origin (Creation/Implementation/Convergence) | Impact on the Requirement |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 03/12/2026 | Are these the environment variables of `REQ-0001`? | No. Environment variables belong to a workspace environment; these belong to one collection and are shown in a separate area. | Resolved | Creation | Section 2.2; `RN-033`, `CA-023` |
| 03/12/2026 | Who can create and toggle the variables? | The API consumer inside the owning collection; the team lead sees them through version control but never sees a clear-text sensitive value. | Resolved | Creation | Section 3 |
| 03/12/2026 | What happens when a variable is disabled? | Its value stays stored and visible but is not substituted; the placeholder stays literal and is reported as missing, and the request is still sent. | Resolved | Creation | `RN-035`; `CA-021` |
| 03/12/2026 | Which value wins when a collection and an environment share a name? | Neither. Since the user decision of 03/12/2026 (row "Where do the variables of the application live?") collection variables are the only variables of the application and environments do not define variables, so the equal-name case does not exist (`RN-034`). | Resolved | Creation | `RN-034`; `CA-023`; Section 12 |
| 03/12/2026 | Is the stored field defined here? | No. The collection document needs a new variable section; field names and defaults are deferred to the specification and the data dictionary. | Pending (not blocking) | Creation | Section 5.4 |
| 03/12/2026 | Do collection variables introduce a new placeholder syntax? | No. The `{{NAME}}` syntax, the unresolved warning and the non-blocking send of `REQ-0001 · RF-005` are reused without change. | Resolved | Creation | `RF-017`; `RN-035` |
| 03/12/2026 | Are sensitive values masked? | Yes, with the same rule as `REQ-0001 · RN-012`: masked in the trail, never in the transmitted request. | Resolved | Creation | `RN-036`; Section 8 |
| 03/12/2026 | Which quality constraints apply? | Deterministic order, versioned schema, translation catalogs and semantic tokens; no hard-coded colour or inline text. | Resolved | Creation | Section 8; `REQ-0001 · RF-009`, `REQ-0001 · RN-022` |
| 03/12/2026 | How are the acceptance criteria verified? | By `CA-021`..`CA-023`, exercised in the specification through interpolation tests plus a browser observation of the two separate areas. | Resolved | Creation | Section 6 |
| 03/12/2026 | Why does numbering start at `RF-015` / `RN-033` / `CA-021`? | To continue the identifiers of `REQ-0003` and keep them unique across the set; every tag still carries the `req-XXXX` prefix. | Resolved | Creation | Whole document; traceability only |

**Clarification coverage (8/8):** scope → rows 1 and 6; actors and permissions → row 2; business rules → rows 3 and 4; data → row 5; integrations → row 6 and row 7; exceptions and edges → row 3; non-functional requirements → row 8; acceptance criteria → row 9. Row 10 records the numbering decision.
