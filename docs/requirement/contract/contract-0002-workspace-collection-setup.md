---
type: contract
title: "CONTRACT-0002 — Workspace and version-control setup for collection persistence"
description: "Executable contract for REQ-0002: stable RF/RN/CA identifiers, candidate target files, dependencies and binary PASS/FAIL verification criteria for workspace/version-control binding, persistence-state visibility and setup re-entry."
resource: "./contract-0002-workspace-collection-setup.md"
tags: [contract, executable, gate, workspace, version-control, persistence]

sources:
  - type: document
    label: "Business requirement"
    url: "../req-0002-workspace-collection-setup.md"
  - type: document
    label: "Technical specification"
    url: "../spec/req-0002-workspace-collection-setup.spec"
  - type: document
    label: "REQ-0001 baseline contract (format reference)"
    url: "./contract-0001-rest-client-mvp.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-04T12:00:00Z"

verified:
  by: "Opencode — writer agent"
  timestamp: "2026-12-04T12:00:00Z"
  method: "inspection of req-0002 triad, codebase paths (wizard.rs, workspace.rs, git.rs, commands.rs, Wizard.svelte, app.svelte.ts, adapters) and documentation validator output"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "contract-0002"
  title_pt: "Contrato Executável — Configuração de workspace e controle de versão para coleções"
  version: 1.0.3
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "04/12/2026"
  updated: "05/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0002-workspace-collection-setup.md"
  source_spec: "req-0002-workspace-collection-setup.spec"
  readiness_gate: "PASS"
---

# CONTRACT-0002 — Workspace and version-control setup for collection persistence

## 1. Objective and Scope

Compact, verifiable brief for the execution and the validation of `REQ-0002`. It does not replace `../req-0002-workspace-collection-setup.md` (business) nor `../spec/req-0002-workspace-collection-setup.spec` (full engineering guide); where this contract is silent, the specification and the REQ-0001 baseline govern.

* **In scope:** the guided workspace and version-control binding (`RF-010`), the persistence-state visibility in the workbench (`RF-011`), and setup re-entry from the workbench (`RF-022`), together with rules `RN-023`..`RN-027`, acceptance criteria `CA-015`..`CA-017`, `CA-029`..`CA-031`, and risks `RSK-06`, `RSK-07`, `RSK-18`.
* **Out of scope:** a second first-run wizard implementation (`REQ-0001 · RF-001`, `RN-001`..`RN-004`, `CA-001`, `CA-010` remain authoritative); a second commit/pull/push implementation (`REQ-0001 · RF-008`, `CA-008` remain authoritative); automatic commits, branch switching, merge conflict resolution, credential management; per-collection variables, response examples and documentation side panel (REQ-0004/REQ-0005/REQ-0006); collection/environment deletion behavior (recorded as a REQ-0001 pendência).
* **Baseline reused (not redefined):** `RF-001`, `RF-008`, `RF-009`, `RN-001`, `RN-004`, `RN-007`, `RN-019`, `RN-020`, `RN-022`, `CA-001`, `CA-008`, `CA-010` from REQ-0001. This contract references them where REQ-0002 depends on them; it does not duplicate their authoritative definitions.
* **Hard constraint carried from REQ-0001/constitution:** the frontend must remain verifiable in a plain browser against the mock adapter (Playwright). All user-facing labels come from i18n catalogs and all colours/states from semantic tokens (`RN-022` / visual standard).

## 2. Stable Identifiers and Candidate Target Files

Candidate paths are confirmed against the current codebase where marked `alter`; paths marked `create` do not exist at contract time and must be confirmed before implementation.

### 2.1 Core crate — `crates/rest-debug-core`

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/src/wizard.rs` | alter | `WizardState`, `WizardStep`, `GitWizardMode`, `commit_wizard`, `configure_git`; extend for explicit re-entry/read-current-binding support and enforce remote validation/no-write guarantees | `req-0002 · RF-010 · RF-022 · RN-023 · RN-027 · CA-015 · CA-017 · CA-029` (baseline `RF-001`, `RN-001`, `RN-004`, `CA-001`, `CA-010`) | `cargo test -p rest-debug-core --test wizard_first_run` passes; new REQ-0002 wizard/setup tests pass |
| `crates/rest-debug-core/src/workspace.rs` | alter | `WorkspaceDoc`, `GitConfig`, workspace load/switch/set-active flows; expose active workspace and git binding state needed by indicator/header without duplicating workspace identity rules | `req-0002 · RF-010 · RF-011 · RN-024 · RN-025 · CA-015 · CA-016 · RSK-06` (baseline `RN-007`) | `cargo test -p rest-debug-core --test workspace_session` passes |
| `crates/rest-debug-core/src/git.rs` | alter/reuse | `ensure_git_repo`, `git_status`, `GitOpError` mapping for readable non-blocking state/operation failures | `req-0002 · RF-011 · RN-026 · CA-030 · CA-031 · RSK-07` (baseline `RF-008`, `RN-019`, `CA-008`) | `cargo test -p rest-debug-core --test git_operations` passes |
| `crates/rest-debug-core/src/storage.rs` | reuse | `write_atomic_file`, containment/path helpers; no write on invalid/cancelled setup | `req-0002 · RN-027 · CA-017 · CA-029 · CA-031` (baseline `RN-004`) | Existing persistence tests remain green; no temp/partial file on refused input |
| `crates/rest-debug-core/src/config.rs` | reuse | `AppConfig` active workspace persistence | `req-0002 · RF-011 · RN-023 · CA-015` (baseline `RN-006`) | `cargo test -p rest-debug-core --test workspace_session` passes |

### 2.2 Core crate — test files

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/tests/wizard_first_run.rs` | alter | baseline wizard idempotency/invalid input remains green; add/extend cases for REQ-0002 remote validation and re-entry/cancel no-side-effect where core-owned | `req-0002 · RF-010 · RF-022 · RN-023 · RN-027 · CA-015 · CA-017 · CA-029` (baseline `CA-001`, `CA-010`) | `cargo test -p rest-debug-core --test wizard_first_run` |
| `crates/rest-debug-core/tests/workspace_session.rs` | alter | active workspace/repo context restored after restart/switch; workspace isolation preserved | `req-0002 · RF-011 · RN-024 · CA-015 · CA-016 · RSK-06` (baseline `CA-002`, `CA-014`) | `cargo test -p rest-debug-core --test workspace_session` |
| `crates/rest-debug-core/tests/git_operations.rs` | alter | missing repo/git yields structured readable error; status usable for indicator state decisions | `req-0002 · RN-026 · CA-031` (baseline `RF-008`, `CA-008`) | `cargo test -p rest-debug-core --test git_operations` |
| `crates/rest-debug-core/tests/setup_reentry.rs` | create | re-entry loads current binding; cancel leaves workspace document and repository byte-identical before/after | `req-0002 · RF-022 · RN-023 · CA-029` | `cargo test -p rest-debug-core --test setup_reentry` |

### 2.3 Desktop shell — `src-tauri`

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src-tauri/src/commands.rs` | alter | `run_wizard` (existing) plus candidate read-only setup-binding query / re-entry command(s); expose persistence/git state needed by UI without duplicating core rules | `req-0002 · RF-010 · RF-011 · RF-022 · RN-023 · RN-026 · CA-015 · CA-029 · CA-030 · CA-031` | `cargo build -p rest-debug-shell` succeeds; command contract covered by tests |
| `src-tauri/src/state.rs` | alter (if needed) | hold active workspace/root state already used by commands; no new global mutable source of truth beyond existing state | `req-0002 · RF-011 · RN-024 · CA-016` | `cargo build -p rest-debug-shell` succeeds |
| `src-tauri/src/lib.rs` | alter (if needed) | register any new setup/re-entry/state command | `req-0002 · RF-010 · RF-022` | every declared command is registered |

### 2.4 Frontend — `src/`

| Candidate path | Action | Symbol / responsibility | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src/lib/components/Wizard.svelte` | alter | guided setup + re-entry view of current binding; cancel without side effects; invalid remote validation message; no hard-coded labels/colors | `req-0002 · RF-010 · RF-022 · RN-023 · RN-027 · CA-015 · CA-017 · CA-029` (baseline `RF-001`, `CA-010`) | `npm run check && npm run e2e -- tests/e2e/wizard.spec.ts` |
| `src/lib/components/WorkspaceSwitcher.svelte` | alter | workspace switching keeps visible collection set isolated and updates header/context | `req-0002 · RF-011 · RN-024 · CA-016 · RSK-06` (baseline `RF-002`, `CA-014`) | `npm run e2e -- tests/e2e/workspace.spec.ts` |
| `src/lib/components/GitPanel.svelte` | alter | readable non-blocking version-control failures; supports committed-state observation after successful commit | `req-0002 · RF-011 · RN-026 · CA-030 · CA-031 · RSK-07` (baseline `RF-008`, `CA-008`) | `npm run e2e -- tests/e2e/git.spec.ts` |
| `src/lib/components/WorkbenchHeader.svelte` (or equivalent existing workbench header surface) | create/alter | show active workspace, version-control active/inactive state, and persistence indicator with stable `data-testid` per state | `req-0002 · RF-011 · RN-024 · RN-026 · CA-015 · CA-016 · CA-030 · RSK-06 · RSK-07` | `npm run e2e` indicator assertions pass |
| `src/lib/stores/app.svelte.ts` | alter | hold active workspace, setup re-entry state, derived persistence indicator state; refresh after edit/save/git operation | `req-0002 · RF-011 · RF-022 · RN-026 · CA-029 · CA-030 · RSK-07` | `npm run check` passes; UI tests observe transitions |
| `src/lib/api/adapter.ts` | alter | adapter contract for setup re-entry/current-binding query and persistence/git state needed by UI | `req-0002 · RF-010 · RF-011 · RF-022 · CA-015 · CA-029 · CA-030 · CA-031` | `npm run check` passes; no component imports Tauri directly |
| `src/lib/api/tauri-adapter.ts` | alter | Tauri adapter implementation for new/changed commands | `req-0002 · RF-010 · RF-011 · RF-022` | `npm run check` passes |
| `src/lib/api/mock-adapter.ts` | alter | mock adapter mirrors setup re-entry, validation errors, workspace switch and indicator transitions | `req-0002 · RF-010 · RF-011 · RF-022 · RN-026 · RN-027 · CA-015 · CA-016 · CA-017 · CA-029 · CA-030 · CA-031` | `npm run e2e` passes against Vite dev server |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | alter | add keys for setup re-entry, persistence indicator states, remote/SSH validation and git-unavailable messages; keep key parity | `req-0002 · RF-011 · RF-022 · RN-026 · RN-027 · CA-017 · CA-029 · CA-030 · CA-031` (baseline `RF-009`, `RN-021`) | `npm run check:i18n` passes |
| `src/lib/theme/tokens.css` | reuse/alter only if needed | indicator states use semantic tokens/component states; no raw color literals | `req-0002 · RF-011 · RN-022 · CA-030` (baseline `RN-022`, `CA-013`) | `npm run check:tokens` passes |

### 2.5 Verification harness

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `tests/e2e/wizard.spec.ts` | alter | first-run setup bind, invalid remote refusal, re-entry cancel no side effect | `req-0002 · RF-010 · RF-022 · RN-027 · CA-015 · CA-017 · CA-029` | `npm run e2e -- tests/e2e/wizard.spec.ts` |
| `tests/e2e/workspace.spec.ts` | alter | skip version control persists; switch workspace swaps context | `req-0002 · RF-011 · RN-024 · RN-025 · CA-016 · RSK-06` | `npm run e2e -- tests/e2e/workspace.spec.ts` |
| `tests/e2e/git.spec.ts` | alter | existing-repo missing/git missing shows readable error; commit transition supports `committed` state | `req-0002 · RF-011 · RN-026 · CA-030 · CA-031` | `npm run e2e -- tests/e2e/git.spec.ts` |
| `tests/e2e/setup-persistence.spec.ts` | create | persistence indicator transitions `unsaved changes` → `saved, not committed` → `committed` with stable selectors | `req-0002 · RF-011 · CA-030 · RSK-07` | `npm run e2e -- tests/e2e/setup-persistence.spec.ts` |
| `playwright.config.ts` | reuse | browser verification against Vite dev server/mock adapter | `req-0002 · CA-015`..`CA-017`, `CA-029`..`CA-031` (baseline `RF-009`) | `npm run e2e` passes |

## 3. Inputs, Outputs and Dependencies

### 3.1 Dependencies

| Dependency / interface | Type | Reference | Observation |
| :--- | :--- | :--- | :--- |
| Business rules `RN-023`..`RN-027` (and baseline `RN-001`, `RN-004`, `RN-007`, `RN-019`, `RN-020`, `RN-022`) | `req` | `../req-0002-workspace-collection-setup.md` | every rule is implemented or explicitly waived before acceptance is declared met |
| Technical design | `spec` | `../spec/req-0002-workspace-collection-setup.spec` | implementation follows the candidate slices and contracts; candidate command/API shape is finalized by this contract + implementation evidence |
| Baseline wizard/git/workspace contracts | `spec` / `contract` | `../spec/req-0001-rest-client-mvp.spec`, `./contract-0001-rest-client-mvp.md` | REQ-0001 remains authoritative for first-run wizard and git commit/pull/push bridge |
| Data dictionary | `did` | `../did/did-req-0001.md` | workspace `git.remote_url` is stored in versioned `workspace.toml` (`workspace.rs:351-352`) and `.gitignore` currently contains only `*.local.toml` and `.env.local` (`wizard.rs:255-259`); this is the basis of `RSK-18` |
| Workspace/wizard core implementation evidence | `code` | `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/src/git.rs`, `crates/rest-debug-core/src/storage.rs` | candidate targets confirmed present at contract time |
| Tauri command surface evidence | `code` | `src-tauri/src/commands.rs` (`run_wizard`, `load_active_workspace`, `list_workspaces`, `switch_workspace`, `set_active_workspace`) | candidate command extension point confirmed present |
| Frontend evidence | `code` | `src/lib/components/Wizard.svelte`, `src/lib/components/WorkspaceSwitcher.svelte`, `src/lib/components/GitPanel.svelte`, `src/lib/stores/app.svelte.ts`, `src/lib/api/*.ts`, `src/lib/i18n/*.json` | candidate UI/adapter/i18n targets confirmed present |
| Architecture / visual standard | `doc` | `../../architecture-tech-stack.md`, `../../design-system/padrao-visual.md` | UI states use semantic tokens; no hard-coded color/inline text |
| ADR-0002 / ADR-0003 / ADR-0004 | `adr` | `../../decisions/ADR-0002.md`, `../../decisions/ADR-0003.md`, `../../decisions/ADR-0004.md` | workspace TOML storage, Svelte 5 runes, git sidecar constraints |
| `git` program on the machine | `service` | `crates/rest-debug-core/src/git.rs` | missing git / not-a-repo must return readable structured errors; no UI freeze |
| Playwright + mock adapter | `service` | `playwright.config.ts`, `src/lib/api/mock-adapter.ts` | browser verification without desktop shell |

### 3.2 Inputs and outputs

* **Inputs:** user setup choices (workspace name/selection, version-control mode `skip|existing|new`, remote name/url/branch when applicable), explicit re-entry action, cancel action, workspace switch action, collection edit/save actions, and git status/operation results.
* **Outputs:** active workspace binding shown in workbench, version-control active/inactive/unavailable state, persistence indicator state (`unsaved changes`, `saved, not committed`, `committed`, `version control unavailable`), restored workspace context after restart, and structured validation/runtime errors.
* **Never an output / forbidden side effect:** a second workspace or repository created for the same directory on re-entry/rerun; any config/workspace file written on invalid input or cancelled re-entry; a false clean persistence state when git state cannot be read.
* **Security-sensitive output constraint (C6 / RN-027 / RSK-18, resolved; T-204 format clarification):** `remote_url` MUST NOT contain embedded credentials. Validation MUST reject embedded credentials at validation time (before any file is written). Users MUST use git credential helpers or SSH keys for authenticated remote access (security best practice constraint, not a new product decision).
  * **Allowed remote formats (no embedded secret):** `https://<host>/<path>` and `http://<host>/<path>` with no userinfo; `ssh://<host>/<path>` or `ssh://<user>@<host>/<path>` where `<user>` is an SSH login name only (no password/token); SCP-style `<user>@<host>:<path>` (e.g. `git@github.com:org/repo.git`) where the `user@` prefix is the SSH login identity, not a secret.
  * **Rejected remote formats:** any remote whose authority/userinfo contains a password or token (`user:secret@` / `user:token@` — colon before `@` in the userinfo); any `http://` or `https://` remote that carries any userinfo (`user@` or `user:secret@`); any remote that does not match an allowed format above; empty/whitespace-only remote when a remote is required by the selected mode.
  * **Rationale (T-204):** CA-017 previously named only `http://`/`https://`, which conflicted with §3.2's SSH-key guidance and with the wizard's accepted prefixes. The security property is "no secret persisted in versioned `workspace.toml`", not "HTTPS-only transport". SSH user names (`git@`) are protocol identities, not credentials; secrets in userinfo are credentials and remain forbidden.

## 4. Binary Verification Criteria (`PASS` / `FAIL`)

### 4.1 Per-criterion table

| ID | Binary criterion | Command / verification | Expected observation | Fails when |
| :--- | :--- | :--- | :--- | :--- |
| `CA-015` | Setup binds workspace and version control and is not repeated | `cargo test -p rest-debug-core --test wizard_first_run && cargo test -p rest-debug-core --test workspace_session && npm run e2e -- tests/e2e/wizard.spec.ts` | The tests report a passing case where a new configuration with workspace "Core API" and a new repository creates/loads the workspace, the workbench shows Core API as active and version control as active, a created collection is listed under Core API, restarting restores the same workspace/repository state/collection, and rerunning setup over the same configuration creates no second workspace and no second repository | `config.toml`/workspace/repo binding is missing or wrong after setup, restart does not restore context, or rerun duplicates workspace/repository |
| `CA-016` | Skipping version control still persists and switching workspace swaps the context | `cargo test -p rest-debug-core --test workspace_session && npm run e2e -- tests/e2e/workspace.spec.ts` | The tests report a passing case where skip-version-control setup leaves no repository created, the workbench reports version control inactive for that workspace, a saved collection remains present after switching to another workspace and back, and only the selected workspace's collections are visible at a time | A repository is created in skip mode, the collection is lost/missing after switch-back, version control is reported active, or collections cross workspace boundaries |
| `CA-017` | Invalid version-control input is refused without writing | `cargo test -p rest-debug-core --test wizard_first_run && npm run e2e -- tests/e2e/wizard.spec.ts` | The tests report a passing case where a remote containing embedded credentials (any `http(s)://` userinfo, or any `user:secret@`/`user:token@` userinfo in SSH/SCP forms) is refused with a clear/structured invalid-remote error, a malformed/unsupported remote (not matching allowed `http://`, `https://`, `ssh://`, or SCP `user@host:path` format) is refused, the setup does not advance, and no configuration or workspace file is written. A credential-free SSH remote (`ssh://host/path`, `ssh://git@host/path`, `git@host:path`) is accepted as a valid remote format when the selected mode requires one. | A remote with embedded credentials is accepted, an unsupported/malformed remote is accepted, setup advances on invalid input, or any config/workspace file is written despite refusal |
| `CA-029` | Re-entering setup and cancelling leaves the workspace unchanged | `cargo test -p rest-debug-core --test setup_reentry && npm run e2e -- tests/e2e/wizard.spec.ts` | The tests report a passing case where reopening setup shows current binding, cancel closes setup, workspace document and repository are byte-identical before/after (comparison exit code 0 / equivalent byte comparison), and the workbench shows the previous selection | Cancel changes workspace document or repository, creates a second workspace/repo, or loses previous selection |
| `CA-030` | Persistence indicator reflects edit, save and commit transitions | `npm run e2e -- tests/e2e/setup-persistence.spec.ts tests/e2e/git.spec.ts` | The browser tests report a passing case where a committed collection shows `unsaved changes` after an edit, `saved, not committed` after save, and `committed` after successful commit; each state is observed through its `data-testid` | Any state transition is missing/wrong, a stale state remains after save/commit, or states are not observable by stable selectors |
| `CA-031` | Existing repository choice refuses a missing repository without side effects | `cargo test -p rest-debug-core --test git_operations && npm run e2e -- tests/e2e/git.spec.ts` | The tests report a passing case where choosing an existing repository for a folder that is not a repository or when git is missing shows the RN-026 readable error, setup does not advance, and folder listing / workspace files are identical before and after | A generic/empty error is shown, setup advances, files are written/changed, or UI becomes unresponsive |

**Note on `CA-030`.** The four states are observed as user-visible indicator states through stable `data-testid` selectors. The `version control unavailable` state is covered by `CA-031`/`RN-026` error-path verification and must never present a false clean state (`RSK-07`).

### 4.2 Suggested command set (local / CI when wired)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
npm run check
npm run build
npm run check:i18n
npm run check:tokens
npm run e2e
```

Targeted evidence commands for this contract:

```bash
cargo test -p rest-debug-core --test wizard_first_run
cargo test -p rest-debug-core --test workspace_session
cargo test -p rest-debug-core --test git_operations
cargo test -p rest-debug-core --test setup_reentry
npm run e2e -- tests/e2e/wizard.spec.ts
npm run e2e -- tests/e2e/workspace.spec.ts
npm run e2e -- tests/e2e/git.spec.ts
npm run e2e -- tests/e2e/setup-persistence.spec.ts
```

## 5. Readiness Gate

Subject to `skills/documentation/prontidao.md` (`R-01`..`R-07`). Implementation planning and code execution are only permitted after `domain.readiness_gate: "PASS"`.

### Veredito — Spec Readiness Gate (`REQ-0002`)

* **Result:** PASS
* **Artifacts evaluated:** `req-0002-workspace-collection-setup.md` (v1.2.0), `spec/req-0002-workspace-collection-setup.spec` (v1.1.0), `contract-0002-workspace-collection-setup.md` (v1.0.1)
* **Checks:** R-01 PASS | R-02 PASS | R-03 PASS | R-04 PASS | R-05 PASS | R-06 PASS | R-07 PASS
* **Evidence per rule:**

| Rule | Verdict | Evidence |
| :--- | :--- | :--- |
| `R-01` | PASS | No unfilled template marker, open task marker or deferred-decision marker remains in the three artifacts; pending items are explicitly registered as `⏳ PENDENTE` with owner/impact. |
| `R-02` | PASS | Former blocking pendências are resolved/acknowledged with evidence: C6/RN-004/RSK-18 resolved by security constraint — `remote_url` MUST NOT contain embedded credentials, validation rejects embedded credentials before any write, users MUST use git credential helpers or SSH keys (recorded in contract §3.2, §6.2 and DID-REQ-0001 `git.remote_url` row). D3 impact acknowledged as a known consequence of the already-approved D3 decision (REQ-0001 `RF-004`/`RN-007` revision pending in a future wave; REQ-0002 consistent with D3; no remote_url/setup UI semantics contradiction identified). Remaining `⏳ PENDENTE [specification]` is explicitly non-blocking. |
| `R-03` | PASS | `CA-015`, `CA-016`, `CA-017`, `CA-029`, `CA-030`, `CA-031` are defined in REQ-0002 and mirrored in Section 4.1 with command/verification, expected observation and objective failure condition. |
| `R-04` | PASS | `RF-010`, `RF-011`, `RF-022`, `RN-023`..`RN-027`, `CA-015`..`CA-017`, `CA-029`..`CA-031`, `RSK-06`, `RSK-07`, `RSK-18` are referenced consistently across REQ-0002, spec and this contract; baseline REQ-0001 IDs are cited as reused dependencies, not redefined. |
| `R-05` | PASS | Frontmatter is present and aligned to the contract-0001 shape (`type`, `title`, `description`, `resource`, `tags`, `sources`, `generated`, `verified`, `status`, `stale_after`, `domain`). `domain.author` is the physical person Rodrigo Araujo Barbosa and `domain.skill_version` is `documentation@2.0.1`. |
| `R-06` | PASS | Clarification coverage exists in REQ-0002 (8/8) and spec clarification log records resolved/pending items; C6 and D3 impact are explicitly resolved/acknowledged in contract clarification log and resolved-items section. |
| `R-07` | PASS | REQ-0002 states business behavior; the spec provides technical slices/candidate paths/contracts; this contract provides candidate files, dependencies and binary criteria. |

* **Action required (if FAIL):** None. Non-blocking pendências remain tracked in Section 6.1.

## 6. Risks, Open Items, and Pending Decisions

| ID | Type | Description | Owner | Status | Blocking |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `RSK-06` | Risk | User loses track of active workspace after switching | `designer` / `implementer` / `tester-quality` | Open — mitigate with `RF-011`, `RN-024`, `CA-016`, `CA-030` | No |
| `RSK-07` | Risk | Stale "saved" indicator hides an uncommitted change | `implementer` / `tester-quality` | Open — mitigate with `RF-011`, `RN-026`, `CA-030`, `CA-031` | No |
| `RSK-18` | Risk | Repository address with embedded credential is versioned (`workspace.toml` is versioned; `.gitignore` excludes only `*.local.toml` and `.env.local`) | `security-reviewer` / `architecture` / `writer` / `implementer` | Resolved (04/12/2026) — `remote_url` MUST NOT contain embedded credentials; validation rejects embedded credentials before any write; users MUST use git credential helpers or SSH keys. SSH remotes without secrets are allowed (T-204 clarification). Security best practice constraint, not a new product decision. | No |

### 6.1 Pending items

- `⏳ PENDENTE [specification] — dono: writer / architecture` — Confirm whether `RF-011` needs a new persisted document field or can be derived from existing workspace/editor/repository state. Non-blocking for user-visible behavior; must be settled in implementation contract details.

### 6.2 Resolved items (evidence-based)

- **C6 / RN-004 / RSK-18 (resolved 04/12/2026):** `remote_url` MUST NOT contain embedded credentials. Validation MUST reject embedded credentials at validation time, before any file is written. Users MUST use git credential helpers or SSH keys. This is a security best practice constraint (not a new product decision). Recorded in this contract and in `../did/did-req-0001.md` (`git.remote_url` row).
- **T-204 / CA-017 vs §3.2 SSH tension (resolved 05/12/2026, Option A):** CA-017 is clarified to allow credential-free SSH remotes (`ssh://...`, SCP `user@host:path`) in addition to `http(s)://` remotes without userinfo, while continuing to reject any embedded credential (`user:secret@`/token in userinfo; any `http(s)://` userinfo). This aligns CA-017 with §3.2 ("use git credential helpers or SSH keys") and with the security property (no secret persisted in versioned `workspace.toml`). SSH user names (`git@`) are protocol identities, not credentials. Implementation evidence (Wave 1): `wizard.rs` (`is_valid_git_remote`/`is_scp_style_remote`/`has_embedded_credentials`) and `workspace.rs::add_workspace_to_config` accept credential-free SSH/SCP remotes and reject embedded credentials before any write; covered by `crates/rest-debug-core/tests/wizard_credentials.rs` and workspace wizard/session tests. See §3.2 and CA-017.
- **D3 impact (acknowledged 04/12/2026):** D3 (collection variables are the only variables, user-approved decision) means REQ-0001 `RF-004`/`RN-007` will be revised in a future wave to remove variable support from environments; REQ-0002/REQ-0003/REQ-0004 are consistent with D3. This is a known consequence of an already-approved decision, not a new decision. No REQ-0002 remote_url/setup UI semantics contradiction identified.

## 7. Change History and Clarification Log

### 7.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial executable contract created for REQ-0002, covering RF-010/RF-011/RF-022, RN-023..RN-027, CA-015..CA-017/CA-029..CA-031, RSK-06/RSK-07/RSK-18; readiness gate recorded as FAIL due blocking C6/RSK-18 and D3-impact pendências. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.0.1 | Resolved C6/RN-004/RSK-18 with security constraint (`remote_url` MUST NOT contain embedded credentials; validation rejects at validation time; use git credential helpers or SSH keys). Acknowledged D3 impact as known consequence of approved decision (REQ-0001 RF-004/RN-007 revision pending in future wave; REQ-0002 consistent with D3). Readiness gate promoted to PASS; RSK-18 closed as resolved. |
| 05/12/2026 | Rodrigo Araujo Barbosa | 1.0.2 | T-204 (Option A): clarified CA-017/§3.2 tension — credential-free SSH remotes (`ssh://`, SCP `user@host:path`) are allowed; embedded credentials (`user:secret@`, any `http(s)://` userinfo) remain rejected. Updated §3.2, CA-017, RSK-18 note, §6.2 and clarification log. |
| 05/12/2026 | Rodrigo Araujo Barbosa | 1.0.3 | Wave 1 doc sync (T-106): recorded implementation evidence for T-204 SSH/SCP credential-free remote handling (`wizard.rs`, `workspace.rs`, `tests/wizard_credentials.rs`) and aligned contract text with delivered behavior. |

### 7.2 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the contract |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 04/12/2026 | Which artifact is the authoritative business source? | `req-0002-workspace-collection-setup.md` (v1.2.0) is the business source; this contract is the executable brief and the spec is the engineering guide. | Resolved | Contract creation | Sections 1, 3.1, 5 |
| 04/12/2026 | Does this contract redefine REQ-0001 wizard/git behavior? | No. REQ-0001 `RF-001`/`RF-008`/`CA-001`/`CA-008`/`CA-010` remain authoritative baselines; REQ-0002 extends the binding/state/re-entry behavior. | Resolved | Contract creation | Sections 1, 2, 4.1 |
| 04/12/2026 | Is the contract-creation pendência still open? | No. This artifact creates `contract-0002-workspace-collection-setup.md`; the former "contract missing" pendência is resolved. | Resolved | Contract creation | Section 5, 6.1 |
| 04/12/2026 | Can embedded-credential remote URLs be safely versioned? | Resolved by security constraint: `remote_url` MUST NOT contain embedded credentials; validation MUST reject embedded credentials at validation time before any file is written. Users MUST use git credential helpers or SSH keys. Security best practice constraint, not a new product decision. | Resolved | REQ-0002 C6/RSK-18/DID | Sections 3.2, 5, 6 |
| 04/12/2026 | Does RF-011 require a new persisted field? | Not assumed. It may be derived from editor/save/git state; user-visible behavior is defined but implementation detail remains pending. | Pending (not blocking) | REQ-0002/spec | Sections 2.1, 6.1 |
| 04/12/2026 | Does REQ-0001 D3 impact REQ-0002 remote_url/setup UI semantics? | Acknowledged. D3 (collection variables are the only variables, user-approved decision) means REQ-0001 `RF-004`/`RN-007` will be revised in a future wave to remove variable support from environments; REQ-0002 is consistent with D3. No remote_url/setup UI semantics contradiction identified. Known consequence of an already-approved decision, not a new decision. | Resolved (acknowledged) | REQ-0001 D3 / cross-req | Sections 5, 6.2 |
| 04/12/2026 | How is `CA-030` observed? | By stable `data-testid` selectors for the four indicator states across edit/save/commit transitions; `version control unavailable` is covered by error-path verification and must not show a false clean state. | Resolved | Contract creation | Section 4.1 |
| 04/12/2026 | Are candidate target files confirmed? | Existing files were confirmed by codebase inspection (`wizard.rs`, `workspace.rs`, `git.rs`, `commands.rs`, `Wizard.svelte`, `WorkspaceSwitcher.svelte`, `GitPanel.svelte`, `app.svelte.ts`, API adapters, i18n JSONs, e2e specs). New files (`setup_reentry.rs`, `setup-persistence.spec.ts`, possible workbench header component) are candidates and must be confirmed at implementation time. | Resolved | Contract creation | Section 2 |
| 05/12/2026 | T-204: CA-017 requires http/https-only remotes but §3.2 instructs users to use SSH keys; implementation accepts `ssh://`/`git@` prefixes yet `has_embedded_credentials` rejects SCP `git@host:path` as false positive. Which is authoritative? | **Option A selected.** Security property is "no embedded secret persisted in versioned `workspace.toml`", not HTTPS-only transport. Allowed: `http(s)://` without userinfo; `ssh://host/path`; `ssh://user@host/path` (SSH login identity only, no password/token); SCP `user@host:path` (SSH login identity only). Rejected: any `user:secret@`/`user:token@` userinfo (password/token); any `http(s)://` userinfo; malformed/unsupported remotes. CA-017 and §3.2 updated accordingly. Implementation evidence: `wizard.rs`/`workspace.rs` validation and `tests/wizard_credentials.rs` cover credential-free SSH/SCP acceptance and embedded-credential rejection. | Resolved | T-204 architecture decision | Sections 3.2, 4.1 (CA-017), 6.2, 7.1, 7.2 |
