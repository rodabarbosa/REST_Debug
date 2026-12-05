---
type: spec
title: "REQ-0002 - Workspace and version-control setup for collection persistence — Technical Specification"
description: "Technical specification for guided workspace/version-control binding, persistence-state visibility, and setup re-entry in REST Debug."
resource: ./docs/requirement/spec/req-0002-workspace-collection-setup.spec
tags:
  - spec
  - requirement
  - rest-debug
  - workspace
  - version-control
  - wizard
  - persistence
sources:
  - ../req-0002-workspace-collection-setup.md
  - ./req-0001-rest-client-mvp.spec
  - ../../architecture-tech-stack.md
  - ../../constituicao.md
  - ../../design-system/padrao-visual.md
  - ../../decisions/ADR-0002.md
  - ../../decisions/ADR-0003.md
  - ../../decisions/ADR-0004.md
generated: 2026-12-04T00:00:00Z
verified:
  status: generated
  by: Rodrigo Araujo Barbosa
  verified_at: 2026-12-04T00:00:00Z
  notes: "Rewritten to align traceability with REQ-0002 origin IDs. Pending contract artifact, C6/RN-004 remote_url decision, and client verification. Not client-approved."
status: draft
stale_after: 2026-06-04T00:00:00Z
domain:
  artifact_id: SPEC-0002
  title_pt: "Especificação Técnica — Configuração de workspace e controle de versão para coleções"
  version: "1.1.0"
  skill_version: "2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "2026-12-04"
  updated: "2026-12-04"
  bundle: null
  language: en
  req_origem: "../req-0002-workspace-collection-setup.md"
  contract_ref: "../contract/contract-0002-workspace-collection-setup.md"
  tasks_status: "Backlog"
---

# REQ-0002 — Workspace and version-control setup for collection persistence — Technical Specification

> **Artifact ID:** `SPEC-0002`
> **Origin requirement:** [`req-0002-workspace-collection-setup.md`](../req-0002-workspace-collection-setup.md)
> **Executable contract:** `../contract/contract-0002-workspace-collection-setup.md` — **not yet created**; contract authoring is owned by `writer` and is a prerequisite for the implementation readiness gate (`AGENTS.md` §2.5, AD-207).
> **Constitution:** [`docs/constituicao.md`](../../constituicao.md)
> **Architecture / stack:** [`docs/architecture-tech-stack.md`](../../architecture-tech-stack.md)

## 1. Business Requirement Summary

REQ-0002 details the user-visible result of the workspace and version-control binding established by REQ-0001. It requires a guided setup that binds a workspace and a version-control choice to collections (`RF-010`), makes persistence state visible in the workbench (`RF-011`), and allows the user to re-enter the setup without changing the binding (`RF-022`). The requirement preserves REQ-0001 baseline behavior: the first-run wizard remains the single setup flow (`RF-001`, `RN-001`) and the git commit/pull/push operations remain governed by the version-control bridge (`RF-008`, `CA-008`).

This specification translates the approved business requirement into implementation-ready technical guidance. It does not invent requirements. Open decisions from REQ-0002 are recorded as `⏳ PENDENTE` and must not be treated as resolved facts.

## 2. Scope and Traceability

### 2.1 In scope

- Guided workspace and version-control binding, reusing REQ-0001 first-run wizard and git bridge (`RF-010`, `RF-001`, `RF-008`, `RN-023`).
- Visible persistence/workspace/repository state in the workbench (`RF-011`, `CA-030`).
- Re-entry into setup from the workbench, read-only review/cancel without side effects (`RF-022`, `CA-029`).
- Local-only persistence when version control is skipped (`RN-025`, `CA-016`).
- Validation and safe refusal for invalid remote address and missing repository/git (`RN-026`, `RN-027`, `CA-017`, `CA-031`).
- Preservation of REQ-0001 constraints: no implicit config rewrite, one collection belongs to one workspace, no secrets in versioned files, non-blocking git failures, semantic tokens/i18n (`RN-001`, `RN-004`, `RN-007`, `RN-019`, `RN-020`, `RN-022`).

### 2.2 Out of scope

- A second first-run wizard implementation; REQ-0001 `RF-001`, `RN-001`..`RN-004`, `CA-001`, `CA-010` remain authoritative.
- A second commit/pull/push implementation; REQ-0001 `RF-008` and `CA-008` remain authoritative.
- Automatic commits, branch switching, merge conflict resolution, credential management.
- Per-collection variables, response examples, documentation side panel (REQ-0004/REQ-0005/REQ-0006).
- Collection/environment deletion behavior (recorded as REQ-0001 pendência in the origin requirement).

### 2.3 Requirement coverage matrix

| Origin ID | Type | Requirement summary | Spec sections | Verification / evidence target |
| :--- | :--- | :--- | :--- | :--- |
| `RF-001` | Baseline (REQ-0001) | Guided first-run wizard is reused; no parallel setup flow | 3.1, 4.1, 5.1, 6.2 | Wizard regression tests `CA-001`; idempotency guard evidence |
| `RF-008` | Baseline (REQ-0001) | Version-control bridge provides commit/pull/push/status; REQ-0002 reuses it | 3.1, 4.4, 5.3, 6.2 | Git bridge regression tests `CA-008`; no duplicate git implementation |
| `RF-009` | Baseline (REQ-0001) | Theming/localization use semantic tokens and i18n catalogs | 3.5, 4.5, 6.2 | i18n/token checks; UI review against visual standard |
| `RF-010` | REQ-0002 | Guided workspace and version-control binding: skip/existing/new repo, confirm applies choice | 3.2, 4.1, 4.4, 5.1, 6.1 | Wizard/setup integration test; `CA-015` |
| `RF-011` | REQ-0002 | Workbench shows active workspace, version-control active/inactive, and four-state persistence indicator | 3.3, 4.3, 5.2, 6.1 | UI/e2e indicator assertions; `CA-030` |
| `RF-022` | REQ-0002 | Re-enter setup from workbench; cancel leaves binding unchanged; no duplicate workspace/repo | 3.2, 4.1, 5.1, 6.1 | Setup re-entry test; `CA-029` |
| `RN-001` | Baseline (REQ-0001) | Existing configuration is not rewritten by implicit re-run | 4.1, 5.1, 6.2 | Wizard idempotency regression; `CA-001` |
| `RN-004` | Baseline (REQ-0001) | Invalid/missing required input is refused and writes no file | 4.1, 4.4, 5.1, 6.2 | Validation tests; `CA-010`, `CA-017` |
| `RN-007` | Baseline (REQ-0001) | Collections belong to exactly one workspace; switching swaps visible set | 3.3, 4.2, 5.2, 6.2 | Workspace isolation regression; `CA-016` |
| `RN-019` | Baseline (REQ-0001) | Version-control failure is readable and non-blocking; UI stays responsive | 4.4, 5.3, 6.2 | Git failure handling regression; `CA-031` |
| `RN-020` | Baseline (REQ-0001) | No credentials/secrets in versioned files; remote address privacy constraints apply | 4.4, 5.3, 7, 6.2 | Security review; ignore/privacy checks; `RSK-18` evidence |
| `RN-022` | Baseline (REQ-0001) | Visual standard semantic tokens/component states; no hard-coded color | 3.5, 4.5, 6.2 | Token/lint/UI review |
| `RN-023` | REQ-0002 | Setup appears when no usable config exists or user reopens it; no implicit rewrite | 4.1, 5.1, 6.1 | Setup entry/re-entry tests; `CA-015`, `CA-029` |
| `RN-024` | REQ-0002 | Collections belong to exactly one workspace; switching changes visible set | 3.3, 4.2, 5.2, 6.1 | Workspace switch test; `CA-016` |
| `RN-025` | REQ-0002 | Skip version control creates no repository and reports inactive; collections persist on disk | 4.4, 5.1, 5.2, 6.1 | No-git setup test; `CA-016` |
| `RN-026` | REQ-0002 | Version-control state/operation failure shows readable message and never freezes window | 4.4, 5.3, 6.1 | Error-path UI/core test; `CA-031` |
| `RN-027` | REQ-0002 | Remote address required only for new repo; must be http/https; SSH refused clearly; invalid/missing required address writes no file | 4.4, 5.1, 6.1 | Validation tests; `CA-017` |
| `CA-001` | Baseline (REQ-0001) | First-run wizard creates initial documents and is idempotent | 4.1, 6.2 | `crates/rest-debug-core/tests/wizard_first_run.rs` regression |
| `CA-008` | Baseline (REQ-0001) | Git bridge structured status/commit/pull/push behavior and errors | 4.4, 6.2 | `crates/rest-debug-core/tests/git_operations.rs` regression |
| `CA-010` | Baseline (REQ-0001) | Wizard refuses invalid input with structured error and no write | 4.1, 4.4, 6.2 | Wizard validation regression |
| `CA-015` | REQ-0002 | Setup binds workspace+version control, shows state, persists after restart, no duplicate workspace/repo on rerun | 5.1, 6.1 | Integration/e2e setup flow |
| `CA-016` | REQ-0002 | Skipping version control still persists; switching workspace swaps context; no repo created | 5.2, 6.1 | Integration/e2e workspace switch/no-git flow |
| `CA-017` | REQ-0002 | Invalid remote address refused without writing | 5.1, 6.1 | Validation/integration test |
| `CA-029` | REQ-0002 | Re-entering setup and cancelling leaves workspace document/repo byte-identical and restores selection | 5.1, 6.1 | Integration test with byte-identical comparison |
| `CA-030` | REQ-0002 | Persistence indicator reflects edit, save, commit transitions with test ids | 5.2, 6.1 | UI/e2e state transition assertions |
| `CA-031` | REQ-0002 | Existing repository choice refuses missing repo/missing git with RN-026 error and no side effects | 5.3, 6.1 | Error-path integration/UI test |
| `RSK-06` | REQ-0002 risk | User loses track of active workspace after switching | 3.3, 5.2, 7 | UI indicator + restore-on-start evidence |
| `RSK-07` | REQ-0002 risk | Stale "saved" indicator hides uncommitted change | 3.3, 5.2, 7 | State refresh/refresh-on-failure tests |
| `RSK-18` | REQ-0002 risk | Repository address with embedded credential is versioned | 4.4, 5.3, 7 | Security review; pending mitigation evidence |

## 3. Architecture and Structural Modelling

### 3.1 Architectural alignment

The implementation MUST preserve the vertical-slice boundary: Svelte UI → Tauri commands → Rust core; the core never imports UI. REQ-0002 extends existing REQ-0001 slices; it does not create a parallel wizard or a parallel git implementation.

| Concern | Existing slice / evidence | REQ-0002 impact | IDs |
| :--- | :--- | :--- | :--- |
| First-run/setup flow | `crates/rest-debug-core/src/wizard.rs` (`commit_wizard`, idempotency guard at `wizard.rs:311-314`) | Reuse wizard for guided binding and re-entry mode; preserve idempotency and no implicit rewrite | `RF-001`, `RF-010`, `RF-022`, `RN-001`, `RN-023`, `CA-001`, `CA-015`, `CA-029` |
| Workspace model | `crates/rest-debug-core/src/workspace.rs` (`WorkspaceDoc`, `GitConfig`) | Keep workspace as container; expose active workspace and git binding state for UI | `RF-010`, `RF-011`, `RN-024`, `RN-025`, `CA-015`, `CA-016` |
| Git bridge | `crates/rest-debug-core/src/git.rs`, `src-tauri` git commands | Reuse status/commit/pull/push; add read-only state needed by indicator without duplicating operations | `RF-008`, `RF-011`, `RN-019`, `RN-026`, `CA-008`, `CA-030`, `CA-031` |
| Persistence | `crates/rest-debug-core/src/storage.rs` (`write_atomic_file`) | No file writes on invalid/cancelled setup; preserve atomic writes and isolation | `RN-004`, `RN-007`, `RN-027`, `CA-017`, `CA-029`, `CA-031` |
| Frontend adapter | `src/lib/api/*`, `src/lib/stores/app.svelte.ts` | Add setup re-entry/state queries through adapter; mock mirrors Tauri | `RF-010`, `RF-011`, `RF-022` |
| UI/i18n/tokens | `src/lib/components/*`, `src/lib/i18n/*.json`, visual standard | All labels from catalogs; colors/states from semantic tokens | `RF-009`, `RN-022`, `CA-030` |

### 3.2 Setup and re-entry flow

```mermaid
flowchart TD
    A[Open app / user requests setup] --> B{Usable config exists?}
    B -->|No| C[Show guided setup]
    B -->|Yes, user reopens setup| D[Open setup with current binding]
    B -->|Yes, normal start| E[Restore active workspace]
    C --> F[Step 1: storage/workspace]
    D --> F
    F --> G[Step 2: version-control mode]
    G --> H{Mode}
    H -->|Skip| I[Persist local-only binding]
    H -->|Existing repo| J[Validate repo/git availability]
    H -->|New repo| K[Validate remote http/https]
    J --> L{Valid?}
    K --> L
    I --> M[Confirm and show workbench]
    L -->|No| N[Show readable error; no write]
    L -->|Yes| M
    D --> O{User cancels?}
    O -->|Yes| P[Close setup; no changes]
    O -->|No| M
```

The re-entry flow (`RF-022`, `CA-029`) MUST present the current binding and MUST NOT create a second workspace or repository for the same directory. Cancellation MUST leave workspace document and repository byte-identical before and after.

### 3.3 Persistence state model

`RF-011` defines four user-visible states. The indicator is derived from editor/save state and repository state; REQ-0002 does not assume a new stored format.

| State | User-visible meaning | Derivation source | IDs |
| :--- | :--- | :--- | :--- |
| `unsaved changes` | Edit made, not saved | UI/editor dirty state | `RF-011`, `CA-030` |
| `saved, not committed` | Saved; repository reports changes for collection file | Saved state + git status for relevant file | `RF-011`, `RF-008`, `CA-030` |
| `committed` | No pending changes for collection file | Clean git status for relevant file | `RF-011`, `RF-008`, `CA-030` |
| `version control unavailable` | Git missing or folder not a repository, or git state cannot be read | Git detection/status error | `RF-011`, `RN-019`, `RN-026`, `CA-031` |

`⏳ PENDENTE [specification] — dono: writer` — confirm in the technical specification/contract whether `RF-011` needs a new document field or can be derived from existing workspace, editor and repository state. Non-blocking for the user-visible behavior defined by REQ-0002.

### 3.4 Remote address and security constraints

| Scenario | Expected behavior | IDs |
| :--- | :--- | :--- |
| Skip version control | No repository created; collection persists locally; indicator reports version control unavailable/inactive as defined by UI contract | `RN-025`, `CA-016` |
| New repository, valid `http://`/`https://` remote | Remote accepted; setup may advance | `RF-010`, `RN-027`, `CA-015` |
| New repository, missing/invalid remote | Refuse to advance; identify address; write no file | `RN-004`, `RN-027`, `CA-017` |
| SSH remote (`git@...`, `ssh://`) | Refuse with clear message in this version; limitation recorded | `RN-027` |
| Existing repository selected but folder is not repo or git missing | Show RN-026 readable error; setup does not advance; no side effects | `RN-026`, `CA-031` |
| Remote address contains embedded credential | Risk recorded; until mitigation implemented, users must use credential helper/address without credentials | `RN-020`, `RSK-18` |

### 3.5 UI, i18n and visual standard

All user-facing labels/messages in touched surfaces MUST come from i18n catalogs and all colors/states from semantic tokens/component states defined by the visual standard (`RF-009`, `RN-022`). The persistence indicator MUST expose testable states (`data-testid` or equivalent contract-defined selectors) for `CA-030`.

## 4. Target Files and Interfaces

> Candidate paths; implementer must confirm before editing and record evidence in AD-6/ledger.

### 4.1 Setup/wizard

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Modify | `crates/rest-debug-core/src/wizard.rs` | Reuse wizard for initial binding and explicit re-entry; enforce no implicit rewrite; validate remote rules | `RF-001`, `RF-010`, `RF-022`, `RN-001`, `RN-004`, `RN-023`, `RN-027`, `CA-001`, `CA-010`, `CA-015`, `CA-017`, `CA-029` |
| Modify | `src-tauri/src/commands.rs` | Expose setup/re-entry commands and read-only current-binding query | `RF-010`, `RF-022` |
| Modify | `src/lib/components/Wizard.svelte` | Setup steps, re-entry display of current binding, cancel without side effects, validation messages | `RF-010`, `RF-022`, `RN-027`, `CA-015`, `CA-017`, `CA-029` |
| Modify | `src/lib/api/adapter.ts`, `tauri-adapter.ts`, `mock-adapter.ts` | Contract for setup/re-entry/state; mock mirrors Tauri | `RF-010`, `RF-011`, `RF-022` |

### 4.2 Workspace state

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Modify | `crates/rest-debug-core/src/workspace.rs` | Active workspace metadata, git binding, workspace switching isolation | `RF-010`, `RF-011`, `RN-007`, `RN-024`, `RN-025`, `CA-015`, `CA-016` |
| Modify | `src/lib/stores/app.svelte.ts` | Hold active workspace, git/persistence indicator state, re-entry modal state | `RF-011`, `RF-022`, `CA-029`, `CA-030` |

### 4.3 Persistence indicator

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Create/Modify | `src/lib/components/*PersistenceIndicator*.svelte` or workbench header component | Render four states with semantic tokens and test ids; refresh after edit/save/git operation | `RF-011`, `RN-022`, `RN-026`, `CA-030`, `RSK-07` |
| Modify | `src/lib/components/*Workbench*` / `App.svelte` | Show active workspace and repository state in header | `RF-011`, `CA-015`, `CA-016`, `RSK-06` |

### 4.4 Git/remote validation

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Reuse/Modify | `crates/rest-debug-core/src/git.rs` | Reuse git status/operations; expose readable status/error for indicator and setup validation | `RF-008`, `RN-019`, `RN-026`, `CA-008`, `CA-031` |
| Modify | `crates/rest-debug-core/src/wizard.rs` | Enforce http/https only; refuse SSH; require remote only for new repo; no write on invalid input | `RN-004`, `RN-027`, `CA-017` |
| Review | `docs/requirement/req-0002-workspace-collection-setup.md`, contract/ADR | Record remote_url embedded-credential mitigation decision | `RN-020`, `RSK-18` |

### 4.5 i18n and visual tokens

| Action | Candidate file | Responsibility | IDs |
| :--- | :--- | :--- | :--- |
| Modify | `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | Externalize setup/indicator/error labels; keep key parity | `RF-009`, `RN-022`, `CA-030` |
| Reuse | `scripts/check-i18n-keys.mjs`, `scripts/check-design-tokens.mjs` | Guard catalog parity and semantic token usage | `RF-009`, `RN-022` |

## 5. Contracts, Flows, and Validation

### 5.1 Setup binding contract (target)

The command/API shape is **candidate** and must be finalized in `contract-0002`. The contract must cover:

| Field | Type | Validation | Notes |
| :--- | :--- | :--- | :--- |
| `workspace_name` / workspace selection | string / selection | Required; reuse REQ-0001 wizard rules | `RF-010`, `RF-001` |
| `version_control_mode` | enum `skip | existing | new` | Required | `RF-010`, `RN-025` |
| `remote_url` | optional string | Required only for `new`; must start with `http://` or `https://`; SSH refused | `RN-027`, `CA-017` |
| `branch` | optional string | Required/validated per contract when creating new repo | `RF-010` |
| `reentry` | bool/context | If true, load current binding; cancel causes no write | `RF-022`, `CA-029` |

Expected outcomes:

- Valid confirm: binding applied, workbench shows active workspace/repo state, restart restores context (`CA-015`).
- Skip mode: no repository created, collections persist locally (`RN-025`, `CA-016`).
- Invalid input: clear error, no file write, setup does not advance (`RN-004`, `RN-027`, `CA-017`).
- Cancel re-entry: byte-identical workspace document and repository before/after (`CA-029`).

### 5.2 Persistence indicator contract (target)

| Input/event | Expected indicator | IDs |
| :--- | :--- | :--- |
| Edit request without saving | `unsaved changes` | `RF-011`, `CA-030` |
| Save collection | `saved, not committed` when git reports changes for collection file | `RF-011`, `RF-008`, `CA-030` |
| Successful commit | `committed` | `RF-011`, `RF-008`, `CA-008`, `CA-030` |
| Git missing / not a repository / status failure | `version control unavailable` or readable error state; never false clean | `RF-011`, `RN-019`, `RN-026`, `CA-031`, `RSK-07` |

The UI must expose stable selectors/test ids for each state as required by `CA-030`.

### 5.3 Error handling

- Invalid setup input: structured validation error; no file write (`RN-004`, `RN-027`, `CA-017`).
- Existing repo selection with missing repo/git: readable RN-026 error; no advance; no side effects (`RN-026`, `CA-031`).
- Git status/operation failure after setup: readable non-blocking message; UI remains responsive (`RN-019`, `RN-026`).
- Embedded-credential remote URL: security risk tracked (`RSK-18`, `RN-020`); mitigation decision pending.

## 6. Implementation, Tests, and Gates

### 6.1 Suggested implementation order

1. **Contract + pending decisions** — create `contract-0002`; resolve C6/RN-004 remote_url persistence/gitignore decision; confirm RF-011 derivation strategy.
2. **Core setup/re-entry** — extend wizard/core commands for binding, skip/existing/new modes, re-entry, validation.
3. **State/indicator model** — derive/publish four-state persistence indicator from editor/save/git status.
4. **UI/i18n/tokens** — setup screens, re-entry, workbench header indicator, catalog parity, semantic tokens.
5. **Tests/gates** — core validation, integration for CA-015/016/017/029/030/031, regression for CA-001/CA-008/CA-010.

### 6.2 Test plan (minimum)

| ID | Type | Target | Scenario | Related IDs |
| :--- | :--- | :--- | :--- | :--- |
| `T-CA-015` | Integration/e2e | setup flow | New config: bind workspace+new repo, create collection, restart restores context; rerun does not duplicate workspace/repo | `RF-010`, `RN-023`, `CA-015`, `RF-001`, `CA-001` |
| `T-CA-016` | Integration/e2e | skip git + workspace switch | Skip version control persists locally; switching workspace swaps context; no repo created | `RF-011`, `RN-024`, `RN-025`, `CA-016`, `RN-007` |
| `T-CA-017` | Unit/integration | remote validation | Invalid remote not starting with http/https refuses advance and writes no file | `RN-004`, `RN-027`, `CA-017`, `CA-010` |
| `T-CA-029` | Integration | setup re-entry cancel | Reopen setup and cancel leaves workspace document/repo byte-identical and restores previous selection | `RF-022`, `RN-023`, `CA-029` |
| `T-CA-030` | UI/e2e | persistence indicator | Edit/save/commit transitions update indicator with stable selectors | `RF-011`, `RF-008`, `CA-030`, `CA-008` |
| `T-CA-031` | Integration/UI | existing repo missing/git missing | RN-026 readable error; no advance; folder listing identical before/after | `RN-019`, `RN-026`, `CA-031`, `RF-008` |
| `T-RSK-18` | Security review | remote_url handling | Embedded credential in remote URL is detected/documented/mitigated per decided contract | `RN-020`, `RSK-18` |

## 7. Risks, Open Items, and Pending Decisions

| ID | Type | Description | Owner | Status |
| :--- | :--- | :--- | :--- | :--- |
| `RSK-06` | Risk | User loses track of active workspace after switching | Product / Frontend | Open — mitigate with `RF-011`, `RN-024` |
| `RSK-07` | Risk | Stale "saved" indicator hides uncommitted change | Frontend / QA | Open — mitigate with `RF-011`, `RN-026`, `CA-030` |
| `RSK-18` | Risk | Repository address with embedded credential is versioned | Security / Architecture / Writer | Open — mitigation pending; see `RN-020` |

### 7.1 Pending items

- ⏳ PENDENTE [REQ-0002 C6 / RN-004] — Decide `remote_url` persistence/gitignore strategy (versioned vs local-only override) before implementation. Owner: Security/Architecture/Writer.
- ⏳ PENDENTE [contract] — Create `docs/requirement/contract/contract-0002-workspace-collection-setup.md` before implementation readiness gate. Owner: Writer.
- ⏳ PENDENTE [specification] — Confirm whether `RF-011` needs a new document field or can be derived from existing workspace/editor/repository state. Owner: Writer/Architecture.
- ⏳ PENDENTE [REQ-0001 D3 impact] — Confirm REQ-0001 D3 resolution does not contradict REQ-0002 remote_url semantics or setup UI layout. Owner: Architecture/Writer.

## 8. Technical Traceability

| Artifact / element | Reference |
| :--- | :--- |
| Origin requirement | `../req-0002-workspace-collection-setup.md` |
| Executable contract | `../contract/contract-0002-workspace-collection-setup.md` (pending, not yet created) |
| REQ-0001 baseline spec | `./req-0001-rest-client-mvp.spec` |
| Architecture / stack | `../../architecture-tech-stack.md` |
| Constitution | `../../constituicao.md` |
| Visual standard | `../../design-system/padrao-visual.md` |
| ADR-0002 Workspace TOML storage | `../../decisions/ADR-0002.md` |
| ADR-0003 Svelte 5 runes | `../../decisions/ADR-0003.md` |
| ADR-0004 Git sidecar | `../../decisions/ADR-0004.md` |
| Code evidence (candidate) | `crates/rest-debug-core/src/wizard.rs:311-314`, `crates/rest-debug-core/src/storage.rs:52-90`, `crates/rest-debug-core/src/workspace.rs:340-360`, `crates/rest-debug-core/src/git.rs` |

## 9. Change History and Clarification Log

### 9.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 2026-12-04 | Rodrigo Araujo Barbosa | 1.0.0 | Initial technical specification created from approved REQ-0002. |
| 2026-12-04 | Rodrigo Araujo Barbosa | 1.1.0 | Rewritten traceability to align with REQ-0002 origin IDs; added explicit baseline coverage for REQ-0001 RF/RN/CA references and REQ-0002 RSK IDs; preserved pending decisions. |

### 9.2 Clarification Log

| Date | Question | Answer | Status | Origin | Technical / business impact |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-12-04 | Should REQ-0002 create a parallel wizard or git implementation? | No. REQ-0002 reuses REQ-0001 `RF-001`/`RF-008` and adds binding/state visibility/re-entry behavior. | Resolved | REQ-0002 scope | No duplicate flow; regression coverage required for `CA-001`, `CA-008`. |
| 2026-12-04 | Is `remote_url` with embedded credential safe to version? | Risky; `RSK-18` remains open. Until mitigation is implemented, users must use credential helper/address without credentials. | Pending | REQ-0002 RSK-18 / RN-020 | Contract/security decision required before implementation closes risk. |
| 2026-12-04 | Does `RF-011` require a new persisted field? | Not assumed. It may be derived from editor/save/git state; decision pending in contract/spec. | Pending | REQ-0002 Section 5.4 | Affects implementation detail, not user-visible acceptance criteria. |
| 2026-12-04 | Can setup re-entry change the binding on cancel? | No. Cancel must leave workspace document and repository byte-identical before/after. | Resolved | REQ-0002 CA-029 | Requires byte-identical comparison in tests. |
| 2026-12-04 | Where is the executable contract? | `contract-0002-workspace-collection-setup.md` is not yet created. | Pending | AD-207 | Implementation readiness gate cannot PASS without contract. |
