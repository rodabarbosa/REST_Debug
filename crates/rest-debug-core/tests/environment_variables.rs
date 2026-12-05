//! req-0001 · RF-004 · RN-007 · RN-012 · CA-004 · CA-011 — Acceptance tests
//! for environment persistence through the public API of
//! `rest_debug_core::environment`.
//!
//! CA-004 observes a real store/reload of a named variable with its secret
//! flag. RN-012 observes the `0o600` file mode on Unix. CA-011 observes that
//! saving one environment rewrites only its own file and leaves no temporary
//! residue.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rest_debug_core::environment::{save_environment_doc, EnvVariableDoc, EnvironmentDoc};
use rest_debug_core::error::SaveDocError;
use rest_debug_core::storage::{environment_file_path, write_atomic_file};
use rest_debug_core::SCHEMA_VERSION;

static ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// req-0001 · CA-004 — A private data root, unique per process and test.
struct DataRoot {
    path: PathBuf,
}

impl DataRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "rest-debug-env-{}-{}",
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

/// req-0001 · CA-011 — Every file below `directory` with its exact bytes.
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

/// req-0001 · RN-012 — An environment with one clear-text and one secret
/// variable. Both values are stored verbatim; only the trail masks the secret.
fn environment(id: &str) -> EnvironmentDoc {
    let mut document = EnvironmentDoc {
        schema_version: SCHEMA_VERSION,
        id: id.to_owned(),
        name: id.to_owned(),
        variables: BTreeMap::new(),
    };
    document.variables.insert(
        "BASE_URL".to_owned(),
        EnvVariableDoc {
            value: "http://localhost:8080".to_owned(),
            secret: false,
        },
    );
    document.variables.insert(
        "API_KEY".to_owned(),
        EnvVariableDoc {
            value: "top-secret".to_owned(),
            secret: true,
        },
    );
    document
}

/// req-0001 · RN-007 · CA-011 — An unsafe file stem is refused before an
/// atomic write begins: no file and no temporary file appears.
#[test]
fn ca_011_rn_007_an_unsafe_environment_slug_is_refused_without_a_write() {
    let root = DataRoot::new();
    let target = root.path.join("environments/bad slug.toml");
    let before = files_under(&root.path);

    let error = save_environment_doc(&target, &environment("env_dev"))
        .expect_err("the unsafe slug is refused");

    assert!(matches!(error, SaveDocError::InvalidTargetPath { .. }));
    assert!(!target.exists());
    assert_eq!(files_under(&root.path), before, "nothing may be written");
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-012 · CA-004 — The environment written to disk round-trips
/// with its identity, its variables and the `secret` flag verbatim.
#[test]
fn ca_004_rn_012_a_stored_environment_round_trips_with_its_secret_flag() {
    let root = DataRoot::new();
    let target = environment_file_path(&root.path, "dev");
    let expected = environment("env_dev");

    save_environment_doc(&target, &expected).expect("the environment is saved");
    let bytes = fs::read(&target).expect("the file exists");
    let stored: EnvironmentDoc =
        toml::from_str(std::str::from_utf8(&bytes).expect("the file is UTF-8"))
            .expect("the environment is parsed");

    assert_eq!(stored, expected);
    assert_eq!(stored.schema_version, SCHEMA_VERSION);
    assert_eq!(stored.id, "env_dev");
    assert_eq!(stored.variables["BASE_URL"].value, "http://localhost:8080");
    assert!(!stored.variables["BASE_URL"].secret);
    assert_eq!(stored.variables["API_KEY"].value, "top-secret");
    assert!(stored.variables["API_KEY"].secret);
    // The flag is in the document, not inferred by the reader.
    let value: toml::Value = toml::from_slice(&bytes).expect("the document is TOML");
    assert_eq!(
        value["variables"]["API_KEY"]["secret"],
        toml::Value::Boolean(true)
    );
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-012 · CA-004 — On Unix the stored environment is private to
/// its owner; the mode comes from the atomic write primitive.
#[cfg(unix)]
#[test]
fn ca_004_rn_012_the_stored_environment_file_is_private() {
    use std::os::unix::fs::PermissionsExt;

    let root = DataRoot::new();
    let target = environment_file_path(&root.path, "prod");

    save_environment_doc(&target, &environment("env_prod")).expect("the environment is saved");

    let mode = fs::metadata(&target)
        .expect("the file is readable")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600, "an environment must not be world-readable");
    assert_no_temporary_files(&root);
}

/// req-0001 · CA-011 — Saving one environment rewrites only its own file: a
/// sibling environment, a collection and `workspace.toml` keep identical bytes.
#[test]
fn ca_011_saving_one_environment_rewrites_only_its_own_file() {
    let root = DataRoot::new();
    let target = environment_file_path(&root.path, "dev");
    let sibling = environment_file_path(&root.path, "prod");
    let collection = root.path.join("collections/orders.toml");
    let workspace = root.path.join("workspace.toml");
    for path in [&target, &sibling, &collection, &workspace] {
        write_atomic_file(path, "untouched = true\n").expect("the sibling is seeded");
    }
    let before = files_under(&root.path);
    assert_eq!(before.len(), 4);

    save_environment_doc(&target, &environment("env_dev")).expect("the environment is saved");

    for (path, bytes) in before {
        if path == target {
            continue;
        }
        assert_eq!(
            fs::read(&path).expect("the sibling is still readable"),
            bytes,
            "{} changed",
            path.display()
        );
    }
    assert_ne!(
        fs::read(&target).expect("the target is readable"),
        b"untouched = true\n"
    );
    assert_no_temporary_files(&root);
}
