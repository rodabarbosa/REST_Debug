//! req-0001 · RF-004 · RN-007 · RN-012 · CA-004 — Environment document.
//!
//! An environment owns one isolated set of named variables. A variable marked
//! as secret is kept in clear text in its file and masked only in the activity
//! trail (RN-012).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use crate::error::SaveDocError;

/// One variable of an environment (RN-012).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EnvVariableDoc {
    /// Value stored in clear text in the file.
    pub value: String,
    /// Whether the value must be masked in the activity trail (RN-012).
    #[serde(default)]
    pub secret: bool,
}

/// The environment document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentDoc {
    /// Version marker of the document.
    #[serde(default = "crate::schema_version_default")]
    pub schema_version: u32,
    /// Stable identifier, prefixed with `env_`.
    pub id: String,
    /// Display name of the environment.
    pub name: String,
    /// Variables keyed by name and serialised in alphabetical order.
    #[serde(default)]
    pub variables: BTreeMap<String, EnvVariableDoc>,
}

impl Default for EnvironmentDoc {
    fn default() -> Self {
        Self {
            schema_version: crate::SCHEMA_VERSION,
            id: String::new(),
            name: String::new(),
            variables: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rn_012_secret_flag_survives_serialization() {
        let mut environment = EnvironmentDoc::default();
        environment.variables.insert(
            "TOKEN".to_string(),
            EnvVariableDoc {
                value: "top-secret".to_string(),
                secret: true,
            },
        );

        let text = toml::to_string(&environment).expect("the environment is serialisable");
        let decoded: EnvironmentDoc =
            toml::from_str(&text).expect("the environment is deserialisable");

        assert!(decoded.variables["TOKEN"].secret);
        assert_eq!(decoded.variables["TOKEN"].value, "top-secret");
    }

    #[test]
    fn ca_004_environment_holds_named_variables() {
        let mut environment = EnvironmentDoc {
            id: "env_dev".to_string(),
            name: "Development".to_string(),
            ..EnvironmentDoc::default()
        };
        environment.variables.insert(
            "HOST".to_string(),
            EnvVariableDoc {
                value: "http://localhost:8080".to_string(),
                secret: false,
            },
        );

        let text = toml::to_string(&environment).expect("the environment is serialisable");
        let value: toml::Value = toml::from_str(&text).expect("the document is TOML");

        assert_eq!(value["id"].as_str(), Some("env_dev"));
        assert_eq!(
            value["variables"]["HOST"]["value"].as_str(),
            Some("http://localhost:8080")
        );
        assert_eq!(
            value["schema_version"].as_integer(),
            Some(i64::from(crate::SCHEMA_VERSION))
        );
    }

    #[test]
    fn variables_are_serialized_in_alphabetical_order() {
        let mut environment = EnvironmentDoc::default();
        for key in ["zulu", "alpha", "middle"] {
            environment.variables.insert(
                key.to_string(),
                EnvVariableDoc {
                    value: key.to_string(),
                    secret: false,
                },
            );
        }

        let text = toml::to_string(&environment).expect("the environment is serialisable");
        let alpha = text.find("[variables.alpha]").expect("alpha is present");
        let middle = text.find("[variables.middle]").expect("middle is present");
        let zulu = text.find("[variables.zulu]").expect("zulu is present");

        assert!(alpha < middle && middle < zulu);
    }

    #[test]
    fn environment_document_round_trips_through_toml() {
        let mut environment = EnvironmentDoc {
            id: "env_prod".to_string(),
            name: "Production".to_string(),
            ..EnvironmentDoc::default()
        };
        environment.variables.insert(
            "TOKEN".to_string(),
            EnvVariableDoc {
                value: "abc".to_string(),
                secret: true,
            },
        );

        let text = toml::to_string(&environment).expect("the environment is serialisable");
        let decoded: EnvironmentDoc =
            toml::from_str(&text).expect("the environment is deserialisable");

        assert_eq!(decoded, environment);
    }
}

/// req-0001 · RF-004 · RN-012 · CA-011 — Stores an environment in one TOML
/// file. Secret variables keep their `secret` flag verbatim.
pub fn save_environment_doc(
    file_path: &std::path::Path,
    environment: &EnvironmentDoc,
) -> Result<(), SaveDocError> {
    use crate::storage::{is_safe_stem, write_atomic_file};

    let slug = file_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if !is_safe_stem(slug) {
        return Err(SaveDocError::InvalidTargetPath {
            path: file_path.to_string_lossy().into_owned(),
        });
    }

    let serialized = toml::to_string_pretty(environment)?;
    write_atomic_file(file_path, &serialized)
}

#[cfg(test)]
mod storage_tests {
    use super::*;
    use crate::storage::{environment_file_path, test_support::TempDir, write_atomic_file};
    use std::path::{Path, PathBuf};

    fn files_under(directory: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(directory).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(files_under(&path));
            } else {
                files.push(path);
            }
        }
        files.sort();
        files
    }

    fn environment(id: &str) -> EnvironmentDoc {
        let mut document = EnvironmentDoc {
            schema_version: crate::SCHEMA_VERSION,
            id: id.to_owned(),
            name: id.to_owned(),
            ..EnvironmentDoc::default()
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

    #[test]
    fn rn_012_the_secret_flag_survives_a_store_and_reload() {
        let directory = TempDir::new();
        let target = environment_file_path(&directory.path, "dev");
        save_environment_doc(&target, &environment("env_dev")).expect("the environment is saved");

        let stored: EnvironmentDoc =
            toml::from_str(&std::fs::read_to_string(&target).unwrap()).unwrap();
        assert!(stored.variables["API_KEY"].secret);
        assert_eq!(stored.variables["API_KEY"].value, "top-secret");
        assert!(!stored.variables["BASE_URL"].secret);
    }

    #[test]
    fn ca_011_saving_one_environment_rewrites_only_its_own_file() {
        let directory = TempDir::new();
        let root = &directory.path;
        let target = environment_file_path(root, "dev");
        let sibling = environment_file_path(root, "prod");
        let collection = root.join("collections/orders.toml");
        let workspace = root.join("workspace.toml");
        for path in [&target, &sibling, &collection, &workspace] {
            write_atomic_file(path, "untouched = true\n").unwrap();
        }
        let before: Vec<(PathBuf, Vec<u8>)> = files_under(root)
            .into_iter()
            .map(|path| (path.clone(), std::fs::read(&path).unwrap()))
            .collect();

        save_environment_doc(&target, &environment("env_dev")).expect("the environment is saved");

        for (path, bytes) in before {
            if path == target {
                continue;
            }
            assert_eq!(
                std::fs::read(&path).unwrap(),
                bytes,
                "{} changed",
                path.display()
            );
        }
        assert!(files_under(root)
            .iter()
            .all(|path| !path.to_string_lossy().ends_with(".tmp")));
    }

    #[cfg(unix)]
    #[test]
    fn rn_012_an_environment_file_is_private() {
        use std::os::unix::fs::PermissionsExt;

        let directory = TempDir::new();
        let target = environment_file_path(&directory.path, "dev");
        save_environment_doc(&target, &environment("env_dev")).expect("the environment is saved");
        assert_eq!(
            std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
