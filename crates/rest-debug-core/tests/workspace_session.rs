//! req-0001 · RF-002 · RN-005 · RN-006 · RN-007 · CA-002 · CA-014 —
//! Acceptance tests for the workspace session through the public API of
//! `rest_debug_core::workspace` and `rest_debug_core::config`.
//!
//! CA-002 observes a real save → load → switch → reload cycle on `config.toml`
//! and proves that adding a workspace leaves the existing one byte-identical.
//! CA-014 / RN-007 observe that switching replaces the loaded result in full:
//! a collection or environment of workspace A is never visible from B.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rest_debug_core::collection::{save_collection_doc, CollectionDoc};
use rest_debug_core::config::{self, Theme};
use rest_debug_core::environment::{save_environment_doc, EnvVariableDoc, EnvironmentDoc};
use rest_debug_core::error::WorkspaceAddError;
use rest_debug_core::storage::{collection_file_path, environment_file_path};
use rest_debug_core::workspace::{
    add_workspace_to_config, load_active_workspace, switch_workspace, EndpointDraft, GitConfig,
    NewWorkspaceInput,
};
use rest_debug_core::SCHEMA_VERSION;

static ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// req-0001 · CA-002 — A private data root, unique per process and test.
struct DataRoot {
    path: PathBuf,
}

impl DataRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "rest-debug-session-{}-{}",
            std::process::id(),
            ROOT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("the temporary data root is created");
        Self { path }
    }
}

impl Drop for DataRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// req-0001 · CA-002 — Every file below `directory` with its exact bytes.
fn files_under(directory: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(files_under(&path));
            } else {
                files.push((path.clone(), fs::read(&path).expect("the file is readable")));
            }
        }
    }
    files.sort();
    files
}

/// req-0001 · RN-005 — Input of an added workspace; the marker makes its
/// endpoint unique so the two workspaces cannot be confused.
fn workspace_input(name: &str, marker: &str) -> NewWorkspaceInput {
    NewWorkspaceInput {
        name: name.to_owned(),
        description: String::new(),
        endpoints: vec![EndpointDraft {
            label: "Local".to_owned(),
            base_url: format!("http://localhost/{marker}"),
        }],
        initial_env_name: "Dev".to_owned(),
        initial_base_url: None,
        git_config: GitConfig::default(),
        set_as_active: true,
    }
}

fn collection(id: &str) -> CollectionDoc {
    CollectionDoc {
        schema_version: SCHEMA_VERSION,
        id: id.to_owned(),
        name: id.to_owned(),
        description: String::new(),
        requests: Vec::new(),
    }
}

/// req-0001 · RN-005 · RN-006 · CA-002 — The active workspace is persisted,
/// survives a reload and can be switched back; adding a workspace leaves the
/// existing entry and folder byte-identical.
#[test]
fn ca_002_rn_005_rn_006_active_workspace_survives_save_load_switch_and_reload() {
    let root = DataRoot::new();
    let (config_a, alpha) = add_workspace_to_config(&root.path, workspace_input("Alpha", "a"))
        .expect("the first workspace is added");

    // Save → load: the stored config is the returned config, byte for byte.
    let raw_a = fs::read_to_string(root.path.join("config.toml")).expect("the config exists");
    let loaded_a = config::load_app_config(&root.path).expect("the config is loaded");
    assert_eq!(loaded_a, config_a);
    assert_eq!(
        raw_a,
        toml::to_string_pretty(&loaded_a).expect("the config is serialisable")
    );
    assert_eq!(
        loaded_a.app.active_workspace_id.as_deref(),
        Some(alpha.id.as_str())
    );
    assert_eq!(loaded_a.app.theme, Theme::Dark);

    // Adding a workspace changes the config, never Alpha's own files.
    let alpha_dir = root.path.join(&alpha.path);
    let alpha_before = files_under(&alpha_dir);
    assert!(!alpha_before.is_empty());
    let (config_b, beta) = add_workspace_to_config(&root.path, workspace_input("Beta", "b"))
        .expect("the second workspace is added");
    assert_eq!(config_b.workspaces.len(), 2);
    assert_eq!(config_b.workspaces[0], config_a.workspaces[0]);
    assert_eq!(config_b.workspaces[1], beta);
    assert_eq!(files_under(&alpha_dir), alpha_before, "Alpha bytes changed");
    assert_ne!(alpha.id, beta.id);
    assert_eq!(
        config_b.app.active_workspace_id.as_deref(),
        Some(beta.id.as_str())
    );

    // Switch → reload: the chosen workspace is the active one on disk.
    let (switched, loaded_alpha) =
        switch_workspace(&root.path, &alpha.id).expect("the first workspace is switched to");
    let reloaded = config::load_app_config(&root.path).expect("the config is reloaded");
    assert_eq!(reloaded, switched);
    assert_eq!(
        reloaded.app.active_workspace_id.as_deref(),
        Some(alpha.id.as_str())
    );
    assert_eq!(loaded_alpha.reference.id, alpha.id);
    assert_eq!(loaded_alpha.reference.path, alpha.path);
    let restored =
        load_active_workspace(&root.path, &reloaded).expect("the active workspace is restored");
    assert_eq!(restored.reference.id, alpha.id);
    assert_eq!(restored.doc.id, alpha.id);

    // Switching again persists the other workspace and replaces the result.
    let (switched_b, loaded_beta) =
        switch_workspace(&root.path, &beta.id).expect("the second workspace is switched to");
    let reloaded_b = config::load_app_config(&root.path).expect("the config is reloaded again");
    assert_eq!(reloaded_b, switched_b);
    assert_eq!(
        reloaded_b.app.active_workspace_id.as_deref(),
        Some(beta.id.as_str())
    );
    assert_eq!(loaded_beta.reference.id, beta.id);
    assert_ne!(loaded_alpha.reference.id, loaded_beta.reference.id);
}

/// req-0001 · RN-007 · CA-014 — Switching exposes only the current workspace's
/// collections and environments; a sibling document is never leaked.
#[test]
fn ca_014_rn_007_switching_never_exposes_sibling_documents() {
    let root = DataRoot::new();
    let (_, alpha) = add_workspace_to_config(&root.path, workspace_input("Alpha", "a"))
        .expect("the first workspace is added");
    let (_, beta) = add_workspace_to_config(&root.path, workspace_input("Beta", "b"))
        .expect("the second workspace is added");
    let alpha_dir = root.path.join(&alpha.path);
    let beta_dir = root.path.join(&beta.path);

    save_collection_doc(
        &collection_file_path(&alpha_dir, "alpha_only"),
        &collection("col_alpha"),
    )
    .expect("Alpha's collection is saved");
    save_collection_doc(
        &collection_file_path(&beta_dir, "beta_only"),
        &collection("col_beta"),
    )
    .expect("Beta's collection is saved");
    let mut production = EnvironmentDoc {
        id: "env_alpha_prod".to_owned(),
        name: "Production".to_owned(),
        ..EnvironmentDoc::default()
    };
    production.variables.insert(
        "TOKEN".to_owned(),
        EnvVariableDoc {
            value: "top-secret".to_owned(),
            secret: true,
        },
    );
    save_environment_doc(&environment_file_path(&alpha_dir, "prod"), &production)
        .expect("Alpha's second environment is saved");

    let (_, loaded_alpha) =
        switch_workspace(&root.path, &alpha.id).expect("the first workspace is switched to");
    assert_eq!(loaded_alpha.reference.id, alpha.id);
    assert_eq!(loaded_alpha.collections.len(), 1);
    assert!(loaded_alpha.collections.contains_key("col_alpha"));
    assert!(!loaded_alpha.collections.contains_key("col_beta"));
    assert!(loaded_alpha.environments.contains_key("dev"));
    assert!(loaded_alpha.environments.contains_key("prod"));
    assert_eq!(loaded_alpha.active_environment_slug.as_deref(), Some("dev"));
    assert_eq!(
        loaded_alpha.environments["prod"].variables["TOKEN"].value,
        "top-secret"
    );

    let (_, loaded_beta) =
        switch_workspace(&root.path, &beta.id).expect("the second workspace is switched to");
    assert_eq!(loaded_beta.reference.id, beta.id);
    assert_eq!(loaded_beta.collections.len(), 1);
    assert!(loaded_beta.collections.contains_key("col_beta"));
    assert!(!loaded_beta.collections.contains_key("col_alpha"));
    assert!(loaded_beta.environments.contains_key("dev"));
    assert!(!loaded_beta.environments.contains_key("prod"));
}

/// req-0002 · RF-022 · RN-027 · CA-017 — A git remote with embedded credentials
/// is rejected by the direct add path before any folder or config file is
/// written (the wizard path is covered separately).
#[test]
fn ca_017_rn_027_rejects_git_remote_with_embedded_credentials_before_write() {
    let root = DataRoot::new();
    let mut input = workspace_input("BadRemote", "bad");
    input.git_config.remote_url = Some("https://user:pass@example.test/repo.git".to_owned());

    let result = add_workspace_to_config(&root.path, input);
    assert!(
        matches!(
            result,
            Err(WorkspaceAddError::InvalidGitRemoteCredentials { .. })
        ),
        "the remote with embedded credentials is refused"
    );

    // req-0002 · RF-022 · RN-027 · CA-017 — The Displayed message must not
    // leak the embedded credentials or the remote host.
    let err = result.unwrap_err();
    let display = format!("{}", err);
    assert!(
        !display.contains("user:pass@"),
        "the error Display leaked credentials: {display}"
    );
    assert!(
        !display.contains("example.test"),
        "the error Display leaked the remote host: {display}"
    );

    assert!(!root.path.join("config.toml").exists());
    assert!(
        files_under(&root.path).is_empty(),
        "no workspace folder or config file was written"
    );
}
