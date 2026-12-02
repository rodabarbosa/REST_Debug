---
type: api
description: "Command contract of the REST Debug desktop shell (Tauri invoke surface) and of the matching frontend adapter interface."
resource: "./api-req-0001.md"
title: "API-REQ-0001 — REST Debug command surface"
tags: [api, contract, integration, tauri]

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
  method: "inspection of the technical specification and of the local design source"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "api-req-0001"
  title_pt: "Command Contract — REST Debug shell"
  version: 1.0.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
---

# API-REQ-0001 — REST Debug command surface

> **Applicability note:** this artifact is mandatory because the application exposes a command surface to its interface. The transport is the local IPC of the desktop shell, not a network API: the commands below are invoked by the frontend adapter through the shell and never from a remote client.

## 1. Objective and Scope

* **Objective:** define every command the desktop shell exposes, with its arguments, its result shape and its error shape, so the frontend adapter and the mock adapter can be implemented against one contract.
* **In scope:** 23 commands grouped as bootstrap (`RF-001`), workspaces (`RF-002`), collections (`RF-003`), environments (`RF-004`), execution (`RF-005`, `RF-006`), trail (`RF-007`), version control (`RF-008`) and presentation (`RF-009`). The enumeration in Section 3.2 is authoritative and the adapter interface in Section 5.1 maps one method to each of those commands.
* **Out of scope:** the payloads sent to the remote services under test — those belong to the user's own requests, not to this application; the version-control transport itself, which is the `git` program on the machine; and HTTP proxy support — the transport is built with `reqwest` using `default-features = false` together with `rustls-tls`, without the `system-proxy` feature, so no proxy is read from the environment and no proxy argument appears in the command surface.

## 2. Identification and Security

| Property | Value |
| :--- | :--- |
| Transport | Local IPC of the desktop shell (Tauri `invoke`); the application opens no listening socket |
| Remote base path | N/A — there is no server side |
| Authentication | None; the commands are reachable only from the local window that the user opened |
| Authorisation | None; the process runs with the rights of the user who started it |
| Credential handling | Values flagged as sensitive are returned in clear text only by the command that reads the environment document; they are masked with `***REDACTED***` in every trail event (`RN-012`) |
| Timeout | The execution command applies the timeout stored in `request_timeout_secs` (`RN-014`) |
| Blocking policy | No command may block the interface thread; execution and version-control operations run on background tasks (`RN-014`, `RN-019`) |
| Rate limit | N/A |

## 3. Contract of Input (Request)

### 3.1 Common argument shapes

| Shape | Fields | Notes |
| :--- | :--- | :--- |
| `BootstrapState` | `first_run: boolean`, `data_root: string \| null` | Returned by `get_bootstrap_state` |
| `WizardInput` | `root_dir: string`, `create_dir_if_missing: boolean`, `git_mode: "skip" \| "use_existing" \| "init_new"`, `git_remote_name: string`, `git_remote_url: string \| null`, `git_branch: string`, `endpoints: Array<{label, base_url}>`, `workspace_name: string`, `workspace_description: string`, `initial_env_name: string`, `initial_base_url_var: string` | Validated before anything is written (`RN-002`, `RN-003`, `RN-004`) |
| `NewWorkspaceInput` | `name: string`, `description: string`, `endpoints: Array<{label, base_url}>`, `initial_env_name: string`, `initial_base_url: string \| null`, `git_config: GitConfig`, `set_as_active: boolean` | Adding a workspace never alters the existing ones (`RN-005`) |
| `CollectionInput` | `file_stem: string`, `doc: CollectionDoc` | The file name is the stable key (`RN-009`) |
| `EnvironmentInput` | `slug: string`, `doc: EnvironmentDoc` | The file name is the stable key (`RN-009`) |
| `RequestSpec` | `method: string`, `url: string`, `query_params: Array<{key, value, enabled}>`, `headers: Record<string, string>`, `body: {kind: "none" \| "json" \| "raw" \| "form", content?: string, fields?: Record<string, string>}` | Exactly one body kind (`RN-011`) |

### 3.2 Commands and arguments

| Command | Arguments | Result shape |
| :--- | :--- | :--- |
| `get_bootstrap_state` | — | `BootstrapState` |
| `run_wizard` | `WizardInput` | `AppConfig` |
| `list_workspaces` | — | `Array<WorkspaceRef>` |
| `add_workspace` | `NewWorkspaceInput` | `WorkspaceRef` |
| `load_active_workspace` | — | `LoadedWorkspace` |
| `switch_workspace` | `workspace_id: string` | `LoadedWorkspace` |
| `set_active_workspace` | `workspace_id: string` | `AppConfig` |
| `list_collections` | — | `Array<{file_stem: string, doc: CollectionDoc}>` |
| `save_collection` | `CollectionInput` | `null` |
| `delete_collection` | `file_stem: string` | `null` |
| `list_environments` | — | `Array<{slug: string, doc: EnvironmentDoc}>` |
| `save_environment` | `EnvironmentInput` | `null` |
| `delete_environment` | `slug: string` | `null` |
| `set_active_environment` | `slug: string` | `LoadedWorkspace` |
| `send_request` | `spec: RequestSpec` | `ExecutionResult` |
| `get_debug_events` | — | `Array<DebugEvent>` |
| `clear_debug_events` | — | `null` |
| `git_status` | — | `GitStatusSummary` |
| `git_commit` | `message: string` | `GitCommandOutput` |
| `git_pull` | `remote: string \| null`, `branch: string \| null` | `GitCommandOutput` |
| `git_push` | `remote: string \| null`, `branch: string \| null`, `set_upstream: boolean` | `GitCommandOutput` |
| `get_theme` | — | `"light" \| "dark" \| "system"` |
| `set_theme` | `theme: "light" \| "dark" \| "system"` | `null` |

### 3.3 Result shapes

```json
{
  "kind": "LoadedWorkspace",
  "reference": { "id": "ws_core_api", "name": "Core API", "path": "workspaces/core-api" },
  "root_path": "/home/user/ApiClientData/workspaces/core-api",
  "doc": {
    "schema_version": 1,
    "id": "ws_core_api",
    "name": "Core API",
    "description": "Core API service",
    "default_environment": "dev",
    "git": {
      "enabled": true,
      "auto_init": true,
      "remote_name": "origin",
      "remote_url": "REPLACE_WITH_LOCAL_TOKEN",
      "branch": "main"
    },
    "endpoints": [{ "id": "ep_1", "label": "Local", "base_url": "http://localhost:8080" }]
  },
  "collections": {},
  "environments": {},
  "active_environment_slug": "dev",
  "warnings": [{ "path": "/home/user/ApiClientData/workspaces/core-api/collections/broken.toml", "message": "invalid TOML" }]
}
```

```json
{
  "kind": "ExecutionResult",
  "request": {
    "method": "GET",
    "url": "http://localhost:8080/users?page=1",
    "headers": { "Accept": "application/json", "Authorization": "Bearer ***REDACTED***" },
    "body": ""
  },
  "response": {
    "status": 200,
    "headers": { "content-type": "application/json" },
    "body": "{\"items\":[]}",
    "elapsed_ms": 148
  },
  "debug_events": [
    { "direction": "OUT", "timestamp_ms": 1767260102000, "method": "GET", "url": "http://localhost:8080/users?page=1", "headers": { "Authorization": "Bearer ***REDACTED***" }, "body": "" },
    { "direction": "IN", "timestamp_ms": 1767260102148, "status": 200, "headers": { "content-type": "application/json" }, "body": "{\"items\":[]}", "elapsed_ms": 148, "error": null }
  ],
  "missing_vars": []
}
```

## 4. Contract of Output (Response)

### 4.1 Success

A successful command returns the shape listed in Section 3.2. Structures are plain data: no callbacks, no streams, no shared mutable handles cross the boundary.

### 4.2 Error shape

Every failure returns a single tagged object. The `kind` field identifies the enumeration variant so the interface can react without parsing a message.

```json
{
  "kind": "not_a_repository",
  "message": "the folder is not a git repository",
  "path": "/home/user/ApiClientData/workspaces/core-api",
  "detail": null
}
```

| `kind` | Origin | When it occurs |
| :--- | :--- | :--- |
| `empty_root_dir` | `WizardError` | The data folder path is empty |
| `root_dir_missing` | `WizardError` | The data folder does not exist and the user did not allow its creation |
| `not_a_directory` | `WizardError` | The data folder path points to a file |
| `empty_workspace_name` | `WizardError` | The workspace name is empty |
| `invalid_endpoint_url` | `WizardError` | An endpoint is not an absolute `http`/`https` address |
| `invalid_git_remote` | `WizardError` | The version-control remote is unusable |
| `io` | `WizardError`, `WorkspaceAddError`, `WorkspaceSessionError`, `SaveDocError` | A filesystem operation failed |
| `serialize_toml` | `WizardError`, `WorkspaceAddError`, `SaveDocError` | A document could not be serialised |
| `git_command` | `WizardError` | A `git` command run by the wizard failed |
| `empty_name` | `WorkspaceAddError` | The workspace name is empty |
| `duplicate_id` | `WorkspaceAddError` | The workspace identifier is already used |
| `duplicate_path` | `WorkspaceAddError` | The workspace folder is already used |
| `deserialize_toml` | `WorkspaceAddError` | An existing document could not be read |
| `workspace_not_found` | `WorkspaceSessionError` | The requested workspace does not exist |
| `no_active_workspace` | `WorkspaceSessionError` | No workspace is active |
| `toml_parse` | `WorkspaceSessionError` | A stored document could not be parsed |
| `invalid_target_path` | `SaveDocError` | The target path of a save is not acceptable |
| `invalid_url` | `BuildError` | The interpolated address is not a valid URL |
| `invalid_method` | `RunnerError` | The method is not one of the supported HTTP methods |
| `invalid_header` | `RunnerError` | A header name or value is not acceptable |
| `http` | `RunnerError` | The transport failed, including a timeout |
| `not_a_repository` | `GitOpError` | The folder is not a repository |
| `empty_commit_message` | `GitOpError` | The commit message is empty |
| `spawn_failed` | `GitOpError` | The `git` program could not be started |
| `command_failed` | `GitOpError` | The `git` program exited with a non-zero code |

### 4.3 Error table by command

| Command | Errors it may return |
| :--- | :--- |
| `run_wizard` | `empty_root_dir`, `root_dir_missing`, `not_a_directory`, `empty_workspace_name`, `invalid_endpoint_url`, `invalid_git_remote`, `io`, `serialize_toml`, `git_command` |
| `add_workspace` | `empty_name`, `duplicate_id`, `duplicate_path`, `invalid_endpoint_url`, `io`, `deserialize_toml`, `serialize_toml` |
| `switch_workspace`, `load_active_workspace`, `set_active_environment` | `workspace_not_found`, `no_active_workspace`, `io`, `toml_parse`, `toml_serialize` |
| `save_collection`, `save_environment`, `delete_collection`, `delete_environment` | `invalid_target_path`, `io`, `serialize_toml` |
| `send_request` | `invalid_url`, `invalid_method`, `invalid_header`, `http` |
| `git_status`, `git_commit`, `git_pull`, `git_push` | `not_a_repository`, `empty_commit_message`, `spawn_failed`, `command_failed` |

### 4.4 Idempotency and concurrency

* A save command with an unchanged document produces an unchanged file; the deterministic-ordering rules keep the byte content stable (`RN-009`).
* A save replaces one file at a time through the atomic-write primitive, so a concurrent reader never observes a partially written document.
* A transport failure still returns the trail collected so far, so the outgoing event is never lost (`RN-017`).
* Commands that touch the network or the `git` program run on background tasks; the interface thread never awaits them (`RN-014`, `RN-019`).

## 5. Diagram of the sequence (Mermaid)

```mermaid
sequenceDiagram
    participant UI as Svelte component
    participant AD as RestDebugAdapter
    participant SH as Tauri shell (commands.rs)
    participant CORE as rest-debug-core

    UI->>AD: sendRequest(spec)
    AD->>SH: invoke("send_request", spec)
    SH->>CORE: execute_request(client, spec, env)
    CORE-->>SH: ExecutionResult with the trail
    SH-->>AD: ExecutionResult
    AD-->>UI: result
    UI->>AD: getDebugEvents()
    AD->>SH: invoke("get_debug_events")
    SH-->>UI: Array of DebugEvent
```

### 5.1 Adapter interface (frontend)

The frontend never calls the shell directly; it calls the interface below. The two implementations — `tauri-adapter.ts` and `mock-adapter.ts` — return the same shapes, so the same component code runs in the desktop shell and in the browser.

| Interface method | Command behind it | Result / error |
| :--- | :--- | :--- |
| `getBootstrapState()` | `get_bootstrap_state` | `BootstrapState` |
| `runWizard(input)` | `run_wizard` | `AppConfig` |
| `listWorkspaces()` | `list_workspaces` | `Array<WorkspaceRef>` |
| `addWorkspace(input)` | `add_workspace` | `WorkspaceRef` |
| `loadActiveWorkspace()` | `load_active_workspace` | `LoadedWorkspace` |
| `switchWorkspace(id)` | `switch_workspace` | `LoadedWorkspace` |
| `setActiveWorkspace(id)` | `set_active_workspace` | `AppConfig` |
| `listCollections()` | `list_collections` | `Array<CollectionEntry>` |
| `saveCollection(input)` | `save_collection` | `void` |
| `deleteCollection(fileStem)` | `delete_collection` | `void` |
| `listEnvironments()` | `list_environments` | `Array<EnvironmentEntry>` |
| `saveEnvironment(input)` | `save_environment` | `void` |
| `deleteEnvironment(slug)` | `delete_environment` | `void` |
| `setActiveEnvironment(slug)` | `set_active_environment` | `LoadedWorkspace` |
| `sendRequest(spec)` | `send_request` | `ExecutionResult` |
| `getDebugEvents()` | `get_debug_events` | `Array<DebugEvent>` |
| `clearDebugEvents()` | `clear_debug_events` | `void` |
| `gitStatus()` | `git_status` | `GitStatusSummary` |
| `gitCommit(message)` | `git_commit` | `GitCommandOutput` |
| `gitPull(remote, branch)` | `git_pull` | `GitCommandOutput` |
| `gitPush(remote, branch, setUpstream)` | `git_push` | `GitCommandOutput` |
| `getTheme()` | `get_theme` | `Theme` |
| `setTheme(theme)` | `set_theme` | `void` |

The mock adapter returns the same error objects as the shell, including the `kind` field, so the interface can render a failure without knowing which adapter is active.

## 6. Traceability and Impacts

* **Business requirement:** `../req-0001-rest-client-mvp.md`
* **Technical specification:** `../spec/req-0001-rest-client-mvp.spec`
* **Executable contract:** `../contract/contract-0001-rest-client-mvp.md`
* **Data dictionary:** `../did/did-req-0001.md`
* **Architecture and technology stack:** `../../architecture-tech-stack.md`
* **Technical components:** `src-tauri/src/commands.rs`, `src-tauri/src/state.rs`, `src/lib/api/adapter.ts`, `src/lib/api/tauri-adapter.ts`, `src/lib/api/mock-adapter.ts`

| Command group | Requirements served |
| :--- | :--- |
| Bootstrap | `req-0001 · RF-001 · RN-001`..`RN-004` |
| Workspaces | `req-0001 · RF-002 · RN-005`..`RN-007` |
| Collections | `req-0001 · RF-003 · RN-008`..`RN-011` |
| Environments | `req-0001 · RF-004 · RN-007 · RN-012` |
| Execution | `req-0001 · RF-005 · RF-006 · RN-010`..`RN-017` |
| Trail | `req-0001 · RF-007 · RN-017 · RN-018` |
| Version control | `req-0001 · RF-008 · RN-019 · RN-020` |
| Presentation | `req-0001 · RF-009 · RN-021 · RN-022` |

## 7. Change History and Clarification Log

### 7.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Command contract created for the REST Debug shell and the frontend adapter |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Command count corrected from 22 to 23 to match the enumeration in Section 3.2 and the shell registration list; HTTP proxy support declared out of scope in Section 1 |

### 7.2 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the API |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 02/12/2026 | Which transport carries the commands? | The local IPC of the desktop shell; no network listener and no remote client | Resolved | Creation | Section 2 |
| 02/12/2026 | Is the command surface authenticated? | No; it is reachable only from the local window the user opened | Resolved | Creation | Section 2 |
| 02/12/2026 | How are failures reported? | One tagged object with a `kind` field taken from the core enumerations | Resolved | Creation | Sections 4.2 and 4.3 |
| 02/12/2026 | Are the clear values of sensitive variables returned? | Only by the command that reads the environment document; the trail always shows `***REDACTED***` | Resolved | Creation | Section 2, `RN-012` |
| 02/12/2026 | Can a failure lose the outgoing trail event? | No; the partial trail is returned with the error | Resolved | Creation | Section 4.4, `RN-017` |
| 02/12/2026 | Does the interface call the shell directly? | No; it calls the adapter interface, which has a shell implementation and a browser implementation | Resolved | Creation | Section 5.1 |
| 02/12/2026 | May a command block the interface thread? | No; execution and version-control commands run on background tasks | Resolved | Creation | Sections 2 and 4.4 |
| 02/12/2026 | Are delete commands part of the surface? | Yes, for collections and environments; they remove one file and never the sibling files | Resolved | Creation | Section 3.2 |
| 02/12/2026 | How many commands does the shell expose? | 23; the enumeration in Section 3.2 and the shell registration list are authoritative, and the adapter interface exposes one method per command | Resolved | Implementation | Section 1, Section 3.2, Section 5.1 |
| 02/12/2026 | Does the command surface configure an HTTP proxy? | No; proxy support is out of scope, and the transport is built with `reqwest` using `default-features = false` together with `rustls-tls`, without the `system-proxy` feature | Resolved | Implementation | Section 1 |
