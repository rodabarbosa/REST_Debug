//! req-0002 · RF-022 · RN-027 · CA-017 — Wizard-path credential and remote
//! validation through the public API of `rest_debug_core::wizard`.
//!
//! CA-017 (T-204) requires that a remote carrying embedded credentials is
//! refused before any file is written, while credential-free SSH remotes
//! (identity-only `user@`) are accepted. This file covers the wizard path
//! (`commit_wizard` / `validate`), complementing the workspace-path coverage in
//! `workspace_session.rs`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rest_debug_core::error::WizardError;
use rest_debug_core::wizard::{commit_wizard, GitWizardMode, WizardState};
use rest_debug_core::workspace::EndpointDraft;

static ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// req-0002 · CA-017 — A private data root, unique per process and test,
/// removed on drop so a case never inherits another case's files.
struct DataRoot {
    path: PathBuf,
}

impl DataRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "rest-debug-wizard-creds-{}-{}",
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

/// req-0002 · CA-017 — Every file below `directory` with its exact bytes.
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

fn state_for(root: &Path) -> WizardState {
    WizardState {
        root_dir: root.to_string_lossy().into_owned(),
        endpoints: vec![EndpointDraft {
            label: "Local".to_owned(),
            base_url: "http://localhost:8080".to_owned(),
        }],
        workspace_name: "Main Workspace".to_owned(),
        git_mode: GitWizardMode::InitNewRepo,
        ..WizardState::default()
    }
}

fn assert_refused_without_write(root: &DataRoot, state: &WizardState) {
    let before = files_under(&root.path);
    let result = commit_wizard(state);
    assert!(
        matches!(result, Err(WizardError::InvalidGitRemote { .. })),
        "remote must be refused as InvalidGitRemote, got: {result:?}"
    );
    assert_eq!(
        files_under(&root.path),
        before,
        "a refused remote must not write any file"
    );

    // req-0002 · RN-027 · CA-017 — The Displayed message must not leak secrets.
    let err = result.unwrap_err();
    let display = format!("{err}");
    assert!(
        !display.contains("s3cret"),
        "the error Display leaked credentials: {display}"
    );
    assert!(
        !display.contains("tok_"),
        "the error Display leaked a token: {display}"
    );
}

/// req-0002 · RF-022 · RN-027 · CA-017 — HTTPS remote with embedded user:password
/// is refused by the wizard path before any write.
#[test]
fn ca_017_rn_027_wizard_rejects_https_remote_with_embedded_password() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "https://user:s3cret@example.test/repo.git".to_owned(),
        ..state_for(&root.path)
    };
    assert_refused_without_write(&root, &state);
}

/// req-0002 · RF-022 · RN-027 · CA-017 — HTTPS remote with embedded token
/// (userinfo without empty password shape) is refused before any write.
#[test]
fn ca_017_rn_027_wizard_rejects_https_remote_with_embedded_token() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "https://tok_abc123@example.test/repo.git".to_owned(),
        ..state_for(&root.path)
    };
    assert_refused_without_write(&root, &state);
}

/// req-0002 · RF-022 · RN-027 · CA-017 — SSH URL with embedded password is
/// refused before any write (user:secret@ is a credential, not identity).
#[test]
fn ca_017_rn_027_wizard_rejects_ssh_remote_with_embedded_password() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "ssh://user:s3cret@example.test/repo.git".to_owned(),
        ..state_for(&root.path)
    };
    assert_refused_without_write(&root, &state);
}

/// req-0002 · RF-022 · RN-027 · CA-017 — SCP-style remote with password/token
/// in the userinfo is refused before any write.
#[test]
fn ca_017_rn_027_wizard_rejects_scp_remote_with_embedded_password() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "user:s3cret@example.test:org/repo.git".to_owned(),
        ..state_for(&root.path)
    };
    assert_refused_without_write(&root, &state);
}

/// req-0002 · RF-022 · RN-027 · CA-017 (T-204) — A credential-free SCP-style
/// SSH remote is accepted as a valid remote format by wizard validation.
#[test]
fn ca_017_t204_wizard_accepts_credential_free_scp_ssh_remote() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "git@github.com:org/repo.git".to_owned(),
        git_mode: GitWizardMode::Skip, // skip git ops; we only validate the remote format
        ..state_for(&root.path)
    };
    // validate() is the pure check; commit_wizard would also try git ops in non-skip modes.
    assert!(
        state.validate().is_ok(),
        "credential-free SCP remote must be accepted by validation: {:?}",
        state.validate().err()
    );
    // Also confirm commit_wizard accepts the remote format (skip mode avoids git binary).
    let result = commit_wizard(&state);
    assert!(
        result.is_ok(),
        "wizard commit with skip mode + SCP remote must succeed: {:?}",
        result.err()
    );
}

/// req-0002 · RF-022 · RN-027 · CA-017 (T-204) — A credential-free ssh:// remote
/// with identity-only user is accepted.
#[test]
fn ca_017_t204_wizard_accepts_credential_free_ssh_scheme_remote() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "ssh://git@github.com/org/repo.git".to_owned(),
        git_mode: GitWizardMode::Skip,
        ..state_for(&root.path)
    };
    assert!(
        state.validate().is_ok(),
        "credential-free ssh:// user@ remote must be accepted: {:?}",
        state.validate().err()
    );
}

/// req-0002 · RF-022 · RN-027 · CA-017 (T-204) — A plain ssh:// remote without
/// userinfo is accepted.
#[test]
fn ca_017_t204_wizard_accepts_plain_ssh_scheme_remote() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "ssh://github.com/org/repo.git".to_owned(),
        git_mode: GitWizardMode::Skip,
        ..state_for(&root.path)
    };
    assert!(
        state.validate().is_ok(),
        "plain ssh:// remote must be accepted: {:?}",
        state.validate().err()
    );
}

/// req-0002 · RF-022 · RN-027 · CA-017 — A malformed remote (not matching any
/// allowed format) is refused by the wizard path before any write.
#[test]
fn ca_017_wizard_rejects_malformed_remote_before_write() {
    let root = DataRoot::new();
    let state = WizardState {
        git_remote_url: "not-a-remote".to_owned(),
        ..state_for(&root.path)
    };
    assert_refused_without_write(&root, &state);
}
