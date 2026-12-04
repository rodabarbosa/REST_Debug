---
type: req
title: "REQ-0001 — REST Client MVP"
description: "Business requirement for the first usable version of the REST Debug desktop client: guided setup, workspaces, collections, environments, request sending, activity log and version-control bridge."
resource: "./req-0001-rest-client-mvp.md"
tags: [requirement, business, mvp]

sources:
  - type: document
    label: "Project README — product vision, stack and roadmap"
    url: "../../README.md"
  - type: document
    label: "Repository governance rules"
    url: "../../AGENTS.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-02T11:55:34Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T11:55:34Z"
  method: "inspection of the product roadmap and repository governance"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "req-0001"
  title_pt: "REST Client MVP"
  version: 1.4.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "04/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  spec_ref: "spec/req-0001-rest-client-mvp.spec"
  coverage_clarification: "8/8"
  cross_artifact_status: "APROVADO"
  quality_checklist: "APROVADO"
  risk_recorte: ["RSK-01", "RSK-02", "RSK-03", "RSK-04", "RSK-05"]
  apf: "N/A — function point counting was not requested"
---

# REQ-0001 — REST Client MVP

> **Audience note:** this document describes **what is delivered** and **why**, in business language, for stakeholder review and approval. The implementation detail lives in the technical specification (`req-0001-rest-client-mvp.spec`) and in the executable contract (`contract-0001-rest-client-mvp.md`).
>
> **Source basis:** the product roadmap maintained locally in the repository (`temp/project.md`, not versioned), the project README and the repository governance rules. Every capability below is traceable to one of those sources.

## 1. Intent and Motivation (Why)

* **Problem or opportunity:** people who work with web APIs today keep their requests, their per-stage addresses and their credentials scattered across text editors, shell history and browser tabs. Every environment switch means rewriting addresses and tokens by hand, and every failure means guessing what was actually sent because the trail was never recorded.
* **Expected outcome:** one desktop application where a request is defined once and reused across environments, where the exact bytes sent and received are always inspectable, and where the whole collection can be shared with the team through version control without leaking credentials.
* **Success indicator:** a developer installs the application, completes the guided setup, defines one request against a local server, sends it, reads the answer and the activity trail, and then commits the work — without writing a single script and without the help of another person.

## 2. Scope

### 2.1 In scope

* A guided first-run experience that asks where the work is stored, whether version control is wanted, which addresses are used and what the first workspace is called.
* A first workspace created with an initial environment and the ability to create further workspaces later without disturbing the existing ones.
* Collections of requests, where each request carries a method, an address, query parameters, headers and an optional body.
* Several environments per workspace, each holding named values, with one environment active at a time.
* Placeholder substitution in addresses, query parameters, headers and bodies, with missing values reported as warnings instead of blocking the request.
* Sending a request in the background with a time limit, and capturing the status, the elapsed time, the response headers and the response body.
* An activity log that records what went out and what came back, with the ability to clear, filter and copy it.
* A bridge to the version-control system for status, commit, download and upload of the stored collection.
* Light, dark and system appearance driven by shared colour definitions, and the interface text available in English, Portuguese, Spanish and Italian.

### 2.2 Out of scope

The following are explicitly **not** part of this delivery:

* gRPC and SOAP/WSDL transports.
* Importing OpenAPI/Swagger or WSDL descriptions.
* A history of previously sent requests.
* A cookie jar or any cookie management.
* Ready-made authentication helpers (OAuth flows, token generation, credential storage).
* Generating request templates from an API description.
* Packaging, signing and the release pipeline.

These are tracked separately in the project roadmap and will be described in their own requirements.

## 3. Actors and Profiles Involved

| Profile / Actor | Role in the process | Business permissions and restrictions |
| :--- | :--- | :--- |
| **API consumer (developer)** | Defines requests, sends them, reads answers and the activity trail | Works only with the workspaces registered on the machine; sees the real value of the sensitive variables he owns |
| **Team lead** | Shares the collection with the team through version control | Sees the structure of the collection; never sees the real credential values, which are masked in the log and kept out of the shared repository |
| **Application itself** | Prepares the data folder on first use and keeps the stored files consistent | May create the data folder and its ignore file only after the user authorizes it; never overwrites an existing configuration on its own |

## 4. Functional Flow (User View)

1. The user opens the application for the first time and is guided step by step: choose the data folder, decide about version control, list the addresses that are used, name the first workspace.
2. The application prepares the data folder, creates the first workspace with a starting environment, and remembers it.
3. The user creates a collection, adds a request, fills in the address using placeholders such as `{{BASE_URL}}`, adds headers and, when needed, a body.
4. The user picks the environment that matches the stage they are testing and sends the request.
5. The application shows the status, the elapsed time, the headers and the body, and fills the activity trail with the outgoing and incoming entries.
6. The user copies what they need from the activity trail, commits the change, and shares it with the team.

## 5. Functional Requirements and Business Rules

### 5.1 Functional Requirements

* **RF-001 — Guided first run:** on the first start the application guides the user through the choice or creation of the data folder, the optional version-control setup (skip, use an existing repository, or initialize a new one with a remote address and a branch), the registration of the initial addresses, and the creation of the first workspace together with its initial environment.
* **RF-002 — Workspace management:** the user can list the workspaces, switch between them and add more of them; the active workspace is remembered and each workspace keeps its own collections and environments.
* **RF-003 — Collections and requests:** a collection holds requests; each request carries a stable identifier, a name, a method, an address, query parameters that can be enabled or disabled individually, a set of headers, and a body of one of the four supported kinds; the order shown to the user is preserved by the stored files.
* **RF-004 — Environments and variables:** each workspace holds several environments; the active environment is selectable; every variable has a name, a value and a flag that marks it as sensitive.
* **RF-005 — Variable substitution:** placeholders written as `{{VARIABLE_NAME}}` are replaced in the address, in the query parameters, in the headers and in the body; a placeholder with no matching variable stays exactly as written and is reported as a warning; sensitive values are replaced by `***REDACTED***` in the activity trail only.
* **RF-006 — Sending a request:** a request is sent in the background with a time limit; the application captures the status, the elapsed time in milliseconds, the response headers and the response body; an answer whose content is structured is displayed formatted.
* **RF-007 — Activity trail:** the trail records structured outgoing and incoming entries, each with a timestamp, a direction, the details, the elapsed time and, when applicable, the error; the user can clear it, filter it and copy from it.
* **RF-008 — Version-control bridge:** the user can see the status of the stored collection, record a commit, download the changes and upload them; the operations use the version-control program installed on the machine and run on the stored work folder; failures are reported as readable errors and never freeze the window.
* **RF-009 — Appearance and languages:** the application offers light, dark and system appearance driven by shared colour definitions rather than colours written directly in the screens; every visible text comes from the translation catalogs for English, Portuguese, Spanish and Italian, and a missing translation falls back to English.

### 5.2 Business Rules

* **RN-001:** the guided first run appears only when no usable configuration exists; an existing configuration is never overwritten without an explicit action by the user.
* **RN-002:** the data folder is created when it is missing if the user allows it; a path that points to a file instead of a folder is refused.
* **RN-003:** the version-control step is optional; choosing to skip it must not create any repository.
* **RN-004:** every registered address must be absolute and start with `http://` or `https://`.
* **RN-005:** every workspace has an identifier and a folder of its own; adding a workspace never removes or alters the ones that already exist.
* **RN-006:** the selected workspace is remembered and restored on the next start.
* **RN-007:** collections, environments and requests belong to exactly one workspace and are never visible from another.
* **RN-008:** a request keeps the same identifier when it is renamed or reordered.
* **RN-009:** saving one collection rewrites only that collection's file; every other file of the workspace keeps its exact content.
* **RN-010:** a query parameter can be switched on and off individually; a switched-off parameter is not sent.
* **RN-011:** a request body has exactly one kind: none, structured text, raw text or form fields.
* **RN-012:** a value flagged as sensitive is replaced by `***REDACTED***` in the activity trail and never in what is transmitted.
* **RN-013:** an unresolved `{{PLACEHOLDER}}` stays exactly as written and is reported as a warning; it never prevents the request from being sent.
* **RN-014:** a request is sent in the background under a time limit; the window stays usable while it runs.
* **RN-015:** the captured answer records the status, the elapsed time, the response headers and the response body.
* **RN-016:** an answer whose content is structured is displayed formatted; any other answer is displayed exactly as received.
* **RN-017:** the activity trail records one outgoing entry before the request leaves and one incoming entry after the answer arrives, even when the request fails.
* **RN-018:** the activity trail can be cleared, filtered and copied.
* **RN-019:** a version-control failure is reported as a readable, structured error and never blocks the window.
* **RN-020:** sensitive values and machine-local overrides are excluded from version control by the ignore file produced during the guided first run.
* **RN-021:** every visible text comes from the translation catalogs; a missing translation falls back to English.
* **RN-022:** every colour comes from a shared semantic definition; no screen hard-codes a colour.

## 6. Acceptance Criteria (Gherkin)

### CA-001 — Guided first run creates the data folder and is not repeated
```gherkin
Given that the chosen data folder is empty
When the user finishes the first-run wizard
Then the data folder contains the global configuration file, the first workspace folder with the workspace metadata file and the initial environment file
And when the wizard is run again over the same folder, the application recognises the existing configuration and recreates no workspace and duplicates none
```

### CA-002 — Workspaces are added, listed and switched without loss
```gherkin
Given that a workspace exists with its collections and its environments
When the user adds a second workspace
Then both workspaces appear in the list
And the content of the first workspace remains intact
And the active workspace is written and restored on the next start
```

### CA-003 — Requests keep their identity, order and definition
```gherkin
Given that a collection contains two requests
When the user edits a request, reorders the collection, disables a query parameter and saves
Then the collection file reflects the new name, the new order, the disabled parameter and the chosen body
And the identifier of the request remains the same
```

### CA-004 — Environments hold named values and one is active
```gherkin
Given that a workspace has two environments
When the user changes the active environment and edits the value of a variable
Then the active environment becomes the new one
And the new value is written only in the file of the changed environment
And the sensitive flag of the variable is preserved
```

### CA-005 — Placeholders are replaced and missing ones are reported
```gherkin
Given that the active environment defines the variable A and does not define the variable B
When a request uses the text {{A}}/{{B}}
Then the value of A is used in place of the placeholder
And the text {{B}} remains exactly as written
And the variable B is reported as missing
And the request is still sent
```

### CA-006 — The answer is captured and failures keep the trail
```gherkin
Given that a request is sent to a local test server
When the response is received
Then the status, the elapsed time in milliseconds, the response headers and the response body are presented
And a response with structured content is presented formatted
And when the destination refuses the connection, the error entry is recorded without losing the outgoing entry
```

### CA-007 — The activity trail is structured, filterable and redacted
```gherkin
Given that a request was sent using a sensitive value
When the user opens the activity trail
Then the outgoing entry shows the sensitive value replaced by ***REDACTED***
And the value actually sent is not altered by that substitution
And the trail can be cleared, filtered and copied
```

### CA-008 — Version-control failures are structured
```gherkin
Given that the working folder is not a valid repository
When the user asks for the version-control state
Then the operation returns the structured error "not a repository"
And when the user tries to record a change without a message
Then the operation returns the structured error "empty message"
And the window remains usable in both cases
```

### CA-009 — The interface builds and all four languages are complete
```gherkin
Given that the project was assembled according to the specification
When the type check and the interface build are executed
Then both finish without error
And the four translation catalogs contain the same set of keys
And a key missing from one catalog falls back to the English text
```

### CA-010 — The guided first run refuses invalid input
```gherkin
Given that the user enters an address that does not start with http:// or https://
When the wizard tries to advance
Then the operation is refused with the invalid address identified
And no file is written
```

### CA-011 — Saving one collection leaves the other files untouched
```gherkin
Given that a workspace has two collections and two environments
When one of the collections is saved
Then only the file of that collection changes content
And the remaining files keep the same content
And no temporary file is left in the folder
```

### CA-012 — A request that exceeds the time limit is reported
```gherkin
Given that a destination does not answer within the configured time limit
When the user sends a request to it
Then the operation ends with an error event
And the elapsed time is recorded
```

### CA-013 — Colours come from shared definitions
```gherkin
Given that the interface code of the application
When the screens are inspected for colours written directly
Then no hard-coded colour is found
And every colour used comes from the shared theme definitions
```

### CA-014 — Workspaces are isolated from one another
```gherkin
Given that two workspaces have collections with the same name
When the user switches between them
Then each workspace shows only its own collections and its own environments
And no collection of one workspace appears in the other
```

## 7. Wireframe / Visual Experience (ASCII)

### 7.1 Guided first run

![REQ-0001 — Guided first run](../design-system/prototipos/req-0001/req-0001-guided-first-run.png)

*Figure 7.1 — Guided first run (Step 2 of 5: Data folder). Covers CA-001, CA-010; RF-001.*

### 7.2 Workbench

![REQ-0001 — Workbench](../design-system/prototipos/req-0001/req-0001-workbench.png)

*Figure 7.2 — Workbench with collections, request, answer and activity trail. Covers CA-003, CA-005, CA-006, CA-008; RF-003, RF-005, RF-006, RF-007.*

### 7.3 Setup summary

![REQ-0001 — Setup summary](../design-system/prototipos/req-0001/req-0001-setup-summary.png)

*Figure 7.3 — Review and create summary. Covers CA-001; RF-001.*

Prototypes created in Google Stitch (project `17501169541575151351`, design system `assets/canvas_node_node_8465174660404502126`) for the wireframe variations documented in this requirement. Each variation has its own image. Reproduction instructions and traceability: [Visual standard §19](../design-system/padrao-visual.md#19-protótipos-de-requisitos-req-0002req-0006--google-stitch) and [manifest-req-0001.json](../design-system/prototipos/req-0001/manifest-req-0001.json). Status: local-only (Playwright-rendered from HTML; no Stitch screen download evidence).

## 8. Quality Requirements (Business Language)

* **Performance:** a request sent to a responsive destination must return its answer within the time limit configured by the user; the window must remain usable for the whole duration.
* **Responsiveness:** no screen may become unresponsive for more than one second while a request or a version-control operation is running.
* **Portability:** the same behaviour and the same stored format must hold on Windows and on Linux.
* **Reliability:** an interrupted write must never leave a stored file half-written; the last valid version of the file must survive.
* **Determinism:** opening a stored collection and saving it without any change must not alter the file, so that shared work produces readable differences only.
* **Privacy:** sensitive values are visible only on the machine that owns them; they are masked in the activity trail and excluded from the shared repository.
* **Compatibility:** every stored file carries a version marker, so a future release can migrate the data of previous versions.
* **Accessibility:** every visible text comes from the translation catalogs and every colour from the shared definitions, so the interface stays readable in all four supported languages and in all three appearance modes.

## 9. Business and Operational Risks (Local Slice)

| ID | Business / Operational Risk | Probability | Impact | Agreed Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| RSK-01 | Credentials leak into the shared repository through a committed environment file | Medium | High | Sensitive values are masked in the activity trail (RN-012) and the ignore file produced during the first run excludes machine-local overrides (RN-020) |
| RSK-02 | A long or unreachable request leaves the window frozen | Medium | High | Requests run in the background under a time limit and version-control operations run off the interface thread (RN-014, RN-019) |
| RSK-03 | A stored file is corrupted by an interrupted write and the user loses work | Low | High | Every file is written atomically; the previous valid file survives a failed write (Reliability) |
| RSK-04 | Two people editing the same shared collection overwrite each other's work silently | Medium | Medium | One file per collection and stable identifiers keep differences readable and narrow (RN-008, RN-009) |
| RSK-05 | A missing translation leaves the interface partly untranslated | Medium | Low | Missing keys fall back to English and the four catalogs are verified to carry the same key set (RN-021, CA-009) |

## 10. Function Point Analysis (APF) — Optional

*N/A — function point counting was not requested for this requirement.*

## 11. Related Artifacts

* **Technical specification:** [`spec/req-0001-rest-client-mvp.spec`](spec/req-0001-rest-client-mvp.spec)
* **Executable contract:** [`contract/contract-0001-rest-client-mvp.md`](contract/contract-0001-rest-client-mvp.md)
* **Data dictionary of the stored documents:** [`did/did-req-0001.md`](did/did-req-0001.md)
* **Interface command contract:** [`api/api-req-0001.md`](api/api-req-0001.md)
* **Cross-artifact analysis:** [`analise/analise-req-0001.md`](analise/analise-req-0001.md)
* **Quality checklist:** [`checklist/checklist-req-0001.md`](checklist/checklist-req-0001.md)
* **Architecture and technology stack:** [`../architecture-tech-stack.md`](../architecture-tech-stack.md)
* **Project constitution:** [`../constituicao.md`](../constituicao.md)
* **Repository governance rules:** [`../../AGENTS.md`](../../AGENTS.md)
* **Project README:** [`../../README.md`](../../README.md)

### 11.1 Architecture decision records

The architectural decisions that serve this requirement are recorded one per file in the decision-record series. The table names, for each decision, the requirement identifiers it serves. The mapping is documentation traceability only: no identifier, no wording and no count of this requirement is changed by it.

The visual standard that serves `RF-009` and `RN-022` is recorded in [the visual standard](../design-system/padrao-visual.md), which defines the semantic tokens, the type scale, the spacing scale and the component states. It is documentation traceability only: no identifier, wording or count of this requirement is changed by it.

| Decision | Architectural decision | Requirement identifiers served |
| :--- | :--- | :--- |
| [ADR-0001 — Vertical slice organisation and one-way dependency direction](../decisions/0001-vertical-slice-organisation.md) | The codebase is organised as vertical slices and the dependency points in one direction only, from the interface to the desktop commands to the domain core | `req-0001 · RF-003 · RN-007 · RN-009` |
| [ADR-0002 — TOML persistence under a user-chosen data root](../decisions/0002-toml-persistence.md) | The stored documents are plain-text TOML files, replaced atomically and carrying a `schema_version`, under a data root the user chooses during the first run | `req-0001 · RF-001 · RF-002 · RN-002 · RN-005 · RN-006 · RN-009 · RN-020` |
| [ADR-0003 — Transport and TLS posture](../decisions/0003-transport-and-tls.md) | Plain HTTP over TLS provided by a pure-Rust stack; no native TLS dependency and no proxy support | `req-0001 · RF-006 · RN-013 · RN-014 · RN-015` |
| [ADR-0004 — The desktop shell security model](../decisions/0004-desktop-shell-security-model.md) | The shell exposes no additional capability, restricts the content security policy, masks secrets only in the activity trail and confines every path to the data root | `req-0001 · RF-004 · RF-008 · RN-012 · RN-019 · RN-020 · RN-022` |
| [ADR-0005 — Execution model: the runner controller and the activity trail](../decisions/0005-execution-model-runner-and-trail.md) | The request runs in the background under an asynchronous runner controller, and the trail records one outgoing and one incoming entry per request | `req-0001 · RF-006 · RF-007 · RN-013 · RN-014 · RN-015 · RN-017 · RN-018` |
| [ADR-0006 — The frontend adapter boundary and the mock adapter](../decisions/0006-frontend-adapter-boundary.md) | The interface talks to a typed adapter that has a desktop-backed implementation and a stand-in one, so the same interface runs in a plain browser | `req-0001 · RF-009 · RN-021 · RN-022` |

## 12. Client / Stakeholder Approval

| Name | Role | Decision | Date | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Rodrigo Araujo Barbosa | Repository owner / product owner | Approved | 04/12/2026 | Approved by the user in chat (04/12/2026) after REQ-0001 prototype images were integrated; spec documents requested/created. |

## 13. Change History and Clarification Log

### 13.1 Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial business requirement for the REST client MVP |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Relative links to the correlated artifacts corrected to resolve from the document's own directory, following the documentation validator report |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Synchronised with the foundation scaffold: the two documentation decisions of this wave — the strict-JSON traceability exemption and the two-clause reading of `CA-009` — recorded in the Clarification Log. The scope, the rules and the acceptance criteria of the requirement are unchanged and no criterion was weakened |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Convergence with the architecture decision records: Section 11.1 maps each of the six decisions of issue #2 to the requirement identifiers it serves. The scope, the wording and the count of the identifiers are unchanged and no acceptance criterion was altered |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Linked the visual standard from Section 11.1 for `RF-009` and `RN-022`; no identifier, rule or acceptance criterion was changed |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.3.0 | Review of REQ-0002..REQ-0006 recorded in the Clarification Log: the decision of 03/12/2026 that collection variables become the only place of variables of the application, with the revision of this requirement pending; the repository address versioned in the workspace document, where an embedded credential would be committed; and the absence of a functional rule and an acceptance test for the deletion of collections and environments. No functional requirement, business rule or acceptance criterion of this document was rewritten |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.4.0 | Integrated REQ-0001 prototype PNGs (7.1-7.3) replacing ASCII wireframes; recorded user approval in §12; no RF/RN/CA semantics changed. |

### 13.2 Clarification Log (Scope and Business)

| Date | Question | Answer | Status (Resolved/Pending) | Origin (Creation/Implementation/Convergence) | Impact on the Requirement |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 02/12/2026 | In which language is the requirement written? | English. The repository governance rules require all project documentation in English and they take precedence over the documentation-skill default. | Resolved | Creation | Whole document; language only |
| 02/12/2026 | Which transports are part of the first delivery? | Only plain web requests. gRPC and SOAP/WSDL are excluded and stay in the roadmap. | Resolved | Creation | Section 2.2; RF-006 |
| 02/12/2026 | Is a request history part of the first delivery? | No. The activity trail shows the current session only and is not persisted. | Resolved | Creation | Section 2.2; RF-007 |
| 02/12/2026 | Are authentication helpers included? | No. Sensitive values are stored as ordinary environment variables flagged as sensitive. | Resolved | Creation | Section 2.2; RF-004, RF-005 |
| 02/12/2026 | Must the interface run outside the desktop shell? | Yes, as a verification condition: the interface must be runnable in a plain browser against a stand-in data source so it can be inspected without the desktop shell. It does not change what the user sees. | Resolved | Creation | RF-009; acceptance criteria of the technical specification |
| 02/12/2026 | Where does the application store its data by default? | The user always chooses the folder during the guided first run. The per-user configuration location only remembers which folder was chosen and never appears in the acceptance criteria, so the default does not affect the acceptance. | Resolved | Creation | RN-001, RN-002; CA-001 |
| 02/12/2026 | Is the function point count required? | No. The section is kept as an explicit non-applicable statement. | Resolved | Creation | Section 10 |
| 02/12/2026 | Which approval is outstanding? | Formal client approval is still pending; it does not change the scope, the rules or the acceptance criteria, so it does not block the readiness gate. | Pending (not blocking) | Creation | Section 12 |
| 02/12/2026 | Can the traceability tag `req-0001 · RF/RN` be applied to the strict-JSON artifacts (`package.json`, `src-tauri/tauri.conf.json` and the four translation catalogs)? | No. Strict JSON cannot carry comments, so the exemption is registered canonically in the contract, Section 2.6, and the affected traceability rows point to it. No sidecar file is created. Every other file keeps its inline tag. | Resolved | Implementation | None. The requirement's scope, rules and acceptance criteria are unchanged; the decision affects documentation traceability only. |
| 02/12/2026 | How are the two clauses of `CA-009` satisfied together — the four catalogs carrying an identical key set, and the browser observing the English text for a key absent from a catalog? | The static `npm run check:i18n` check covers the identical key set. The second clause is observed at runtime: the browser test loads a catalog that lacks one key — served through Playwright route interception, without modifying the versioned catalogs — and asserts the English text is shown. | Resolved | Implementation | None. The criterion is satisfied as written; its text, command and failure condition are unchanged and no acceptance criterion is weakened. |
| 02/12/2026 | Where is the link between the requirement and the architecture decisions? | In Section 11.1, which maps each of the six decision records to the requirement identifiers it serves; no identifier, rule or acceptance criterion is altered | Resolved | Convergence | Section 11.1; documentation traceability only |
| 02/12/2026 | Where is the visual standard that serves the theming requirement? | In `docs/design-system/padrao-visual.md`, indexed from the documentation root and linked from Section 11.1; it governs `RF-009` and `RN-022` without changing any identifier, rule or acceptance criterion | Resolved | Convergence | Section 11.1; documentation traceability only |
| 03/12/2026 | Where do the variables of the application live? | User decision of 03/12/2026, verbatim: "crie variaveis apenas por colletion" and "o usuário deverá cria-la na collection. deve ser facil e localizar, incluir ou alterar esta variavel na UI". Confirmed with the option "Só variáveis de collection (Recomendado)": collection variables become the only place of variables of the application and environments stop defining variables. Affected items: `RF-005` and every rule that resolves, masks or persists variables through environments (`RF-004`, `RN-012`, `RN-020`, `CA-004`, `CA-005`, `CA-007`, `CA-011`, `CA-014`), the base address variable seeded by the setup (`wizard.rs:106`, `wizard.rs:125`) and the environment commands of the interface command contract. This requirement is revised in a later step and the already implemented environment parts are adapted in a later implementation wave, outside the review fix of 03/12/2026. Owner: `writer`. | Accepted — revision pending | Review of REQ-0002..REQ-0006 | `RF-004`, `RF-005`, `RN-012`, `RN-020`; Sections 7.2 and 7.3 |
| 03/12/2026 | Is a credential embedded in the repository address excluded from version control? | No. The setup stores the repository address in the workspace document (`wizard.rs:233-248`) and `remote_url` is serialized whenever it is set (`workspace.rs:351-352`), so the address is versioned and an embedded credential would be committed. The ignore file written by the setup contains only `*.local.toml` and `.env.local` (`wizard.rs:255-259`). Owner: `implementer`. | Open | Review of REQ-0002..REQ-0006 | `RF-001`, `RF-008`, `RN-020`; `RSK-01` |
| 03/12/2026 | How are collections and environments deleted? | Deletion of collections and environments has no functional rule and no acceptance test in this requirement. Owner: `writer`. | Open | Review of REQ-0002..REQ-0006 | `RF-002`, `RF-003`; Section 6 (no criterion) |
| 04/12/2026 | Is REQ-0001 approved after prototype integration? | User approved REQ-0001 in chat (04/12/2026) after prototype images were integrated and requested spec document creation. | Resolved | User chat (04/12/2026) | Section 12; no RF/RN/CA semantics changed |
