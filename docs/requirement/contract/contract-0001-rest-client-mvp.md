---
type: contract
title: "CONTRACT-0001 — REST Client MVP"
description: "Executable contract for the REST Debug MVP: stable RF/RN/CA identifiers, candidate target files, dependencies and binary PASS/FAIL verification criteria."
resource: "./contract-0001-rest-client-mvp.md"
tags: [contract, executable, gate]

sources:
  - type: document
    label: "Business requirement"
    url: "../req-0001-rest-client-mvp.md"
  - type: document
    label: "Technical specification"
    url: "../spec/req-0001-rest-client-mvp.spec"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-02T11:55:34Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T11:55:34Z"
  method: "inspection of the requirement triad and of the documentation validator output"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "contract-0001"
  title_pt: "Executable Contract — REST Client MVP"
  version: 1.1.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0001-rest-client-mvp.md"
  source_spec: "req-0001-rest-client-mvp.spec"
  readiness_gate: "PASS"
---

# CONTRACT-0001 — REST Client MVP

## 1. Objective and Scope

Compact, verifiable brief for the execution and the validation of `REQ-0001`. It does not replace `../req-0001-rest-client-mvp.md` (business) nor `../spec/req-0001-rest-client-mvp.spec` (full engineering guide); where this contract is silent, the specification governs.

* **In scope:** the guided first run (`RF-001`), workspace management (`RF-002`), collections and requests (`RF-003`), environments and variables (`RF-004`), variable interpolation (`RF-005`), request execution (`RF-006`), the activity trail (`RF-007`), the version-control bridge (`RF-008`) and appearance plus localization (`RF-009`), together with the rules `RN-001`..`RN-022` and the acceptance criteria `CA-001`..`CA-014`.
* **Out of scope:** gRPC, SOAP/WSDL, OpenAPI and WSDL import, request history, cookie jar, authentication helpers, request builder from schema, packaging and release pipeline.
* **Hard constraint carried from the specification:** the frontend must run in a plain browser against a mock adapter so the interface can be verified with Playwright outside the desktop shell. The adapter boundary is defined in Section 3.2 of the specification.

## 2. Stable Identifiers and Candidate Target Files

### 2.1 Core crate — `crates/rest-debug-core`

| Candidate path | Action | Symbol | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/Cargo.toml` | create | crate manifest | `req-0001 · RF-001`..`RF-009` | `cargo build -p rest-debug-core` succeeds |
| `crates/rest-debug-core/src/lib.rs` | create | module declarations | `req-0001 · RF-001`..`RF-009` | `cargo build --workspace` succeeds |
| `crates/rest-debug-core/src/storage.rs` | create | `write_atomic_file`, `read_toml_files`, `slugify`, `collection_file_path`, `environment_file_path` | `req-0001 · RF-003 · RN-009 · CA-011` | `cargo test -p rest-debug-core --test collection_persistence` |
| `crates/rest-debug-core/src/config.rs` | create | `AppConfig`, `AppSettings`, `WorkspaceRef`, `load_app_config`, `save_app_config` | `req-0001 · RF-002 · RN-005 · RN-006 · CA-002` | `cargo test -p rest-debug-core --test workspace_session` |
| `crates/rest-debug-core/src/workspace.rs` | create | `WorkspaceDoc`, `GitConfig`, `EndpointEntry`, `LoadedWorkspace`, `add_workspace_to_config`, `set_active_workspace`, `load_workspace_by_id`, `switch_workspace` | `req-0001 · RF-002 · RN-005 · RN-006 · RN-007 · CA-002 · CA-014` | `cargo test -p rest-debug-core --test workspace_session` |
| `crates/rest-debug-core/src/collection.rs` | create | `CollectionDoc`, `RequestDoc`, `QueryParam`, `RequestBody`, `save_collection_doc` | `req-0001 · RF-003 · RN-008 · RN-009 · RN-010 · RN-011 · CA-003 · CA-011` | `cargo test -p rest-debug-core --test collection_persistence` |
| `crates/rest-debug-core/src/environment.rs` | create | `EnvironmentDoc`, `EnvVariableDoc`, `save_environment_doc` | `req-0001 · RF-004 · RN-007 · RN-012 · CA-004` | `cargo test -p rest-debug-core --test environment_variables` |
| `crates/rest-debug-core/src/interpolate.rs` | create | `interpolate`, `mask_secret_headers`, `mask_secret_body`, `build_final_url`, `resolve_body`, `apply_resolved_body` | `req-0001 · RF-005 · RN-010 · RN-012 · RN-013 · CA-005` | `cargo test -p rest-debug-core --test interpolation` |
| `crates/rest-debug-core/src/http.rs` | create | `execute_request`, `RunnerError`, `CapturedPayload`, `CapturedResponse`, `ExecutionResult` | `req-0001 · RF-006 · RN-014 · RN-015 · RN-016 · CA-006 · CA-012` | `cargo test -p rest-debug-core --test http_execution` |
| `crates/rest-debug-core/src/debug.rs` | create | `DebugEvent` (`Out`, `In`) | `req-0001 · RF-007 · RN-017 · CA-007` | `cargo test -p rest-debug-core --test http_execution` |
| `crates/rest-debug-core/src/git.rs` | create | `GitOpError`, `ensure_git_repo`, `run_git`, `git_status`, `git_commit`, `git_pull`, `git_push` | `req-0001 · RF-008 · RN-019 · RN-020 · CA-008` | `cargo test -p rest-debug-core --test git_operations` |
| `crates/rest-debug-core/src/wizard.rs` | create | `WizardState`, `WizardStep`, `GitWizardMode`, `WizardError`, `commit_wizard`, `configure_git` | `req-0001 · RF-001 · RN-001 · RN-002 · RN-003 · RN-004 · CA-001 · CA-010` | `cargo test -p rest-debug-core --test wizard_first_run` |
| `crates/rest-debug-core/src/runner.rs` | create | `RunnerController`, `UiRunnerMessage`, `trigger_request`, `poll_ui_messages` | `req-0001 · RF-006 · RN-014 · CA-006` | `cargo test -p rest-debug-core --test http_execution` |

### 2.2 Core crate — test files

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `crates/rest-debug-core/tests/wizard_first_run.rs` | create | first-run creation, idempotent re-run, invalid input refusal | `req-0001 · RF-001 · CA-001 · CA-010` | `cargo test -p rest-debug-core --test wizard_first_run` |
| `crates/rest-debug-core/tests/workspace_session.rs` | create | add, list, switch, persisted active workspace, isolation | `req-0001 · RF-002 · CA-002 · CA-014` | `cargo test -p rest-debug-core --test workspace_session` |
| `crates/rest-debug-core/tests/collection_persistence.rs` | create | identity, order, sibling isolation, no temporary residue | `req-0001 · RF-003 · CA-003 · CA-011` | `cargo test -p rest-debug-core --test collection_persistence` |
| `crates/rest-debug-core/tests/environment_variables.rs` | create | variable map, secret flag, active environment | `req-0001 · RF-004 · CA-004` | `cargo test -p rest-debug-core --test environment_variables` |
| `crates/rest-debug-core/tests/interpolation.rs` | create | resolution, literal unresolved placeholder, missing list | `req-0001 · RF-005 · CA-005` | `cargo test -p rest-debug-core --test interpolation` |
| `crates/rest-debug-core/tests/http_execution.rs` | create | capture, transport failure with preserved `Out`, timeout, secret masking | `req-0001 · RF-006 · RF-007 · CA-006 · CA-007 · CA-012` | `cargo test -p rest-debug-core --test http_execution` |
| `crates/rest-debug-core/tests/git_operations.rs` | create | `NotARepository`, `EmptyCommitMessage`, status parsing | `req-0001 · RF-008 · CA-008` | `cargo test -p rest-debug-core --test git_operations` |

### 2.3 Desktop shell — `src-tauri`

| Candidate path | Action | Symbol | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `src-tauri/Cargo.toml` | create | crate manifest | `req-0001 · RF-001`..`RF-009` | `cargo build -p rest-debug-shell` succeeds |
| `src-tauri/build.rs` | create | Tauri build step | `req-0001 · RF-001`..`RF-009` | `cargo build -p rest-debug-shell` succeeds |
| `src-tauri/tauri.conf.json` | create | window, identifier, `devUrl` | `req-0001 · RF-001`..`RF-009` — strict JSON, registered in Section 2.6 | `npm run dev` serves the interface |
| `src-tauri/src/main.rs` | create | desktop entry point | `req-0001 · RF-001`..`RF-009` | `cargo build -p rest-debug-shell` succeeds |
| `src-tauri/src/lib.rs` | create | command registration | `req-0001 · RF-001`..`RF-009` | every command of `../api/api-req-0001.md` is registered |
| `src-tauri/src/commands.rs` | create | the command handlers listed in `../api/api-req-0001.md` | `req-0001 · RF-001`..`RF-009 · CA-001`..`CA-014` | `cargo test -p rest-debug-shell` succeeds |
| `src-tauri/src/state.rs` | create | data root, active workspace, runner controller | `req-0001 · RF-002 · RF-006 · RN-006 · RN-014` | `cargo test -p rest-debug-shell` succeeds |

### 2.4 Frontend — `src/`

| Candidate path | Action | Symbol | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `package.json` | create | scripts `dev`, `check`, `build`, `check:i18n`, `check:tokens`, `e2e` | `req-0001 · RF-009 · CA-009 · CA-013` — strict JSON, registered in Section 2.6 | `npm run check` and `npm run build` pass |
| `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html` | create | frontend toolchain | `req-0001 · RF-009` | `npm run build` passes |
| `src/main.ts`, `src/App.svelte`, `src/app.css` | create | frontend entry and shell layout | `req-0001 · RF-001`..`RF-009` | `npm run build` passes |
| `src/lib/api/adapter.ts` | create | `RestDebugAdapter` interface | `req-0001 · RF-001`..`RF-009 · CA-001`..`CA-014` | `npm run check` passes; no component imports Tauri directly |
| `src/lib/api/tauri-adapter.ts` | create | adapter backed by `invoke` | `req-0001 · RF-001`..`RF-009` | `npm run check` passes |
| `src/lib/api/mock-adapter.ts` | create | in-memory adapter for browser verification | `req-0001 · RF-009 · CA-009` | `npm run e2e` passes against the Vite dev server |
| `src/lib/api/index.ts` | create | runtime adapter selection | `req-0001 · RF-009` | `npm run e2e` observes the mock adapter |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | create | locale catalogs with identical key sets | `req-0001 · RF-009 · RN-021 · CA-009` — strict JSON, registered in Section 2.6 | `npm run check:i18n` passes |
| `src/lib/i18n/index.ts` | create | locale loading with English fallback | `req-0001 · RF-009 · RN-021 · CA-009` | `npm run e2e` observes the English fallback |
| `src/lib/theme/tokens.css` | create | semantic tokens for light, dark and system | `req-0001 · RF-009 · RN-022 · CA-013` | `npm run check:tokens` passes |
| `src/lib/theme/theme.ts` | create | theme resolution and persistence | `req-0001 · RF-009` | `npm run e2e` observes the theme change |
| `src/lib/components/Wizard.svelte` | create | guided first run | `req-0001 · RF-001 · CA-001 · CA-010` | `npm run e2e` passes |
| `src/lib/components/WorkspaceSwitcher.svelte` | create | workspace list and switch | `req-0001 · RF-002 · CA-002 · CA-014` | `npm run e2e` passes |
| `src/lib/components/RequestEditor.svelte` | create | request definition and send | `req-0001 · RF-003 · RF-005 · RF-006 · CA-003 · CA-005 · CA-006` | `npm run e2e` passes |
| `src/lib/components/ResponseViewer.svelte` | create | status, elapsed time, headers, formatted body | `req-0001 · RF-006 · RN-015 · RN-016 · CA-006` | `npm run e2e` passes |
| `src/lib/components/DebugConsole.svelte` | create | activity trail: clear, filter, copy | `req-0001 · RF-007 · RN-017 · RN-018 · CA-007` | `npm run e2e` passes |
| `src/lib/components/GitPanel.svelte` | create | status, commit, pull, push | `req-0001 · RF-008 · RN-019 · CA-008` | `npm run e2e` passes |
| `src/lib/components/ThemeSwitcher.svelte` | create | light, dark and system selection | `req-0001 · RF-009 · RN-022 · CA-013` | `npm run e2e` passes |
| `src/lib/stores/app.svelte.ts` | create | frontend state with Svelte 5 runes | `req-0001 · RF-001`..`RF-009` | `npm run check` passes |
| `scripts/check-i18n-keys.mjs` | create | locale key-parity check | `req-0001 · RF-009 · RN-021 · CA-009` | `npm run check:i18n` passes |
| `scripts/check-design-tokens.mjs` | create | rejects raw colour literals outside the token file | `req-0001 · RF-009 · RN-022 · CA-013` | `npm run check:tokens` passes |

### 2.5 Verification harness

| Candidate path | Action | Scenario | Traceability | Observation |
| :--- | :--- | :--- | :--- | :--- |
| `playwright.config.ts` | create | browser runner configuration | `req-0001 · RF-001`..`RF-009` | `npm run e2e` starts the Vite dev server and runs against the mock adapter |
| `tests/e2e/wizard.spec.ts` | create | first run in the browser | `req-0001 · RF-001 · CA-001 · CA-010` | `npm run e2e` passes |
| `tests/e2e/workspace.spec.ts` | create | add and switch workspaces | `req-0001 · RF-002 · CA-002 · CA-014` | `npm run e2e` passes |
| `tests/e2e/request.spec.ts` | create | send a request and read the answer | `req-0001 · RF-005 · RF-006 · CA-005 · CA-006` | `npm run e2e` passes |
| `tests/e2e/debug-console.spec.ts` | create | clear, filter and copy the trail | `req-0001 · RF-007 · CA-007` | `npm run e2e` passes |
| `tests/e2e/git.spec.ts` | create | structured version-control errors | `req-0001 · RF-008 · CA-008` | `npm run e2e` passes |
| `tests/e2e/theme-i18n.spec.ts` | create | theme switching and locale fallback | `req-0001 · RF-009 · CA-009 · CA-013` | `npm run e2e` passes |
| `.github/workflows/ci.yml` | alter | add the new commands to the existing jobs | `req-0001 · CA-009 · CA-013` | the job runs the same commands locally |

### 2.6 Traceability in strict-JSON files

Three groups of files of the workspace are strict JSON documents and therefore cannot carry a comment or an inline tag:

| File group | Why the tag is impossible | Registered traceability | Acceptance observation |
| :--- | :--- | :--- | :--- |
| `src-tauri/tauri.conf.json` (Section 2.3) | JSON without comments | `req-0001 · RF-001`..`RF-009` | `npm run dev` serves the interface |
| `package.json` (Section 2.4) | JSON without comments | `req-0001 · RF-009 · CA-009 · CA-013` | `npm run check` and `npm run build` pass |
| `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` (Section 2.4) | JSON without comments | `req-0001 · RF-009 · RN-021 · CA-009` | `npm run check:i18n` passes |

**Rule.** For a file whose format is strict JSON, the reference `req-0001 · RF-### · RN-### · CA-###` is registered in this contract, in the row that lists the file, and no sidecar file is created next to it. The reference stays discoverable from the file path, the acceptance observation of the row is unchanged, and the file itself is verified by the command of that row. Every other file of the workspace carries the reference inline, in the native comment syntax of its language.

## 3. Inputs, Outputs and Dependencies

### 3.1 Dependencies

| Dependency / interface | Type | Reference | Observation |
| :--- | :--- | :--- | :--- |
| Business rules `RN-001`..`RN-022` | `req` | `../req-0001-rest-client-mvp.md` | every rule is implemented or explicitly waived before the acceptance is declared met |
| Technical design | `spec` | `../spec/req-0001-rest-client-mvp.spec` | the implementation follows the slices, the paths and the ordering of Section 4 and Section 6.1 of the specification |
| Command and adapter contract | `api` | `../api/api-req-0001.md` | every command has a matching method on `RestDebugAdapter` and the same error shape on both adapters |
| Persisted document fields | `data` | `../did/did-req-0001.md` | every field written to disk appears in the data dictionary with its type and default |
| `rest-debug-core` crate | `service` | `crates/rest-debug-core` | pure domain; it does not depend on the shell or on the frontend |
| `tauri` 2.x and `tauri-build` 2.x | `service` | `src-tauri/Cargo.toml` | the shell registers the commands; `cargo build -p rest-debug-shell` succeeds |
| `reqwest` 0.12 with `rustls-tls` | `service` | `crates/rest-debug-core/Cargo.toml` | the client applies the configured timeout; no native TLS dependency is required |
| `tokio` 1 with `full` | `service` | `crates/rest-debug-core/Cargo.toml` | the runner uses a channel; no blocking receive on the interface thread |
| `serde` 1 (derive), `serde_json` 1, `toml` 1.x, `thiserror` 2 | `service` | `crates/rest-debug-core/Cargo.toml` | documents round-trip without loss and errors are structured enumerations |
| `directories` | `service` | `crates/rest-debug-core/Cargo.toml` | the per-user configuration location stores only the chosen data root |
| `git` program on the machine | `service` | `crates/rest-debug-core/src/git.rs` | `git version 2.56.1` is available in the development environment; the operations run with `GIT_TERMINAL_PROMPT=0` |
| Rust toolchain | `service` | `Cargo.toml` | `rustc 1.99.1` with edition 2021; `cargo fmt` and `cargo clippy` run without findings |
| `@tauri-apps/api` and `@tauri-apps/cli` 2.13.0 | `service` | `package.json` | the Tauri adapter calls the shell; the mock adapter does not need them at runtime |
| Svelte 5.59.2, TypeScript 6.0.3, Vite 8.4.1, `@sveltejs/vite-plugin-svelte` 7.3.2, `svelte-check` 4.7.9 | `service` | `package.json` | `npm run check` and `npm run build` pass |
| Local test server bound to `127.0.0.1` | `service` | `crates/rest-debug-core/tests/http_execution.rs` | the test starts the server in-process; the port is chosen by the operating system |
| Temporary data root | `service` | `crates/rest-debug-core/tests/` | a guard creates `std::env::temp_dir()/api_runner_test_*` and removes it on drop |

### 3.2 Inputs and outputs of the contract

* **Inputs:** the stored documents (`config.toml`, `workspace.toml`, collection and environment files), the user actions issued through the interface, and the optional secrets held in the active environment.
* **Outputs:** the updated documents written atomically, the captured response (status, elapsed milliseconds, headers, body), the structured activity trail, the structured version-control results, and the structured errors of the enumerations `WizardError`, `WorkspaceAddError`, `WorkspaceSessionError`, `SaveDocError`, `BuildError`, `RunnerError` and `GitOpError`.
* **Never an output:** the clear-text value of a variable flagged as sensitive, except inside the environment document that owns it.

### 3.3 Governing architecture decisions

The six architecture decision records in `docs/decisions/` govern the slices of this contract. Each row names the governed section and the identifiers it serves; the decision itself is recorded in the ADR, not duplicated here.

| ADR | Governed section of this contract | Identifiers served |
| :--- | :--- | :--- |
| [ADR-0001 — Vertical slice organisation](../../decisions/0001-vertical-slice-organisation.md) | §2.1, §2.3, §2.4 — core modules, shell commands and frontend layout | `req-0001 · RF-003 · RN-007 · RN-009` |
| [ADR-0002 — TOML persistence](../../decisions/0002-toml-persistence.md) | §2.1, §2.2 — data root, documents and atomic writes | `req-0001 · RF-001 · RF-002 · RN-002 · RN-005 · RN-006 · RN-009 · RN-020` |
| [ADR-0003 — Transport and TLS](../../decisions/0003-transport-and-tls.md) | §2.1, §3.1 — request execution and TLS posture | `req-0001 · RF-006 · RN-013 · RN-014 · RN-015` |
| [ADR-0004 — Desktop shell security model](../../decisions/0004-desktop-shell-security-model.md) | §2.3, §3.2, §4.1 — capability set, CSP, masking and path containment | `req-0001 · RF-004 · RF-008 · RN-012 · RN-019 · RN-020 · RN-022` |
| [ADR-0005 — Execution model: runner and trail](../../decisions/0005-execution-model-runner-and-trail.md) | §2.1, §2.2 — runner controller and activity trail | `req-0001 · RF-006 · RF-007 · RN-013 · RN-014 · RN-015 · RN-017 · RN-018` |
| [ADR-0006 — Frontend adapter boundary](../../decisions/0006-frontend-adapter-boundary.md) | §2.4, §2.5 — adapter boundary and mock adapter | `req-0001 · RF-009 · RN-021 · RN-022` |

No identifier, rule, criterion, command or failure condition is changed by this cross-reference.

## 4. Binary Verification Criteria (`PASS` / `FAIL`)

### 4.1 Per-criterion table

| ID | Binary criterion | Command / verification | Expected observation | Fails when |
| :--- | :--- | :--- | :--- | :--- |
| `CA-001` | The first run creates the data root and is not repeated | `cargo test -p rest-debug-core --test wizard_first_run` | The test output reports two passing cases: the first creates `config.toml`, `workspaces/<slug>/workspace.toml` and `workspaces/<slug>/environments/<slug>.toml`; the second finds the existing configuration and creates no additional file and no duplicate workspace | `config.toml` or the workspace or environment document is missing after the first run, or the second run rewrites or duplicates anything |
| `CA-002` | Workspaces are added, listed and switched without loss | `cargo test -p rest-debug-core --test workspace_session` | The test output reports a passing case in which the second workspace appears in the list, the first workspace keeps its content and `config.toml` records the active workspace identifier, which is restored on the next load | A workspace is lost, the first workspace content changes, or the active identifier is not persisted or not restored |
| `CA-003` | Requests keep identity, order and definition | `cargo test -p rest-debug-core --test collection_persistence` | The test output reports a passing case in which the collection file shows the new name, the new order, the disabled query parameter and the chosen body kind, and the request identifier is unchanged | The identifier changes, the order is not the requested one, or the disabled parameter or the body kind is not reflected in the file |
| `CA-004` | Environments hold named values and one is active | `cargo test -p rest-debug-core --test environment_variables` | The test output reports a passing case in which the active environment becomes the new one, the edited value appears only in the file of the edited environment and the secret flag is preserved | The new value is written to another file, the active environment does not change, or the secret flag is lost |
| `CA-005` | Placeholders are replaced and missing ones are reported | `cargo test -p rest-debug-core --test interpolation` | The test output reports a passing case in which `{{A}}/{{B}}` resolves to `<value of A>/{{B}}`, `{{B}}` remains literal, the missing list contains `B`, and the request is still sent | The unresolved placeholder is replaced or dropped, the missing variable is not reported, or the request is refused because of it |
| `CA-006` | The answer is captured and failures keep the trail | `cargo test -p rest-debug-core --test http_execution` | The test output reports a passing case in which the local server answer yields status, elapsed milliseconds, headers and body, and a second case in which a refused connection produces an `In` event with `status = null` while the `Out` event is still present | Any of status, elapsed, headers or body is missing, or the `Out` event is lost on a transport failure |
| `CA-007` | The trail is structured, filterable and redacted | `cargo test -p rest-debug-core --test http_execution` and `npm run e2e -- tests/e2e/debug-console.spec.ts` | The Rust test reports that a secret header value appears as `***REDACTED***` in the `Out` event while the header actually sent still carries the original value; the browser test reports that the trail can be cleared, filtered and copied | The secret value appears in the trail, the transmitted header is altered, or one of clear, filter or copy does not work |
| `CA-008` | Version-control failures are structured | `cargo test -p rest-debug-core --test git_operations` | The test output reports a passing case in which `git status` on a non-repository path returns `GitOpError::NotARepository` and `git commit` with an empty message returns `GitOpError::EmptyCommitMessage`, with the interface thread still responsive | A generic or empty error is returned, the commit runs without a message, or the operation blocks the interface thread |
| `CA-009` | The interface builds and the four languages are complete | `npm run check && npm run build && npm run check:i18n && npm run e2e` | All four commands exit with code 0; the key-parity check reports zero missing keys across `en`, `pt`, `es` and `it`; the browser test observes the English text for a key absent from a catalog | Any command exits non-zero, the key sets differ, or a missing key does not fall back to English |
| `CA-010` | The first run refuses invalid input | `cargo test -p rest-debug-core --test wizard_first_run` | The test output reports a passing case in which an empty root path, an address that does not start with `http://` or `https://`, and an empty workspace name each return the matching structured error and write no file | An invalid input is accepted, or a file is written despite the refusal |
| `CA-011` | Saving one collection leaves the other files untouched | `cargo test -p rest-debug-core --test collection_persistence` | The test output reports a passing case in which only the target collection file differs, the sibling collection, the sibling environment and `workspace.toml` keep identical bytes, and no file ending in `.tmp` remains under the tree | A sibling file changes, a temporary file remains, or the target file is not updated |
| `CA-012` | A request that exceeds the time limit is reported | `cargo test -p rest-debug-core --test http_execution` | The test output reports a passing case in which the request to a silent target ends with a timeout error event, the elapsed time is recorded and no task is left running | The call blocks indefinitely, no error event is produced, or the elapsed time is not recorded |
| `CA-013` | Colours come from shared definitions | `npm run check:tokens` | The command exits with code 0 and reports zero raw colour literals outside `src/lib/theme/tokens.css`; light, dark and system are all reachable in the browser test | A raw colour literal exists outside the token file, or one of the three appearance modes is unreachable |
| `CA-014` | Workspaces are isolated from one another | `cargo test -p rest-debug-core --test workspace_session` | The test output reports a passing case in which, after switching, each workspace exposes only its own collections and environments, and no collection of one workspace appears in the other | A collection or environment crosses the workspace boundary |

**Note on `CA-009`.** The criterion is read as two clauses that are satisfied together, and **neither clause is weakened**. The **static clause** — the four catalogs expose the same key set — is observed by `npm run check:i18n`, which exits with code 0 and reports zero missing keys across `en`, `pt`, `es` and `it`. The **runtime clause** — a key absent from the loaded catalog falls back to English — is observed by `npm run e2e`, in a browser test that loads a catalog missing one key through Playwright route interception, without modifying the versioned catalogs on disk. The text of the criterion, the command and the failure condition are unchanged; this note only states which observation covers which clause.

### 4.2 Whole-suite commands already wired into continuous integration

`.github/workflows/ci.yml` runs the eight commands of the verification set (lines 68, 73, 78, 130, 135, 140, 145 and 155):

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

Both manifests exist — `Cargo.toml` and `package.json` at the root of the repository — and the eight commands are declared in them, so the pipeline runs them against the real scaffold. The skip notice emitted at `.github/workflows/ci.yml` lines 82 and 159 is a fallback for a checkout in which a manifest is absent, not the current behaviour.

### 4.3 Execution order of the contract

| Order | Target | Verification | Depends on |
| :--- | :--- | :--- | :--- |
| 1 | `Cargo.toml`, `crates/rest-debug-core/` | `cargo build --workspace` | — |
| 2 | `storage.rs`, `config.rs` | `cargo test -p rest-debug-core --test collection_persistence` | 1 |
| 3 | `collection.rs`, `environment.rs` | `cargo test -p rest-debug-core --test environment_variables` | 2 |
| 4 | `workspace.rs` | `cargo test -p rest-debug-core --test workspace_session` | 3 |
| 5 | `wizard.rs` | `cargo test -p rest-debug-core --test wizard_first_run` | 4 |
| 6 | `interpolate.rs` | `cargo test -p rest-debug-core --test interpolation` | 3 |
| 7 | `debug.rs`, `http.rs`, `runner.rs` | `cargo test -p rest-debug-core --test http_execution` | 6 |
| 8 | `git.rs` | `cargo test -p rest-debug-core --test git_operations` | 1 |
| 9 | `src-tauri/` | `cargo build -p rest-debug-shell` | 1–8 |
| 10 | `src/lib/api/` | `npm run check` | 9 |
| 11 | `src/lib/theme/`, `src/lib/i18n/`, `scripts/check-*.mjs` | `npm run check:i18n && npm run check:tokens` | 10 |
| 12 | `src/lib/components/`, `src/App.svelte` | `npm run build` | 10, 11 |
| 13 | `playwright.config.ts`, `tests/e2e/` | `npm run e2e` | 12 |

## 5. Readiness Gate

Subject to `prontidao.md` (`R-01`..`R-07`). Implementation planning and code execution are only permitted after `domain.readiness_gate: "PASS"`.

### Veredito — Spec Readiness Gate (`REQ-0001`)

* **Result:** PASS
* **Artifacts evaluated:** `req-0001-rest-client-mvp.md` (v1.0.0), `req-0001-rest-client-mvp.spec` (v1.0.0), `contract-0001-rest-client-mvp.md` (v1.0.0)
* **Checks:** R-01 PASS | R-02 PASS | R-03 PASS | R-04 PASS | R-05 PASS | R-06 PASS | R-07 PASS
* **Evidence per rule:**

| Rule | Verdict | Evidence |
| :--- | :--- | :--- |
| `R-01` | PASS | No unfilled template marker, open task marker or deferred-decision marker remains in the three artifacts — a scan of `docs/` for those markers returns no occurrence; the only `N/A` statements are the deliberate non-applicability declarations for the entity-relationship diagram and for the function point count |
| `R-02` | PASS | The only open item is non-blocking and carries an owner: the formal client approval, pending with the repository owner / product owner. It is recorded in the Clarification Log of the requirement, of the specification and of this contract. The npm scripts named by `CA-009` and `CA-013` are declared in `package.json` (lines 12–14) and are executed by the continuous integration (`.github/workflows/ci.yml`, lines 140, 145 and 155), so the former second pending item is closed |
| `R-03` | PASS | `CA-001`..`CA-014` are defined in the requirement, are mirrored one-to-one in Section 4.1 of this contract with an exact command, an expected observation and an objective failure condition |
| `R-04` | PASS | `RF-001`..`RF-009`, `RN-001`..`RN-022`, `CA-001`..`CA-014` and `RSK-01`..`RSK-05` appear once as definitions and are referenced with the same meaning in the requirement, in the specification and in this contract |
| `R-05` | PASS | The frontmatter of the three artifacts is valid OKF v0.2 with `domain.author` set to the physical person Rodrigo Araujo Barbosa, `domain.skill_version` set to `documentation@2.0.1` and no `## Metadados` section in the body |
| `R-06` | PASS | The Clarification Log covers the eight required areas (language, transports, request history, authentication helpers, browser verification, data folder default, function point count, approval) and the single pending item does not affect scope, rules or acceptance |
| `R-07` | PASS | The requirement carries no technical jargon; the specification carries the layer and slice map, the exact target paths, the class, sequence and flow diagrams, the persisted document model, the adapter boundary and the command and data-dictionary cross-references; this contract lists the candidate paths, the dependencies and the binary criteria |

* **Action required (if FAIL):** —

## 6. Change History and Clarification Log

### 6.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Executable contract created for the REST Client MVP, with the Spec Readiness Gate verdict recorded |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Synchronised with the foundation scaffold: strict-JSON traceability exemption registered in Section 2.6 and marked on the affected rows, the two-clause reading of `CA-009` attached as a note without changing the criterion, Section 4.2 expanded from five to the eight commands with the real `ci.yml` line numbers, and the obsolete skip-notice paragraph removed; rule `R-02` now leaves only the client approval open |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Added Section 3.3, a compact cross-reference from the contract to the six architecture decision records; no identifier, criterion, command or failure condition was changed |

### 6.2 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the contract |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 02/12/2026 | In which language are the artifacts written? | English, as required by the repository governance rules, which take precedence over the documentation-skill default | Resolved | Creation | Whole document; language only |
| 02/12/2026 | Which transports are contracted? | Plain web requests only; gRPC and SOAP/WSDL stay in the roadmap and are not contracted | Resolved | Creation | `RF-006`, `CA-006` |
| 02/12/2026 | Is the request history contracted? | No; the activity trail covers the current session only and is not persisted | Resolved | Creation | `RF-007`, `CA-007` |
| 02/12/2026 | Are authentication helpers contracted? | No; a sensitive value is an ordinary environment variable carrying the sensitive flag | Resolved | Creation | `RF-004`, `RN-012` |
| 02/12/2026 | Must the interface be verifiable outside the desktop shell? | Yes, as a verification condition; the adapter boundary with the mock adapter is contracted and the browser tests run against it | Resolved | Creation | Sections 2.4, 2.5 and 4.1 |
| 02/12/2026 | Where is the data root chosen? | By the user during the guided first run; the per-user configuration location only remembers the choice and is not part of the acceptance criteria | Resolved | Creation | `RN-001`, `RN-002`, `CA-001` |
| 02/12/2026 | Is the function point count contracted? | No; it is kept as an explicit non-applicable statement in the requirement | Resolved | Creation | Section 1 |
| 02/12/2026 | Which approval is still outstanding? | Formal client approval is pending; it does not change the scope, the rules or the acceptance criteria and therefore does not block the readiness gate | Pending (not blocking) | Creation | Section 5, rule `R-02` |
| 02/12/2026 | Which commands of Section 4.1 do not exist yet? | `npm run check:i18n`, `npm run check:tokens` and `npm run e2e`; they are declared in `package.json` (lines 12–14) and executed by the continuous integration (`.github/workflows/ci.yml`, lines 140, 145 and 155) | Resolved | Implementation | Section 4.2, `CA-009`, `CA-013` |
| 02/12/2026 | Can the strict-JSON files carry the traceability tag? | No. `package.json`, `src-tauri/tauri.conf.json` and the four locale catalogs are strict JSON and cannot hold a comment. Their `req-0001 · RF-###` reference is registered in Section 2.6 as a canonical rule, and no sidecar file is created next to them | Resolved | Implementation | Sections 2.3, 2.4 and 2.6 |
| 02/12/2026 | How is `CA-009` satisfied without weakening it? | By two observations that cover the two clauses together: the static parity check `npm run check:i18n` for the identical key sets, and a runtime observation, in the browser, of the English text for a key absent from the loaded catalog, obtained by Playwright route interception without modifying the versioned catalogs. The text of the criterion, its command and its failure condition are unchanged | Resolved | Implementation | Section 4.1, note on `CA-009` |
