//! req-0001 · RF-002 · RF-003 · RN-007 · RN-009 · RN-011 · CA-011 — Document storage slice.
//!
//! One primitive writes every stored document: a unique temporary file is
//! created in the destination directory, flushed with `sync_all`, then renamed
//! over the target. A failed write removes the temporary file and leaves the
//! previous document byte-identical (CA-011). The same primitive creates every
//! file with mode `0o600` on Unix, so a stored environment is never readable by
//! other users.
//!
//! Path helpers are deterministic and refuse traversal, absolute paths and
//! symlinks, which is what makes later delete commands safe to implement.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::de::DeserializeOwned;

pub use crate::error::SaveDocError;
use crate::workspace::WorkspaceWarning;

static TMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn invalid_path(path: &Path) -> SaveDocError {
    SaveDocError::InvalidTargetPath {
        path: path.to_string_lossy().into_owned(),
    }
}

/// req-0001 · RN-007 · CA-011 — Accepts only a single safe file stem.
///
/// A stem matching `^[A-Za-z0-9_-]+$` cannot contain `..`, a separator or an
/// absolute-path prefix, so a caller that validates user input with this
/// function cannot escape the workspace folder.
pub fn is_safe_stem(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// req-0001 · RF-003 · RN-009 · CA-011 — Writes a document atomically.
///
/// The sequence is `create_dir_all(parent)` → unique `.{name}.{pid}.{seq}.tmp`
/// opened with `create_new(true)` and mode `0o600` → `write_all` → `sync_all`
/// → `rename(tmp, target)`. Any error removes the temporary file; the target
/// is only replaced after the temporary file is complete and flushed.
///
/// The `0o600` mode is enforced here, at temporary-file creation; on Linux a
/// rename preserves the inode mode, so the stored environment inherits it.
pub fn write_atomic_file(target: &Path, content: &str) -> Result<(), SaveDocError> {
    let parent = target
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| invalid_path(target))?;
    let name = target
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| invalid_path(target))?;
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let dotfile_stem = name.strip_prefix('.').unwrap_or(name);
    if !is_safe_stem(stem) && !is_safe_stem(dotfile_stem) {
        return Err(invalid_path(target));
    }

    fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        TMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));

    let staged = (|| -> std::io::Result<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temporary)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(source) = staged {
        let _ = fs::remove_file(&temporary);
        return Err(SaveDocError::Io(source));
    }
    if let Err(source) = fs::rename(&temporary, target) {
        let _ = fs::remove_file(&temporary);
        return Err(SaveDocError::Io(source));
    }
    Ok(())
}

/// req-0001 · RN-009 — Reads every `.toml` file of a directory in sorted order.
///
/// A malformed or unreadable sibling produces a warning and is skipped; the
/// remaining documents still load. Warning paths are relative to the directory
/// being read, never absolute, so they can be returned by a shell command.
pub fn read_toml_files<T: DeserializeOwned>(
    directory: &Path,
    warnings: &mut Vec<WorkspaceWarning>,
) -> Vec<(String, T)> {
    let mut items = Vec::new();
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            warnings.push(WorkspaceWarning {
                path: relative_label(directory),
                message: format!("cannot read directory: {error}"),
            });
            return items;
        }
    };

    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.is_file() && path.extension().and_then(|value| value.to_str()) == Some("toml")
        })
        .collect();
    paths.sort();

    for path in paths {
        let label = relative_label(&path);
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_owned();
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) => {
                warnings.push(WorkspaceWarning {
                    path: label,
                    message: format!("cannot read document: {error}"),
                });
                continue;
            }
        };
        match toml::from_str::<T>(&content) {
            Ok(document) => items.push((stem, document)),
            Err(error) => warnings.push(WorkspaceWarning {
                path: label,
                message: format!("invalid TOML document: {error}"),
            }),
        }
    }
    items
}

fn relative_label(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_owned()
}

/// req-0001 · RF-002 · RN-005 — Deterministic, ASCII-only slug of a display
/// name. Identical inputs always produce an identical slug.
pub fn slugify(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut previous_was_dash = false;
    for character in input.trim().to_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            output.push(character);
            previous_was_dash = false;
        } else if !previous_was_dash && !output.is_empty() {
            output.push('-');
            previous_was_dash = true;
        }
    }
    output.trim_matches('-').to_owned()
}

/// req-0001 · RF-003 · RN-009 · CA-011 — Deterministic path of one collection.
pub fn collection_file_path(workspace_root: &Path, file_stem: &str) -> PathBuf {
    workspace_root
        .join("collections")
        .join(format!("{file_stem}.toml"))
}

/// req-0001 · RF-004 · RN-007 — Deterministic path of one environment.
pub fn environment_file_path(workspace_root: &Path, env_slug: &str) -> PathBuf {
    workspace_root
        .join("environments")
        .join(format!("{env_slug}.toml"))
}

/// req-0001 · RN-007 · CA-011 — Resolves a relative path inside `root`,
/// refusing traversal, absolute paths and symlinks along the way.
///
/// Every component must be a plain `Normal` component; the root is canonical
/// and each existing prefix is checked with `symlink_metadata` so a symlink
/// cannot redirect the operation outside the data root. This is the check the
/// later delete commands use before `canonicalize` and containment comparison.
pub fn contained_path(root: &Path, relative: &Path) -> Result<PathBuf, SaveDocError> {
    let mut components = relative.components();
    if !matches!(components.next(), Some(Component::Normal(_))) {
        return Err(invalid_path(relative));
    }
    if !components.all(|component| matches!(component, Component::Normal(_))) {
        return Err(invalid_path(relative));
    }

    let canonical_root = fs::canonicalize(root).map_err(SaveDocError::Io)?;
    let mut cursor = canonical_root;
    for component in relative.components() {
        cursor.push(component.as_os_str());
        match fs::symlink_metadata(&cursor) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Err(invalid_path(relative));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(SaveDocError::Io(error)),
        }
    }
    Ok(cursor)
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static DIRECTORY_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    /// A unique temporary directory removed on drop.
    pub(crate) struct TempDir {
        pub(crate) path: PathBuf,
    }

    impl TempDir {
        pub(crate) fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "rest-debug-core-{}-{}",
                std::process::id(),
                DIRECTORY_SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).expect("the temporary directory is created");
            Self { path }
        }

        pub(crate) fn join(&self, relative: &str) -> PathBuf {
            self.path.join(relative)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::TempDir;
    use super::*;

    fn files_under(directory: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    files.extend(files_under(&path));
                } else {
                    files.push(path);
                }
            }
        }
        files.sort();
        files
    }

    #[test]
    fn ca_011_an_atomic_write_leaves_no_temporary_residue() {
        let directory = TempDir::new();
        let target = directory.join("config.toml");

        write_atomic_file(&target, "schema_version = 1\n").expect("the write succeeds");
        assert_eq!(fs::read_to_string(&target).unwrap(), "schema_version = 1\n");
        assert!(files_under(&directory.path)
            .iter()
            .all(|path| !path.to_string_lossy().ends_with(".tmp")));
    }

    #[test]
    fn ca_011_a_failed_write_keeps_the_previous_bytes_and_leaves_no_temporary() {
        let directory = TempDir::new();
        let blocker = directory.join("blocker");
        fs::write(&blocker, b"previous bytes").expect("the blocker is written");
        let target = blocker.join("child.toml");

        assert!(write_atomic_file(&target, "replacement").is_err());
        assert_eq!(fs::read(&blocker).unwrap(), b"previous bytes");
        assert!(files_under(&directory.path)
            .iter()
            .all(|path| !path.to_string_lossy().ends_with(".tmp")));
    }

    #[test]
    fn rn_009_a_malformed_sibling_is_skipped_with_a_warning() {
        let directory = TempDir::new();
        let documents = directory.join("collections");
        fs::create_dir_all(&documents).expect("the directory is created");
        fs::write(documents.join("good.toml"), "id = \"col_one\"\n").unwrap();
        fs::write(documents.join("bad.toml"), "= broken =").unwrap();

        let mut warnings = Vec::new();
        let loaded = read_toml_files::<toml::Value>(&documents, &mut warnings);

        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].0, "good");
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].path, "bad.toml");
    }

    #[test]
    fn rn_005_slugify_is_deterministic() {
        let first = slugify("My Workspace!");
        assert_eq!(first, "my-workspace");
        assert_eq!(slugify("  My   Workspace! "), "my-workspace");
        assert_eq!(slugify(first.as_str()), first);
        assert_eq!(slugify("!!!"), "");
    }

    #[test]
    fn rn_009_path_builders_are_deterministic() {
        let root = Path::new("/data");
        assert_eq!(
            collection_file_path(root, "orders"),
            root.join("collections").join("orders.toml")
        );
        assert_eq!(
            environment_file_path(root, "dev"),
            root.join("environments").join("dev.toml")
        );
        assert_eq!(
            collection_file_path(root, "orders"),
            collection_file_path(root, "orders")
        );
    }

    #[test]
    fn rn_007_traversal_absolute_paths_and_unsafe_stems_are_rejected() {
        let directory = TempDir::new();
        for candidate in ["../escape", "a/../b", "/etc/passwd"] {
            assert!(
                contained_path(&directory.path, Path::new(candidate)).is_err(),
                "{candidate} must be rejected"
            );
            assert!(!is_safe_stem(candidate));
        }
        assert!(!is_safe_stem("a\\b"));
        assert!(is_safe_stem("dev_1"));
        assert!(contained_path(&directory.path, Path::new("workspace.toml")).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn rn_012_stored_documents_are_private() {
        use std::os::unix::fs::PermissionsExt;

        let directory = TempDir::new();
        let target = directory.join("dev.toml");
        write_atomic_file(&target, "id = \"env_dev\"\n").expect("the write succeeds");
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
