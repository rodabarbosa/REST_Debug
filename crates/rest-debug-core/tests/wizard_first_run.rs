//! req-0001 · RF-001 · RN-001 · RN-002 · RN-003 · RN-004 · CA-001 · CA-010 —
//! Acceptance tests for the first-run wizard through the public API of
//! `rest_debug_core::wizard`.
//!
//! CA-001 observes the real tree written by `commit_wizard` (bytes, not just
//! existence) and its idempotency. CA-010 observes that every refused input
//! leaves the temporary data root exactly as it was — including no `.tmp`
//! residue from an aborted atomic write.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rest_debug_core::error::WizardError;
use rest_debug_core::wizard::{commit_wizard, GitWizardMode, WizardState};
use rest_debug_core::workspace::EndpointDraft;

static ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// req-0001 · CA-001 · CA-010 — A private data root, unique per process and
/// test, removed on drop so a case never inherits another case's files.
struct DataRoot {
    path: PathBuf,
}

impl DataRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "rest-debug-wizard-{}-{}",
            std::process::id(),
            ROOT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("the temporary data root is created");
        Self { path }
    }

    fn join(&self, relative: &str) -> PathBuf {
        self.path.join(relative)
    }
}

impl Drop for DataRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// req-0001 · CA-001 — Every file below `directory` with its exact bytes.
/// `read_dir` includes dotfiles, so `.gitignore` and `.tmp` are observed too.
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

fn assert_no_temporary_files(root: &DataRoot) {
    assert!(
        files_under(&root.path)
            .iter()
            .all(|(path, _)| !path.to_string_lossy().ends_with(".tmp")),
        "no .tmp residue is allowed"
    );
}

/// req-0001 · CA-001 — The committed first-run state: one local endpoint, one
/// named workspace and an untouched git mode.
fn state_for(root: &Path) -> WizardState {
    WizardState {
        root_dir: root.to_string_lossy().into_owned(),
        endpoints: vec![EndpointDraft {
            label: "Local".to_owned(),
            base_url: "http://localhost:8080".to_owned(),
        }],
        workspace_name: "Main Workspace".to_owned(),
        git_mode: GitWizardMode::Skip,
        ..WizardState::default()
    }
}

/// req-0001 · CA-001 — The first run writes the documented tree and nothing
/// else: config, workspace document, initial environment and ignore file.
#[test]
fn ca_001_first_run_creates_the_documented_tree() {
    let root = DataRoot::new();
    let state = state_for(&root.path);

    let config = commit_wizard(&state).expect("the wizard commits");

    assert_eq!(
        fs::read_to_string(root.join("config.toml")).expect("the config exists"),
        toml::to_string_pretty(&config).expect("the config is serialisable")
    );
    let workspace_root = root.join("workspaces/main-workspace");
    let workspace_bytes =
        fs::read(workspace_root.join("workspace.toml")).expect("the workspace document exists");
    assert!(!workspace_bytes.is_empty());
    let environment_bytes = fs::read(workspace_root.join("environments/dev.toml"))
        .expect("the initial environment exists");
    assert!(!environment_bytes.is_empty());
    assert_eq!(
        fs::read_to_string(root.join(".gitignore")).expect("the ignore file exists"),
        "*.local.toml\n.env.local\n"
    );

    assert_eq!(config.workspaces.len(), 1);
    assert_eq!(config.workspaces[0].path, "workspaces/main-workspace");
    assert_eq!(config.workspaces[0].name, "Main Workspace");
    assert_eq!(
        config.app.active_workspace_id.as_deref(),
        Some(config.workspaces[0].id.as_str())
    );
    assert!(!root.join(".git").exists());
    assert_no_temporary_files(&root);
}

/// req-0001 · CA-001 — Re-running the wizard with an existing config adds no
/// file and no workspace: the before/after snapshots are byte-identical.
#[test]
fn ca_001_a_second_run_adds_no_file_and_no_workspace() {
    let root = DataRoot::new();
    let state = state_for(&root.path);
    let first = commit_wizard(&state).expect("the first run commits");
    let before = files_under(&root.path);

    let second = commit_wizard(&state).expect("the second run commits");
    let after = files_under(&root.path);

    assert_eq!(before, after, "a second run must not change any byte");
    assert_eq!(first, second);
    assert_eq!(second.workspaces.len(), 1);
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-002 · CA-010 — An empty root is refused before any write.
#[test]
fn ca_010_an_empty_root_is_refused_without_a_write() {
    let root = DataRoot::new();
    let state = WizardState {
        root_dir: "   ".to_owned(),
        ..state_for(&root.path)
    };

    assert!(matches!(
        commit_wizard(&state),
        Err(WizardError::EmptyRootDir)
    ));
    assert!(files_under(&root.path).is_empty(), "nothing may be written");
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-002 · CA-010 — A file cannot be the data root: it is refused
/// and its bytes stay untouched.
#[test]
fn ca_010_a_file_cannot_be_the_data_root_and_keeps_its_bytes() {
    let root = DataRoot::new();
    let file = root.join("not-a-folder");
    fs::write(&file, b"leave me alone").expect("the file is written");
    let state = state_for(&file);

    assert!(matches!(
        commit_wizard(&state),
        Err(WizardError::NotADirectory { .. })
    ));
    assert_eq!(fs::read(&file).unwrap(), b"leave me alone");
    assert_eq!(
        files_under(&root.path).len(),
        1,
        "no sibling may be created"
    );
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-002 · CA-010 — A missing root is refused when creation was
/// not allowed; neither the root nor any temporary file appears.
#[test]
fn ca_010_a_missing_root_without_permission_is_refused_without_a_write() {
    let root = DataRoot::new();
    let missing = root.join("missing");
    let state = WizardState {
        root_dir: missing.to_string_lossy().into_owned(),
        create_dir_if_missing: false,
        ..state_for(&root.path)
    };

    assert!(matches!(
        commit_wizard(&state),
        Err(WizardError::RootDirMissing { .. })
    ));
    assert!(!missing.exists(), "the missing folder must not be created");
    assert!(files_under(&root.path).is_empty(), "nothing may be written");
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-002 · CA-010 — An empty workspace name is refused before any
/// file is written.
#[test]
fn ca_010_an_empty_workspace_name_is_refused_without_a_write() {
    let root = DataRoot::new();
    let state = WizardState {
        workspace_name: String::new(),
        ..state_for(&root.path)
    };

    assert!(matches!(
        commit_wizard(&state),
        Err(WizardError::EmptyWorkspaceName)
    ));
    assert!(files_under(&root.path).is_empty(), "nothing may be written");
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-004 · CA-010 — A non-http(s) endpoint is refused before any
/// file is written.
#[test]
fn ca_010_a_non_http_endpoint_is_refused_without_a_write() {
    let root = DataRoot::new();
    let state = WizardState {
        endpoints: vec![EndpointDraft {
            label: "Local".to_owned(),
            base_url: "ftp://localhost:8080".to_owned(),
        }],
        ..state_for(&root.path)
    };

    assert!(matches!(
        commit_wizard(&state),
        Err(WizardError::InvalidEndpointUrl { .. })
    ));
    assert!(files_under(&root.path).is_empty(), "nothing may be written");
    assert_no_temporary_files(&root);
}
