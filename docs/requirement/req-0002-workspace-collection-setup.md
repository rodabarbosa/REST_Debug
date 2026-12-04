---
type: req
title: "REQ-0002 — Workspace and version-control setup for collection persistence"
description: "Business requirement for the guided configuration that binds a workspace and a version-control repository to the collections, and makes that binding visible to the user."
resource: "./req-0002-workspace-collection-setup.md"
tags: [requirement, business, workspace, version-control, persistence]

sources:
  - type: document
    label: "Documentation index — conventions and current set scope"
    url: "../README.md"
  - type: document
    label: "Project README — product vision and roadmap"
    url: "../../README.md"
  - type: document
    label: "Repository governance rules — language and traceability"
    url: "../../AGENTS.md"
  - type: document
    label: "REQ-0001 — baseline wizard, workspaces and version-control bridge"
    url: "req-0001-rest-client-mvp.md"
  - type: document
    label: "Visual standard — semantic tokens and state model"
    url: "../design-system/padrao-visual.md"
  - type: document
    label: "Project constitution"
    url: "../constituicao.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-03T12:00:00Z"

verified:
  by: "Pending user verification"
  timestamp: "2026-12-04T01:09:00Z"
  method: "Review corrections applied by the documentation agent; user verification pending (section 12)"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "req-0002"
  title_pt: "Configuração de workspace e controle de versão para coleções"
  version: 1.2.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "03/12/2026"
  updated: "03/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule."
  spec_ref: "spec/req-0002-workspace-collection-setup.spec"
  spec_status: "planned — out of scope of this documentation delivery"
  coverage_clarification: "8/8"
  cross_artifact_status: "PENDENTE — specification and executable contract to be produced before implementation"
  quality_checklist: "PENDENTE — checklist to be produced with the specification"
  risk_recorte: ["RSK-06", "RSK-07", "RSK-18"]
  apf: "N/A — function point counting was not requested"
---

# REQ-0002 — Workspace and version-control setup for collection persistence

> **Audience note:** this document states **what is delivered** and **why**, in business language, for review and approval. Implementation detail belongs to the technical specification and to the executable contract, both produced in a later step.
>
> **Source basis:** the direct user request of 03/12/2026 — item 1, "wizard to configure the workspace and git so collections persist" — cross-checked against [REQ-0001](req-0001-rest-client-mvp.md), which already defines the guided first run (`RF-001`) and the version-control bridge (`RF-008`). This requirement details the user-visible result of those capabilities; it does not replace or weaken them.

## 1. Intent and Motivation (Why)

* **Problem or opportunity:** a user who defines requests needs confidence that the work is stored in a known place, attached to a known workspace, and recoverable through version control. When that binding is implicit, the user cannot tell where a collection went or whether a change was committed.
* **Expected outcome:** a guided setup asks for the workspace and the version-control choice up front, then the collection area always shows which workspace and repository hold the current collections.
* **Success indicator:** a new user completes setup, creates a collection, sees it listed under the chosen workspace, confirms the repository state, and can return after restarting the application to find the same collection in the same place.

## 2. Scope

### 2.1 In scope

* A guided setup step that chooses or names the workspace that will hold the collections.
* A version-control choice for that workspace: skip, use an existing repository, or initialize a new one with a remote address and a branch.
* A visible confirmation of the active workspace, the repository state and whether the collection change is saved.
* Re-entry into the setup from the workbench so the binding can be reviewed without recreating the workspace.

### 2.2 Out of scope

* A second implementation of the first-run wizard — [REQ-0001](req-0001-rest-client-mvp.md) `RF-001`, `RN-001`..`RN-004` and `CA-001`, `CA-010` remain the single source for folder creation and input validation.
* A second implementation of the commit, pull and push operations — `REQ-0001` `RF-008` and `CA-008` remain the source for those operations and their structured errors.
* Automatic commits, branch switching, merge conflict resolution and credential management.
* Per-collection variables, response examples and documentation content; they are covered by [REQ-0004](req-0004-collection-variables.md), [REQ-0006](req-0006-saved-response-examples.md) and [REQ-0005](req-0005-workbench-documentation-sidepanel.md).
* Deletion of collections and environments is not covered by any requirement. The commands exist in `REQ-0001` without a functional rule or acceptance test; this is recorded as a `REQ-0001` pendência.

## 3. Actors and Profiles Involved

| Profile / Actor | Role in the process | Business permissions and restrictions |
| :--- | :--- | :--- |
| **API consumer (developer)** | Chooses the workspace and the version-control mode during setup | May skip version control entirely; sees the real value of the sensitive remote address he owns |
| **Team lead** | Reuses the shared collection through the repository | Sees the collection structure and repository state; never sees the clear-text secret values |
| **Application itself** | Applies the setup and reports the resulting state | May create the workspace folder and the ignore file only after the user authorizes it; never overwrites an existing configuration on its own |

## 4. Functional Flow (User View)

1. The user opens the application and the setup asks where the collections live, which workspace holds them and whether version control is used.
2. The user names the workspace, picks the version-control mode and confirms.
3. The application creates or selects the workspace and shows the collection area bound to it.
4. The user creates a collection. The workbench header shows the workspace name and the repository state.
5. On a later start, the application restores the same workspace and repository context; the collection is still listed.

## 5. Functional Requirements and Business Rules

### 5.1 Functional Requirements

* **RF-010 — Guided workspace and version-control binding:** the setup lets the user choose or name the workspace that holds the collections and choose the version-control mode for it — skip, existing repository or new repository with a remote address and a branch — and applies the choice when the user confirms. It reuses the first-run flow of `REQ-0001 · RF-001` and the bridge of `REQ-0001 · RF-008`.
* **RF-011 — Persistence state visibility:** the workbench shows the active workspace, whether version control is active for it, and the collection persistence state as one of four values: `unsaved changes` (an edit was made and not saved), `saved, not committed` (saved; the repository reports changes for the collection file), `committed` (no pending changes for the collection file), and `version control unavailable` (git is missing or the folder is not a repository). The indicator refreshes immediately after every edit, save and version-control operation.
* **RF-022 — Re-enter the setup from the workbench:** the user can reopen the setup for the current workspace from the workbench; it opens showing the current binding (storage directory and repository). It can be cancelled without changing anything and never creates a second workspace or repository for the same directory.

### 5.2 Business Rules

* **RN-023:** setup appears when no usable configuration exists, or when the user explicitly reopens it; an existing configuration is never rewritten by an implicit re-run (`REQ-0001 · RN-001`).
* **RN-024:** collections belong to exactly one workspace; switching the active workspace changes the collection set shown, and a collection never appears in two workspaces at once (`REQ-0001 · RN-007`).
* **RN-025:** choosing to skip version control creates no repository and reports version control as inactive; the collection still persists on disk.
* **RN-026:** a version-control state or operation failure is shown as a readable message and never freezes the window (`REQ-0001 · RN-019`).
* **RN-027:** the remote address is required only when setup creates a new repository; it is optional when an existing repository is used. When supplied, it must start with `http://` or `https://`. SSH addresses (`git@host:path`, `ssh://`) are refused with a clear message in this version; the limitation is recorded for a later release. A missing or malformed required address prevents the setup from advancing and writes no file (`REQ-0001 · RN-004`).

### 5.3 Traceability to the requested capability

| Requested capability | Covered by | Baseline in REQ-0001 |
| :--- | :--- | :--- |
| Wizard to configure the workspace and git so collections persist | `RF-010`, `RF-011`, `RN-023`..`RN-027`, `CA-015`, `CA-016` | `RF-001`, `RF-008`, `RN-001`..`RN-004`, `CA-001`, `CA-008`, `CA-010` |
| Re-enter setup from the workbench without changing the binding | `RF-022`, `CA-029` | `RF-001`, `RN-001` |
| Persistence indicator reflects edit, save and commit transitions | `RF-011`, `CA-030` | `RF-008`, `CA-008` |
| Existing repository choice refuses a missing repository or missing git without side effects | `RN-026`, `CA-031` | `RF-008`, `RN-019` |
| Repository address with embedded credential is versioned | `RSK-18`, `RN-027` | `RN-020` |

### 5.4 Data impact (proposed, not assumed)

The workspace and git binding already exist in the persisted model of [REQ-0001](req-0001-rest-client-mvp.md). The new part is the user-visible **state indicator** of `RF-011`; showing unsaved or uncommitted changes may require a new read-only view over the existing documents. No change to the stored format is assumed in this business requirement.

`⏳ PENDENTE [specification] — dono: writer` — confirm in the technical specification whether `RF-011` needs a new document field or can be derived from the existing workspace and repository state. Non-blocking: the user-visible behaviour is defined here and does not depend on that choice.

## 6. Acceptance Criteria (Gherkin)

### CA-015 — Setup binds the workspace and version control and is not repeated
```gherkin
Given that no usable configuration exists and the user chooses a workspace named Core API and a new repository
When the user confirms the setup and creates one collection
Then the workbench shows Core API as the active workspace and reports version control as active
And the collection is listed under Core API
And restarting the application restores the same workspace, repository state and collection
And running the setup again over the same configuration does not create a second workspace or a second repository
```

### CA-016 — Skipping version control still persists and switching workspace swaps the context
```gherkin
Given that the setup was completed with version control skipped and the user creates the second workspace it switches to
When the user saves a collection and switches to the second workspace and back
Then the workbench reports version control as inactive for the first workspace
And the collection is still present when the user returns to the first workspace
And no repository was created for that workspace
```

### CA-017 — Invalid version-control input is refused without writing
```gherkin
Given that the user is on the version-control step of the setup
When the user enters a remote address that does not start with http:// or https://
Then the setup refuses to advance and identifies the invalid address
And no configuration or workspace file is written
```

### CA-029 — Re-entering setup and cancelling leaves the workspace unchanged
```gherkin
Given a configured workspace
When the user reopens the setup and cancels
Then the workspace document and the repository are byte-identical before and after (comparison exit code 0)
And the workbench shows the previous selection
```

### CA-030 — Persistence indicator reflects edit, save and commit transitions
```gherkin
Given a committed collection
When the user edits a request without saving
Then the indicator reads "unsaved changes"
When the user saves the collection
Then the indicator reads "saved, not committed"
When the user completes a successful commit
Then the indicator reads "committed"
And each state is read through its data-testid
```

### CA-031 — Existing repository choice refuses a missing repository without side effects
```gherkin
Given that the user chooses an existing repository and the chosen folder is not a repository or git is missing
When the user confirms the setup
Then the RN-026 error is shown
And the setup does not advance
And the folder listing is identical before and after
```

## 7. Visual Experience (Prototypes)

The prototypes below replace the ASCII wireframes for REQ-0002 and cover every documented variation in the [prototype manifest](../design-system/prototipos/req-0002-0006/manifest.json). The setup and the state indicator use only the semantic tokens and the component states of the [visual standard](../design-system/padrao-visual.md); no colour is written directly in the screen (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

### 7.1 Setup wizard — Step 1: Storage directory

![Step 1 — Storage directory](../design-system/prototipos/req-0002-0006/req-0002-step1-storage-directory.png)

*Variation:* `step1-storage-directory` — Covers `CA-015`; `RF-010`, `RN-023`.

### 7.2 Setup wizard — Step 2: Git setup (use existing repository)

![Step 2 — Git setup, use existing repository](../design-system/prototipos/req-0002-0006/req-0002-step2-git-setup-existing-repo.png)

*Variation:* `step2-git-setup-existing-repo` — Covers `CA-015`, `CA-016`; `RF-010`, `RN-025`, `RN-026`.

### 7.3 Setup wizard — Step 2: Git setup (create new repository)

![Step 2 — Git setup, create new repository](../design-system/prototipos/req-0002-0006/req-0002-step2-git-setup-create-new-repo.png)

*Variation:* `step2-git-setup-create-new-repo` — Covers `CA-015`, `CA-017`; `RF-010`, `RN-027`.

### 7.4 Setup wizard — Step 2: Git setup (invalid remote)

![Step 2 — Git setup, invalid remote](../design-system/prototipos/req-0002-0006/req-0002-step2-git-setup-invalid-remote.png)

*Variation:* `step2-git-setup-invalid-remote` — Covers `CA-017`, `CA-031`; `RF-010`, `RN-027`, `RN-026`.

### 7.5 Setup wizard — Step 3: Endpoints

![Step 3 — Endpoints](../design-system/prototipos/req-0002-0006/req-0002-step3-endpoints.png)

*Variation:* `step3-endpoints` — Covers `CA-015`; `RF-010`.

### 7.6 Setup wizard — Step 4: Workspace details

![Step 4 — Workspace details](../design-system/prototipos/req-0002-0006/req-0002-step4-workspace-details.png)

*Variation:* `step4-workspace-details` — Covers `CA-015`; `RF-010`.

### 7.7 Setup wizard — Step 5: Review and create

![Step 5 — Review and create](../design-system/prototipos/req-0002-0006/req-0002-step5-review-and-create.png)

*Variation:* `step5-review-and-create` — Covers `CA-015`, `CA-029`; `RF-010`, `RF-022`, `RN-023`.

### 7.8 RF-011 — Persistence indicator states

![RF-011 — Persistence indicator states](../design-system/prototipos/req-0002-0006/req-0002-rf011-persistence-indicator-states.png)

*Variation:* `rf011-persistence-indicator-states` — Covers `CA-030`, `CA-016`; `RF-011`, `RN-026`.

### 7.9 Attribution and reproduction

Prototypes created in Google Stitch (project `17501169541575151351`, design system `assets/canvas_node_node_8465174660404502126`). Reproduction instructions for collaborators are in [Visual standard §19](../design-system/padrao-visual.md#19-protótipos-de-requisitos-req-0002req-0006--google-stitch). The prototype manifest is [manifest.json](../design-system/prototipos/req-0002-0006/manifest.json).

All REQ-0002 variations in the manifest have status `local-only`: Stitch screens were generated in the referenced project, but PNG download was blocked in the capture environment (`download_file`/`get_screen` returned "Requested entity was not found" for generated hex-id files; `downloadUrl` returned 401 without auth). Local HTML prototypes were rendered via Playwright as evidence. The PNG files in `docs/design-system/prototipos/req-0002-0006/` are the authoritative local artifacts for this documentation set.

## 8. Quality Requirements (Business Language)

* **Responsiveness:** changing workspace or reading the version-control state keeps the window usable for the whole operation.
* **Reliability:** a failed or interrupted state refresh never clears the last known good state and never corrupts the stored collection.
* **Determinism:** opening the workbench and saving without edits leaves the stored files unchanged, so shared work produces readable differences only.
* **Privacy:** the repository address is stored in `workspace.toml` (`workspace.rs:351-352`) inside the workspace folder; the ignore file contains only `*.local.toml` and `.env.local` (`wizard.rs:255-259`), so the workspace document is versioned. An address with an embedded credential (for example `https://user:token@host/repo.git`) would be committed. Until setup strips or refuses embedded credentials, users must use a credential helper or an address without credentials; this is an open implementation pendência of `REQ-0001`.
* **Accessibility:** every text comes from the translation catalogs and every colour from the shared definitions, in all four languages and three appearance modes (`REQ-0001 · RF-009`, `REQ-0001 · RN-022`).

## 9. Business and Operational Risks (Local Slice)

| ID | Business / Operational Risk | Probability | Impact | Agreed Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| RSK-06 | The user loses track of which workspace holds a collection after switching contexts | Medium | Medium | The active workspace and repository state are shown in the workbench header and restored on start (`RF-011`, `RN-024`) |
| RSK-07 | A stale "saved" indicator hides an uncommitted change | Medium | Medium | The state refreshes after each save and version-control operation, and a failure is reported instead of showing a false clean state (`RF-011`, `RN-026`) |
| RSK-18 | Repository address with embedded credential is versioned | Medium | High | The address is stored in `workspace.toml` (`workspace.rs:351-352`) inside the workspace folder; the ignore file contains only `*.local.toml` and `.env.local` (`wizard.rs:255-259`), so the workspace document is versioned. Until setup strips or refuses embedded credentials, users must use a credential helper or an address without credentials; open implementation pendência of `REQ-0001`. Owner: `implementer`. Status: Open. |

## 10. Function Point Analysis (APF) — Optional

*N/A — function point counting was not requested for this requirement.*

## 11. Related Artifacts

* **Baseline business requirement:** [REQ-0001 — REST Client MVP](req-0001-rest-client-mvp.md)
* **Documentation index:** [docs/README.md](../README.md)
* **Project constitution:** [constituicao.md](../constituicao.md)
* **Visual standard:** [padrao-visual.md](../design-system/padrao-visual.md)
* **Repository governance:** [AGENTS.md](../../AGENTS.md)
* **Planned technical specification:** `spec/req-0002-workspace-collection-setup.spec` — to be produced before implementation (out of scope here)
* **Planned executable contract:** `contract/contract-0002-workspace-collection-setup.md` — to be produced before implementation (out of scope here)

## 12. Client / Stakeholder Approval

| Name | Role | Decision | Date | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Rodrigo Araujo Barbosa | Repository owner / product owner | Pending | — | Approval pending; scope derived from the direct user request and the REQ-0001 baseline |

## 13. Change History and Clarification Log

### 13.1 Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial business requirement for the workspace and version-control setup of collections |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Review corrections: RN-027 scoped to HTTP/HTTPS with SSH refusal recorded; RF-011 four-state indicator; RF-022 re-entry; CA-029..CA-031; RSK-18 embedded-credential risk; privacy and out-of-scope clarifications |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Integrated Google Stitch prototype PNGs for all documented variations; ASCII wireframes replaced; reproduction/attribution recorded |

### 13.2 Clarification Log (Scope and Business)

| Date | Question | Answer | Status (Resolved/Pending) | Origin (Creation/Implementation/Convergence) | Impact on the Requirement |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 03/12/2026 | Is a second wizard specified here? | No. `REQ-0001 · RF-001` remains the single first-run wizard; this requirement details the workspace and git binding it produces and adds the visible state indicator. | Resolved | Creation | Section 2.2; `RF-010`, `RF-011` |
| 03/12/2026 | Who may change the workspace and repository binding? | The API consumer during setup or an explicit re-entry; the application never rewrites an existing binding implicitly. | Resolved | Creation | Section 3; `RN-023` |
| 03/12/2026 | Does skipping version control stop persistence? | No. The collection still persists on disk; only the repository binding is absent. | Resolved | Creation | `RN-025`; `CA-016` |
| 03/12/2026 | Does this requirement change the stored document format? | No change is assumed. A possible read-only state view is registered as a pending item for the specification. | Pending (not blocking) | Creation | Section 5.4 |
| 03/12/2026 | Must version-control failures stay non-blocking? | Yes, as in `REQ-0001 · RN-019`; the state indicator reports the failure rather than a false clean state. | Resolved | Creation | `RN-026` |
| 03/12/2026 | What happens on an invalid remote address? | The setup refuses to advance, identifies the address and writes no file, as in `REQ-0001 · CA-010`. | Resolved | Creation | `RN-027`; `CA-017` |
| 03/12/2026 | Which quality constraints apply to the setup screens? | The four translation catalogs, the semantic tokens and the component states of the visual standard; no hard-coded colour or inline text. | Resolved | Creation | Section 8; `REQ-0001 · RF-009`, `REQ-0001 · RN-022` |
| 03/12/2026 | How are the acceptance criteria verified? | By `CA-015`..`CA-017`, exercised in the technical specification through the existing wizard and workspace tests plus a browser observation of the state indicator. | Resolved | Creation | Section 6; `CA-015`, `CA-016`, `CA-017` |
| 03/12/2026 | Why does numbering start at `RF-010` / `RN-023` / `CA-015`? | To keep identifiers unique across the documentation set after `REQ-0001`; the `req-XXXX` prefix is still present in every tag. | Resolved | Creation | Whole document; traceability only |
| 03/12/2026 | In which language is the requirement written? | English, as required by the repository governance rules, which take precedence over the documentation-skill default. | Resolved | Creation | Whole document; language only |
| 03/12/2026 | Which remote address protocols does the setup accept in this version? | "Só http e https por agora" — the wizard refuses SSH addresses (`git@host:path`, `ssh://`) with a clear message in this version; the limitation is recorded for a later release. | Resolved | Review of REQ-0002..REQ-0006 | `RN-027`; Section 13.2 |

**Clarification coverage (8/8):** scope → rows 1 and 3; actors and permissions → row 2; business rules → row 5; data → row 4; integrations → row 1 and row 5; exceptions and edges → row 6; non-functional requirements → row 7; acceptance criteria → row 8. The remaining rows record numbering, language and review decisions.
