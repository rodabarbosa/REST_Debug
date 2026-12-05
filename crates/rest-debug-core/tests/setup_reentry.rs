//! req-0002 · RF-010 · RF-022 · RN-023 · CA-029 — Setup re-entry through the
//! public API of `rest_debug_core::wizard`.
//!
//! CA-029 observes the two guarantees of a repeated setup: the current binding
//! is returned unchanged (no second workspace, no second repository, no extra
//! file) and an interrupted first run leaves nothing behind, so a later run can
//! resume from a clean state. Every snapshot compares real bytes, not just
//! existence, and includes dotfiles such as `.gitignore` and `.git/*`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rest_debug_core::error::WizardError;
use rest_debug_core::wizard::{commit_wizard, GitWizardMode, WizardState};
use rest_debug_core::workspace::EndpointDraft;

static ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// req-0002 · CA-029 — A private data root, unique per process and test,
/// removed on drop so a case never inherits another case's files.
struct DataRoot {
    path: PathBuf,
}

impl DataRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "rest-debug-reentry-{}-{}",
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

/// req-0002 · CA-029 — Every file below `directory` with its exact bytes.
/// `read_dir` includes dotfiles, so `.gitignore` and `.git/*` are observed too.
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

/// req-0002 · CA-029 — A complete committed first run: one endpoint, one named
/// workspace and no git mode.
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

/// req-0002 · RF-022 · RN-023 · CA-029 — Re-opening setup over an existing
/// `config.toml` returns the stored binding, not the freshly typed one, and
/// leaves the whole tree byte-identical: no duplicate workspace and no extra
/// file.
#[test]
fn ca_029_reentry_loads_the_current_binding_without_a_second_workspace_or_file() {
    let root = DataRoot::new();
    let state = state_for(&root.path);
    let first = commit_wizard(&state).expect("the first run commits");
    assert_eq!(first.workspaces.len(), 1);
    let before = files_under(&root.path);

    // A different name and endpoint must be ignored on re-entry: the stored
    // binding is authoritative, so nothing is added or rewritten.
    let changed = WizardState {
        workspace_name: "A Second Workspace".to_owned(),
        endpoints: vec![EndpointDraft {
            label: "Other".to_owned(),
            base_url: "https://other.example.test".to_owned(),
        }],
        ..state_for(&root.path)
    };
    let second = commit_wizard(&changed).expect("the re-entry commits");

    assert_eq!(second, first, "re-entry returns the stored configuration");
    assert_eq!(second.workspaces.len(), 1, "no second workspace is created");
    assert_eq!(second.workspaces[0].name, "Main Workspace");
    assert_eq!(files_under(&root.path), before, "re-entry changed a byte");
    assert!(root.join("config.toml").exists());
    assert_no_temporary_files(&root);
}

/// req-0002 · RF-022 · RN-023 · CA-029 — When the first run created a
/// repository, re-entry (and a cancel, which performs no commit at all) leaves
/// the repository and the workspace document byte-identical before and after.
#[test]
fn ca_029_reentry_of_a_git_backed_setup_leaves_the_repository_byte_identical() {
    let root = DataRoot::new();
    let state = WizardState {
        git_mode: GitWizardMode::InitNewRepo,
        git_branch: "main".to_owned(),
        ..state_for(&root.path)
    };
    commit_wizard(&state).expect("the git-backed first run commits");

    assert!(root.join(".git").exists(), "the new repository exists");
    let before = files_under(&root.path);
    let workspace_file = before
        .iter()
        .find(|(path, _)| path.ends_with("workspace.toml"))
        .map(|(path, _)| path.clone())
        .expect("the workspace document exists");

    // Re-entry with a different git mode must not reinitialise or duplicate
    // the repository: the existing `config.toml` short-circuits every write.
    let changed = WizardState {
        git_mode: GitWizardMode::Skip,
        workspace_name: "Another Workspace".to_owned(),
        ..state_for(&root.path)
    };
    commit_wizard(&changed).expect("the re-entry commits");

    assert_eq!(
        files_under(&root.path),
        before,
        "the repository bytes changed"
    );
    assert_eq!(
        fs::read(&workspace_file).expect("the workspace document is readable"),
        before
            .iter()
            .find(|(path, _)| path == &workspace_file)
            .map(|(_, bytes)| bytes.clone())
            .expect("the snapshot holds the workspace document")
    );
    assert_no_temporary_files(&root);
}

/// req-0002 · RF-010 · CA-029 — An interrupted first run writes nothing, so a
/// later run resumes cleanly and produces the documented tree exactly once.
#[test]
fn ca_029_an_incomplete_first_run_is_resumable() {
    let root = DataRoot::new();
    let missing = root.join("not-created-yet");
    let refused = WizardState {
        root_dir: missing.to_string_lossy().into_owned(),
        create_dir_if_missing: false,
        ..state_for(&root.path)
    };

    assert!(matches!(
        commit_wizard(&refused),
        Err(WizardError::RootDirMissing { .. })
    ));
    assert!(!missing.exists(), "the refused run created no folder");
    assert!(
        files_under(&root.path).is_empty(),
        "the refused run wrote nothing"
    );

    // The second attempt is allowed to create the folder and succeeds without
    // inheriting any partial state from the refused run.
    let resumed = WizardState {
        root_dir: missing.to_string_lossy().into_owned(),
        create_dir_if_missing: true,
        ..state_for(&root.path)
    };
    let config = commit_wizard(&resumed).expect("the resumed run commits");

    assert!(missing.join("config.toml").exists());
    assert_eq!(config.workspaces.len(), 1);
    assert!(!root.join("not-created-yet/.git").exists());
    assert_no_temporary_files(&root);
}
