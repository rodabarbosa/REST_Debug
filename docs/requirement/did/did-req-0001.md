---
type: did
description: "Data dictionary of the documents persisted by the REST Debug MVP."
resource: "./did-req-0001.md"
title: "DID-REQ-0001 — Persisted documents"
tags: [did, data, dictionary]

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
  artifact_id: "did-req-0001"
  title_pt: "Data Dictionary — Persisted documents"
  version: 1.3.5
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "05/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
---

# DID-REQ-0001 — Persisted documents

> **Applicability note:** the application has **no relational store**. The entity-relationship diagram is therefore **N/A** — there is no schema, no migration and no query layer. The persisted state consists of four kinds of TOML document plus one ignore file, all stored as human-reviewable text under the data root chosen during the guided first run.

## 1. Storage layout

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

| Property | Value |
| :--- | :--- |
| Data root | Chosen by the user during the guided first run; remembered in the per-user configuration location |
| Write strategy | Atomic replacement — temporary file in the same directory, `write_all`, `sync_all`, `fs::rename` |
| Ordering | `BTreeMap` for maps (alphabetical) — request headers, request body fields, environment variables, and the collections/environments keyed by slug in `LoadedWorkspace`; explicit `order: u32` for requests, applied by `serialize_requests_in_order` and `sort_requests` (`collection.rs:110`, `collection.rs:105`); `Vec` preserves insertion order for workspaces and endpoints, with endpoints sorted by identifier on load (`workspace.rs:94`); sorted file paths when a directory is read |
| Versioning | Every persisted document carries `schema_version: u32`, whose value is `SCHEMA_VERSION = 1` (`lib.rs:29`); `schema_version_default()` supplies the value when the field is absent (`lib.rs:35`); added fields carry a serde default so that older files keep loading |
| Failure handling | A malformed file produces a warning entry and does not prevent the rest of the workspace from loading (`RN-009`) |

## 2. `config.toml` — application configuration

| Document | Field | Type | Required | Rule / domain | Sensitivity |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `config.toml` | `schema_version` | integer (`u32`) | Yes | Version marker of the document format; default `1` (`SCHEMA_VERSION`) | Public |
| `config.toml` | `app.active_workspace_id` | string, optional (`Option<String>`) | No | Identifier of a workspace declared in `[[workspaces]]`; restored on the next start (`RN-006`); default `None`, key omitted when absent | Public |
| `config.toml` | `app.theme` | string (`Theme`, lowercase) | Yes | One of `light`, `dark`, `system`; default `dark` (`RN-022`) | Public |
| `config.toml` | `app.request_timeout_secs` | integer (`u64`) | Yes | Seconds allowed for one request; default `30` (`RN-014`) | Public |
| `config.toml` | `app.mask_secrets_in_debug` | boolean | Yes | When true, sensitive values are replaced by `***REDACTED***` in the trail; default `true` (`RN-012`) | Public |
| `config.toml` | `workspaces[]` | array | No | One entry per registered workspace; the order is the order of creation | Public |
| `config.toml` | `workspaces[].id` | string | Yes | Stable identifier, `ws_` prefix; never reused (`RN-005`) | Public |
| `config.toml` | `workspaces[].name` | string | Yes | Display name; renaming does not change the identifier | Public |
| `config.toml` | `workspaces[].path` | string | Yes | Relative to the data root (for example `workspaces/core-api`) or absolute | Public |

## 3. `workspace.toml` — workspace metadata

| Document | Field | Type | Required | Rule / domain | Sensitivity |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `workspace.toml` | `schema_version` | integer (`u32`) | Yes | Version marker of the document format; default `1` (`SCHEMA_VERSION`) | Public |
| `workspace.toml` | `id` | string | Yes | Stable identifier, `ws_` prefix; matches the reference in `config.toml` (`RN-005`) | Public |
| `workspace.toml` | `name` | string | Yes | Display name | Public |
| `workspace.toml` | `description` | string | No | Free text | Public |
| `workspace.toml` | `default_environment` | string, optional | No | Slug of an environment file; the active environment when the workspace opens | Public |
| `workspace.toml` | `selected_endpoint_id` | string, optional (`Option<String>`) | No | Identifier of the last selected endpoint for the workspace navigator/workbench context; persisted on each endpoint selection (save-on-selection, not batch) and restored on reopen (`req-0003 · RF-012 · RN-031 · CA-018`, resolved 04/12/2026). `None`/absent means no endpoint selection is restored. | Public |
| `workspace.toml` | `git.enabled` | boolean | No | Whether the version-control panel acts on this workspace (`RN-019`); serde default `false` (`workspace.rs:22`) | Public |
| `workspace.toml` | `git.auto_init` | boolean | No | Whether a repository may be created on demand; serde default `false` (`workspace.rs:25`) | Public |
| `workspace.toml` | `git.remote_name` | string, optional | No | Name of the remote; `origin` when absent | Public |
| `workspace.toml` | `git.remote_url` | string, optional | No | Address of the remote. The repository address is stored in `workspace.toml` inside the workspace folder (`workspace.rs:351-352`). The ignore file written by the setup contains only `*.local.toml` and `.env.local` (`wizard.rs:255-259`), so the workspace document is versioned. **Resolution (C6 / RN-004 / RSK-18, 04/12/2026):** `remote_url` MUST NOT contain embedded credentials. Validation MUST reject embedded credentials at validation time, before any file is written. Users MUST use git credential helpers or SSH keys for authenticated remote access. This is a security best practice constraint, not a new product decision. | **Sensitive** |
| `workspace.toml` | `git.branch` | string, optional | No | Branch used when a repository is created; `main` when absent | Public |
| `workspace.toml` | `endpoints[]` | array | No | Initial addresses registered during the first run; sorted by identifier when loaded. These entries are initial base addresses registered by the workspace setup; they are not endpoints in the sense of REQ-0003, where an endpoint is a stored request address written as `{{base_url}}/path`. | Public |
| `workspace.toml` | `endpoints[].id` | string | Yes | Stable identifier, `ep_` prefix, numbered from 1 | Public |
| `workspace.toml` | `endpoints[].label` | string | Yes | Human-readable label | Public |
| `workspace.toml` | `endpoints[].base_url` | string | Yes | Absolute address starting with `http://` or `https://` (`RN-004`) | Public |
| `workspace.toml` | `documentation_panel` | table, optional | No | UI preference for the REQ-0005 documentation side panel; serde default when absent so older workspace files keep loading | Public |
| `workspace.toml` | `documentation_panel.open` | boolean | No | Whether the documentation panel is open; serde default `false` | Public |
| `workspace.toml` | `documentation_panel.width` | integer (`u32`) | No | Panel width in pixels as a workspace UI preference; serde default applies when absent (implementation-defined default, persisted on change) | Public |

## 4. `collections/<collection-slug>.toml` — collection and requests

| Document | Field | Type | Required | Rule / domain | Sensitivity |
| :--- | :--- | :--- | :--- | :--- | :--- |
| collection file | `schema_version` | integer (`u32`) | Yes | Version marker of the document format; default `1` (`SCHEMA_VERSION`) | Public |
| collection file | `id` | string | Yes | Stable identifier, `col_` prefix; the file name is the key (`RN-009`) | Public |
| collection file | `name` | string | Yes | Display name; renaming does not rename the file (`RN-009`) | Public |
| collection file | `description` | string | No | Free text | Public |
| collection file | `requests[]` | array | No | Requests of the collection; written in ascending `order` (`RN-008`) | Public |
| collection file | `requests[].id` | string | Yes | Stable identifier, `req_` prefix; unchanged when renamed or reordered (`RN-008`) | Public |
| collection file | `requests[].name` | string | Yes | Display name | Public |
| collection file | `requests[].method` | string | Yes | HTTP method; one of `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, `OPTIONS` | Public |
| collection file | `requests[].url` | string | Yes | Address, possibly containing `{{PLACEHOLDER}}` tokens (`RN-013`) | Public |
| collection file | `requests[].description` | string | No | Free text | Public |
| collection file | `requests[].order` | integer (`u32`) | Yes | Position of the request in the collection; drives the stored order (`RN-008`); no serde default, so every request must declare it | Public |
| collection file | `requests[].query_params[]` | array | No | Query parameters of the request | Public |
| collection file | `requests[].query_params[].key` | string | Yes | Parameter name; may contain a placeholder | Public |
| collection file | `requests[].query_params[].value` | string | Yes | Parameter value; may contain a placeholder | Public |
| collection file | `requests[].query_params[].enabled` | boolean | Yes | When false the parameter is not sent (`RN-010`); default `true` | Public |
| collection file | `requests[].headers` | map of string to string | No | Header names and values; written alphabetically; values may contain a placeholder | **Sensitive** — may carry a token |
| collection file | `requests[].body.kind` | string | Yes | Exactly one of `none`, `json`, `raw`, `form` (`RN-011`) | Public |
| collection file | `requests[].body.content` | string, optional | No | Body content for the `json` and `raw` kinds | **Sensitive** — may carry a token |
| collection file | `requests[].body.fields` | map of string to string, optional | No | Form fields for the `form` kind | **Sensitive** — may carry a token |

## 5. `environments/<environment-slug>.toml` — environment and variables

| Document | Field | Type | Required | Rule / domain | Sensitivity |
| :--- | :--- | :--- | :--- | :--- | :--- |
| environment file | `schema_version` | integer (`u32`) | Yes | Version marker of the document format; default `1` (`SCHEMA_VERSION`) | Public |
| environment file | `id` | string | Yes | Stable identifier, `env_` prefix; the file name is the key (`RN-009`) | Public |
| environment file | `name` | string | Yes | Display name | Public |
| environment file | `variables` | map of string to object | No | Variables of the environment; written alphabetically | Public |
| environment file | `variables.KEY.value` | string | Yes | Value substituted for `{{KEY}}`; may hold a token | **Sensitive** |
| environment file | `variables.KEY.secret` | boolean | Yes | When true the value is masked with `***REDACTED***` in the trail and never in the transmitted request (`RN-012`); default `false` | Public |

## 6. `.gitignore` — file produced by the guided first run

| Document | Field | Type | Required | Rule / domain | Sensitivity |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `.gitignore` | `*.local.toml` | literal line | Yes | Excludes machine-local overrides from version control (`RN-020`) | Public |
| `.gitignore` | `.env.local` | literal line | Yes | Excludes local environment files from version control (`RN-020`) | Public |

## 7. Per-user configuration location

| Document | Field | Type | Required | Rule / domain | Sensitivity |
| :--- | :--- | :--- | :--- | :--- | :--- |
| bootstrap file in the per-user configuration directory | `data_root_dir` | string | Yes | Records which data root the user chose; its absence, or the absence of `config.toml` inside it, triggers the guided first run (`RN-001`) | Public |

This file holds no credential and no request data; it exists only to remember the chosen folder.

## 7.1 Serializable types implemented in wave 1

The wave 1 core (`crates/rest-debug-core/src/`) now defines every persisted document. This section is the field-by-field bridge between this dictionary and the Rust types. Names, Rust types and serde defaults below are read from the code, not inferred from the specification; each `file:line` points to the declaring line of the type or field.

### 7.1.1 `config.toml` — `config.rs`

| Rust type (source) | Field | Rust type | Serde behaviour / default | Dictionary field |
| :--- | :--- | :--- | :--- | :--- |
| `AppConfig` (`config.rs:128`) | `schema_version` | `u32` | `#[serde(default = "crate::schema_version_default")]` → `1` (`lib.rs:29`, `lib.rs:35`) | `schema_version` |
| `AppConfig` | `app` | `AppSettings` | `#[serde(default)]` → `AppSettings::default()` (`config.rs:104`) | `app.*` |
| `AppConfig` | `workspaces` | `Vec<WorkspaceRef>` | `#[serde(default)]` → empty; insertion order is the order of creation | `workspaces[]` |
| `AppSettings` (`config.rs:89`) | `active_workspace_id` | `Option<String>` | `#[serde(default, skip_serializing_if = "Option::is_none")]` → `None` | `app.active_workspace_id` |
| `AppSettings` | `theme` | `Theme` (`config.rs:66`) | `#[serde(default)]` → `Theme::Dark`, serialised as `dark`; `rename_all = "lowercase"` gives `light` / `dark` / `system` | `app.theme` |
| `AppSettings` | `request_timeout_secs` | `u64` | `#[serde(default = "default_request_timeout_secs")]` → `30` (`config.rs:77`, `config.rs:79`) | `app.request_timeout_secs` |
| `AppSettings` | `mask_secrets_in_debug` | `bool` | `#[serde(default = "default_mask_secrets_in_debug")]` → `true` (`config.rs:83`, `config.rs:100-101`, `config.rs:110`) | `app.mask_secrets_in_debug` |
| `WorkspaceRef` (`config.rs:117`) | `id`, `name`, `path` | `String`, `String`, `String` | Required; no serde default | `workspaces[].id`, `.name`, `.path` |

`AppSettings` declares exactly these four fields (`config.rs:89-102`). `config.toml` has **no `[git]` table**: git settings belong to `GitConfig` (`workspace.rs:340-355`) and are written to `workspace.toml`. This is the resolution of the stored-format divergence recorded in Section 8.2.

### 7.1.2 `workspace.toml` — `workspace.rs`

| Rust type (source) | Field | Rust type | Serde behaviour / default | Dictionary field |
| :--- | :--- | :--- | :--- | :--- |
| `WorkspaceDoc` (`workspace.rs:70`) | `schema_version` | `u32` | `#[serde(default = "crate::schema_version_default")]` → `1` | `schema_version` |
| `WorkspaceDoc` | `id`, `name` | `String`, `String` | Required; no serde default | `id`, `name` |
| `WorkspaceDoc` | `description` | `String` | `#[serde(default)]` → `""` | `description` |
| `WorkspaceDoc` | `default_environment` | `Option<String>` | `#[serde(default, skip_serializing_if = "Option::is_none")]` → `None` | `default_environment` |
| `WorkspaceDoc` | `selected_endpoint_id` | `Option<String>` | `#[serde(default, skip_serializing_if = "Option::is_none")]` → `None` (planned by REQ-0003 contract; code not yet implemented) | `selected_endpoint_id` |
| `WorkspaceDoc` | `git` | `GitConfig` | `#[serde(default)]` → `GitConfig::default()` | `git.*` |
| `WorkspaceDoc` | `endpoints` | `Vec<EndpointEntry>` | `#[serde(default)]` → empty; `sort_endpoints()` sorts by `id` (`workspace.rs:94`) | `endpoints[]` |
| `WorkspaceDoc` | `documentation_panel` | `DocumentationPanelPref` (planned) | `#[serde(default)]` (planned) → default when absent; preserves older workspace files | `documentation_panel.*` |
| `GitConfig` (`workspace.rs:20`) | `enabled` | `bool` | `#[serde(default)]` → `false` | `git.enabled` |
| `GitConfig` | `auto_init` | `bool` | `#[serde(default)]` → `false` | `git.auto_init` |
| `GitConfig` | `remote_name` | `Option<String>` | `#[serde(default, skip_serializing_if = "Option::is_none")]` → `None`; effective value `origin` (`workspace.rs:40`) | `git.remote_name` |
| `GitConfig` | `remote_url` | `Option<String>` | `#[serde(default, skip_serializing_if = "Option::is_none")]` → `None`; sensitive | `git.remote_url` |
| `GitConfig` | `branch` | `Option<String>` | `#[serde(default, skip_serializing_if = "Option::is_none")]` → `None`; effective value `main` (`workspace.rs:42`) | `git.branch` |
| `EndpointEntry` (`workspace.rs:59`) | `id`, `label`, `base_url` | `String`, `String`, `String` | Required; no serde default | `endpoints[].id`, `.label`, `.base_url` |
| `DocumentationPanelPref` (planned, REQ-0005) | `open` | `bool` | `#[serde(default)]` (planned) → `false` | `documentation_panel.open` |
| `DocumentationPanelPref` (planned, REQ-0005) | `width` | `u32` | `#[serde(default = "...")]` (planned) → implementation-defined default width; persisted on change | `documentation_panel.width` |

*Note (REQ-0005, 04/12/2026):* `documentation_panel` is a resolved contract decision recorded in this dictionary before code implementation. The Rust type/field names and exact default constant are implementation candidates; the persisted shape (`open` bool, `width` u32, serde defaults, absent = default) is normative for CONTRACT-0005.

### 7.1.3 Collections — `collection.rs`

| Rust type (source) | Field | Rust type | Serde behaviour / default | Dictionary field |
| :--- | :--- | :--- | :--- | :--- |
| `CollectionDoc` (`collection.rs:87`) | `schema_version` | `u32` | `#[serde(default = "crate::schema_version_default")]` → `1` | collection `schema_version` |
| `CollectionDoc` | `id`, `name` | `String`, `String` | Required; no serde default | collection `id`, `name` |
| `CollectionDoc` | `description` | `String` | `#[serde(default)]` → `""` | collection `description` |
| `CollectionDoc` | `requests` | `Vec<RequestDoc>` | `#[serde(default)]` → empty; `serialize_requests_in_order` writes ascending `order` (`collection.rs:110`) | collection `requests[]` |
| `RequestDoc` (`collection.rs:60`) | `id`, `name`, `method`, `url` | `String` × 4 | Required; no serde default | `requests[].id`, `.name`, `.method`, `.url` |
| `RequestDoc` | `description` | `String` | `#[serde(default)]` → `""` | `requests[].description` |
| `RequestDoc` | `order` | `u32` | Required; no serde default | `requests[].order` |
| `RequestDoc` | `query_params` | `Vec<QueryParam>` | `#[serde(default)]` → empty; disabled entries are kept | `requests[].query_params[]` |
| `RequestDoc` | `headers` | `BTreeMap<String, String>` | `#[serde(default)]` → empty map; alphabetical order | `requests[].headers` |
| `RequestDoc` | `body` | `RequestBody` | `#[serde(default)]` → `RequestBody::default()`, that is `kind = none` | `requests[].body.*` |
| `QueryParam` (`collection.rs:48`) | `key`, `value` | `String`, `String` | Required; no serde default | `query_params[].key`, `.value` |
| `QueryParam` | `enabled` | `bool` | `#[serde(default = "default_true")]` → `true` (`collection.rs:42`) | `query_params[].enabled` |
| `RequestBody` (`collection.rs:31`) | `kind` | `BodyKind` (`collection.rs:17`) | Required inside a present `[requests.body]` table; `rename_all = "snake_case"` gives `none` / `json` / `raw` / `form`; `#[default]` is `None` → `none` | `body.kind` |
| `RequestBody` | `content` | `String` | `#[serde(default, skip_serializing_if = "String::is_empty")]` → `""` | `body.content` |
| `RequestBody` | `fields` | `BTreeMap<String, String>` | `#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]` → empty map; alphabetical order | `body.fields` |

### 7.1.4 Environments — `environment.rs`

| Rust type (source) | Field | Rust type | Serde behaviour / default | Dictionary field |
| :--- | :--- | :--- | :--- | :--- |
| `EnvironmentDoc` (`environment.rs:25`) | `schema_version` | `u32` | `#[serde(default = "crate::schema_version_default")]` → `1` | environment `schema_version` |
| `EnvironmentDoc` | `id`, `name` | `String`, `String` | Required; no serde default | environment `id`, `name` |
| `EnvironmentDoc` | `variables` | `BTreeMap<String, EnvVariableDoc>` | `#[serde(default)]` → empty map; alphabetical order | `variables` |
| `EnvVariableDoc` (`environment.rs:15`) | `value` | `String` | Required; no serde default; stored in clear text | `variables.KEY.value` |
| `EnvVariableDoc` | `secret` | `bool` | `#[serde(default)]` → `false` | `variables.KEY.secret` |

### 7.1.5 Serializable API shapes — not persisted

| Rust type (source) | Field | Rust type | Serde behaviour / default | Role |
| :--- | :--- | :--- | :--- | :--- |
| `WorkspaceWarning` (`workspace.rs:101`) | `path`, `message` | `String`, `String` | Required | Warning produced by a tolerant sibling load; carried in `LoadedWorkspace.warnings` (`RN-009`). New in wave 1 |
| `LoadedWorkspace` (`workspace.rs:110`) | `kind` | `&'static str` | Injected by a manual `Serialize` (`workspace.rs:127`, `workspace.rs:145`) | API discriminator `"LoadedWorkspace"` |
| `LoadedWorkspace` | `reference`, `root_path`, `doc`, `collections`, `environments`, `active_environment_slug`, `warnings` | `WorkspaceRef`, `String`, `WorkspaceDoc`, `BTreeMap<String, CollectionDoc>`, `BTreeMap<String, EnvironmentDoc>`, `Option<String>`, `Vec<WorkspaceWarning>` | Required; `root_path` is `String`, not a path type | API-facing result of opening a workspace (`CA-014`) |
| `DebugEvent` (`debug.rs:22`) | `direction` | `String` (`OUT` / `IN`) | `#[serde(tag = "direction", rename_all = "UPPERCASE")]` (`debug.rs:21`) | In-memory activity trail; not written to disk (`RF-007`) |
| `CapturedResponse` (`http.rs:92`) | `status` | `u16` | Required | HTTP status of the response (`RF-006`, `CA-006`) |
| `CapturedResponse` | `headers` | `BTreeMap<String, String>` | Required; alphabetical order | Response headers (`RF-006`, `CA-006`) |
| `CapturedResponse` | `body` | `String` | Required | Raw bytes of the response as received; never rewritten (`RF-006`, `RN-016`) |
| `CapturedResponse` | `display_body` | `String` | Derived, not persisted; `pretty_print_json` (`http.rs:146`, `http.rs:319`, `http.rs:343`) | Formatted copy shown by the response viewer; non-JSON bytes are returned unchanged (`RF-006`, `RN-016`, `CA-006`) |
| `CapturedResponse` | `elapsed_ms` | `u128` | Required; measured around the send (`CA-006`) | Elapsed time reported to the UI |
| `ExecutionResult` (`http.rs:107`) | `kind` | injected string | Manual `Serialize` | API discriminator `"ExecutionResult"` |
| `ExecutionResult` | `request`, `response`, `debug_events`, `missing_vars` | `CapturedPayload`, `CapturedResponse`, `Vec<DebugEvent>`, `Vec<String>` | Required | Executed request, captured response, trail events and unresolved placeholder names (`RF-006`, `RN-013`, `RN-016`, `CA-006`, `CA-012`) |

The public execution boundary is `execute_request(client: &reqwest::Client, spec: &RequestSpec, env: &EnvironmentDoc, timeout_secs: u64, tx: &mpsc::Sender<UiRunnerMessage>) -> Result<ExecutionResult, ErrorPayload>` (`http.rs:222`). `execute_request_configured(client, spec, env, tx)` supplies `DEFAULT_REQUEST_TIMEOUT_SECS = 30` (`config.rs:77`). Redaction changes only the trail copy: the value actually transmitted is untouched (`RF-006`, `RN-012`, `RN-016`, `CA-007`, `CA-012`).

The `.gitignore` file of Section 6 and the per-user bootstrap file of Section 7 are produced by the wizard slice; no serializable Rust type exists for them. That is a phase boundary, not a divergence.

### 7.1.6 Divergences recorded during alignment

* `⏳ PENDENTE [divergência de código: `ErrorCode` expõe `serialize_toml` e `toml_serialize`] — dono: implementer` — both keys exist (`error.rs:35`, `error.rs:37`) and both are reachable (`error.rs:306`, `error.rs:325`, `error.rs:335`). This dictionary records `serialize_toml` as canonical for persisted document errors and `toml_serialize` as the workspace-session variant. Scope: consolidate the taxonomy in a later wave. Non-blocking: the two kinds are distinct and can be documented without ambiguity.

The remaining divergences found in this alignment were documentation defects and are corrected in this version: `git.enabled` and `git.auto_init` were marked required although the code defaults them to `false`; `schema_version` had no documented type or default; `WorkspaceWarning`, the `kind` discriminators and the `direction` tag were absent from the dictionary. Each correction is recorded in Section 8.1 and Section 8.2.

## 8. Change History and Clarification Log

### 8.1 Change history

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Data dictionary created for the persisted documents |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Aligned field by field with the wave 1 core: added Section 7.1 with the implemented Rust types and serde defaults; recorded `schema_version: u32 = 1`; corrected `git.enabled` and `git.auto_init` from required to optional with default `false`; added `WorkspaceWarning`, the `LoadedWorkspace` and `ExecutionResult` `kind` discriminators and the `DebugEvent` `direction` tag; filed the `serialize_toml` / `toml_serialize` duplication as a pendência. No requirement identifier was changed |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Aligned Section 7.1.5 with the wave 3 HTTP surface: added `CapturedResponse.display_body` and its raw `body` counterpart, the `ExecutionResult` payload fields and the public execution signature; refreshed the `config.rs` line references; recorded that `config.toml` has no `[git]` table and that git settings belong to `workspace.toml`. Traceability: `RF-006`, `RN-012`, `RN-016`, `CA-006`, `CA-007`, `CA-012`. No requirement identifier was changed |
| 03/12/2026 | Rodrigo Araujo Barbosa | 1.3.0 | Review corrections: recorded that the repository address is stored in the versioned `workspace.toml` and that the ignore file written by the setup contains only `*.local.toml` and `.env.local`, with an open implementation pendência for an address with an embedded credential; clarified that the `endpoints[]` entries are initial base addresses and not endpoints in the sense of `REQ-0003`. No field definition was changed |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.3.1 | Resolved C6/RN-004/RSK-18 for `workspace.toml` `git.remote_url`: embedded credentials MUST NOT be present; validation rejects at validation time before any write; users MUST use git credential helpers or SSH keys. Security best practice constraint, not a new product decision. No field definition changed. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.3.2 | Added `documentation_panel` UI preference to `workspace.toml` schema (`open: bool`, `width: u32`, serde defaults) for CONTRACT-0005/REQ-0005 panel-state persistence; recorded documentation source resolution (reuse existing `description` field, no new field). No existing field definition changed. |
| 04/12/2026 | Rodrigo Araujo Barbosa | 1.3.2 | Added `workspace.toml` `selected_endpoint_id` (`Option<String>`) for REQ-0003 endpoint selection persistence/restore on reopen (save after each selection, not batch). Clarification recorded. |
| 05/12/2026 | Rodrigo Araujo Barbosa | 1.3.3 | Wave 1 REQ-0002 sync: documented implementation evidence for credential-safe `git.remote_url` validation (core rejects embedded credentials before write; `WorkspaceAddError::InvalidGitRemoteCredentials` added, redacted; wizard re-run is idempotent / no duplicate workspace or repository). No persisted field shape changed. |
| 05/12/2026 | Rodrigo Araujo Barbosa | 1.3.4 | T-204 decision (Option A): clarified `git.remote_url` valid formats — credential-free SSH/SCP allowed; embedded secrets (userinfo password/token, any http(s) userinfo) rejected. Aligns DID with contract-0002 v1.0.2 §3.2/CA-017. No field shape changed. |

### 8.2 Clarification Log

| Date | Question | Answer | Status | Origin | Impact on the dictionary |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 02/12/2026 | Is a relational store used? | No; the persisted state is a set of TOML documents, therefore the entity-relationship diagram is not applicable | Resolved | Creation | Sections 1 and the applicability note |
| 02/12/2026 | Where do the documents live? | Under the data root chosen during the guided first run, in the layout of Section 1 | Resolved | Creation | Section 1 |
| 02/12/2026 | How is a document replaced? | Through an atomic replacement: temporary file, flush, rename | Resolved | Creation | Section 1 |
| 02/12/2026 | Are the values of sensitive variables masked on disk? | No; masking happens only in the trail. The value is stored as it was entered, which is why the ignore file excludes local overrides (`RN-020`) | Resolved | Creation | Sections 5 and 6 |
| 02/12/2026 | Which document holds the active workspace? | `config.toml`, in `app.active_workspace_id` (`RN-006`) | Resolved | Creation | Section 2 |
| 02/12/2026 | Which document holds the active environment? | `workspace.toml`, in `default_environment`; the file name of the environment is the key | Resolved | Creation | Sections 3 and 5 |
| 02/12/2026 | How is the order of the requests preserved? | By the explicit `order` field, applied on save and on load (`RN-008`) | Resolved | Creation | Section 4 |
| 02/12/2026 | Does the dictionary cover the trail? | No; the trail lives in memory for the current session and is not persisted (`RF-007`) | Resolved | Creation | Whole document |
| 02/12/2026 | What is the type and value of `schema_version`? | `u32`, value `SCHEMA_VERSION = 1`; `schema_version_default()` supplies it when the field is absent (`lib.rs:29`, `lib.rs:35`) | Resolved | T-015 alignment | Sections 1, 2, 3, 4, 5 and 7.1 |
| 02/12/2026 | Are `git.enabled` and `git.auto_init` required on disk? | No. Both carry `#[serde(default)]` and default to `false` (`workspace.rs:22`, `workspace.rs:25`); the dictionary had marked them required and now records the code default | Resolved | T-015 alignment | Sections 3 and 7.1 |
| 02/12/2026 | Which error-code key is canonical for a persisted-document failure? | `serialize_toml` (`error.rs:35`); `toml_serialize` (`error.rs:37`) is the workspace-session variant. Both are reachable, so the duplication is documented and filed as a pendência for the implementer | Resolved with pendência | T-015 alignment | Section 7.1 |
| 02/12/2026 | Does the dictionary now describe the API-facing serializable shapes? | Yes, in Section 7.1.5: `WorkspaceWarning`, the `kind` discriminators of `LoadedWorkspace` and `ExecutionResult`, and the `direction` tag of `DebugEvent`. They are contract shapes, not persisted fields | Resolved | T-015 alignment | Section 7.1 |
| 02/12/2026 | Does the captured response carry a formatted body? | Yes. `CapturedResponse` (`http.rs:92`) keeps the raw `body` and adds `display_body`, produced by `pretty_print_json` (`http.rs:146`, `http.rs:319`); non-JSON bytes pass through unchanged. The field is API-facing and is not persisted | Resolved | W3 wave sync | Section 7.1.5, `RF-006`, `RN-016`, `CA-006` |
| 02/12/2026 | Does `config.toml` carry the git settings captured by the wizard? | No. `AppSettings` (`config.rs:89-102`) declares only `active_workspace_id`, `theme`, `request_timeout_secs` and `mask_secrets_in_debug`; `mask_secrets_in_debug` defaults to `true` (`config.rs:83`, `config.rs:110`). Git settings are captured by the wizard into `workspace.toml` `[git]` through `GitConfig` (`workspace.rs:340-355`), as shown in Section 5.2 of the specification. The divergence was a misplaced statement in the specification, not a missing implementation; no implementer pendência is warranted | Resolved | T-026 divergence | Sections 2, 3 and 7.1.1, `RF-001`, `RN-020` |
| 03/12/2026 | Is the repository address excluded from version control? | No. It is stored in `workspace.toml` (`workspace.rs:351-352`) and the ignore file written by the setup contains only `*.local.toml` and `.env.local` (`wizard.rs:255-259`), so an address with an embedded credential would be committed. **Resolution (C6 / RN-004 / RSK-18, 04/12/2026):** `remote_url` MUST NOT contain embedded credentials; validation MUST reject embedded credentials at validation time before any file is written. Users MUST use git credential helpers or SSH keys. Security best practice constraint, not a new product decision. RSK-18 resolution recorded. | Resolved | Review of REQ-0002..REQ-0006 / C6 resolution | Section 3, `git.remote_url` |
| 03/12/2026 | Are the `endpoints[]` entries of the workspace document endpoints? | No. They are initial base addresses registered by the workspace setup; an endpoint as defined by `REQ-0003` is a stored request address written as `{{base_url}}/path` | Resolved | Review of REQ-0002..REQ-0006 | Section 3, `endpoints[]` |
| 04/12/2026 | Where does REQ-0005 documentation panel content come from? | Reuse the existing `description` field on workspace, collection, and request (DID-REQ-0001 §§88, 107, 113). No new documentation field is added. The panel displays the selected item's description as read-only text; the user edits description elsewhere. | Resolved | User decision 04/12/2026 ("Reusar campo description") | Sections 3, 4, 7.1; CONTRACT-0005 `RF-019`/Section 3 |
| 04/12/2026 | Is REQ-0005 documentation panel size/open state persisted? | Yes. Persisted in `workspace.toml` as UI preference `documentation_panel: { open: bool, width: u32 }` with serde defaults; restored on workspace reopen. | Resolved | User decision 04/12/2026 ("Persistido no workspace") | Sections 3, 7.1.2; CONTRACT-0005 `RF-018`/`RN-040` |
| 04/12/2026 | Can pending REQ-0005 product/architecture documentation resolutions be applied? | Yes. User confirmed "sim" to proceeding with pending documentation resolutions. | Resolved | User approval 04/12/2026 | CONTRACT-0005 readiness gate promoted to PASS; this DID updated with resolved schema decisions |
| 04/12/2026 | Which endpoint is selected when the workbench reopens? | Persisted in `workspace.toml` as `selected_endpoint_id` (`Option<String>`); restored on reopen. Save occurs after each endpoint selection (not batch). | Resolved | REQ-0003 contract / user decision 04/12/2026 | Sections 3, 7.1.2, 8.1; `req-0003 · RF-012 · RN-031 · CA-018` |
| 05/12/2026 | Was the REQ-0002 remote_url credential constraint implemented in code? | Yes. Core validation rejects embedded credentials before any write: `wizard::has_embedded_credentials()` + `WizardState::validate()`/`configure_git()` (redacted `InvalidGitRemote`), and `workspace::add_workspace_to_config()` returns `WorkspaceAddError::InvalidGitRemoteCredentials` (redacted display). `commit_wizard()` remains idempotent on re-run (returns existing config; no duplicate workspace/repository). | Resolved | Wave 1 REQ-0002 implementation (T-106) | Section 3 `git.remote_url` rule confirmed by implementation; no schema change |
| 05/12/2026 | T-204: CA-017 (http/https-only literal) conflicts with §3.2 (SSH keys allowed) and implementation accepts SSH prefixes but rejects SCP `git@host:path` as false positive. Which remote formats are valid? | **Option A (contract decision):** credential-free SSH remotes are valid (`ssh://host/path`, `ssh://user@host/path`, SCP `user@host:path` where user is SSH login identity). Rejected: any embedded secret (`user:secret@`/token in userinfo; any `http(s)://` userinfo) and malformed/unsupported remotes. The security property is "no secret persisted in versioned `workspace.toml`". Implementation follow-up needed in `wizard.rs` (`has_embedded_credentials` false positive on SCP/ssh user@). | Resolved | T-204 architecture decision (contract-0002 v1.0.2) | Section 3 `git.remote_url` interpretation clarified; no field shape change |
