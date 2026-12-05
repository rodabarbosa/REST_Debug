//! req-0001 · RF-001..RF-009 — Shared error taxonomy of the core slices.
//!
//! Every slice keeps its own enumeration of failures; this module is the one
//! place where a failure becomes the tagged object of the command contract
//! (`docs/requirement/api/api-req-0001.md` §4.2): a stable `kind`, a readable
//! `message` and the optional `path` and `detail`. The enumerations live here
//! so that the taxonomy has a single definition, and every slice re-exports
//! the one it owns (`http::RunnerError`, `git::GitOpError`,
//! `wizard::WizardError`, …).

use serde::{Deserialize, Serialize};

/// Machine-readable kind of a failure, as exposed by the command contract.
///
/// The names are the `kind` values of `docs/requirement/api/api-req-0001.md`
/// §4.2 and §4.3; the interface reacts to them without parsing a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The data folder path is empty.
    EmptyRootDir,
    /// The data folder does not exist and its creation was not allowed.
    RootDirMissing,
    /// The data folder path points to a file.
    NotADirectory,
    /// The workspace name is empty.
    EmptyWorkspaceName,
    /// An endpoint is not an absolute `http`/`https` address.
    InvalidEndpointUrl,
    /// The version-control remote is unusable.
    InvalidGitRemote,
    /// A filesystem operation failed.
    Io,
    /// A document could not be serialised.
    SerializeToml,
    /// A document could not be serialised by the workspace session.
    TomlSerialize,
    /// A `git` command run by the wizard failed.
    GitCommand,
    /// The workspace name is empty.
    EmptyName,
    /// The workspace identifier is already used.
    DuplicateId,
    /// The workspace folder is already used.
    DuplicatePath,
    /// An existing document could not be read.
    DeserializeToml,
    /// The requested workspace does not exist.
    WorkspaceNotFound,
    /// No workspace is active.
    NoActiveWorkspace,
    /// A stored document could not be parsed.
    TomlParse,
    /// The target path of a save is not acceptable.
    InvalidTargetPath,
    /// The interpolated address is not a valid URL.
    InvalidUrl,
    /// The method is not one of the supported HTTP methods.
    InvalidMethod,
    /// A header name or value is not acceptable.
    InvalidHeader,
    /// The transport failed, including a timeout.
    Http,
    /// The folder is not a repository.
    NotARepository,
    /// The commit message is empty.
    EmptyCommitMessage,
    /// The `git` program could not be started.
    SpawnFailed,
    /// The `git` program exited with a non-zero code.
    CommandFailed,
}

/// The tagged object returned by every failed command
/// (`docs/requirement/api/api-req-0001.md` §4.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorPayload {
    /// Stable kind of the failure.
    pub kind: ErrorCode,
    /// Readable description of the failure.
    pub message: String,
    /// Path the failure refers to, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Extra information the interface may display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Contract shared by every enumeration of the taxonomy: a stable kind and the
/// shell-facing payload built from it.
pub trait CoreError: std::error::Error + Send + Sync + 'static {
    /// The stable kind of the failure.
    fn code(&self) -> ErrorCode;

    /// The path the failure refers to, when there is one.
    fn path(&self) -> Option<&str> {
        None
    }

    /// Extra information the interface may display.
    fn detail(&self) -> Option<String> {
        None
    }

    /// Builds the tagged payload of the failure.
    fn payload(&self) -> ErrorPayload {
        ErrorPayload {
            kind: self.code(),
            message: self.to_string(),
            path: self.path().map(|path| path.to_owned()),
            detail: self.detail(),
        }
    }
}

/// Failures of the guided first run (RN-001..RN-004).
#[derive(Debug, thiserror::Error)]
pub enum WizardError {
    /// The data folder path is empty.
    #[error("the data folder path is empty")]
    EmptyRootDir,
    /// The data folder does not exist and its creation was not allowed.
    #[error("the data folder {path} does not exist and its creation was not allowed")]
    RootDirMissing { path: String },
    /// The data folder path points to a file.
    #[error("the data folder path {path} points to a file instead of a folder")]
    NotADirectory { path: String },
    /// The workspace name is empty.
    #[error("the workspace name is empty")]
    EmptyWorkspaceName,
    /// An endpoint is not an absolute `http`/`https` address.
    #[error("the endpoint address {url} is not an absolute http or https address")]
    InvalidEndpointUrl { url: String },
    /// The version-control remote is unusable.
    /// req-0002 · RF-022 · RN-027 · CA-017 — Display is redacted: never
    /// interpolate `remote` so embedded credentials cannot leak.
    #[error("the git remote URL contains embedded credentials or is invalid")]
    InvalidGitRemote { remote: String },
    /// A filesystem operation failed.
    #[error("the filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),
    /// A document could not be serialised.
    #[error("the document could not be serialised: {0}")]
    SerializeToml(#[from] toml::ser::Error),
    /// A `git` command run by the wizard failed.
    #[error("the git command {command} failed: {stderr}")]
    GitCommand { command: String, stderr: String },
}

/// Failures of the operation that adds a workspace (RN-005).
#[derive(Debug, thiserror::Error)]
pub enum WorkspaceAddError {
    /// The workspace name is empty.
    #[error("the workspace name is empty")]
    EmptyName,
    /// The workspace identifier is already used.
    #[error("the workspace identifier {id} is already used")]
    DuplicateId { id: String },
    /// The workspace folder is already used.
    #[error("the workspace folder {path} is already used")]
    DuplicatePath { path: String },
    /// An endpoint is not an absolute `http`/`https` address.
    #[error("the endpoint address {url} is not an absolute http or https address")]
    InvalidEndpointUrl { url: String },
    /// req-0002 · RF-022 · RN-027 · CA-017 — A git remote carries embedded
    /// credentials in its authority and must not be persisted.
    /// req-0002 · RF-022 · RN-027 · CA-017 — Display is redacted: never
    /// interpolate `url` so embedded credentials cannot leak.
    #[error("the git remote URL must not contain embedded credentials")]
    InvalidGitRemoteCredentials { url: String },
    /// A filesystem operation failed.
    #[error("the filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),
    /// An existing document could not be read.
    #[error("the stored document could not be read: {0}")]
    DeserializeToml(#[from] toml::de::Error),
    /// A document could not be serialised.
    #[error("the document could not be serialised: {0}")]
    SerializeToml(#[from] toml::ser::Error),
}

/// Failures of the workspace session: loading, switching and listing.
#[derive(Debug, thiserror::Error)]
pub enum WorkspaceSessionError {
    /// The requested workspace does not exist.
    #[error("the workspace {id} does not exist")]
    WorkspaceNotFound { id: String },
    /// No workspace is active.
    #[error("no workspace is active")]
    NoActiveWorkspace,
    /// A filesystem operation failed.
    #[error("the filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),
    /// A stored document could not be parsed.
    #[error("the stored document could not be parsed: {0}")]
    TomlParse(#[from] toml::de::Error),
    /// A document could not be serialised.
    #[error("the document could not be serialised: {0}")]
    TomlSerialize(#[from] toml::ser::Error),
}

/// Failures of the operation that saves a document (RN-009).
#[derive(Debug, thiserror::Error)]
pub enum SaveDocError {
    /// The target path of the save is not acceptable.
    #[error("the target path {path} is not acceptable")]
    InvalidTargetPath { path: String },
    /// A filesystem operation failed.
    #[error("the filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),
    /// A document could not be serialised.
    #[error("the document could not be serialised: {0}")]
    SerializeToml(#[from] toml::ser::Error),
}

/// Failures of the preparation of a request (RN-010, RN-013).
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    /// The interpolated address is not a valid URL.
    #[error("the interpolated address {url} is not a valid URL")]
    InvalidUrl { url: String },
}

/// Failures of the execution of a request (RN-014, RN-015).
#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    /// The method is not one of the supported HTTP methods.
    #[error("the HTTP method {method} is not supported")]
    InvalidMethod { method: String },
    /// A header name or value is not acceptable.
    #[error("the header {name} is not acceptable")]
    InvalidHeader {
        /// Name of the refused header.
        name: String,
        /// Reason the value was refused.
        #[source]
        source: reqwest::header::InvalidHeaderValue,
    },
    /// The transport failed, including a timeout.
    #[error("the HTTP transport failed: {0}")]
    Http(#[from] reqwest::Error),
}

/// Failures of the version-control operations (RN-019).
#[derive(Debug, thiserror::Error)]
pub enum GitOpError {
    /// The folder is not a repository.
    #[error("the folder {path} is not a git repository")]
    NotARepository { path: String },
    /// The commit message is empty.
    #[error("the commit message is empty")]
    EmptyCommitMessage,
    /// The `git` program could not be started.
    #[error("the git program {command} could not be started: {source}")]
    SpawnFailed {
        /// Command that could not be started.
        command: String,
        /// Reason the program could not be started.
        #[source]
        source: std::io::Error,
    },
    /// The `git` program exited with a non-zero code.
    #[error("the git command {command} failed with status {status}: {stderr}")]
    CommandFailed {
        /// Command that failed.
        command: String,
        /// Exit status of the command.
        status: i32,
        /// Output the command wrote on the error stream.
        stderr: String,
    },
}

impl CoreError for WizardError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::EmptyRootDir => ErrorCode::EmptyRootDir,
            Self::RootDirMissing { .. } => ErrorCode::RootDirMissing,
            Self::NotADirectory { .. } => ErrorCode::NotADirectory,
            Self::EmptyWorkspaceName => ErrorCode::EmptyWorkspaceName,
            Self::InvalidEndpointUrl { .. } => ErrorCode::InvalidEndpointUrl,
            Self::InvalidGitRemote { .. } => ErrorCode::InvalidGitRemote,
            Self::Io(_) => ErrorCode::Io,
            Self::SerializeToml(_) => ErrorCode::SerializeToml,
            Self::GitCommand { .. } => ErrorCode::GitCommand,
        }
    }

    fn path(&self) -> Option<&str> {
        match self {
            Self::RootDirMissing { path } | Self::NotADirectory { path } => Some(path),
            _ => None,
        }
    }

    fn detail(&self) -> Option<String> {
        match self {
            Self::GitCommand { stderr, .. } => Some(stderr.clone()),
            _ => None,
        }
    }
}

impl CoreError for WorkspaceAddError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::EmptyName => ErrorCode::EmptyName,
            Self::DuplicateId { .. } => ErrorCode::DuplicateId,
            Self::DuplicatePath { .. } => ErrorCode::DuplicatePath,
            Self::InvalidEndpointUrl { .. } => ErrorCode::InvalidEndpointUrl,
            // req-0002 · RF-022 · RN-027 · CA-017 — Reuse the existing remote kind.
            Self::InvalidGitRemoteCredentials { .. } => ErrorCode::InvalidGitRemote,
            Self::Io(_) => ErrorCode::Io,
            Self::DeserializeToml(_) => ErrorCode::DeserializeToml,
            Self::SerializeToml(_) => ErrorCode::SerializeToml,
        }
    }

    fn path(&self) -> Option<&str> {
        match self {
            Self::DuplicatePath { path } => Some(path),
            _ => None,
        }
    }
}

impl CoreError for WorkspaceSessionError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::WorkspaceNotFound { .. } => ErrorCode::WorkspaceNotFound,
            Self::NoActiveWorkspace => ErrorCode::NoActiveWorkspace,
            Self::Io(_) => ErrorCode::Io,
            Self::TomlParse(_) => ErrorCode::TomlParse,
            Self::TomlSerialize(_) => ErrorCode::TomlSerialize,
        }
    }
}

impl CoreError for SaveDocError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidTargetPath { .. } => ErrorCode::InvalidTargetPath,
            Self::Io(_) => ErrorCode::Io,
            Self::SerializeToml(_) => ErrorCode::SerializeToml,
        }
    }

    fn path(&self) -> Option<&str> {
        match self {
            Self::InvalidTargetPath { path } => Some(path),
            _ => None,
        }
    }
}

impl CoreError for BuildError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidUrl { .. } => ErrorCode::InvalidUrl,
        }
    }
}

impl CoreError for RunnerError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidMethod { .. } => ErrorCode::InvalidMethod,
            Self::InvalidHeader { .. } => ErrorCode::InvalidHeader,
            Self::Http(_) => ErrorCode::Http,
        }
    }

    fn detail(&self) -> Option<String> {
        match self {
            Self::InvalidHeader { source, .. } => Some(source.to_string()),
            _ => None,
        }
    }
}

impl CoreError for GitOpError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotARepository { .. } => ErrorCode::NotARepository,
            Self::EmptyCommitMessage => ErrorCode::EmptyCommitMessage,
            Self::SpawnFailed { .. } => ErrorCode::SpawnFailed,
            Self::CommandFailed { .. } => ErrorCode::CommandFailed,
        }
    }

    fn path(&self) -> Option<&str> {
        match self {
            Self::NotARepository { path } => Some(path),
            _ => None,
        }
    }

    fn detail(&self) -> Option<String> {
        match self {
            Self::CommandFailed { stderr, .. } => Some(stderr.clone()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::Error as _;
    use serde::ser::Error as _;
    use std::collections::BTreeSet;

    fn kind_of(value: ErrorCode) -> String {
        serde_json::to_value(value)
            .expect("the kind is serialisable")
            .as_str()
            .expect("the kind is a string")
            .to_owned()
    }

    #[test]
    fn every_kind_of_the_command_contract_is_reachable() {
        let payloads = vec![
            WizardError::EmptyRootDir.payload(),
            WizardError::RootDirMissing {
                path: "/data".to_string(),
            }
            .payload(),
            WizardError::NotADirectory {
                path: "/data".to_string(),
            }
            .payload(),
            WizardError::EmptyWorkspaceName.payload(),
            WizardError::InvalidEndpointUrl {
                url: "localhost".to_string(),
            }
            .payload(),
            WizardError::InvalidGitRemote {
                remote: "origin".to_string(),
            }
            .payload(),
            WizardError::Io(std::io::Error::other("boom")).payload(),
            WizardError::SerializeToml(toml::ser::Error::custom("boom")).payload(),
            WizardError::GitCommand {
                command: "git init".to_string(),
                stderr: "boom".to_string(),
            }
            .payload(),
            WorkspaceAddError::EmptyName.payload(),
            WorkspaceAddError::DuplicateId {
                id: "ws_1".to_string(),
            }
            .payload(),
            WorkspaceAddError::DuplicatePath {
                path: "workspaces/one".to_string(),
            }
            .payload(),
            WorkspaceAddError::InvalidEndpointUrl {
                url: "localhost".to_string(),
            }
            .payload(),
            WorkspaceAddError::DeserializeToml(toml::de::Error::custom("boom")).payload(),
            WorkspaceAddError::SerializeToml(toml::ser::Error::custom("boom")).payload(),
            WorkspaceSessionError::WorkspaceNotFound {
                id: "ws_1".to_string(),
            }
            .payload(),
            WorkspaceSessionError::NoActiveWorkspace.payload(),
            WorkspaceSessionError::Io(std::io::Error::other("boom")).payload(),
            WorkspaceSessionError::TomlParse(toml::de::Error::custom("boom")).payload(),
            WorkspaceSessionError::TomlSerialize(toml::ser::Error::custom("boom")).payload(),
            SaveDocError::InvalidTargetPath {
                path: "/data/x.toml".to_string(),
            }
            .payload(),
            SaveDocError::Io(std::io::Error::other("boom")).payload(),
            SaveDocError::SerializeToml(toml::ser::Error::custom("boom")).payload(),
            BuildError::InvalidUrl {
                url: "not a url".to_string(),
            }
            .payload(),
            RunnerError::InvalidMethod {
                method: "BREW".to_string(),
            }
            .payload(),
            GitOpError::NotARepository {
                path: "/data".to_string(),
            }
            .payload(),
            GitOpError::EmptyCommitMessage.payload(),
            GitOpError::SpawnFailed {
                command: "git status".to_string(),
                source: std::io::Error::other("boom"),
            }
            .payload(),
            GitOpError::CommandFailed {
                command: "git status".to_string(),
                status: 128,
                stderr: "not a repository".to_string(),
            }
            .payload(),
        ];

        let code_kinds: BTreeSet<String> = [
            ErrorCode::EmptyRootDir,
            ErrorCode::RootDirMissing,
            ErrorCode::NotADirectory,
            ErrorCode::EmptyWorkspaceName,
            ErrorCode::InvalidEndpointUrl,
            ErrorCode::InvalidGitRemote,
            ErrorCode::Io,
            ErrorCode::SerializeToml,
            ErrorCode::TomlSerialize,
            ErrorCode::GitCommand,
            ErrorCode::EmptyName,
            ErrorCode::DuplicateId,
            ErrorCode::DuplicatePath,
            ErrorCode::DeserializeToml,
            ErrorCode::WorkspaceNotFound,
            ErrorCode::NoActiveWorkspace,
            ErrorCode::TomlParse,
            ErrorCode::InvalidTargetPath,
            ErrorCode::InvalidUrl,
            ErrorCode::InvalidMethod,
            ErrorCode::InvalidHeader,
            ErrorCode::Http,
            ErrorCode::NotARepository,
            ErrorCode::EmptyCommitMessage,
            ErrorCode::SpawnFailed,
            ErrorCode::CommandFailed,
        ]
        .into_iter()
        .map(kind_of)
        .collect();

        let expected: BTreeSet<String> = [
            "empty_root_dir",
            "root_dir_missing",
            "not_a_directory",
            "empty_workspace_name",
            "invalid_endpoint_url",
            "invalid_git_remote",
            "io",
            "serialize_toml",
            "toml_serialize",
            "git_command",
            "empty_name",
            "duplicate_id",
            "duplicate_path",
            "deserialize_toml",
            "workspace_not_found",
            "no_active_workspace",
            "toml_parse",
            "invalid_target_path",
            "invalid_url",
            "invalid_method",
            "invalid_header",
            "http",
            "not_a_repository",
            "empty_commit_message",
            "spawn_failed",
            "command_failed",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();

        assert_eq!(code_kinds, expected);

        let payload_kinds: BTreeSet<String> = payloads
            .iter()
            .map(|payload| kind_of(payload.kind))
            .collect();
        assert!(payload_kinds.is_subset(&expected));
        assert!(payload_kinds.contains("not_a_repository"));
        assert!(payload_kinds.contains("empty_commit_message"));
    }

    #[test]
    fn ca_008_git_failures_carry_the_contracted_kinds() {
        let not_a_repository = GitOpError::NotARepository {
            path: "/data".to_string(),
        }
        .payload();
        assert_eq!(not_a_repository.kind, ErrorCode::NotARepository);
        assert_eq!(not_a_repository.path.as_deref(), Some("/data"));

        let empty_message = GitOpError::EmptyCommitMessage.payload();
        assert_eq!(empty_message.kind, ErrorCode::EmptyCommitMessage);
    }

    #[test]
    fn the_payload_carries_the_message_and_the_optional_detail() {
        let payload = GitOpError::CommandFailed {
            command: "git status".to_string(),
            status: 128,
            stderr: "not a repository".to_string(),
        }
        .payload();

        assert_eq!(payload.kind, ErrorCode::CommandFailed);
        assert!(payload.message.contains("git status"));
        assert_eq!(payload.detail.as_deref(), Some("not a repository"));
        assert!(payload.path.is_none());

        let json = serde_json::to_value(&payload).expect("the payload is serialisable");
        assert_eq!(json["kind"], "command_failed");
        assert!(json.get("path").is_none());
    }
}
