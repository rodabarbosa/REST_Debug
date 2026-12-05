//! req-0001 · RF-001..RF-009 · CA-001..CA-014 — Command surface of the REST Debug desktop shell.
//!
//! The command names, the argument names and the result shapes are the ones
//! contracted in `docs/requirement/api/api-req-0001.md` (Section 3.2 and
//! Section 5.1). The frontend never calls them directly: it goes through the
//! `RestDebugAdapter` interface, which has a desktop implementation and a
//! browser implementation. Every failure is mapped from the core taxonomy to
//! the tagged `{kind, message, path?, detail?}` object of Section 4.2.

use std::fs;
use std::path::{Path, PathBuf};

use rest_debug_core::collection::CollectionDoc;
use rest_debug_core::config::{self, Theme as CoreTheme};
use rest_debug_core::environment::EnvironmentDoc;
use rest_debug_core::error::{CoreError, ErrorPayload};
use rest_debug_core::git::{self, GitStatusEntry};
use rest_debug_core::http::{execute_request, RequestSpec};
use rest_debug_core::wizard::{commit_wizard, GitWizardMode, WizardState};
use rest_debug_core::workspace::{self, EndpointDraft, LoadedWorkspace, NewWorkspaceInput};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::State;

use crate::state::{persist_data_root, AppState};

/// req-0001 · RF-001..RF-009 · CA-001..CA-014 — Structured failure returned by
/// every command of the shell, in the shape of `api-req-0001.md` §4.2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellError {
    /// Tag of the failure; it identifies the core error variant.
    pub kind: String,
    /// Human readable explanation of the failure.
    pub message: String,
    /// Path involved in the failure, relative to the data root when possible.
    pub path: Option<String>,
    /// Extra technical detail, when there is one.
    pub detail: Option<String>,
}

impl ShellError {
    /// req-0001 · RF-001..RF-009 — Builds a shell failure with no context fields.
    pub(crate) fn new(kind: &str, message: impl Into<String>) -> Self {
        Self {
            kind: kind.to_owned(),
            message: message.into(),
            path: None,
            detail: None,
        }
    }
}

/// req-0001 · RF-001..RF-009 · RN-022 — Appearance selected by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// The light appearance.
    Light,
    /// The dark appearance.
    Dark,
    /// The appearance that follows the operating system.
    System,
}

impl From<Theme> for CoreTheme {
    fn from(theme: Theme) -> Self {
        match theme {
            Theme::Light => Self::Light,
            Theme::Dark => Self::Dark,
            Theme::System => Self::System,
        }
    }
}

impl From<CoreTheme> for Theme {
    fn from(theme: CoreTheme) -> Self {
        match theme {
            CoreTheme::Light => Self::Light,
            CoreTheme::Dark => Self::Dark,
            CoreTheme::System => Self::System,
        }
    }
}

/// req-0001 · RF-008 · RN-019 · CA-008 — Rendered `git status --porcelain=v1 -b`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitStatusSummary {
    /// Whether the data root is a repository.
    pub is_repo: bool,
    /// Branch reported by git, when there is one.
    pub branch: Option<String>,
    /// Working-tree changes in the order git reported them.
    pub files: Vec<GitStatusEntryDto>,
}

/// req-0001 · RF-008 · RN-019 · CA-008 — One changed file of a status query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitStatusEntryDto {
    /// Two-character porcelain code.
    pub status: String,
    /// Path reported by git.
    pub path: String,
}

/// req-0001 · RF-008 · RN-019 · CA-008 — Result of a version-control command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitCommandOutput {
    /// Whether git completed successfully.
    pub ok: bool,
    /// Readable output of the operation.
    pub stdout: String,
    /// Diagnostics of the operation; failures arrive as tagged errors.
    pub stderr: String,
}

/// req-0001 · RF-001 · RN-001 — Input of the guided first run.
#[derive(Debug, Deserialize)]
struct WizardInput {
    root_dir: String,
    create_dir_if_missing: bool,
    git_mode: GitWizardMode,
    git_remote_name: String,
    git_remote_url: Option<String>,
    git_branch: String,
    endpoints: Vec<EndpointDraft>,
    workspace_name: String,
    workspace_description: String,
    initial_env_name: String,
    initial_base_url_var: String,
}

/// req-0001 · RF-003 · RN-009 — Input of a collection save.
#[derive(Debug, Deserialize)]
struct CollectionInput {
    file_stem: String,
    doc: CollectionDoc,
}

/// req-0001 · RF-004 · RN-009 — Input of an environment save.
#[derive(Debug, Deserialize)]
struct EnvironmentInput {
    slug: String,
    doc: EnvironmentDoc,
}

/// req-0001 · RF-001..RF-009 — Converts the stable path of a core error into a
/// path relative to the data root, never an absolute user path.
fn relative_path(value: Option<String>, root: &Path) -> Option<String> {
    let value = value?;
    let path = Path::new(&value);
    path.strip_prefix(root)
        .ok()
        .map(|relative| relative.to_string_lossy().into_owned())
        .or_else(|| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
}

/// req-0001 · RF-001..RF-009 — Maps a core error payload into `ShellError`.
fn from_payload(payload: ErrorPayload, root: &Path) -> ShellError {
    let kind = serde_json::to_value(payload.kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "io".to_owned());
    ShellError {
        kind,
        message: payload.message,
        path: relative_path(payload.path, root),
        detail: payload.detail,
    }
}

/// req-0001 · RF-001..RF-009 — Maps any core error type of the taxonomy.
pub(crate) fn core_error<E: CoreError>(error: E, root: &Path) -> ShellError {
    from_payload(error.payload(), root)
}

/// req-0001 · RF-001..RF-009 — Maps an I/O failure that has no core variant.
fn io_error(error: std::io::Error, root: &Path) -> ShellError {
    let path = error
        .to_string()
        .split_once(": ")
        .map(|(_, path)| path.to_owned());
    ShellError {
        kind: "io".to_owned(),
        message: format!("the operation failed: {error}"),
        path: relative_path(path, root),
        detail: None,
    }
}

/// req-0001 · RF-001..RF-009 — Decodes one command argument object.
fn parse<T: DeserializeOwned>(value: Value, command: &str, _root: &Path) -> Result<T, ShellError> {
    serde_json::from_value(value).map_err(|error| {
        ShellError::new(
            "io",
            format!("the arguments of `{command}` are invalid: {error}"),
        )
    })
}

/// req-0001 · RF-001 · RN-001 — Data root of a command that needs documents.
fn required_root(state: &AppState) -> Result<PathBuf, ShellError> {
    state.root().ok_or_else(|| {
        ShellError::new(
            "root_dir_missing",
            "the first-run wizard has not chosen a data root",
        )
    })
}

/// req-0001 · RF-002 · RN-006 — Opens the active workspace for a command.
fn active_workspace(state: &AppState) -> Result<(PathBuf, LoadedWorkspace), ShellError> {
    let (root, config) = state.config()?;
    let loaded = workspace::load_active_workspace(&root, &config)
        .map_err(|error| core_error(error, &root))?;
    Ok((root, loaded))
}

/// req-0001 · RF-002 · RF-004 · RN-006 — Serialises a workspace with the
/// environment selected in this session when one was chosen.
fn loaded_json(loaded: &LoadedWorkspace, state: &AppState) -> Result<Value, ShellError> {
    let mut value = serde_json::to_value(loaded).map_err(|error| {
        ShellError::new(
            "io",
            format!("the workspace could not be rendered: {error}"),
        )
    })?;
    if let Some(slug) = state.active_environment() {
        value["active_environment_slug"] = json!(slug);
    }
    Ok(value)
}

/// req-0001 · RF-001 · CA-001 — Returns the state of the guided first run.
#[tauri::command]
pub async fn get_bootstrap_state(state: State<'_, AppState>) -> Result<Value, ShellError> {
    let root = state.root();
    Ok(json!({ "first_run": root.is_none(), "data_root": root }))
}

/// req-0001 · RF-001 · RN-001..RN-004 · CA-001 — Runs the guided first run and stores the initial documents.
#[tauri::command]
pub async fn run_wizard(input: Value, state: State<'_, AppState>) -> Result<Value, ShellError> {
    let input: WizardInput = parse(input, "run_wizard", Path::new(""))?;
    let wizard = WizardState {
        root_dir: input.root_dir,
        create_dir_if_missing: input.create_dir_if_missing,
        git_mode: input.git_mode,
        git_remote_name: input.git_remote_name,
        git_remote_url: input.git_remote_url.unwrap_or_default(),
        git_branch: input.git_branch,
        endpoints: input.endpoints,
        workspace_name: input.workspace_name,
        workspace_description: input.workspace_description,
        initial_env_name: input.initial_env_name,
        initial_base_url_var: input.initial_base_url_var,
        ..WizardState::default()
    };
    let root = wizard
        .validate()
        .map_err(|error| core_error(error, Path::new("")))?;
    let config = commit_wizard(&wizard).map_err(|error| core_error(error, &root))?;
    persist_data_root(&root)?;
    state.set_root(root.clone());
    if let Ok(mut current) = config::load_app_config(&root) {
        current.app.theme = state.theme();
        let _ = config::save_app_config(&root, &current);
    }
    serde_json::to_value(config).map_err(|error| {
        ShellError::new(
            "io",
            format!("the configuration could not be rendered: {error}"),
        )
    })
}

/// req-0001 · RF-002 · RN-005 — Lists the known workspaces.
#[tauri::command]
pub async fn list_workspaces(state: State<'_, AppState>) -> Result<Value, ShellError> {
    let (_, config) = state.config()?;
    serde_json::to_value(config.workspaces).map_err(|error| {
        ShellError::new(
            "io",
            format!("the workspaces could not be rendered: {error}"),
        )
    })
}

/// req-0001 · RF-002 · RN-005 · RN-007 — Adds a workspace without touching the existing ones.
#[tauri::command]
pub async fn add_workspace(input: Value, state: State<'_, AppState>) -> Result<Value, ShellError> {
    let root = required_root(&state)?;
    let input: NewWorkspaceInput = parse(input, "add_workspace", &root)?;
    let (_, reference) = workspace::add_workspace_to_config(&root, input)
        .map_err(|error| core_error(error, &root))?;
    serde_json::to_value(reference).map_err(|error| {
        ShellError::new(
            "io",
            format!("the workspace could not be rendered: {error}"),
        )
    })
}

/// req-0001 · RF-002 · RN-006 · CA-014 — Loads the active workspace with its collections and environments.
#[tauri::command]
pub async fn load_active_workspace(state: State<'_, AppState>) -> Result<Value, ShellError> {
    let (_, loaded) = active_workspace(&state)?;
    loaded_json(&loaded, &state)
}

/// req-0001 · RF-002 · RN-006 — Switches to the given workspace.
#[tauri::command]
pub async fn switch_workspace(
    workspace_id: String,
    state: State<'_, AppState>,
) -> Result<Value, ShellError> {
    let root = required_root(&state)?;
    let (_, loaded) = workspace::switch_workspace(&root, &workspace_id)
        .map_err(|error| core_error(error, &root))?;
    state.set_active_environment(
        loaded
            .active_environment_slug
            .clone()
            .or_else(|| loaded.doc.default_environment.clone())
            .unwrap_or_default(),
    );
    loaded_json(&loaded, &state)
}

/// req-0001 · RF-002 · RN-006 — Records the given workspace as the active one.
#[tauri::command]
pub async fn set_active_workspace(
    workspace_id: String,
    state: State<'_, AppState>,
) -> Result<Value, ShellError> {
    let root = required_root(&state)?;
    let config = workspace::set_active_workspace(&root, &workspace_id)
        .map_err(|error| core_error(error, &root))?;
    serde_json::to_value(config).map_err(|error| {
        ShellError::new(
            "io",
            format!("the configuration could not be rendered: {error}"),
        )
    })
}

/// req-0001 · RF-003 · RN-008 · RN-009 — Lists the collections of the active workspace.
#[tauri::command]
pub async fn list_collections(state: State<'_, AppState>) -> Result<Value, ShellError> {
    let (_, loaded) = active_workspace(&state)?;
    let entries: Vec<Value> = loaded
        .collections
        .iter()
        .map(|(file_stem, doc)| json!({ "file_stem": file_stem, "doc": doc }))
        .collect();
    serde_json::to_value(entries).map_err(|error| {
        ShellError::new(
            "io",
            format!("the collections could not be rendered: {error}"),
        )
    })
}

/// req-0001 · RF-003 · RN-009 — Stores one collection document.
#[tauri::command]
pub async fn save_collection(input: Value, state: State<'_, AppState>) -> Result<(), ShellError> {
    let (root, loaded) = active_workspace(&state)?;
    let input: CollectionInput = parse(input, "save_collection", &root)?;
    let target = rest_debug_core::storage::collection_file_path(
        Path::new(&loaded.root_path),
        &input.file_stem,
    );
    rest_debug_core::collection::save_collection_doc(&target, &input.doc)
        .map_err(|error| core_error(error, &root))
}

/// req-0001 · RF-003 · RF-004 · RN-009 — Resolves a user-supplied stem to a
/// file inside `subdir` of the workspace, refusing traversal, absolute paths,
/// separators and symlinks before the caller is allowed to remove anything.
/// Both delete commands share this check so an injected script cannot reach
/// `fs::remove_file` with an arbitrary path.
fn safe_delete_target(
    workspace_root: &Path,
    subdir: &str,
    stem: &str,
) -> Result<PathBuf, ShellError> {
    if !rest_debug_core::storage::is_safe_stem(stem) {
        return Err(core_error(
            rest_debug_core::storage::SaveDocError::InvalidTargetPath {
                path: stem.to_owned(),
            },
            workspace_root,
        ));
    }
    let relative = PathBuf::from(subdir).join(format!("{stem}.toml"));
    rest_debug_core::storage::contained_path(workspace_root, &relative)
        .map_err(|error| core_error(error, workspace_root))
}

/// req-0001 · RF-003 · RN-009 — Removes one collection document.
#[tauri::command]
pub async fn delete_collection(
    file_stem: String,
    state: State<'_, AppState>,
) -> Result<(), ShellError> {
    let (root, loaded) = active_workspace(&state)?;
    let target = safe_delete_target(Path::new(&loaded.root_path), "collections", &file_stem)?;
    fs::remove_file(&target).map_err(|error| io_error(error, &root))
}

/// req-0001 · RF-004 · RN-009 — Lists the environments of the active workspace.
#[tauri::command]
pub async fn list_environments(state: State<'_, AppState>) -> Result<Value, ShellError> {
    let (_, loaded) = active_workspace(&state)?;
    let entries: Vec<Value> = loaded
        .environments
        .iter()
        .map(|(slug, doc)| json!({ "slug": slug, "doc": doc }))
        .collect();
    serde_json::to_value(entries).map_err(|error| {
        ShellError::new(
            "io",
            format!("the environments could not be rendered: {error}"),
        )
    })
}

/// req-0001 · RF-004 · RN-009 — Stores one environment document.
#[tauri::command]
pub async fn save_environment(input: Value, state: State<'_, AppState>) -> Result<(), ShellError> {
    let (root, loaded) = active_workspace(&state)?;
    let input: EnvironmentInput = parse(input, "save_environment", &root)?;
    let target =
        rest_debug_core::storage::environment_file_path(Path::new(&loaded.root_path), &input.slug);
    rest_debug_core::environment::save_environment_doc(&target, &input.doc)
        .map_err(|error| core_error(error, &root))
}

/// req-0001 · RF-004 · RN-009 — Removes one environment document.
#[tauri::command]
pub async fn delete_environment(
    slug: String,
    state: State<'_, AppState>,
) -> Result<(), ShellError> {
    let (root, loaded) = active_workspace(&state)?;
    let target = safe_delete_target(Path::new(&loaded.root_path), "environments", &slug)?;
    fs::remove_file(&target).map_err(|error| io_error(error, &root))
}

/// req-0001 · RF-004 · RN-006 — Activates one environment of the active workspace.
#[tauri::command]
pub async fn set_active_environment(
    slug: String,
    state: State<'_, AppState>,
) -> Result<Value, ShellError> {
    let (root, mut loaded) = active_workspace(&state)?;
    if !loaded.environments.contains_key(&slug) {
        return Err(ShellError {
            kind: "workspace_not_found".to_owned(),
            message: format!("the environment `{slug}` does not exist in the active workspace"),
            path: relative_path(Some(loaded.root_path.clone()), &root),
            detail: None,
        });
    }
    loaded.active_environment_slug = Some(slug.clone());
    state.set_active_environment(slug);
    loaded_json(&loaded, &state)
}

/// req-0001 · RF-005 · RF-006 · RN-013..RN-017 · CA-006 — Sends one request and
/// returns the captured answer together with the trail, on the async runtime.
#[tauri::command]
pub async fn send_request(spec: Value, state: State<'_, AppState>) -> Result<Value, ShellError> {
    let (root, config) = state.config()?;
    let loaded = workspace::load_active_workspace(&root, &config)
        .map_err(|error| core_error(error, &root))?;
    let slug = state
        .active_environment()
        .or_else(|| loaded.active_environment_slug.clone())
        .or_else(|| loaded.doc.default_environment.clone());
    let environment = slug
        .and_then(|slug| loaded.environments.get(&slug).cloned())
        .unwrap_or_default();
    let spec: RequestSpec = parse(spec, "send_request", &root)?;
    let tx = {
        let runner = state.runner().lock().expect("runner lock is poisoned");
        runner.sender()
    };
    let client = state.client();
    let result = execute_request(
        &client,
        &spec,
        &environment,
        config.app.request_timeout_secs,
        &tx,
    )
    .await
    .map_err(|payload| from_payload(payload, &root))?;
    state.record(result.debug_events.iter().cloned());
    serde_json::to_value(result).map_err(|error| {
        ShellError::new("io", format!("the answer could not be rendered: {error}"))
    })
}

/// req-0001 · RF-007 · RN-017 · CA-007 — Returns the activity trail collected in the current session.
#[tauri::command]
pub async fn get_debug_events(state: State<'_, AppState>) -> Result<Value, ShellError> {
    serde_json::to_value(state.trail())
        .map_err(|error| ShellError::new("io", format!("the trail could not be rendered: {error}")))
}

/// req-0001 · RF-007 · RN-017 — Clears the activity trail.
#[tauri::command]
pub async fn clear_debug_events(state: State<'_, AppState>) -> Result<(), ShellError> {
    state.clear_trail();
    Ok(())
}

/// req-0001 · RF-008 · RN-019 · CA-008 — Summarises the version-control state
/// of the data root on a blocking thread, never on the event loop.
#[tauri::command]
pub async fn git_status(state: State<'_, AppState>) -> Result<Value, ShellError> {
    let root = required_root(&state)?;
    let status_root = root.clone();
    let status = tauri::async_runtime::spawn_blocking(move || {
        git::git_status(&status_root).map_err(|error| core_error(error, &status_root))
    })
    .await
    .map_err(|error| ShellError::new("io", format!("the status task failed: {error}")))??;
    let summary = GitStatusSummary {
        is_repo: true,
        branch: status.branch.clone(),
        files: status
            .entries
            .iter()
            .map(|entry: &GitStatusEntry| GitStatusEntryDto {
                status: entry.code.clone(),
                path: entry.path.clone(),
            })
            .collect(),
    };
    serde_json::to_value(summary).map_err(|error| {
        ShellError::new("io", format!("the status could not be rendered: {error}"))
    })
}

/// req-0001 · RF-008 · RN-019 · CA-008 — Commits the pending changes off the
/// interface thread, with the structured failure of the git bridge.
#[tauri::command]
pub async fn git_commit(message: String, state: State<'_, AppState>) -> Result<Value, ShellError> {
    let root = required_root(&state)?;
    let commit_root = root.clone();
    tauri::async_runtime::spawn_blocking(move || {
        git::git_commit(&commit_root, &message).map_err(|error| core_error(error, &commit_root))
    })
    .await
    .map_err(|error| ShellError::new("io", format!("the commit task failed: {error}")))??;
    serde_json::to_value(GitCommandOutput {
        ok: true,
        stdout: "commit-created".to_owned(),
        stderr: String::new(),
    })
    .map_err(|error| ShellError::new("io", format!("the output could not be rendered: {error}")))
}

/// req-0001 · RF-008 · RN-019 · CA-008 — Pulls the active branch off the
/// interface thread, with the structured failure of the git bridge.
#[tauri::command]
pub async fn git_pull(
    remote: Option<String>,
    branch: Option<String>,
    state: State<'_, AppState>,
) -> Result<Value, ShellError> {
    let root = required_root(&state)?;
    let pull_root = root.clone();
    tauri::async_runtime::spawn_blocking(move || {
        git::git_pull(&pull_root, remote.as_deref(), branch.as_deref())
            .map_err(|error| core_error(error, &pull_root))
    })
    .await
    .map_err(|error| ShellError::new("io", format!("the pull task failed: {error}")))??;
    serde_json::to_value(GitCommandOutput {
        ok: true,
        stdout: "pull-complete".to_owned(),
        stderr: String::new(),
    })
    .map_err(|error| ShellError::new("io", format!("the output could not be rendered: {error}")))
}

/// req-0001 · RF-008 · RN-019 · CA-008 — Pushes the active branch off the
/// interface thread; `--set-upstream` is passed as a separate argv value.
#[tauri::command]
pub async fn git_push(
    remote: Option<String>,
    branch: Option<String>,
    set_upstream: bool,
    state: State<'_, AppState>,
) -> Result<Value, ShellError> {
    let root = required_root(&state)?;
    let push_root = root.clone();
    let stdout = tauri::async_runtime::spawn_blocking(move || -> Result<String, ShellError> {
        if set_upstream {
            git::ensure_git_repo(&push_root).map_err(|error| core_error(error, &push_root))?;
            let mut args = vec!["push", "--set-upstream"];
            if let Some(remote) = remote
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                args.push("--");
                args.push(remote);
                if let Some(branch) = branch
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                {
                    args.push(branch);
                }
            }
            let output =
                git::run_git(&push_root, &args).map_err(|error| core_error(error, &push_root))?;
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            git::git_push(&push_root, remote.as_deref(), branch.as_deref())
                .map_err(|error| core_error(error, &push_root))?;
            Ok("push-complete".to_owned())
        }
    })
    .await
    .map_err(|error| ShellError::new("io", format!("the push task failed: {error}")))??;
    serde_json::to_value(GitCommandOutput {
        ok: true,
        stdout,
        stderr: String::new(),
    })
    .map_err(|error| ShellError::new("io", format!("the output could not be rendered: {error}")))
}

/// req-0001 · RF-009 · RN-022 — Returns the appearance selected by the user.
#[tauri::command]
pub async fn get_theme(state: State<'_, AppState>) -> Result<Theme, ShellError> {
    Ok(state.theme().into())
}

/// req-0001 · RF-009 · RN-022 — Stores the appearance selected by the user.
#[tauri::command]
pub async fn set_theme(theme: Theme, state: State<'_, AppState>) -> Result<(), ShellError> {
    state.set_theme(theme.into());
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    struct TestRoot(PathBuf);

    impl TestRoot {
        fn new() -> Self {
            static SEQUENCE: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "rest-debug-shell-delete-{}-{}",
                std::process::id(),
                SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("the test root is created");
            Self(path)
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn rf_001_a_core_payload_keeps_its_kind_and_relativises_its_path() {
        let root = Path::new("/home/user/ApiClientData");
        let payload = ErrorPayload {
            kind: rest_debug_core::error::ErrorCode::InvalidTargetPath,
            message: "unsafe path".to_owned(),
            path: Some("/home/user/ApiClientData/workspaces/bad.toml".to_owned()),
            detail: None,
        };

        let error = from_payload(payload, root);

        assert_eq!(error.kind, "invalid_target_path");
        assert_eq!(error.path.as_deref(), Some("workspaces/bad.toml"));
    }

    #[test]
    fn rn_022_the_theme_conversion_round_trips() {
        for theme in [Theme::Light, Theme::Dark, Theme::System] {
            assert_eq!(Theme::from(CoreTheme::from(theme)), theme);
        }
    }

    #[test]
    fn rf_001_an_external_path_is_reduced_to_its_file_name() {
        assert_eq!(
            relative_path(Some("/etc/passwd".to_owned()), Path::new("/home/user/data")),
            Some("passwd".to_owned())
        );
    }

    #[test]
    fn rf_003_rf_004_rn_009_ca_003_unsafe_stems_are_refused_before_a_delete() {
        let root = TestRoot::new();
        let collections = root.0.join("collections");
        fs::create_dir_all(&collections).expect("the collections folder is created");
        let kept = collections.join("escape.toml");
        fs::write(&kept, "id = \"kept\"\n").expect("the sentinel is written");

        for stem in ["../escape", "/etc/passwd", "a/b", "a\\b", "", "..", "."] {
            let error = safe_delete_target(&root.0, "collections", stem)
                .expect_err("{stem} must be refused before any removal");
            assert_eq!(error.kind, "invalid_target_path", "stem: {stem}");
            assert!(kept.exists(), "no file may be removed for {stem}");
        }
    }

    #[test]
    fn rf_003_rf_004_rn_009_ca_003_a_valid_stem_resolves_only_inside_its_subdir() {
        let root = TestRoot::new();
        for subdir in ["collections", "environments"] {
            fs::create_dir_all(root.0.join(subdir)).expect("the subfolder is created");
        }
        let collection = root.0.join("collections").join("orders.toml");
        let environment = root.0.join("environments").join("dev.toml");
        fs::write(&collection, "id = \"orders\"\n").expect("the collection is written");
        fs::write(&environment, "id = \"env_dev\"\n").expect("the environment is written");
        let canonical_root = fs::canonicalize(&root.0).expect("the root is canonicalised");

        assert_eq!(
            safe_delete_target(&root.0, "collections", "orders").expect("the target is safe"),
            canonical_root.join("collections").join("orders.toml")
        );
        assert_eq!(
            safe_delete_target(&root.0, "environments", "dev").expect("the target is safe"),
            canonical_root.join("environments").join("dev.toml")
        );

        fs::remove_file(
            safe_delete_target(&root.0, "collections", "orders").expect("the target is safe"),
        )
        .expect("the collection is removed");
        assert!(!collection.exists());
        assert!(environment.exists());
    }

    #[cfg(unix)]
    #[test]
    fn rn_009_ca_003_a_symlinked_subfolder_is_refused() {
        use std::os::unix::fs::symlink;

        let root = TestRoot::new();
        let outside = TestRoot::new();
        symlink(&outside.0, root.0.join("environments")).expect("the link is created");

        let error = safe_delete_target(&root.0, "environments", "keep")
            .expect_err("a symlinked subfolder must be refused");
        assert_eq!(error.kind, "invalid_target_path");
    }
}
