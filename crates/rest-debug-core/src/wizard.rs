//! req-0001 · RF-001 · RN-001 · RN-002 · RN-003 · RN-004 · RN-020 · CA-001 ·
//! CA-010 — First-run wizard slice.
//! req-0002 · RF-010 · RF-011 · RF-022 · RN-023 · RN-027 · CA-015 · CA-017 ·
//! CA-029 — Setup re-entry and credential-safe git remotes.
//!
//! `validate` is pure: every bad input is refused before anything is written.
//! `commit_wizard` creates the data root only when allowed, writes the config,
//! one workspace document, its initial environment and a `.gitignore` that
//! keeps machine-local overrides out of a shared repository. A second run with
//! an existing `config.toml` returns it unchanged: no extra file, no duplicate
//! workspace. Git is invoked as an argv vector, never through a shell.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::config::{self, AppConfig, AppSettings, Theme, DEFAULT_REQUEST_TIMEOUT_SECS};
pub use crate::error::WizardError;
use crate::error::WorkspaceAddError;
use crate::storage::write_atomic_file;
use crate::workspace::{self, EndpointDraft, GitConfig, NewWorkspaceInput};

/// req-0001 · RN-001 — The five steps of the first-run form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WizardStep {
    /// Choose the data folder.
    StorageDirectory,
    /// Decide whether git is used.
    GitSetup,
    /// Register base addresses.
    Endpoints,
    /// Name the first workspace.
    WorkspaceDetails,
    /// Confirm before writing.
    ReviewAndCreate,
}

impl WizardStep {
    /// req-0001 · RN-001 — Advances to the next step, saturating at review.
    pub fn next(self) -> Self {
        match self {
            Self::StorageDirectory => Self::GitSetup,
            Self::GitSetup => Self::Endpoints,
            Self::Endpoints => Self::WorkspaceDetails,
            Self::WorkspaceDetails | Self::ReviewAndCreate => Self::ReviewAndCreate,
        }
    }

    /// req-0001 · RN-001 — Returns to the previous step, saturating at start.
    pub fn prev(self) -> Self {
        match self {
            Self::StorageDirectory | Self::GitSetup => Self::StorageDirectory,
            Self::Endpoints => Self::GitSetup,
            Self::WorkspaceDetails => Self::Endpoints,
            Self::ReviewAndCreate => Self::WorkspaceDetails,
        }
    }
}

/// req-0001 · RN-003 — What the wizard does about version control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GitWizardMode {
    /// Do not touch git at all.
    #[serde(rename = "skip")]
    #[default]
    Skip,
    /// Reuse the repository already present in the data folder.
    #[serde(rename = "use_existing")]
    UseExistingRepo,
    /// Initialise a repository in the data folder.
    #[serde(rename = "init_new")]
    InitNewRepo,
}

/// req-0001 · RF-001 · RN-001 · RN-004 — All values entered in the wizard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WizardState {
    /// Current step of the form.
    pub step: WizardStep,
    /// Chosen data folder, as typed by the user.
    pub root_dir: String,
    /// Whether an absent folder may be created.
    pub create_dir_if_missing: bool,
    /// Version-control mode.
    pub git_mode: GitWizardMode,
    /// Name of the git remote.
    pub git_remote_name: String,
    /// Address of the git remote.
    pub git_remote_url: String,
    /// Initial branch of a new repository.
    pub git_branch: String,
    /// Endpoints already committed to the form.
    pub endpoints: Vec<EndpointDraft>,
    /// Address being typed in the endpoint form.
    pub draft_endpoint_label: String,
    /// Label being typed in the endpoint form.
    pub draft_endpoint_url: String,
    /// Display name of the first workspace.
    pub workspace_name: String,
    /// Description of the first workspace.
    pub workspace_description: String,
    /// Display name of the initial environment.
    pub initial_env_name: String,
    /// Name of the base-URL variable.
    pub initial_base_url_var: String,
}

impl Default for WizardState {
    fn default() -> Self {
        Self {
            step: WizardStep::StorageDirectory,
            root_dir: String::new(),
            create_dir_if_missing: true,
            git_mode: GitWizardMode::Skip,
            git_remote_name: "origin".to_owned(),
            git_remote_url: String::new(),
            git_branch: "main".to_owned(),
            endpoints: Vec::new(),
            draft_endpoint_label: String::new(),
            draft_endpoint_url: String::new(),
            workspace_name: "Default Workspace".to_owned(),
            workspace_description: String::new(),
            initial_env_name: "Dev".to_owned(),
            initial_base_url_var: "BASE_URL".to_owned(),
        }
    }
}

impl WizardState {
    /// req-0001 · RN-004 — Commits the endpoint draft after validating its
    /// address. Invalid drafts leave the form untouched.
    pub fn add_draft_endpoint(&mut self) -> Result<(), WizardError> {
        let url = self.draft_endpoint_url.trim().to_owned();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(WizardError::InvalidEndpointUrl {
                url: self.draft_endpoint_url.clone(),
            });
        }
        let label = {
            let value = self.draft_endpoint_label.trim();
            if value.is_empty() {
                format!("Endpoint {}", self.endpoints.len() + 1)
            } else {
                value.to_owned()
            }
        };
        self.endpoints.push(EndpointDraft {
            label,
            base_url: url,
        });
        self.draft_endpoint_label.clear();
        self.draft_endpoint_url.clear();
        Ok(())
    }

    /// req-0001 · RN-002 · RN-004 · CA-010 · req-0002 · RF-022 · RN-027 ·
    /// CA-017 — Refuses invalid input, including remotes with embedded
    /// credentials, without touching the filesystem. Returns the root on success.
    pub fn validate(&self) -> Result<PathBuf, WizardError> {
        let typed_root = self.root_dir.trim();
        if typed_root.is_empty() {
            return Err(WizardError::EmptyRootDir);
        }
        let root = PathBuf::from(typed_root);
        if root.exists() {
            if !root.is_dir() {
                return Err(WizardError::NotADirectory {
                    path: typed_root.to_owned(),
                });
            }
        } else if !self.create_dir_if_missing {
            return Err(WizardError::RootDirMissing {
                path: typed_root.to_owned(),
            });
        }

        if self.workspace_name.trim().is_empty() {
            return Err(WizardError::EmptyWorkspaceName);
        }
        for endpoint in &self.endpoints {
            let url = endpoint.base_url.trim();
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return Err(WizardError::InvalidEndpointUrl {
                    url: endpoint.base_url.clone(),
                });
            }
        }
        if self.git_mode != GitWizardMode::Skip {
            let remote = self.git_remote_url.trim();
            if !remote.is_empty()
                && (has_embedded_credentials(remote) || !is_valid_git_remote(remote))
            {
                return Err(WizardError::InvalidGitRemote {
                    remote: remote.to_owned(),
                });
            }
        }
        Ok(root)
    }
}

/// req-0002 · RF-022 · RN-027 · CA-017 — Accepts HTTP(S), SSH scheme and
/// SCP-style remotes (`user@host:path`). Anything else is refused before use.
fn is_valid_git_remote(remote: &str) -> bool {
    if remote.starts_with("http://")
        || remote.starts_with("https://")
        || remote.starts_with("ssh://")
    {
        return true;
    }
    is_scp_style_remote(remote)
}

/// req-0002 · RF-022 · RN-027 · CA-017 — Accepts SCP-style remotes in the
/// form `user@host:path` (no URL scheme). The colon must separate host and
/// path after `@`, which distinguishes SCP syntax from local paths.
fn is_scp_style_remote(remote: &str) -> bool {
    if remote.is_empty() || remote.contains("://") || remote.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((user, host_path)) = remote.split_once('@') else {
        return false;
    };
    if user.is_empty() || user.contains('/') || user.contains(':') {
        // A ':' in the user part indicates password/token, not a valid SCP identity.
        return false;
    }
    let Some((host, path)) = host_path.split_once(':') else {
        return false;
    };
    !host.is_empty() && !host.contains('/') && !path.is_empty()
}

/// req-0002 · RF-022 · RN-027 · CA-017 — Returns true only when a remote
/// carries an embedded password/token. Identity-only SSH userinfo (`user@`)
/// is allowed for `ssh://` and SCP-style remotes; any userinfo in HTTP(S)
/// remotes is refused.
pub(crate) fn has_embedded_credentials(remote: &str) -> bool {
    if let Some(rest) = remote
        .strip_prefix("https://")
        .or_else(|| remote.strip_prefix("http://"))
    {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
        // Any userinfo in an HTTP(S) remote is a credential-leak risk.
        return authority.contains('@');
    }

    if let Some(rest) = remote.strip_prefix("ssh://") {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
        return authority
            .rsplit_once('@')
            .is_some_and(|(userinfo, _)| userinfo.contains(':'));
    }

    // SCP-style: `user@host:path` (no scheme). Reject only password/token.
    if remote.contains("://") || remote.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((userinfo, _host_path)) = remote.rsplit_once('@') else {
        return false;
    };
    userinfo.contains(':')
}

/// req-0001 · RN-003 — Builds the version-control configuration. The git
/// binary is only invoked by `commit_wizard`, never here.
pub fn configure_git(root_dir: &Path, state: &WizardState) -> Result<GitConfig, WizardError> {
    if !root_dir.is_dir() {
        return Err(WizardError::RootDirMissing {
            path: root_dir.to_string_lossy().into_owned(),
        });
    }
    let enabled = state.git_mode != GitWizardMode::Skip;
    let mut config = GitConfig {
        enabled,
        auto_init: state.git_mode == GitWizardMode::InitNewRepo,
        remote_name: None,
        remote_url: None,
        branch: {
            let branch = state.git_branch.trim();
            if branch.is_empty() {
                None
            } else {
                Some(branch.to_owned())
            }
        },
    };
    if !enabled {
        return Ok(config);
    }
    let remote = state.git_remote_url.trim();
    if remote.is_empty() {
        return Ok(config);
    }
    if has_embedded_credentials(remote) || !is_valid_git_remote(remote) {
        // req-0002 · RF-022 · RN-027 · CA-017 — Defense in depth: redact
        // `remote` from the Displayed message.
        return Err(WizardError::InvalidGitRemote {
            remote: String::new(),
        });
    }
    let name = state.git_remote_name.trim();
    config.remote_name = Some(if name.is_empty() {
        "origin".to_owned()
    } else {
        name.to_owned()
    });
    config.remote_url = Some(remote.to_owned());
    Ok(config)
}

/// req-0001 · RN-020 · RSK-01 — Creates the ignore file once. Local overrides
/// never reach a shared repository, and an existing file is never replaced.
fn write_ignore_file(root_dir: &Path) -> Result<(), WizardError> {
    let path = root_dir.join(".gitignore");
    if path.exists() {
        return Ok(());
    }
    write_atomic_file(&path, "*.local.toml\n.env.local\n").map_err(map_save_error)
}

/// req-0001 · RN-003 — Runs git with an argv vector, a `--` separator and
/// hooks disabled. No shell is involved and no command string is interpreted.
fn run_git(root_dir: &Path, arguments: &[&str]) -> Result<(), WizardError> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(root_dir)
        .output()
        .map_err(WizardError::Io)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(WizardError::GitCommand {
            command: format!("git {}", arguments.join(" ")),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

fn map_save_error(error: crate::error::SaveDocError) -> WizardError {
    match error {
        crate::error::SaveDocError::Io(source) => WizardError::Io(source),
        crate::error::SaveDocError::SerializeToml(source) => WizardError::SerializeToml(source),
        crate::error::SaveDocError::InvalidTargetPath { path } => {
            WizardError::Io(io::Error::new(io::ErrorKind::InvalidInput, path))
        }
    }
}

fn map_add_error(error: WorkspaceAddError) -> WizardError {
    match error {
        WorkspaceAddError::InvalidEndpointUrl { url } => WizardError::InvalidEndpointUrl { url },
        // req-0002 · RF-022 · RN-027 · CA-017 — Never fall through to the
        // Debug formatting of the inner error, which would leak credentials.
        WorkspaceAddError::InvalidGitRemoteCredentials { .. } => WizardError::InvalidGitRemote {
            remote: String::new(),
        },
        WorkspaceAddError::Io(source) => WizardError::Io(source),
        WorkspaceAddError::SerializeToml(source) => WizardError::SerializeToml(source),
        WorkspaceAddError::DeserializeToml(source) => {
            WizardError::Io(io::Error::new(io::ErrorKind::InvalidData, source))
        }
        other => WizardError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{other:?}"),
        )),
    }
}

/// req-0001 · RF-001 · RN-001 · RN-003 · RN-020 · CA-001 — Creates the first
/// configuration, workspace and environment. Re-running with an existing
/// `config.toml` writes nothing and returns the stored configuration.
pub fn commit_wizard(state: &WizardState) -> Result<AppConfig, WizardError> {
    let root = state.validate()?;

    if config::config_file_path(&root).exists() {
        return config::load_app_config(&root).map_err(map_add_error);
    }

    fs::create_dir_all(&root)?;
    let git_config = configure_git(&root, state)?;
    write_ignore_file(&root)?;

    let empty = AppConfig {
        schema_version: crate::SCHEMA_VERSION,
        app: AppSettings {
            active_workspace_id: None,
            theme: Theme::Dark,
            request_timeout_secs: DEFAULT_REQUEST_TIMEOUT_SECS,
            mask_secrets_in_debug: true,
        },
        workspaces: Vec::new(),
    };
    config::save_app_config(&root, &empty).map_err(map_add_error)?;

    let input = NewWorkspaceInput {
        git_config: git_config.clone(),
        ..NewWorkspaceInput::from_wizard(state)
    };
    let (app_config, _) =
        workspace::add_workspace_to_config(&root, input).map_err(map_add_error)?;

    if state.git_mode == GitWizardMode::InitNewRepo && !root.join(".git").exists() {
        let branch = git_config
            .branch
            .clone()
            .unwrap_or_else(|| "main".to_owned());
        run_git(
            &root,
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "init",
                "-b",
                &branch,
                "--",
            ],
        )?;
    }
    if state.git_mode == GitWizardMode::UseExistingRepo
        && root.join(".git").exists()
        && git_config.remote_url.is_some()
    {
        let name = git_config.remote_name.as_deref().unwrap_or("origin");
        let url = git_config.remote_url.as_deref().unwrap_or_default();
        run_git(
            &root,
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "remote",
                "add",
                "--",
                name,
                url,
            ],
        )?;
    }

    Ok(app_config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_support::TempDir;

    fn state_for(root: &Path) -> WizardState {
        WizardState {
            root_dir: root.to_string_lossy().into_owned(),
            endpoints: vec![EndpointDraft {
                label: "Local".to_owned(),
                base_url: "http://localhost:8080".to_owned(),
            }],
            workspace_name: "Main Workspace".to_owned(),
            ..WizardState::default()
        }
    }

    fn files_under(directory: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut files = Vec::new();
        for entry in fs::read_dir(directory).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(files_under(&path));
            } else {
                files.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
        files.sort();
        files
    }

    fn assert_nothing_written(directory: &TempDir) {
        assert!(files_under(&directory.path).is_empty());
    }

    #[test]
    fn rn_002_ca_010_an_empty_root_is_refused_without_a_write() {
        let directory = TempDir::new();
        let state = WizardState {
            root_dir: "   ".to_owned(),
            ..state_for(&directory.path)
        };
        assert!(matches!(
            commit_wizard(&state),
            Err(WizardError::EmptyRootDir)
        ));
        assert_nothing_written(&directory);
    }

    #[test]
    fn rn_002_ca_010_a_file_cannot_be_the_data_root() {
        let directory = TempDir::new();
        let file = directory.join("not-a-folder");
        fs::write(&file, "leave me alone").unwrap();
        let state = state_for(&file);
        assert!(matches!(
            commit_wizard(&state),
            Err(WizardError::NotADirectory { .. })
        ));
        assert_eq!(fs::read(&file).unwrap(), b"leave me alone");
        assert_eq!(files_under(&directory.path).len(), 1);
    }

    #[test]
    fn rn_002_ca_010_a_missing_folder_is_refused_when_creation_is_disallowed() {
        let directory = TempDir::new();
        let missing = directory.join("missing");
        let state = WizardState {
            root_dir: missing.to_string_lossy().into_owned(),
            create_dir_if_missing: false,
            ..state_for(&directory.path)
        };
        assert!(matches!(
            commit_wizard(&state),
            Err(WizardError::RootDirMissing { .. })
        ));
        assert!(!missing.exists());
        assert_nothing_written(&directory);
    }

    #[test]
    fn rn_002_ca_010_an_empty_workspace_name_is_refused_without_a_write() {
        let directory = TempDir::new();
        let state = WizardState {
            workspace_name: String::new(),
            ..state_for(&directory.path)
        };
        assert!(matches!(
            commit_wizard(&state),
            Err(WizardError::EmptyWorkspaceName)
        ));
        assert_nothing_written(&directory);
    }

    #[test]
    fn rn_004_ca_010_a_bad_address_is_refused_without_a_write() {
        let directory = TempDir::new();
        let state = WizardState {
            endpoints: vec![EndpointDraft {
                label: "Local".to_owned(),
                base_url: "localhost:8080".to_owned(),
            }],
            ..state_for(&directory.path)
        };
        assert!(matches!(
            commit_wizard(&state),
            Err(WizardError::InvalidEndpointUrl { .. })
        ));
        assert_nothing_written(&directory);
    }

    #[test]
    fn rn_004_http_and_https_addresses_are_accepted() {
        let directory = TempDir::new();
        for url in ["http://localhost:8080", "https://api.example.test"] {
            let state = WizardState {
                endpoints: vec![EndpointDraft {
                    label: "Local".to_owned(),
                    base_url: url.to_owned(),
                }],
                ..state_for(&directory.path)
            };
            assert!(state.validate().is_ok(), "{url} must be accepted");
        }
    }

    #[test]
    fn ca_001_the_first_run_creates_the_documented_files() {
        let directory = TempDir::new();
        let state = state_for(&directory.path);

        let config = commit_wizard(&state).expect("the wizard commits");

        let root = &directory.path;
        let workspace = root.join("workspaces/main-workspace");
        assert!(root.join("config.toml").exists());
        assert!(workspace.join("workspace.toml").exists());
        assert!(workspace.join("environments/dev.toml").exists());
        assert_eq!(
            fs::read_to_string(root.join(".gitignore")).unwrap(),
            "*.local.toml\n.env.local\n"
        );
        assert_eq!(config.workspaces.len(), 1);
        assert_eq!(config.workspaces[0].path, "workspaces/main-workspace");
        assert_eq!(
            config.app.active_workspace_id.as_deref(),
            Some(config.workspaces[0].id.as_str())
        );
        assert!(!root.join(".git").exists());
    }

    #[test]
    fn rn_001_ca_001_a_second_run_adds_no_file_and_no_workspace() {
        let directory = TempDir::new();
        let state = state_for(&directory.path);
        let first = commit_wizard(&state).expect("the first run commits");
        let before = files_under(&directory.path);

        let second = commit_wizard(&state).expect("the second run commits");
        let after = files_under(&directory.path);

        assert_eq!(before, after);
        assert_eq!(first, second);
        assert_eq!(second.workspaces.len(), 1);
    }

    #[test]
    fn rn_001_ca_001_an_absent_data_root_is_created_when_allowed() {
        let directory = TempDir::new();
        let missing = directory.join("created/on/commit");
        let state = WizardState {
            root_dir: missing.to_string_lossy().into_owned(),
            create_dir_if_missing: true,
            ..state_for(&missing)
        };

        commit_wizard(&state).expect("the data root is created");
        assert!(missing.join("config.toml").exists());
        assert!(missing
            .join("workspaces/main-workspace/workspace.toml")
            .exists());
    }

    #[test]
    fn rn_003_skipping_git_creates_no_repository() {
        let directory = TempDir::new();
        let state = WizardState {
            git_mode: GitWizardMode::Skip,
            git_remote_url: "https://example.test/repo.git".to_owned(),
            ..state_for(&directory.path)
        };
        assert!(state.validate().is_ok());
        commit_wizard(&state).expect("the wizard commits without git");
        assert!(!directory.join(".git").exists());
    }

    #[test]
    fn rn_003_a_bad_git_remote_is_refused_before_any_write() {
        let directory = TempDir::new();
        let state = WizardState {
            git_mode: GitWizardMode::UseExistingRepo,
            git_remote_url: "not-a-remote".to_owned(),
            ..state_for(&directory.path)
        };
        assert!(matches!(
            commit_wizard(&state),
            Err(WizardError::InvalidGitRemote { .. })
        ));
        assert_nothing_written(&directory);
    }

    #[test]
    fn rn_003_an_existing_repository_is_reused_without_reinitialising() {
        let directory = TempDir::new();
        fs::create_dir_all(directory.join(".git")).unwrap();
        let state = WizardState {
            git_mode: GitWizardMode::UseExistingRepo,
            ..state_for(&directory.path)
        };

        let config = commit_wizard(&state).expect("the wizard commits");
        let loaded = config::load_app_config(&directory.path).unwrap();
        let workspace =
            workspace::load_workspace_by_id(&directory.path, &loaded, &config.workspaces[0].id)
                .expect("the workspace is loaded");
        assert!(workspace.doc.git.enabled);
        assert!(!workspace.doc.git.auto_init);
        assert!(directory.join(".git").is_dir());
    }

    #[test]
    fn rn_001_wizard_steps_advance_and_return_without_wrapping() {
        assert_eq!(WizardStep::StorageDirectory.next(), WizardStep::GitSetup);
        assert_eq!(
            WizardStep::ReviewAndCreate.next(),
            WizardStep::ReviewAndCreate
        );
        assert_eq!(WizardStep::GitSetup.prev(), WizardStep::StorageDirectory);
        assert_eq!(
            WizardStep::ReviewAndCreate.prev(),
            WizardStep::WorkspaceDetails
        );
    }

    #[test]
    fn rn_004_draft_endpoints_are_validated_before_being_added() {
        let directory = TempDir::new();
        let mut state = state_for(&directory.path);
        state.draft_endpoint_url = "ftp://example.test".to_owned();
        assert!(state.add_draft_endpoint().is_err());
        assert_eq!(state.endpoints.len(), 1);

        state.draft_endpoint_label = "Second".to_owned();
        state.draft_endpoint_url = "https://example.test".to_owned();
        state.add_draft_endpoint().expect("the endpoint is valid");
        assert_eq!(state.endpoints.len(), 2);
        assert_eq!(state.endpoints[1].label, "Second");
        assert!(state.draft_endpoint_url.is_empty());
    }

    #[test]
    fn rn_020_the_ignore_file_is_never_overwritten() {
        let directory = TempDir::new();
        fs::write(directory.join(".gitignore"), "# custom\n").unwrap();
        commit_wizard(&state_for(&directory.path)).expect("the wizard commits");
        assert_eq!(
            fs::read_to_string(directory.join(".gitignore")).unwrap(),
            "# custom\n"
        );
    }
}
