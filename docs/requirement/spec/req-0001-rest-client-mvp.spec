---
type: spec
title: "SPEC REQ-0001 — REST Client MVP"
description: "Technical engineering specification for the REST Debug MVP: layered Rust core, Tauri command surface, Svelte 5 frontend with a swappable adapter boundary, TOML persistence model and deterministic verification commands."
resource: "./req-0001-rest-client-mvp.spec"
tags: [spec, engineering, architecture, implementation]

sources:
  - type: document
    label: "Business requirement (origin)"
    url: "../req-0001-rest-client-mvp.md"
  - type: document
    label: "Architecture and technology stack"
    url: "../../architecture-tech-stack.md"
  - type: document
    label: "Project constitution"
    url: "../../constituicao.md"
  - type: document
    label: "Repository governance rules"
    url: "../../AGENTS.md"
  - type: document
    label: "Product README"
    url: "../../README.md"
  - type: document
    label: "Local design source (not versioned)"
    url: "../../../temp/project.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-02T11:55:34Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T11:55:34Z"
  method: "inspection of the local design source, the repository governance rules and the pinned dependency versions"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "req-0001.spec"
  title_pt: "Technical Specification — REST Client MVP"
  version: 1.5.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  req_origem: "../req-0001-rest-client-mvp.md"
  contract_ref: "../contract/contract-0001-rest-client-mvp.md"
  coverage_clarification: "8/8"
  tasks_status: "M — implementation backlog defined in Section 7"
  der: "N/A — no relational store; documents are persisted as TOML files"
---

# SPEC REQ-0001 — REST Client MVP

## 1. Business Requirement Summary

* **Origin:** `../req-0001-rest-client-mvp.md` (version `1.0.0`).
* **What:** a desktop client that lets a developer define an HTTP request once and reuse it across environments. It covers nine functional requirements — guided first-run setup (`RF-001`), workspace management (`RF-002`), collections and requests (`RF-003`), environments and variables (`RF-004`), variable interpolation (`RF-005`), request execution (`RF-006`), an activity log (`RF-007`), version-control integration (`RF-008`) and theming plus localization (`RF-009`) — governed by 22 business rules (`RN-001`..`RN-022`) and verified by 14 acceptance criteria (`CA-001`..`CA-014`).
* **Why:** today the request, its per-stage addresses and its credentials live in text editors, shell history and browser tabs; every environment switch is a manual rewrite and every failure is unexplained because nothing recorded what was actually sent. The deliverable removes that rework by recording the exact bytes sent and received.
* **Success condition (business):** a developer completes the guided setup, defines one request against a local server, sends it, reads the answer and the activity trail, and commits the work — without writing a script.

## 2. Architecture, Patterns and Applicable Decisions

### 2.1 Architectural and governance references

| Reference | Version / Date | Section / Decision | Application in this requirement |
| :--- | :--- | :--- | :--- |
| `docs/architecture-tech-stack.md` | 1.0.0 | Layering and stack | Svelte UI → Tauri commands → Rust core → disk/network/git; pinned versions and verification commands per layer |
| `docs/constituicao.md` | 1.0.0 | One-way dependency, single owner, secret masking, versioned schema, deterministic ordering | Binding constraints reproduced in Sections 3, 5 and 6 |
| `docs/decisions/` | 1.0.0 | The architectural decision records are being produced in this same wave: `0001-vertical-slice-organisation.md`, `0002-toml-persistence.md`, `0003-transport-and-tls.md`, `0004-desktop-shell-security-model.md`, `0005-execution-model-runner-and-trail.md` and `0006-frontend-adapter-boundary.md` | The slice organisation, the persistence technology, the transport and TLS posture, the desktop security model, the execution model and the frontend adapter boundary are the decisions this specification implements; no deviation is expected |
| `AGENTS.md` (repository) | current | Vertical slices, dependency direction, i18n catalogs, semantic tokens | Section 3.1 slice map; Section 4.3 conventions; `CA-009`, `CA-013` |

### 2.2 Applied design patterns

* **Layered architecture with one-way dependencies.** The frontend never calls the core directly; it calls a Tauri command. The core never imports the frontend. Enforced by crate boundaries: `src-tauri` depends on `rest-debug-core`; `rest-debug-core` depends on no workspace member.
* **Vertical slices inside the core.** The core is organised by feature — `workspace`, `collection`, `environment`, `http`, `debug`, `git` — not by technical layer. Each slice owns its model, its persistence and its rules, and exposes plain functions; a shared `storage` module owns the atomic-write primitive. Justification: repository `AGENTS.md` (line 23) mandates vertical slices; the repository `AGENTS.md` (line 23) also forbids the core from importing the UI.
* **Ports and adapters at the UI boundary.** The frontend talks to a single `RestDebugAdapter` interface. Two adapters implement it: the Tauri adapter (desktop) and the mock adapter (browser). This is the mechanism that makes the UI verifiable outside the desktop shell (Section 3.4).
* **Adapters at the I/O boundary of the core.** The core talks to the filesystem, the network and the `git` binary through thin, injectable functions (`run_git`, the `reqwest::Client` passed in, path roots passed in). Justification: every core function that touches the outside world takes its boundary as an argument, which is what makes the deterministic tests in Section 6.3 possible.
* **Immutable documents with explicit ordering.** Every persisted document is a `serde` struct serialized to TOML; `BTreeMap` gives deterministic (alphabetical) key order for headers and variables, and an explicit `order: u32` field gives deterministic request order.
* **Atomic write.** Every file replacement goes through `write_atomic_file` (`storage.rs:52`): `create_dir_all` on the parent, a unique sibling `.{name}.{pid}.{seq}.tmp` name from an `AtomicU64` counter, `create_new(true)`, `write_all`, `sync_all`, then `fs::rename`. On any error the temporary file is removed and the previous file keeps its exact bytes. Environment documents are created with mode `0o600` (`storage.rs:69-76`, `#[cfg(unix)]` with `OpenOptionsExt::mode`) before the rename, so a stored secret is never broadly readable.
* **Path containment.** Every document path passes `contained_path` (`storage.rs:36`, `storage.rs:202`): each component must be `Normal`, the root is canonicalized, `symlink_metadata` is checked prefix by prefix, symlinks and I/O errors are refused, and `NotFound` is tolerated only on the last component. File stems must match the `is_safe_stem` allowlist `^[A-Za-z0-9_-]+$`.
* **No deviation from the architecture baseline.** No hexagonal framework, no event bus, no ORM, no dependency-injection container.

### 2.3 Explicitly rejected alternatives

| Alternative | Why rejected |
| :--- | :--- |
| A relational database for workspaces, collections and environments | The repository roadmap defines the persistence as reviewable text files; `AGENTS.md` requires textual, human-reviewable persistence |
| Storing secrets in the environment file in plain text with a `secret` flag only | The flag exists to mask the value in diagnostics; the value itself is stored on disk and is therefore covered by the "no credentials in versioned files" rule — see `RSK-01` and `RN-020` |
| Running HTTP requests directly from the UI thread | Blocking the UI thread would freeze the window during slow calls and during `git` invocations |
| Binding the UI to Tauri APIs only, with no adapter | The UI could then not be exercised in a browser, and the Playwright verification loop would be impossible |

## 3. Structural Modelling: Modules, Documents and Data Flow

### 3.1 Affected components and layers

| Component / Layer | Exact path / identifier | Current responsibility | Change required by this requirement | Dependencies / contracts |
| :--- | :--- | :--- | :--- | :--- |
| Workspace root manifest | `Cargo.toml` (repository root) | Does not exist | Create the workspace manifest with members `crates/rest-debug-core`, `src-tauri` | Rust edition 2021; workspace dependency table |
| Domain core crate | `crates/rest-debug-core/` | Does not exist | Create the pure domain crate: models, interpolation, HTTP execution, persistence, git operations | `serde`, `serde_json`, `toml`, `thiserror`, `reqwest`, `tokio`, `url`, `directories`; no UI dependency |
| Shared error taxonomy | `crates/rest-debug-core/src/error.rs` | — | Create one definition of `ErrorCode`, `ErrorPayload`, the `CoreError` trait and all seven error enums; every slice re-exports the enum it owns | `serde`, `thiserror`; no dependency on a slice |
| Workspace slice | `crates/rest-debug-core/src/workspace.rs` | — | Create: workspace document model, load/add/switch, isolation | `storage`, `config`, `error` |
| Collection slice | `crates/rest-debug-core/src/collection.rs` | — | Create: collection and request model, per-file save, ordering | `storage` |
| Environment slice | `crates/rest-debug-core/src/environment.rs` | — | Create: environment and variable model, per-file save | `storage` |
| Interpolation slice | `crates/rest-debug-core/src/interpolate.rs` | — | Create: placeholder resolution, secret masking, URL and body resolution | `environment`, `collection` |
| HTTP slice | `crates/rest-debug-core/src/http.rs` | — | Create: request execution, capture, timeout | `interpolate`, `debug`, `reqwest` |
| Debug slice | `crates/rest-debug-core/src/debug.rs` | — | Create: structured trace events | `serde` |
| Git slice | `crates/rest-debug-core/src/git.rs` | — | Create: status, commit, pull, push over the `git` binary | `std::process::Command` |
| Storage slice | `crates/rest-debug-core/src/storage.rs` | — | Create: atomic write, path helpers, slugify, tolerant directory load | `toml`, `serde` |
| Wizard slice | `crates/rest-debug-core/src/wizard.rs` | — | Create: first-run flow, validation, initial document creation | `config`, `workspace`, `environment`, `storage`, `git` |
| Config slice | `crates/rest-debug-core/src/config.rs` | — | Create: application configuration document and load/save | `storage` |
| Async runner | `crates/rest-debug-core/src/runner.rs` | — | Create: channel-based execution controller that never blocks the UI thread | `http`, `debug`, `tokio` |
| Shell crate | `src-tauri/` | Does not exist | Create: Tauri shell, command handlers, application state | `rest-debug-core`, `tauri` 2.x |
| Command surface | `src-tauri/src/commands.rs` | — | Create: the commands described in `../api/api-req-0001.md` | `rest-debug-core` |
| Frontend | `src/` | Does not exist | Create: Svelte 5 + TypeScript frontend, adapter boundary, i18n catalogs, design tokens | `@tauri-apps/api`; no core dependency |
| Adapter boundary | `src/lib/api/` | — | Create: `adapter.ts` (interface), `tauri-adapter.ts`, `mock-adapter.ts`, `index.ts` (selection) | `../api/api-req-0001.md` |
| Verification harness | `tests/e2e/`, `playwright.config.ts` | — | Create: browser-driven acceptance tests against the mock adapter | `@playwright/test` |

The error taxonomy is **shared, not duplicated per slice**. `WizardError`, `WorkspaceAddError`, `WorkspaceSessionError`, `SaveDocError`, `BuildError`, `RunnerError` and `GitOpError` are all declared in `error.rs` (`error.rs:119`, `:151`, `:177`, `:197`, `:211`, `:219`, `:239`) and re-exported by the slice that owns the operation — for example `workspace.rs:12`, `collection.rs:12` and `environment.rs:11`. A slice therefore never defines its own error enum; it points at the single definition.

### 3.2 Module diagram (Mermaid)

```mermaid
classDiagram
    class AppConfig {
        +schema_version: u32
        +app: AppSettings
        +workspaces: Vec~WorkspaceRef~
    }
    class AppSettings {
        +active_workspace_id: Option~String~
        +theme: String
        +request_timeout_secs: u64
        +mask_secrets_in_debug: bool
    }
    class WorkspaceRef {
        +id: String
        +name: String
        +path: String
    }
    class WorkspaceDoc {
        +schema_version: u32
        +id: String
        +name: String
        +description: String
        +default_environment: Option~String~
        +git: GitConfig
        +endpoints: Vec~EndpointEntry~
    }
    class GitConfig {
        +enabled: bool
        +auto_init: bool
        +remote_name: Option~String~
        +remote_url: Option~String~
        +branch: Option~String~
    }
    class EndpointEntry {
        +id: String
        +label: String
        +base_url: String
    }
    class CollectionDoc {
        +schema_version: u32
        +id: String
        +name: String
        +description: String
        +requests: Vec~RequestDoc~
    }
    class RequestDoc {
        +id: String
        +name: String
        +method: String
        +url: String
        +description: String
        +order: u32
        +query_params: Vec~QueryParam~
        +headers: BTreeMap~String,String~
        +body: RequestBody
    }
    class QueryParam {
        +key: String
        +value: String
        +enabled: bool
    }
    class BodyKind {
        <<enumeration>>
        none
        json
        raw
        form
    }
    class RequestBody {
        +kind: BodyKind
        +content: String
        +fields: BTreeMap~String,String~
    }
    class EnvironmentDoc {
        +schema_version: u32
        +id: String
        +name: String
        +variables: BTreeMap~String,EnvVariableDoc~
    }
    class EnvVariableDoc {
        +value: String
        +secret: bool
    }
    class DebugEvent {
        <<enumeration>>
        Out
        In
    }
    class CapturedResponse {
        +status: u16
        +headers: BTreeMap~String,String~
        +body: String
        +display_body: String
        +elapsed_ms: u128
    }
    class ExecutionResult {
        +request: CapturedPayload
        +response: CapturedResponse
        +debug_events: Vec~DebugEvent~
        +missing_vars: Vec~String~
    }
    class WorkspaceWarning {
        +path: String
        +message: String
    }
    class LoadedWorkspace {
        +kind: "LoadedWorkspace"
        +reference: WorkspaceRef
        +root_path: String
        +doc: WorkspaceDoc
        +collections: BTreeMap~String,CollectionDoc~
        +environments: BTreeMap~String,EnvironmentDoc~
        +active_environment_slug: Option~String~
        +warnings: Vec~WorkspaceWarning~
    }
    class GitStatusSummary {
        +branch: Option~String~
        +changes: Vec~GitFileChange~
        +is_clean: bool
    }

    AppConfig --> AppSettings
    AppConfig --> WorkspaceRef
    WorkspaceRef --> LoadedWorkspace
    WorkspaceDoc --> GitConfig
    WorkspaceDoc --> EndpointEntry
    LoadedWorkspace --> WorkspaceDoc
    LoadedWorkspace --> CollectionDoc
    LoadedWorkspace --> EnvironmentDoc
    LoadedWorkspace --> WorkspaceWarning
    CollectionDoc --> RequestDoc
    RequestDoc --> QueryParam
    RequestDoc --> RequestBody
    RequestDoc --> BodyKind
    EnvironmentDoc --> EnvVariableDoc
    ExecutionResult --> CapturedResponse
    ExecutionResult --> DebugEvent
```

**Discriminators and tags.** Two API-facing shapes carry an explicit `kind` discriminator so the frontend can select the variant without inspecting its fields: `LoadedWorkspace` uses `"LoadedWorkspace"` (`workspace.rs:145`) and `ExecutionResult` uses `"ExecutionResult"` (`http.rs:69`). `DebugEvent` carries a `direction` tag with the values `OUT` and `IN` (`debug.rs:21`), which is the serialised form of the `Out` and `In` variants shown above.

### 3.3 Persistence model

The application owns no relational store. **DER: N/A** — there is no schema, no migration and no query layer. Persistence consists of four kinds of TOML document plus one ignore file under a **data root chosen by the user in the first-run wizard** (`RF-001`, `CA-001`, `ADR-0002`). The authoritative field list lives in `../did/did-req-0001.md`; the on-disk layout is:

```text
<data-root>/
  config.toml
  .gitignore
  workspaces/
    <workspace-slug>/
      workspace.toml
      collections/
        <collection-slug>.toml
      environments/
        <environment-slug>.toml
```

`config.toml` sits at the data root and holds `active_workspace_id`, `theme`, `request_timeout_secs` and `mask_secrets_in_debug` in `[app]` (`config.rs:89-102`) plus the `[[workspaces]]` list of known workspaces. It has **no `[git]` table**. Each workspace lives in its own `workspaces/<slug>/` directory: `workspace.toml` holds the endpoint list (`[[endpoints]]`) and the `[git]` configuration captured by the wizard (`GitConfig`, `workspace.rs:340-355`), while `collections/` and `environments/` hold **one file per document** (`<slug>.toml`). The display name is never used as a file name; the slug is the stable key (`RN-009`).

Document responsibilities:

| Document | Owner slice | Written by | Contains |
| :--- | :--- | :--- | :--- |
| `config.toml` | `config` | `save_app_config` (atomic) | `schema_version`, `[app]` settings (`active_workspace_id`, `theme`, `request_timeout_secs`, `mask_secrets_in_debug`), `[[workspaces]]` references; no `[git]` table |
| `workspace.toml` | `workspace` | `add_workspace_to_config`, wizard commit | `schema_version`, identity, `default_environment`, `[git]`, `[[endpoints]]` |
| `collections/<slug>.toml` | `collection` | `save_collection_doc` | `schema_version`, identity, `[[requests]]`; one file per collection |
| `environments/<slug>.toml` | `environment` | `save_environment_doc` | `schema_version`, identity, `[variables.KEY]`; one file per environment, created with mode `0o600` on Unix |
| `.gitignore` | `wizard` | wizard commit | `*.local.toml`, `.env.local` |

Ordering and determinism rules applied to documents:

* Every document carries `schema_version`, a `u32` whose current marker value is `1` (`lib.rs:29`, `lib.rs:35`; the same type and default are recorded in `../did/did-req-0001.md`). The marker is written explicitly on every persisted document, never inferred from its absence.
* Fields that may be absent in an older document are filled by serde defaults. In particular `git.enabled` and `git.auto_init` default to `false`, so a workspace document that omits `[git]` does not enable version control implicitly.
* `headers` and `variables` are `BTreeMap`, therefore serialized in alphabetical order; requests are sorted by their explicit `order` field before serialization and after loading. Both rules make file content and request order deterministic.
* Directory loads sort the file paths before reading, so the result does not depend on the operating system.
* A malformed sibling file produces a warning entry, not a load failure — one broken file must not hide the rest of the workspace (`RN-009`).
* Renaming a collection or environment display name must not rename its file; the file name is the stable key (`RN-009`).
* Persisted-document failures use the canonical error key `serialize_toml` (`error.rs:35`); `toml_serialize` remains the distinct workspace-session variant (`error.rs:37`). Both are declared once in the shared error taxonomy.

#### 3.3.1 Write and path guarantees

* **Atomic replacement.** `write_atomic_file` (`storage.rs:52`) creates the parent directory, reserves a unique sibling `.{name}.{pid}.{seq}.tmp` name from an `AtomicU64` counter, opens it with `create_new(true)`, writes and `sync_all`s the bytes, then renames it over the target. A failure removes the temporary file and leaves the previous document byte-identical; no reader can observe a partial document. This is the mechanism behind the byte-identical sibling assertion of `CA-011`.
* **Secret file permissions.** On Unix, environment documents are opened with mode `0o600` through `OpenOptionsExt::mode` under `#[cfg(unix)]` (`storage.rs:69-76`) before the rename. Other users on the same machine cannot read a stored secret (`RN-012`, `RN-020`, `RSK-01`).
* **Path containment.** `contained_path` (`storage.rs:36`, `storage.rs:202`) requires every path component to be `Normal`, canonicalizes the root, checks `symlink_metadata` on each prefix, refuses symlinks and I/O errors, and tolerates `NotFound` only on the last component. `is_safe_stem` restricts slugs to `^[A-Za-z0-9_-]+$`. A crafted slug or symlink therefore cannot write outside the data root. Deletions use the same boundary through `safe_delete_target` (`commands.rs:385`): the stem allowlist is checked first (`commands.rs:390`), then `contained_path` canonicalization with per-component `symlink_metadata` and symlink refusal (`commands.rs:399`), and only then may `fs::remove_file` run. A rejection maps to `SaveDocError::InvalidTargetPath` → `ShellError { kind: "invalid_target_path" }`; the file and its siblings stay unchanged (`RF-001`..`RF-009`, `CA-001`..`CA-014`).
* **Idempotent first run.** `commit_wizard` checks `config_file_path(&root).exists()` before any write (`wizard.rs:311-314`). A second run adds no file and no workspace (`CA-001`).

#### 3.3.2 Ignore file and privacy

The wizard writes `.gitignore` at the data root with `*.local.toml` and `.env.local`. These machine-local overrides stay out of version control, so a developer can keep a local endpoint or credential override without committing it (`RN-020`, `RSK-01`; see also Section 6.2, "Environment values marked as secret are still stored on disk"). This rule applies to the ignore file the application creates in the data root, not to the repository-level `.gitignore` described in `../../architecture-tech-stack.md`, Section 6.

### 3.4 The adapter boundary (verification-grade constraint)

The frontend must be runnable in a plain browser, against a mock adapter, so the interface can be verified with Playwright **outside** the desktop shell. This is a hard requirement of this specification, not an optional convenience.

```mermaid
flowchart LR
    subgraph Browser["Browser (Vite dev server)"]
        UI[Svelte 5 components]
        SEL["src/lib/api/index.ts<br/>adapter selection"]
        MOCK["src/lib/api/mock-adapter.ts<br/>in-memory fixtures"]
        UI --> SEL
    end
    subgraph Shell["Desktop shell"]
        TA["src/lib/api/tauri-adapter.ts"]
        CMD["src-tauri/src/commands.rs"]
        CORE["crates/rest-debug-core"]
        TA -->|"invoke(command, args)"| CMD
        CMD --> CORE
    end
    SEL -->|"Tauri runtime present"| TA
    SEL -->|"otherwise"| MOCK
```

Selection rule (deterministic, no build flag needed for local verification):

1. `src/lib/api/index.ts` checks whether the Tauri runtime is present in the browser context (the Tauri 2 global `__TAURI_INTERNALS__`).
2. If present → the Tauri adapter is instantiated.
3. Otherwise → the mock adapter is instantiated, backed by an in-memory fixture that mirrors the shapes defined in `../api/api-req-0001.md`.

Consequences for the implementation:

* The interface `RestDebugAdapter` in `src/lib/api/adapter.ts` is the single surface the components use; a component may not call `invoke` directly.
* The mock adapter must return the same TypeScript types as the Tauri adapter, including the error shapes, so the same component code paths run in both environments.
* The mock adapter is a test double, not a second implementation of the domain: it stores fixtures in memory and never writes files, runs `git` or opens sockets.
* Playwright drives the browser build (`npm run dev`) against the mock adapter; the Tauri shell is exercised separately through the same command surface.
* The adapter boundary is therefore also the boundary that keeps the core free of UI concerns (repository `AGENTS.md`, line 23).

### 3.5 Request execution flow (Mermaid)

```mermaid
flowchart TD
    A[Request selected in the editor] --> B[Spec assembled from the request document]
    B --> C[interpolate: URL, query keys and values, headers, body]
    C --> D{Placeholder unresolved?}
    D -->|"yes"| E[Keep the placeholder literal<br/>and collect the name in missing_vars]
    D -->|"no"| F[build_final_url: parse URL, append enabled query params]
    E --> F
    F --> G{URL valid?}
    G -->|"no"| H[BuildError::InvalidUrl]
    G -->|"yes"| I[resolve_body: none / json / raw / form]
    I --> J[Mask secret values for the trace only]
    J --> K[Push the OUT event]
    K --> L[Send through reqwest with the configured timeout]
    L --> M{Transport succeeded?}
    M -->|"no"| N[Push the IN event with status = null<br/>and the error message]
    M -->|"yes"| O[Capture status, headers, raw body, display_body and elapsed time]
    N --> P[Return the partial trace together with the error]
    O --> Q[Push the IN event]
    Q --> R[Format the body into display_body; non-JSON bytes stay unchanged]
    R --> S[Return ExecutionResult]
```

### 3.6 Sequence diagram — sending a request (Mermaid)

```mermaid
sequenceDiagram
    actor User
    participant UI as Svelte UI
    participant AD as RestDebugAdapter
    participant CMD as Tauri command
    participant RN as RunnerController
    participant CORE as http::execute_request
    participant SRV as Target service

    User->>UI: Press Send
    UI->>AD: sendRequest(spec)
    AD->>CMD: invoke("send_request", spec)
    CMD->>RN: trigger_request(spec)
    RN->>CORE: execute_request(client, spec, env, timeout_secs, tx)
    CORE-->>RN: DebugEvent::Out (timestamp, method, url, headers, body)
    RN-->>UI: UiRunnerMessage::DebugLog(Out)
    CORE->>SRV: HTTP request in a spawned task
    alt transport failure
        SRV-->>CORE: connection error
        CORE-->>RN: DebugEvent::In (status = null, error)
        RN-->>UI: UiRunnerMessage::DebugLog(In)
        CMD-->>AD: error result
        AD-->>UI: structured error
    else timeout
        CORE->>CORE: select! sleep expires; abort the in-flight task, then await it
        CORE-->>RN: DebugEvent::In (status = null, timeout error)
        RN-->>UI: UiRunnerMessage::DebugLog(In)
        CMD-->>AD: error result
        AD-->>UI: structured error
    else success
        SRV-->>CORE: status, headers, raw body
        CORE->>CORE: pretty_print_json builds display_body
        CORE-->>RN: DebugEvent::In + ExecutionResult
        RN-->>UI: UiRunnerMessage::DebugLog(In), then Finished(result)
        CMD-->>AD: ExecutionResult
        AD-->>UI: result
    end
```

`trigger_request` takes an injected closure (`runner.rs:59`) so the controller can be exercised with a stub; the wave 3 implementation binds that closure to `execute_request(client: &reqwest::Client, spec: &RequestSpec, env: &EnvironmentDoc, timeout_secs: u64, tx: &mpsc::Sender<UiRunnerMessage>) -> Result<ExecutionResult, ErrorPayload>` (`http.rs:222`). `execute_request_configured(client, spec, env, tx)` supplies `DEFAULT_REQUEST_TIMEOUT_SECS = 30` (`config.rs:77`). The timeout is normative: the send runs in `tokio::spawn` and `tokio::select!` races it against a sleep of `timeout_secs`; on expiry `in_flight.abort()` (`http.rs:254`) is followed by `in_flight.await` (`http.rs:255`) before the statusless `IN` error is emitted, so no task is orphaned (`RF-006`, `RN-014`, `RN-016`, `CA-006`, `CA-012`). `display_body` is derived from the raw body by `pretty_print_json` (`http.rs:146`, `http.rs:319`) and non-JSON bytes pass through unchanged.

### 3.7 Sequence diagram — first-run setup (Mermaid)

```mermaid
sequenceDiagram
    actor User
    participant UI as Wizard view
    participant AD as RestDebugAdapter
    participant CMD as Tauri command
    participant WZ as wizard slice
    participant FS as Filesystem

    User->>UI: Open the application
    UI->>AD: getBootstrapState()
    AD->>CMD: invoke("get_bootstrap_state")
    CMD->>FS: read the per-user bootstrap file
    FS-->>CMD: bootstrap state
    CMD-->>UI: FirstRun | AlreadyConfigured
    alt FirstRun
        UI->>AD: runWizard(input)
        AD->>CMD: invoke("run_wizard", input)
        CMD->>WZ: commit_wizard(state)
        WZ->>FS: create directories, write .gitignore, environment, workspace and config documents
        FS-->>WZ: documents written
        WZ-->>CMD: AppConfig
        CMD-->>UI: result
    else AlreadyConfigured
        UI->>AD: loadActiveWorkspace()
    end
```

## 4. Target Files and Code Conventions

### 4.1 Exact target file matrix

| Action | Exact relative path | Responsibility / content | Pattern / existing evidence | IDs served |
| :--- | :--- | :--- | :--- | :--- |
| Create | `Cargo.toml` | Workspace manifest, members and shared dependency versions | Repository `AGENTS.md`, line 23 | `RF-001`..`RF-009` |
| Create | `crates/rest-debug-core/Cargo.toml` | Core crate manifest | — | all |
| Create | `crates/rest-debug-core/src/lib.rs` | Module declarations and public re-exports | — | all |
| Create | `crates/rest-debug-core/src/config.rs` | `AppConfig`, `AppSettings`, `WorkspaceRef`, load and atomic save | Local design source, config model | `RF-002`, `RN-005`, `RN-006`, `CA-002` |
| Create | `crates/rest-debug-core/src/workspace.rs` | `WorkspaceDoc`, `GitConfig`, `EndpointEntry`, `LoadedWorkspace`, `add_workspace_to_config`, `set_active_workspace`, `load_workspace_by_id`, `switch_workspace` | Local design source, workspace section | `RF-002`, `RN-005`, `RN-006`, `RN-007`, `CA-002`, `CA-014` |
| Create | `crates/rest-debug-core/src/collection.rs` | `CollectionDoc`, `RequestDoc`, `QueryParam`, `RequestBody`, `save_collection_doc`, `collection_file_path` | Local design source, collection section | `RF-003`, `RN-008`, `RN-009`, `RN-010`, `RN-011`, `CA-003`, `CA-011` |
| Create | `crates/rest-debug-core/src/environment.rs` | `EnvironmentDoc`, `EnvVariableDoc`, `save_environment_doc`, `environment_file_path` | Local design source, environment section | `RF-004`, `RN-007`, `RN-012`, `CA-004` |
| Create | `crates/rest-debug-core/src/interpolate.rs` | `interpolate`, `mask_secret_headers`, `mask_secret_body`, `build_final_url`, `resolve_body`, `apply_resolved_body` | Local design source, interpolation section | `RF-005`, `RN-010`, `RN-012`, `RN-013`, `CA-005` |
| Create | `crates/rest-debug-core/src/http.rs` | `execute_request`, `RunnerError`, `CapturedPayload`, `CapturedResponse`, `ExecutionResult` | Local design source, execution section | `RF-006`, `RN-014`, `RN-015`, `RN-016`, `CA-006`, `CA-012` |
| Create | `crates/rest-debug-core/src/debug.rs` | `DebugEvent` (`Out`/`In`), serialisation with `direction` tag | Local design source, debug section | `RF-007`, `RN-017`, `CA-007` |
| Create | `crates/rest-debug-core/src/git.rs` | `GitOpError`, `ensure_git_repo`, `run_git`, `git_status`, `git_commit`, `git_pull`, `git_push` | Local design source, git section | `RF-008`, `RN-019`, `RN-020`, `CA-008` |
| Create | `crates/rest-debug-core/src/storage.rs` | `write_atomic_file`, `read_toml_files`, `slugify`, path helpers | Local design source, storage section | `RF-003`, `RN-009`, `CA-011` |
| Create | `crates/rest-debug-core/src/wizard.rs` | `WizardState`, `WizardStep`, `GitWizardMode`, `WizardError`, `commit_wizard`, `configure_git` | Local design source, wizard section | `RF-001`, `RN-001`, `RN-002`, `RN-003`, `RN-004`, `CA-001`, `CA-010` |
| Create | `crates/rest-debug-core/src/runner.rs` | `RunnerController`, `UiRunnerMessage`, `trigger_request`, `poll_ui_messages` | Local design source, async section | `RF-006`, `RN-014`, `CA-006` |
| Create | `crates/rest-debug-core/tests/wizard_first_run.rs` | First-run detection and wizard document creation | Local design source, reference tests | `CA-001`, `CA-010` |
| Create | `crates/rest-debug-core/tests/workspace_session.rs` | Add, list, switch and isolation of workspaces | Local design source, reference tests | `CA-002`, `CA-014` |
| Create | `crates/rest-debug-core/tests/collection_persistence.rs` | Ordering, sibling isolation and no temporary residue | Local design source, reference tests | `CA-003`, `CA-011` |
| Create | `crates/rest-debug-core/tests/environment_variables.rs` | Environment documents, active environment and secret flag | Local design source | `CA-004` |
| Create | `crates/rest-debug-core/tests/interpolation.rs` | Resolution, literal unresolved placeholders and warnings | Local design source, unit test | `CA-005` |
| Create | `crates/rest-debug-core/tests/http_execution.rs` | Capture of a successful response, transport failure with a preserved OUT event, timeout | Local design source | `CA-006`, `CA-012` |
| Create | `crates/rest-debug-core/tests/git_operations.rs` | `NotARepository`, `EmptyCommitMessage`, status parsing | Local design source | `CA-008` |
| Create | `src-tauri/Cargo.toml` | Shell crate manifest | — | all |
| Create | `src-tauri/build.rs` | Tauri build step (`tauri-build`) | — | all |
| Create | `src-tauri/tauri.conf.json` | Window, bundle identifier and `devUrl` | — | all |
| Create | `src-tauri/src/main.rs` | Desktop entry point | — | all |
| Create | `src-tauri/src/lib.rs` | Command registration and plugin setup | — | all |
| Create | `src-tauri/src/commands.rs` | The commands described in `../api/api-req-0001.md` | — | `RF-001`..`RF-009` |
| Create | `src-tauri/src/state.rs` | Application state: data root, active workspace, runner controller | — | `RF-002`, `RF-006` |
| Create | `package.json` | Frontend scripts: `dev`, `check`, `build`, `check:i18n`, `check:tokens`, `e2e` | Repository `AGENTS.md` line 12 | `RF-009`, `CA-009`, `CA-013` |
| Create | `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html` | Frontend toolchain | — | all |
| Create | `src/main.ts`, `src/App.svelte`, `src/app.css` | Frontend entry point and shell layout | — | all |
| Create | `src/lib/api/adapter.ts` | `RestDebugAdapter` interface — the only surface the components use | Section 3.4 | all |
| Create | `src/lib/api/tauri-adapter.ts` | Adapter backed by `invoke` from `@tauri-apps/api` | Section 3.4 | all |
| Create | `src/lib/api/mock-adapter.ts` | In-memory adapter for browser verification | Section 3.4 | all |
| Create | `src/lib/api/index.ts` | Runtime adapter selection | Section 3.4 | all |
| Create | `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | Locale catalogs with identical key sets | Repository `AGENTS.md` line 12 | `RF-009`, `RN-021`, `CA-009` |
| Create | `src/lib/i18n/index.ts` | Locale loading with English fallback | — | `RF-009`, `CA-009` |
| Create | `src/lib/theme/tokens.css` | Semantic tokens for light, dark and system | Repository `AGENTS.md` line 24 | `RF-009`, `RN-022`, `CA-013` |
| Create | `src/lib/theme/theme.ts` | Theme resolution and persistence | — | `RF-009` |
| Create | `src/lib/components/Wizard.svelte` | Guided first-run flow | Local design source, wizard | `RF-001`, `CA-001` |
| Create | `src/lib/components/WorkspaceSwitcher.svelte` | Workspace list and switch | Local design source | `RF-002`, `CA-002` |
| Create | `src/lib/components/RequestEditor.svelte` | Request definition and send | Local design source | `RF-003`, `RF-006` |
| Create | `src/lib/components/ResponseViewer.svelte` | Status, elapsed time, headers, pretty-printed body | — | `RF-006`, `CA-006` |
| Create | `src/lib/components/DebugConsole.svelte` | Activity trail: clear, filter, copy | Local design source | `RF-007`, `CA-007` |
| Create | `src/lib/components/GitPanel.svelte` | Status, commit, pull, push | Local design source | `RF-008`, `CA-008` |
| Create | `src/lib/components/ThemeSwitcher.svelte` | Light, dark and system selection | — | `RF-009`, `CA-013` |
| Create | `src/lib/stores/app.svelte.ts` | Frontend state held with Svelte 5 runes | — | all |
| Create | `scripts/check-i18n-keys.mjs` | Locale key-parity check | Repository `AGENTS.md` line 12 | `CA-009` |
| Create | `scripts/check-design-tokens.mjs` | Rejects raw colour literals outside the token file | Repository `AGENTS.md` line 24 | `CA-013` |
| Create | `playwright.config.ts` | Browser test runner configuration | Section 3.4 | `CA-007`, `CA-009` |
| Create | `tests/e2e/wizard.spec.ts`, `workspace.spec.ts`, `request.spec.ts`, `debug-console.spec.ts`, `git.spec.ts`, `theme-i18n.spec.ts` | Browser acceptance tests against the mock adapter | Section 3.4 | `CA-001`..`CA-014` |

### 4.2 Affected directory tree

```text
Cargo.toml
crates/
  rest-debug-core/
    Cargo.toml
    src/
      lib.rs config.rs workspace.rs collection.rs environment.rs
      interpolate.rs http.rs debug.rs git.rs storage.rs wizard.rs runner.rs
    tests/
      wizard_first_run.rs workspace_session.rs collection_persistence.rs
      environment_variables.rs interpolation.rs http_execution.rs git_operations.rs
src-tauri/
  Cargo.toml build.rs tauri.conf.json
  src/
    main.rs lib.rs commands.rs state.rs
src/
  main.ts App.svelte app.css
  lib/
    api/ adapter.ts tauri-adapter.ts mock-adapter.ts index.ts
    i18n/ en.json pt.json es.json it.json index.ts
    theme/ tokens.css theme.ts
    components/ Wizard.svelte WorkspaceSwitcher.svelte RequestEditor.svelte
                 ResponseViewer.svelte DebugConsole.svelte GitPanel.svelte ThemeSwitcher.svelte
    stores/ app.svelte.ts
scripts/
  check-i18n-keys.mjs check-design-tokens.mjs
tests/
  e2e/ wizard.spec.ts workspace.spec.ts request.spec.ts debug-console.spec.ts git.spec.ts theme-i18n.spec.ts
playwright.config.ts
package.json vite.config.ts svelte.config.js tsconfig.json index.html
```

### 4.3 Naming and conventions

| Element | Project convention | Required form | Evidence |
| :--- | :--- | :--- | :--- |
| Rust module / file | snake_case, one slice per file | `workspace.rs`, `interpolate.rs` | Repository `AGENTS.md`, line 23 (vertical slices) |
| Rust item | snake_case functions, PascalCase types, `thiserror` enums | `save_collection_doc`, `GitOpError` | Repository `AGENTS.md`, line 23; local design source |
| Rust edition / lint | 2021 edition, `clippy -D warnings` in CI | `edition = "2021"` | `.github/workflows/ci.yml`, lines 45–55 |
| Tauri command | snake_case verb + noun, registered in `src-tauri/src/commands.rs` | `send_request`, `git_status` | `../api/api-req-0001.md` |
| Frontend module | camelCase file, PascalCase component | `tauri-adapter.ts`, `DebugConsole.svelte` | Repository `AGENTS.md`, line 23 |
| Frontend type | PascalCase interface, camelCase members | `RestDebugAdapter` | Section 3.4 |
| i18n key | flat dotted key, identical across the four catalogs | `wizard.step.storage` | Repository `AGENTS.md`, line 12 |
| Colour | semantic token only | `var(--color-surface)` | Repository `AGENTS.md`, line 24 |
| Document identifier | prefixed, stable, never reused | `ws_core_api`, `env_dev`, `col_users`, `req_users_list`, `ep_1` | Local design source, identifier section |
| Slug | lowercase ASCII alphanumeric separated by `-`, trimmed | `core-api` | Local design source, `slugify` |
| Test fixture | `TempWorkspaceGuard` with automatic cleanup | `TempWorkspaceGuard::new("wizard")` | Local design source, test helpers |
| Traceability tag | `·` separator, IDs only | `req-0001 · RF-005` | Repository `AGENTS.md`, Section 6.3 |

## 5. Technical Contracts, Information Flow and Examples

### 5.1 API / command contracts

* **Linked artifact:** `../api/api-req-0001.md` — the complete command surface (name, arguments, result shape, error shape) for the desktop shell, and the matching method names of the `RestDebugAdapter` interface.
* **Input:** every command receives plain, serialisable arguments; identifiers are strings; secrets are never returned to the frontend in clear text when they were stored as secret.
* **Output:** successful commands return the structures defined in `../did/did-req-0001.md`, including the API-facing shapes `WorkspaceWarning`, `LoadedWorkspace`, `ExecutionResult` and `DebugEvent`. Failures return a tagged error object whose `kind` matches the error enumerations of the core (`WizardError`, `WorkspaceAddError`, `WorkspaceSessionError`, `SaveDocError`, `BuildError`, `RunnerError`, `GitOpError`); those seven enums are defined once in the shared error taxonomy (`error.rs`) and re-exported by the slice that owns the operation, so a tagged `kind` is stable across every command. Persisted-document failures use the canonical key `serialize_toml`; `toml_serialize` is the distinct workspace-session variant.
* **Execution output contract (wave 3):** the public boundary is `execute_request(client: &reqwest::Client, spec: &RequestSpec, env: &EnvironmentDoc, timeout_secs: u64, tx: &mpsc::Sender<UiRunnerMessage>) -> Result<ExecutionResult, ErrorPayload>` (`http.rs:222`); `execute_request_configured(client, spec, env, tx)` uses `DEFAULT_REQUEST_TIMEOUT_SECS = 30` (`config.rs:77`). `ExecutionResult` (`http.rs:107`) carries `request`, `response`, `debug_events` and `missing_vars`; `CapturedResponse` (`http.rs:92`) carries `status`, `headers`, the raw `body`, `display_body` (formatted by `pretty_print_json`, `http.rs:146` and `http.rs:319`) and `elapsed_ms`. Trace: `RF-006`, `RN-016`, `CA-006`, `CA-012`.
* **Discriminators:** the API-facing shapes carry an explicit `kind` discriminator — `"LoadedWorkspace"` for `LoadedWorkspace` and `"ExecutionResult"` for `ExecutionResult` — so the frontend can select the variant without inspecting its fields.
* **Trace direction:** `DebugEvent` carries a `direction` tag with the values `OUT` and `IN`, the serialised form of the `Out` and `In` variants; the frontend filters and groups the activity trail on this tag.
* **Idempotency and concurrency:** save operations are idempotent for identical content. Saves replace one file at a time through the atomic-write primitive, so a concurrent reader never observes a partially written document. Git operations are executed off the UI thread and never hold a lock while a network transfer is in progress.
* **Version-control bridge (wave 4, `git.rs`):** every operation goes through `run_git` (`git.rs:77`), which invokes `Command::new("git")` (`git.rs:79`) with an argv vector only — no shell and no interpolation of caller input. Two tokens are injected before each subcommand (`HOOKS_DISABLED`, `git.rs:19`): `-c core.hooksPath=/dev/null`, so repository-local hooks never run. `GIT_TERMINAL_PROMPT=0` is set on every invocation (`git.rs:83`), so a missing credential makes the operation fail instead of blocking on a prompt. Exact argv, all with `current_dir(path)`: `rev-parse --is-inside-work-tree` (`ensure_git_repo`, `git.rs:109`), `status --porcelain=v1 -b` (`git_status`, `git.rs:158`), `commit -m <message> --` (`git_commit`, `git.rs:172`), `pull [-- <remote> [<branch>]]` (`git_pull`, `git.rs:188`) and `push [-- <remote> [<branch>]]` (`git_push`, `git.rs:210`). A blank positional is dropped, so a branch without a remote is ignored and an absent remote falls back to the configured upstream. An empty or whitespace-only commit message is refused before any process is spawned (`git.rs:173-175`). Failures are the structured variants of `GitOpError` (`error.rs`, re-exported at `git.rs:14`): `NotARepository`, `EmptyCommitMessage`, `SpawnFailed` (the `git` binary could not start) and `CommandFailed` (non-zero exit, with status and trimmed stderr); `GitOpError::payload()` yields `{kind, message, path?, detail?}`. `parse_status` (`git.rs:124`) strips the `## ` branch header and reads the `XY` code from bytes 0..2 and the path from byte 3, preserving spaces and non-ASCII bytes. Trace: `RF-008`, `RN-019`, `RN-020`, `CA-008`.
* **Known limitations of the version-control bridge (wave 4):** the `-c core.hooksPath=/dev/null` flag is contract-fixed and Unix-oriented; on Windows an equivalent null device may be required. `GIT_TERMINAL_PROMPT=0` suppresses terminal credential prompts but not an SSH-agent passphrase prompt; SSH-agent interaction is outside the contracted scope (`CA-008`). The extra `rev-parse` call before every operation is deliberate: it yields `NotARepository` as a structured error instead of a generic command failure.
* **Content security policy (shell boundary):** `src-tauri/tauri.conf.json:25` preserves the original directives and appends `object-src 'none'`, `frame-src 'none'`, `base-uri 'none'` and `form-action 'none'`. No external HTTP origin is permitted and `script-src` inherits `default-src 'self'`. Strict JSON cannot carry an inline `req-0001` tag without breaking the schema, so the traceability reference is recorded here instead of in the configuration file (`RF-008`, `RN-019`, `RN-020`, `CA-008`).

### 5.2 Examples

Application configuration after the wizard completes:

```toml
schema_version = 1

[app]
active_workspace_id = "ws_core_api"
theme = "dark"
request_timeout_secs = 30
mask_secrets_in_debug = true

[[workspaces]]
id = "ws_core_api"
name = "Core API"
path = "workspaces/core-api"
```

The `[app]` and `[[workspaces]]` sections above are the complete shape of the implemented `config.toml`: `AppSettings` declares exactly those four fields (`config.rs:89-102`), and `mask_secrets_in_debug` is a real field with serde default `true` (`config.rs:83`, `config.rs:100-101`, `config.rs:110`). `config.toml` has no `[git]` table. The git settings captured by the wizard are written to `workspace.toml` under `[git]` (`GitConfig`, `workspace.rs:340-355`), as shown in the workspace example below. This settles the divergence recorded in Section 10.2.

Workspace document:

```toml
schema_version = 1
id = "ws_core_api"
name = "Core API"
description = "Core API service"
default_environment = "dev"

[git]
enabled = true
auto_init = true
remote_name = "origin"
remote_url = "REPLACE_WITH_LOCAL_TOKEN"
branch = "main"

[[endpoints]]
id = "ep_1"
label = "Local"
base_url = "http://localhost:8080"
```

Collection document (note the alphabetical header map and the explicit request order):

```toml
schema_version = 1
id = "col_users"
name = "Users"
description = "User endpoints"

[[requests]]
id = "req_users_list"
name = "List users"
method = "GET"
url = "{{BASE_URL}}/users"
description = ""
order = 1

[[requests.query_params]]
key = "page"
value = "1"
enabled = true

[requests.headers]
Accept = "application/json"
Authorization = "Bearer REPLACE_WITH_LOCAL_TOKEN"

[requests.body]
kind = "none"
```

Environment document:

```toml
schema_version = 1
id = "env_dev"
name = "Dev"

[variables.API_TOKEN]
value = "REPLACE_WITH_LOCAL_TOKEN"
secret = true

[variables.BASE_URL]
value = "http://localhost:8080"
secret = false
```

Interpolated URL and unresolved placeholder, matching the reference unit test:

| Input | Environment | Result | Missing |
| :--- | :--- | :--- | :--- |
| `{{HOST}}/api/{{VERSION}}/{{MISSING_KEY}}` | `HOST = http://localhost:8080`, `VERSION = v1` | `http://localhost:8080/api/v1/{{MISSING_KEY}}` | `MISSING_KEY` |

Masked header, matching the reference masking test:

| Header sent | Header shown in the trail |
| :--- | :--- |
| `Bearer segredo-real` | `Bearer ***REDACTED***` |

### 5.3 Error surfacing

| Failure | Structured error | User-visible outcome |
| :--- | :--- | :--- |
| Empty data root path | `WizardError::EmptyRootDir` | The wizard refuses to continue |
| Endpoint that is not `http`/`https` | `WizardError::InvalidEndpointUrl` | The draft endpoint is rejected |
| Workspace identifier already used | `WorkspaceAddError::DuplicateId` | The add operation is refused; existing workspaces are untouched |
| Requested workspace does not exist | `WorkspaceSessionError::WorkspaceNotFound` | The previous workspace stays active |
| Malformed URL after interpolation | `BuildError::InvalidUrl` | The request is not sent; the reason is shown |
| Transport failure | `RunnerError::Http` plus an `In` event with `status = null` | The trail keeps the `Out` event and shows the failure |
| Directory that is not a repository | `GitOpError::NotARepository` | The panel shows the structured reason; the UI stays responsive |
| Empty commit message | `GitOpError::EmptyCommitMessage` | The commit is refused before any command runs |
| Secret value in the trail | — | Replaced by `***REDACTED***`; the value actually sent is unchanged |
| Deletion target outside the allowlist, outside the data root or behind a symlink | `SaveDocError::InvalidTargetPath` → `ShellError { kind: "invalid_target_path" }` | The delete is refused before any removal; the target file and its siblings stay unchanged |

## 6. Implementation Sequence, Practices and Tests

### 6.1 Implementation order

| Order | File(s) | Concrete action | Prerequisite | Verifiable result |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `Cargo.toml`, `crates/rest-debug-core/Cargo.toml`, `crates/rest-debug-core/src/lib.rs` | Create the workspace and the core crate with the pinned dependencies | — | `cargo build --workspace` succeeds |
| 2 | `crates/rest-debug-core/src/storage.rs`, `src/config.rs` | Implement the atomic write primitive, the slug helper and the configuration document | 1 | `cargo test -p rest-debug-core storage` passes |
| 3 | `crates/rest-debug-core/src/collection.rs`, `src/environment.rs` | Implement the request and environment models with deterministic ordering | 2 | `cargo test -p rest-debug-core --test collection_persistence` passes |
| 4 | `crates/rest-debug-core/src/workspace.rs` | Implement load, add and switch, with tolerant directory loading | 3 | `cargo test -p rest-debug-core --test workspace_session` passes |
| 5 | `crates/rest-debug-core/src/wizard.rs` | Implement the wizard flow, validation and first-run detection | 4 | `cargo test -p rest-debug-core --test wizard_first_run` passes |
| 6 | `crates/rest-debug-core/src/interpolate.rs` | Implement resolution, masking, URL building and body resolution | 3 | `cargo test -p rest-debug-core --test interpolation` passes |
| 7 | `crates/rest-debug-core/src/debug.rs`, `src/http.rs`, `src/runner.rs` | Implement capture, the trace events and the non-blocking runner | 6 | `cargo test -p rest-debug-core --test http_execution` passes |
| 8 | `crates/rest-debug-core/src/git.rs` | Implement the `git` operations and their structured errors | 1 | `cargo test -p rest-debug-core --test git_operations` passes |
| 9 | `src-tauri/` | Create the shell, the state and the commands | 1–8 | `cargo build -p rest-debug-shell` succeeds and the commands are registered |
| 10 | `src/lib/api/` | Create the adapter interface, the Tauri adapter and the mock adapter | 9 | `npm run check` passes |
| 11 | `src/lib/theme/`, `src/lib/i18n/`, `scripts/check-*.mjs` | Create the tokens, the four catalogs and the two guard scripts | 10 | `npm run check:i18n` and `npm run check:tokens` pass |
| 12 | `src/lib/components/`, `src/App.svelte` | Build the interface over the adapter | 10, 11 | `npm run build` succeeds |
| 13 | `playwright.config.ts`, `tests/e2e/` | Add the browser acceptance tests | 12 | `npm run e2e` passes |
| 14 | `.github/workflows/ci.yml` | Add the new commands to the existing jobs | 13 | The CI job runs the same commands locally |

### 6.2 Practices, restrictions and points of attention

| Type | Concrete instruction | Risk avoided | Evidence / ID |
| :--- | :--- | :--- | :--- |
| Follow | Keep every core function free of UI types; the core returns data, the shell adapts it | The core would import the UI and break the dependency direction | Repository `AGENTS.md`, line 23 |
| Follow | Use `BTreeMap` for headers and variables | Non-deterministic file content and noisy diffs | `RN-009` |
| Follow | Sort requests by `order` before saving and after loading | A different order on every open | `RN-008` |
| Follow | Write every file through `write_atomic_file` (`storage.rs:52`): `create_dir_all`, a unique `.{name}.{pid}.{seq}.tmp` sibling, `create_new(true)`, `write_all`, `sync_all`, `rename`; remove the temporary file on error | A half-written document after a crash or a full disk; the previous file stays byte-identical | `RN-009`, `CA-011` |
| Follow | Validate every deletion target through `safe_delete_target` (`commands.rs:385`) in this order: `is_safe_stem` allowlist `^[A-Za-z0-9_-]+$` (`commands.rs:390`), `contained_path` canonicalization with per-component `symlink_metadata` and symlink refusal (`commands.rs:399`), then `fs::remove_file`; surface a rejection as `invalid_target_path` | A crafted stem, traversal path or symlinked subdir removes a file outside the data root | `RF-001`..`RF-009` · `CA-001`..`CA-014`; tests `commands.rs:714-770` |
| Follow | Create environment documents with mode `0o600` on Unix (`storage.rs:69-76`) before the rename | A stored secret readable by other users on the same machine | `RN-012`, `RN-020`, `RSK-01` |
| Follow | Confine every document path with `contained_path` (`storage.rs:36`, `storage.rs:202`) and restrict slugs with the `is_safe_stem` allowlist | A crafted slug or symlink writing outside the data root | `RN-009`, `CA-011` |
| Follow | Check `config_file_path(&root).exists()` before any wizard write (`wizard.rs:311-314`) | A second run would recreate documents or add a duplicate workspace | `RF-001`, `CA-001` |
| Follow | Push the `Out` event before the request leaves the process | The trail would lose the sent payload on a transport failure | `RN-017`, `CA-006` |
| Timeout handling | `tokio::spawn` + `tokio::select!`, `in_flight.abort()` (`http.rs:254`) then await (`:255`) before the statusless IN error; RF-006 · RN-014 · CA-006 · CA-012 | — | — |
| Trail redaction | Mask only trail copies at `http.rs:236-237` and `:380`; the transmitted value stays intact; RN-012 · CA-007 | — | — |
| Follow | Mask secret values only in the trace, never in the payload actually sent | The request would carry `***REDACTED***` to the server | `RN-012`, `CA-007` |
| Follow | Set `GIT_TERMINAL_PROMPT=0` for every `git` invocation | The application would block waiting for a credential prompt | `RN-019` |
| Avoid | `blocking_recv()` on the UI thread, or `.await` inside a UI callback | A frozen window during a slow call | `RN-014` |
| Avoid | Sharing a mutable `Arc<Mutex<…>>` between the UI and the execution task | Lock contention and lost wake-ups | `RN-002` |
| Avoid | Saving on every keystroke | Excessive disk writes and noisy diffs; save on blur, on explicit save, or after a short debounce | Local design source, persistence advice |
| Avoid | Renaming a collection file when the display name changes | The saved identity would be lost | `RN-009` |
| Attention | A malformed sibling file yields a warning, not a load failure | One broken file would hide an entire workspace | `RN-009`, `CA-011` |
| Attention | The commit message is validated before the command runs | An empty commit would fail with an opaque message | `CA-008` |
| Attention | Environment values marked as secret are still stored on disk | The rule "no credentials in versioned files" must be respected by the user; the application must never commit them silently | `RSK-01`, `RN-020` |
| Follow | Write `.gitignore` with `*.local.toml` and `.env.local` at the data root | Machine-local overrides would be committed to version control; documented beside the privacy rule above | `RN-020`, `RSK-01`, Section 3.3.2 |

### 6.3 Test plan and verified commands

| ID (`CA`) | Test type | Test file | Scenario verified | Command |
| :--- | :--- | :--- | :--- | :--- |
| `CA-001` | Integration | `crates/rest-debug-core/tests/wizard_first_run.rs` | A wizard run on an empty temporary root creates `config.toml`, `workspaces/<slug>/workspace.toml` and `environments/<slug>.toml`; a second run detects the existing configuration and does not recreate it | `cargo test -p rest-debug-core --test wizard_first_run` |
| `CA-002` | Integration | `crates/rest-debug-core/tests/workspace_session.rs` | A second workspace is added without losing the first; switching persists the active identifier in `config.toml` | `cargo test -p rest-debug-core --test workspace_session` |
| `CA-003` | Integration | `crates/rest-debug-core/tests/collection_persistence.rs` | A request keeps a stable identifier and is stored in the requested order | `cargo test -p rest-debug-core --test collection_persistence` |
| `CA-004` | Integration | `crates/rest-debug-core/tests/environment_variables.rs` | An environment holds a variable map with a secret flag; the active environment is selectable | `cargo test -p rest-debug-core --test environment_variables` |
| `CA-005` | Unit | `crates/rest-debug-core/tests/interpolation.rs` | `{{A}}/{{B}}` with `A` defined and `B` undefined resolves to `<value>/{{B}}` and reports `B` as missing | `cargo test -p rest-debug-core --test interpolation` |
| `CA-006` | Integration | `crates/rest-debug-core/tests/http_execution.rs` | A request to a local test server returns status, elapsed milliseconds, headers and body; a refused connection produces an `In` error event while the `Out` event is preserved | `cargo test -p rest-debug-core --test http_execution` |
| `CA-007` | Unit + browser | `crates/rest-debug-core/tests/http_execution.rs`, `tests/e2e/debug-console.spec.ts` | A secret value appears as `***REDACTED***` in the `Out` event and never in the header actually sent; the console can be cleared, filtered and copied | `cargo test -p rest-debug-core --test http_execution` and `npm run e2e` |
| `CA-008` | Integration | `crates/rest-debug-core/tests/git_operations.rs` | `git status` on a non-repository path returns `NotARepository`; `git commit` with an empty message returns `EmptyCommitMessage` | `cargo test -p rest-debug-core --test git_operations` |
| `CA-009` | Static + browser | `scripts/check-i18n-keys.mjs`, `tests/e2e/theme-i18n.spec.ts` | `npm run check` and `npm run build` pass; the four catalogs expose the same key set and a missing key falls back to English | `npm run check && npm run build && npm run check:i18n && npm run e2e` |
| `CA-010` | Integration | `crates/rest-debug-core/tests/wizard_first_run.rs` | An empty root path, an endpoint that is not `http`/`https` and an empty workspace name are each refused with a structured error | `cargo test -p rest-debug-core --test wizard_first_run` |
| `CA-011` | Integration | `crates/rest-debug-core/tests/collection_persistence.rs` | Saving one collection leaves the sibling collection, the sibling environment and `workspace.toml` byte-identical, and leaves no temporary file behind | `cargo test -p rest-debug-core --test collection_persistence` |
| `CA-012` | Integration | `crates/rest-debug-core/tests/http_execution.rs` | A target that does not answer within the configured timeout ends the request with a timeout error and no orphan task | `cargo test -p rest-debug-core --test http_execution` |
| `CA-013` | Static | `scripts/check-design-tokens.mjs` | No raw colour literal exists outside the token file; light, dark and system are all reachable | `npm run check:tokens` |
| `CA-014` | Integration | `crates/rest-debug-core/tests/workspace_session.rs` | Collections and environments of one workspace are invisible from another | `cargo test -p rest-debug-core --test workspace_session` |

Whole-suite commands already wired into CI (`.github/workflows/ci.yml`, lines 68, 73, 78, 130, 135, 140, 145 and 155):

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

## 7. Implementation Tasks

| # | Task | Type | Effort | Dependencies | Definition of done | Issue # | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Create the Rust workspace and the core crate with the pinned dependencies | code | S | — | `cargo build --workspace` succeeds; edition 2021 | 1 | Backlog |
| 2 | Implement the storage, configuration, collection and environment slices | code | M | 1 | Unit tests of ordering and atomic write pass | 1 | Backlog |
| 3 | Implement the workspace slice with tolerant loading and switching | code | M | 2 | `workspace_session` tests pass | 2 | Backlog |
| 4 | Implement the wizard slice with validation and first-run detection | code | M | 3 | `wizard_first_run` tests pass | 2 | Backlog |
| 5 | Implement the interpolation slice with masking | code | M | 2 | `interpolation` tests pass | 3 | Backlog |
| 6 | Implement the debug, HTTP and runner slices | code | L | 5 | `http_execution` tests pass; no blocking call on the UI thread | 3 | Backlog |
| 7 | Implement the git slice over the `git` binary | code | M | 1 | `git_operations` tests pass | 2 | Backlog |
| 8 | Create the Tauri shell, the state and the command surface | code | M | 3–7 | `cargo build -p rest-debug-shell` succeeds; commands registered | 1 | Backlog |
| 9 | Create the frontend with the adapter boundary | code | M | 8 | `npm run check` and `npm run build` pass | 1 | Backlog |
| 10 | Create the design tokens, the theme switch and the four locale catalogs | code | M | 9 | `npm run check:i18n` and `npm run check:tokens` pass | 8, 9 | Backlog |
| 11 | Build the interface views over the adapter | code | L | 10 | The views render against the mock adapter in a browser | 10 | Backlog |
| 12 | Add the browser acceptance tests and wire the new commands into CI | code | M | 11 | `npm run e2e` passes; CI runs the same commands | 11, 13 | Backlog |

## 8. Mapping to GitHub Issues

| # (Task) | Issue # | URL | Current status |
| :--- | :--- | :--- | :--- |
| 1 | 1 | `issues/1` | Backlog |
| 2 | 1 | `issues/1` | Backlog |
| 3 | 2 | `issues/2` | Backlog |
| 4 | 2 | `issues/2` | Backlog |
| 5 | 3 | `issues/3` | Backlog |
| 6 | 3 | `issues/3` | Backlog |
| 7 | 2 | `issues/2` | Backlog |
| 8 | 1 | `issues/1` | Backlog |
| 9 | 1 | `issues/1` | Backlog |
| 10 | 8, 9 | `issues/8`, `issues/9` | Backlog |
| 11 | 10 | `issues/10` | Backlog |
| 12 | 11, 13 | `issues/11`, `issues/13` | Backlog |

Issues 4, 5, 6, 7, 12, 14 and 16 are outside the scope of this requirement (see the "Out of scope" section of `../req-0001-rest-client-mvp.md`); issue 15 does not appear in the repository roadmap table.

## 9. Technical Traceability

| Artifact / element | Reference |
| :--- | :--- |
| Business requirement | `../req-0001-rest-client-mvp.md` |
| Executable contract | `../contract/contract-0001-rest-client-mvp.md` |
| Command and adapter contract | `../api/api-req-0001.md` |
| Data dictionary | `../did/did-req-0001.md` |
| Entity relationship diagram | N/A — no relational store |
| Cross-artifact analysis | `../analise/analise-req-0001.md` |
| Quality checklist | `../checklist/checklist-req-0001.md` |
| Architecture and technology stack | `../../architecture-tech-stack.md` |
| Project constitution | `../../constituicao.md` |

## 10. Change History and Clarification Log

### 10.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Technical specification created for the REST Client MVP |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Synchronised with the foundation scaffold: the whole-suite command set now lists the eight commands wired into the continuous-integration workflow with their real line numbers, the npm scripts are recorded as available, and the architectural decision records are referenced as produced in the same wave. The scope, the rules and the acceptance criteria of the specification are unchanged and no criterion was weakened |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Aligned the specification with the implemented data model: shared error taxonomy, `RequestBody` struct with `BodyKind`, corrected `LoadedWorkspace` fields and API discriminators, serde defaults and ordering rules, canonical `serialize_toml` key, and the injected transport boundary in the runner |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Reconciled the stored format with wave 2: data root chosen in the wizard, `config.toml` fields, one file per collection and environment under `workspaces/<slug>/`, explicit `schema_version` marker, the full atomic-write sequence with `0o600` environment documents, path containment and first-run idempotency; added the wizard ignore-file rules beside the privacy requirement (`RN-020`, `RSK-01`) |
| 1.3.0 | 2026-12-02 | Wave 3 execution API: CapturedResponse.display_body, real execute_request signature, normative timeout and trail-only redaction; resolved the persisted-format divergence (config.toml has no [git] table; GitConfig belongs to workspace.toml). RF-006 · RN-012 · RN-014 · RN-016 · CA-006 · CA-007 · CA-012 |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.4.0 | Synchronised the version-control bridge with the implementation: argv-only invocation through `run_git`, `GIT_TERMINAL_PROMPT=0` and hook disabling on every operation, pre-spawn empty-message refusal, structured `GitOpError` kinds and payload, and the two documented limitations. RF-008 · RN-019 · RN-020 · CA-008 |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.5.0 | Post-security sync: deletion validation sequence and the `invalid_target_path` error in Sections 3.3.1, 5.3 and 6.2, the hardened content security policy in Section 5.1, and one Clarification Log row; all RF/RN/CA and prior log rows preserved. RF-001 · RF-008 · RN-019 · RN-020 · CA-008 |

### 10.2 Clarification Log (technical and cross-artifact)

| Date | Question | Answer | Status | Origin | Technical / business impact |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 02/12/2026 | May the frontend depend directly on Tauri APIs? | No. A single `RestDebugAdapter` interface with a Tauri adapter and a mock adapter keeps the UI runnable in a browser and satisfies the verification constraint | Resolved | Creation | Section 3.4, `CA-001`..`CA-014` |
| 02/12/2026 | Which persistence technology is used? | TOML documents written atomically; no relational store, therefore no DER | Resolved | Creation | Section 3.3, `../did/did-req-0001.md` |
| 02/12/2026 | How is the request timeout configured? | `request_timeout_secs` in the `[app]` section of `config.toml`; the HTTP client applies it per request | Resolved | Creation | `CA-012` |
| 02/12/2026 | Where are secrets stored and where are they masked? | In the environment document with `secret = true`; masked with `***REDACTED***` in the trail only | Resolved | Creation | `RN-012`, `CA-007`, `RSK-01` |
| 02/12/2026 | How is the first run detected? | A bootstrap file in the per-user configuration directory records the data root; the wizard opens when it is absent or when `config.toml` is missing inside it | Resolved | Creation | `RF-001`, `CA-001` |
| 02/12/2026 | Are the `git` operations allowed to prompt for credentials? | No. Every invocation sets `GIT_TERMINAL_PROMPT=0` and runs off the UI thread | Resolved | Creation | `RN-019`, `CA-008` |
| 02/12/2026 | Which commands are already available in continuous integration? | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `npm run check`, `npm run build`, `npm run check:i18n`, `npm run check:tokens` and `npm run e2e` | Resolved | Implementation | Section 6.3 |
| 02/12/2026 | Are the new npm scripts (`check:i18n`, `check:tokens`, `e2e`) available today? | Yes — they are declared in `package.json` (lines 12–14) and run by the continuous-integration workflow at lines 140, 145 and 155 | Resolved | Implementation | Section 6.3, `CA-009`, `CA-013` |
| 02/12/2026 | What is the type and default of `schema_version`? | It is a `u32` with default `1` (`lib.rs:29`, `lib.rs:35`); every persisted document writes the marker explicitly | Resolved | Implementation | Section 3.3, Section 5.2 |
| 02/12/2026 | Do `git.enabled` and `git.auto_init` default to `true`? | No. The specification was wrong; the implementation is authoritative: both default to `false` (`config.rs`), so omitting `[git]` does not enable version control | Resolved | Implementation | Section 3.3, `RF-008`, `RN-019` |
| 02/12/2026 | Is `LoadedWorkspace.root_path` a `PathBuf`? | No. It is a `String` in the API-facing shape (`workspace.rs`); the specification was corrected to match the implementation | Resolved | Implementation | Section 3.2, `../did/did-req-0001.md` |
| 02/12/2026 | What values does the `DebugEvent.direction` tag take? | `OUT` and `IN` (`debug.rs:21`), the serialised form of the `Out` and `In` variants; the frontend groups the trail on this tag | Resolved | Implementation | Section 3.2, Section 5.1, `RF-007` |
| 02/12/2026 | Which error key is canonical for persisted-document failures? | `serialize_toml` (`error.rs:35`); `toml_serialize` (`error.rs:37`) remains the distinct workspace-session variant. Both are declared once in the shared error taxonomy | Resolved | Implementation | Section 3.3, Section 5.1 |
| 02/12/2026 | What does the stored format look like after wave 2? | A user-chosen data root with `config.toml`, a wizard-written `.gitignore` (`*.local.toml`, `.env.local`) and `workspaces/<slug>/` holding `workspace.toml`, `collections/<slug>.toml` and `environments/<slug>.toml`; one file per collection and environment | Resolved | Implementation | Section 3.3, `RF-001`, `RF-002`, `RN-009`, `CA-001` |
| 02/12/2026 | What guarantees a document write? | `storage.rs:52`: `create_dir_all`, a unique `.{name}.{pid}.{seq}.tmp` sibling, `create_new(true)`, `write_all`, `sync_all`, `rename`; on error the temporary file is removed and the previous file keeps its exact bytes. Environment documents use mode `0o600` on Unix (`storage.rs:69-76`) | Resolved | Implementation | Section 3.3.1, `RN-009`, `RN-012`, `RN-020`, `CA-011` |
| 02/12/2026 | How is a document path confined to the data root? | `contained_path` (`storage.rs:36`, `storage.rs:202`) requires `Normal` components, a canonicalized root and `symlink_metadata` per prefix, refuses symlinks and I/O errors and tolerates `NotFound` only on the last component; `is_safe_stem` allows only `^[A-Za-z0-9_-]+$` | Resolved | Implementation | Section 3.3.1, Section 6.2 |
| 02/12/2026 | Is the first-run wizard idempotent? | Yes. `config_file_path(&root).exists()` is checked before any write (`wizard.rs:311-314`); a second run adds no file and no workspace | Resolved | Implementation | Section 3.3.1, `RF-001`, `CA-001` |
| 2026-12-02 | Convergence | Resolved — the persisted-format divergence was a misplaced declaration in this specification, not a missing code field. config.rs:89-102 declares AppSettings.mask_secrets_in_debug (default via :100-101, :110) with no git keys; GitConfig is in workspace.rs:340-355 and is persisted in workspace.toml. RF-001 · RN-020 |
| 02/12/2026 | How does the implemented git bridge invoke git and report failures? | Every operation runs through `run_git` with argv only, `GIT_TERMINAL_PROMPT=0` and `core.hooksPath=/dev/null`; an empty commit message is refused before spawn; failures are the structured `GitOpError` variants (`NotARepository`, `EmptyCommitMessage`, `SpawnFailed`, `CommandFailed`) with payload `{kind, message, path?, detail?}`. The `/dev/null` hooksPath is Unix-oriented and the prompt flag does not suppress SSH-agent prompts; both are recorded as limitations. | Resolved | Implementation | req-0001 · RF-008 · RN-019 · CA-008 |
| 02/12/2026 | How are deletion targets validated and what is the hardened content security policy? | Deletion goes through `safe_delete_target` (`commands.rs:385`): `is_safe_stem` `^[A-Za-z0-9_-]+$` (`commands.rs:390`), then `contained_path` canonicalization with per-component `symlink_metadata` and symlink refusal (`commands.rs:399`), before any `fs::remove_file`; a rejection maps to `SaveDocError::InvalidTargetPath` → `ShellError { kind: "invalid_target_path" }`. `tauri.conf.json:25` preserves its directives and appends `object-src 'none'`, `frame-src 'none'`, `base-uri 'none'`, `form-action 'none'`; no external HTTP origin is allowed and `script-src` inherits `default-src 'self'`. Strict JSON cannot carry an inline tag, so the reference is recorded in the documents. | Resolved | Security gate | Section 3.3.1, Section 5.1, Section 5.3, Section 6.2; `commands.rs:714-770`, `tauri.conf.json:25` |

The duplicate-error-key observation behind the earlier decision is owned and tracked in `../did/did-req-0001.md`; this specification points to it and does not open a second pendência.

**Resolved 2026-12-02.** The divergence was contradictory prose in this specification, not a code defect: config.rs:89-102 declares AppSettings.mask_secrets_in_debug (serde default true at :100-101, :110) and no git keys; GitConfig (workspace.rs:340-355) is persisted in workspace.toml. Section 5.2 now reflects the real shape. No action for the implementer.
