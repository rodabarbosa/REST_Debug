//! req-0001 · RF-008 · RN-019 · CA-008 — acceptance suite for the version-control bridge.
//!
//! Every case drives the public `rest_debug_core::git` API against the real
//! `git` program inside an isolated temporary repository. No case reads or
//! writes the ambient checkout, and no case uses the network: the only remote
//! is a throwaway bare repository created in a temporary directory.

use rest_debug_core::error::{CoreError, ErrorPayload};
use rest_debug_core::git::{
    ensure_git_repo, git_commit, git_pull, git_push, git_status, run_git, GitOpError,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

/// Isolated fixture directory, removed on drop even when an assertion panics.
struct TempRepo {
    path: PathBuf,
}

impl TempRepo {
    fn new(label: &str) -> Self {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "rest-debug-git-acceptance-{label}-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("the temporary directory is created");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    /// Initialise a working repository with a local identity, so no global
    /// git configuration can influence the result.
    fn init(&self) {
        run_git(self.path(), &["init", "--quiet"]).expect("git init succeeds");
        run_git(
            self.path(),
            &["config", "user.email", "acceptance@example.test"],
        )
        .expect("the local author e-mail is configured");
        run_git(self.path(), &["config", "user.name", "Acceptance Test"])
            .expect("the local author name is configured");
    }

    fn write(&self, relative: &str, content: &str) {
        let file = self.path().join(relative);
        fs::write(file, content).expect("the fixture file is written");
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.path).ok();
    }
}

/// Read the stable wire tag of a structured failure.
fn tagged_kind(payload: &ErrorPayload) -> String {
    serde_json::to_value(payload)
        .expect("the failure payload serialises")
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .expect("kind is a stable string tag")
        .to_owned()
}

#[test]
fn non_repository_path_returns_the_tagged_not_a_repository_failure() {
    // req-0001 · RF-008 · RN-019 · CA-008
    let dir = TempRepo::new("not-repo");

    let error = git_status(dir.path()).expect_err("status must refuse a non-repository path");
    assert!(matches!(error, GitOpError::NotARepository { .. }));
    let payload = error.payload();
    assert_eq!(tagged_kind(&payload), "not_a_repository");
    assert_eq!(
        payload.path.as_deref(),
        Some(dir.path().to_str().expect("the temporary path is UTF-8"))
    );
    assert!(!payload.message.is_empty(), "the failure is readable");

    for result in [
        ensure_git_repo(dir.path()),
        git_commit(dir.path(), "message"),
        git_pull(dir.path(), None, None),
        git_push(dir.path(), None, None),
    ] {
        let error = result.expect_err("every operation must refuse a non-repository path");
        assert!(
            matches!(error, GitOpError::NotARepository { .. }),
            "expected NotARepository, got {error:?}"
        );
    }
}

#[test]
fn blank_commit_message_is_refused_before_any_git_process_starts() {
    // req-0001 · RF-008 · RN-019 · CA-008
    // The fixture is deliberately not a repository: if the message check ran
    // after the repository check, the result would be NotARepository instead.
    let dir = TempRepo::new("blank-message");

    for message in ["", "   ", "\t\n "] {
        let error = git_commit(dir.path(), message)
            .expect_err("a blank message must be refused before git is spawned");
        assert!(matches!(error, GitOpError::EmptyCommitMessage));
        let payload = error.payload();
        assert_eq!(tagged_kind(&payload), "empty_commit_message");
        assert_eq!(payload.path, None);
        assert_eq!(payload.detail, None);
    }
}

#[test]
fn status_and_commit_work_against_a_real_temporary_repository() {
    // req-0001 · RF-008 · RN-019 · CA-008
    let dir = TempRepo::new("status");
    dir.init();

    let fresh = git_status(dir.path()).expect("status works in a fresh repository");
    assert!(fresh.branch.is_some(), "the branch header is reported");
    assert!(
        fresh.entries.is_empty(),
        "a fresh repository has no changes"
    );

    dir.write("notes.txt", "first line\n");
    let untracked = git_status(dir.path()).expect("status works after writing a file");
    assert_eq!(untracked.entries.len(), 1);
    assert_eq!(untracked.entries[0].code, "??");
    assert_eq!(untracked.entries[0].path, "notes.txt");

    run_git(dir.path(), &["add", "notes.txt"]).expect("the file is staged");
    let staged = git_status(dir.path()).expect("status works after staging");
    assert!(
        staged
            .entries
            .iter()
            .any(|entry| entry.code == "A " && entry.path == "notes.txt"),
        "the staged file is reported: {staged:?}"
    );

    git_commit(dir.path(), "add notes").expect("the staged file is committed");
    let committed = git_status(dir.path()).expect("status works after the commit");
    assert!(committed.entries.is_empty(), "a clean tree has no entries");

    let subject = run_git(dir.path(), &["log", "-1", "--pretty=%s"]).expect("the commit exists");
    assert_eq!(String::from_utf8_lossy(&subject.stdout).trim(), "add notes");
}

#[test]
fn rename_is_reported_with_both_paths_from_real_git_output() {
    // req-0001 · RF-008 · RN-019 · CA-008
    let dir = TempRepo::new("rename");
    dir.init();
    dir.write("old.txt", "content\n");
    run_git(dir.path(), &["add", "old.txt"]).expect("the original file is staged");
    git_commit(dir.path(), "add original").expect("the original file is committed");

    fs::rename(dir.path().join("old.txt"), dir.path().join("new.txt"))
        .expect("the fixture file is renamed");
    run_git(dir.path(), &["add", "-A"]).expect("the rename is staged");

    let status = git_status(dir.path()).expect("status reports the staged rename");
    assert!(
        status
            .entries
            .iter()
            .any(|entry| entry.code == "R " && entry.path == "old.txt -> new.txt"),
        "real git rename output was not parsed: {status:?}"
    );
}

#[test]
fn failing_git_command_returns_a_structured_command_failure() {
    // req-0001 · RF-008 · RN-019 · CA-008
    let dir = TempRepo::new("failure");
    dir.init();

    let hooks = run_git(dir.path(), &["config", "--get", "core.hooksPath"])
        .expect("the effective hook setting is readable");
    assert_eq!(String::from_utf8_lossy(&hooks.stdout).trim(), "/dev/null");

    let error = run_git(dir.path(), &["not-a-git-subcommand"])
        .expect_err("an unknown subcommand must fail");
    let (command, status, stderr) = match &error {
        GitOpError::CommandFailed {
            command,
            status,
            stderr,
        } => (command, status, stderr),
        other => panic!("expected CommandFailed, got {other:?}"),
    };
    assert!(
        command.contains("-c core.hooksPath=/dev/null"),
        "hooks must be disabled: {command}"
    );
    assert!(
        !command.contains('|') && !command.contains(';'),
        "argv must never be interpreted by a shell: {command}"
    );
    assert_ne!(*status, 0, "the failing command has a non-zero status");
    assert!(!stderr.is_empty(), "the stderr text is preserved");

    let payload = error.payload();
    assert_eq!(tagged_kind(&payload), "command_failed");
    assert_eq!(payload.detail.as_deref(), Some(stderr.as_str()));
}

#[test]
fn pull_and_push_use_explicit_arguments_against_a_local_bare_remote() {
    // req-0001 · RF-008 · RN-019 · CA-008
    // The remote is a throwaway bare repository on disk; no network is used.
    let dir = TempRepo::new("remote-work");
    dir.init();
    dir.write("notes.txt", "remote fixture\n");
    run_git(dir.path(), &["add", "notes.txt"]).expect("the file is staged");
    git_commit(dir.path(), "prepare remote fixture").expect("the fixture is committed");

    let remote = TempRepo::new("remote-bare");
    run_git(remote.path(), &["init", "--bare", "--quiet"]).expect("the bare remote is created");
    let remote_url = remote.path().to_string_lossy().into_owned();
    run_git(dir.path(), &["remote", "add", "origin", &remote_url])
        .expect("the local remote is registered");

    let branch = run_git(dir.path(), &["rev-parse", "--abbrev-ref", "HEAD"])
        .expect("the current branch is readable");
    let branch = String::from_utf8_lossy(&branch.stdout).trim().to_owned();
    assert!(!branch.is_empty(), "git reports a branch name");

    let refspec = format!("{branch}:{branch}");
    git_push(dir.path(), Some("origin"), Some(&refspec)).expect("the local push succeeds");
    git_pull(dir.path(), Some("origin"), Some(&branch)).expect("the local pull succeeds");

    let pushed = run_git(remote.path(), &["rev-parse", "--verify", &branch])
        .expect("the pushed ref exists in the bare remote");
    assert!(!pushed.stdout.is_empty(), "the ref resolves to a commit");
}
