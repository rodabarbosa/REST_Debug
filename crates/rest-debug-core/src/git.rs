//! req-0001 · RF-008 · RN-019 · RN-020 · CA-008 — Version-control slice.
//!
//! A thin, non-interactive bridge over the system `git` program. Every
//! operation runs in the requested folder through [`run_git`], which uses an
//! argv vector (never a shell), disables hooks and forbids credential prompts.
//! Failures are the structured variants of [`GitOpError`] so the shell can map
//! them to the tagged payload of the command contract.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Command, Output};

// req-0001 · RF-008 · RN-019 · CA-008 — the shared taxonomy owns the variants.
pub use crate::error::GitOpError;

/// Value injected before the subcommand of every `git` invocation: hooks are
/// never allowed to run, so an operation cannot be hijacked by repository
/// local hooks.
const HOOKS_DISABLED: [&str; 2] = ["-c", "core.hooksPath=/dev/null"];

/// One entry of `git status --porcelain=v1` after the branch header is removed.
///
/// req-0001 · RF-008 · RN-019 · CA-008
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitStatusEntry {
    /// The two-character porcelain status (`XY`), including a leading space
    /// when the index status is unmodified.
    pub code: String,
    /// Path reported by git; for a rename or copy it is `old -> new`.
    pub path: String,
}

/// Structured result of a version-control status query.
///
/// req-0001 · RF-008 · RN-019 · CA-008
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GitStatus {
    /// Branch line reported by `--porcelain=v1 -b`, when present.
    pub branch: Option<String>,
    /// Working-tree entries in the order git reported them.
    pub entries: Vec<GitStatusEntry>,
}

/// Render the exact argv for diagnostics. It is built only from argv tokens
/// and is never passed to a shell or re-parsed.
fn display_command(args: &[&str]) -> String {
    let mut parts = vec!["git", HOOKS_DISABLED[0], HOOKS_DISABLED[1]];
    parts.extend_from_slice(args);
    parts.join(" ")
}

/// Lossy, readable form of a path for the structured `path` field.
fn display_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// Build the `not_a_repository` failure for a path.
fn not_a_repository(path: &Path) -> GitOpError {
    GitOpError::NotARepository {
        path: display_path(path),
    }
}

/// Execute a `git` subcommand in `path` and return its raw output.
///
/// `args` holds the subcommand and its arguments, without the `git` program
/// name and without the hook-disabling prefix, which this function adds. Every
/// token is passed as a separate argv element; there is no shell and no string
/// interpolation of caller input. `GIT_TERMINAL_PROMPT=0` makes an operation
/// fail instead of waiting for credentials, and `-c core.hooksPath=/dev/null`
/// prevents repository hooks from executing.
///
/// A spawn failure becomes [`GitOpError::SpawnFailed`]; a non-zero exit becomes
/// [`GitOpError::CommandFailed`] with the status and trimmed stderr attached.
///
/// req-0001 · RF-008 · RN-019 · CA-008
pub fn run_git(path: &Path, args: &[&str]) -> Result<Output, GitOpError> {
    let command = display_command(args);
    let output = Command::new("git")
        .args(HOOKS_DISABLED)
        .args(args)
        .current_dir(path)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|source| GitOpError::SpawnFailed {
            command: command.clone(),
            source,
        })?;

    if !output.status.success() {
        return Err(GitOpError::CommandFailed {
            command,
            status: output.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }

    Ok(output)
}

/// Confirm that `path` is inside a git work tree.
///
/// Runs `git rev-parse --is-inside-work-tree`. A non-zero answer or an answer
/// other than `true` is reported as [`GitOpError::NotARepository`]; a missing
/// `git` program stays a [`GitOpError::SpawnFailed`] so the two causes remain
/// distinguishable.
///
/// req-0001 · RF-008 · RN-019 · CA-008
pub fn ensure_git_repo(path: &Path) -> Result<(), GitOpError> {
    let output = match run_git(path, &["rev-parse", "--is-inside-work-tree"]) {
        Ok(output) => output,
        Err(GitOpError::CommandFailed { .. }) => return Err(not_a_repository(path)),
        Err(err) => return Err(err),
    };

    if String::from_utf8_lossy(&output.stdout).trim() == "true" {
        Ok(())
    } else {
        Err(not_a_repository(path))
    }
}

/// Parse the text of `git status --porcelain=v1 -b` into structured data.
fn parse_status(text: &str) -> GitStatus {
    let mut status = GitStatus::default();

    for line in text.lines() {
        if let Some(branch) = line.strip_prefix("## ") {
            status.branch = Some(branch.trim_end().to_owned());
            continue;
        }

        // Porcelain v1 reserves bytes 0..2 for XY and byte 2 for a space; the
        // path starts at byte 3 and may contain spaces or non-ASCII bytes.
        if line.len() < 4 {
            continue;
        }
        let path = line[3..].trim_end();
        if path.is_empty() {
            continue;
        }
        status.entries.push(GitStatusEntry {
            code: line[..2].to_owned(),
            path: path.to_owned(),
        });
    }

    status
}

/// Read the branch and working-tree status of `path`.
///
/// Runs `git status --porcelain=v1 -b` after [`ensure_git_repo`], so a folder
/// that is not a repository yields [`GitOpError::NotARepository`] rather than
/// an empty or generic result.
///
/// req-0001 · RF-008 · RN-019 · CA-008
pub fn git_status(path: &Path) -> Result<GitStatus, GitOpError> {
    ensure_git_repo(path)?;
    let output = run_git(path, &["status", "--porcelain=v1", "-b"])?;
    Ok(parse_status(&String::from_utf8_lossy(&output.stdout)))
}

/// Commit the staged changes of `path` with `message`.
///
/// An empty or whitespace-only message is refused with
/// [`GitOpError::EmptyCommitMessage`] **before** any git process is spawned.
/// The message is a separate argv value of `-m`; the trailing `--` ends option
/// parsing so nothing in the input can be interpreted as a pathspec option.
///
/// req-0001 · RF-008 · RN-019 · CA-008
pub fn git_commit(path: &Path, message: &str) -> Result<(), GitOpError> {
    if message.trim().is_empty() {
        return Err(GitOpError::EmptyCommitMessage);
    }
    ensure_git_repo(path)?;
    run_git(path, &["commit", "-m", message, "--"])?;
    Ok(())
}

/// Pull from `remote` and `branch` into `path`.
///
/// Absent or blank values fall back to the configured upstream; when a remote
/// is supplied the positional arguments follow a `--` separator. A branch
/// without a remote is ignored because a refspec cannot name a repository.
///
/// req-0001 · RF-008 · RN-019 · CA-008
pub fn git_pull(path: &Path, remote: Option<&str>, branch: Option<&str>) -> Result<(), GitOpError> {
    ensure_git_repo(path)?;

    let mut args = vec!["pull"];
    if let Some(remote) = remote.map(str::trim).filter(|value| !value.is_empty()) {
        args.push("--");
        args.push(remote);
        if let Some(branch) = branch.map(str::trim).filter(|value| !value.is_empty()) {
            args.push(branch);
        }
    }
    run_git(path, &args)?;
    Ok(())
}

/// Push from `path` to `remote` and `branch`.
///
/// Absent or blank values fall back to the configured upstream; when a remote
/// is supplied the positional arguments follow a `--` separator. A branch
/// without a remote is ignored because a refspec cannot name a repository.
///
/// req-0001 · RF-008 · RN-019 · CA-008
pub fn git_push(path: &Path, remote: Option<&str>, branch: Option<&str>) -> Result<(), GitOpError> {
    ensure_git_repo(path)?;

    let mut args = vec!["push"];
    if let Some(remote) = remote.map(str::trim).filter(|value| !value.is_empty()) {
        args.push("--");
        args.push(remote);
        if let Some(branch) = branch.map(str::trim).filter(|value| !value.is_empty()) {
            args.push(branch);
        }
    }
    run_git(path, &args)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    fn scratch_dir(label: &str) -> PathBuf {
        let index = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rest-debug-git-{label}-{}-{index}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("the scratch directory is created");
        dir
    }

    #[test]
    fn empty_commit_message_is_refused_before_spawning_git() {
        let error = git_commit(Path::new("/does/not/exist"), "  \t\n ")
            .expect_err("a blank message must be refused");
        assert!(matches!(error, GitOpError::EmptyCommitMessage));
    }

    #[test]
    fn missing_git_binary_returns_spawn_failed() {
        // The harness shares one process across tests: changing PATH globally
        // would race with sibling tests, so re-run this single test in a child
        // with an empty PATH and keep the assertion in the guarded branch.
        if std::env::var_os("REST_DEBUG_TEST_NO_GIT").is_none() {
            let output = Command::new(std::env::current_exe().expect("the test binary has a path"))
                .arg("git::tests::missing_git_binary_returns_spawn_failed")
                .arg("--exact")
                .env("REST_DEBUG_TEST_NO_GIT", "1")
                .env("PATH", "")
                .output()
                .expect("the child test runs");
            assert!(
                output.status.success(),
                "the child must observe SpawnFailed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }

        let error = run_git(Path::new("/tmp"), &["status"]).expect_err("git is not on PATH");
        assert!(matches!(error, GitOpError::SpawnFailed { .. }));
    }

    #[test]
    fn a_non_repository_path_returns_the_structured_error() {
        let dir = scratch_dir("not-repo");

        let error = ensure_git_repo(&dir).expect_err("the scratch folder is not a repository");
        assert!(matches!(error, GitOpError::NotARepository { .. }));

        let error = git_status(&dir).expect_err("status must refuse a non-repository path");
        assert!(matches!(error, GitOpError::NotARepository { .. }));

        let error = git_push(&dir, None, None).expect_err("push must refuse a non-repository path");
        assert!(matches!(error, GitOpError::NotARepository { .. }));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn porcelain_status_is_parsed_into_structured_entries() {
        let text = "## main...origin/main [ahead 1]\n M src/main.rs\n?? notes.txt\nR  old.txt -> new.txt\n\n";
        let status = parse_status(text);

        assert_eq!(
            status.branch.as_deref(),
            Some("main...origin/main [ahead 1]")
        );
        assert_eq!(status.entries.len(), 3);
        assert_eq!(status.entries[0].code, " M");
        assert_eq!(status.entries[0].path, "src/main.rs");
        assert_eq!(status.entries[1].code, "??");
        assert_eq!(status.entries[1].path, "notes.txt");
        assert_eq!(status.entries[2].code, "R ");
        assert_eq!(status.entries[2].path, "old.txt -> new.txt");
    }

    #[test]
    fn status_without_branch_header_has_no_branch() {
        let status = parse_status(" M file with spaces.txt\n");
        assert!(status.branch.is_none());
        assert_eq!(status.entries.len(), 1);
        assert_eq!(status.entries[0].path, "file with spaces.txt");
    }
}
