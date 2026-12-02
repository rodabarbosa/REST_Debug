//! req-0001 · RF-002 · RN-005 · RN-006 · RN-012 · RN-014 · RN-022 · CA-002 — Application configuration document.
//!
//! `config.toml` holds the settings of the application and the ordered list of
//! known workspaces. Loading, saving and switching preserve every existing
//! entry (RN-005) and persist the active workspace (RN-006).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{SaveDocError, WorkspaceAddError, WorkspaceSessionError};
use crate::storage::write_atomic_file;

/// req-0001 · RF-002 · RN-005 — Deterministic location of `config.toml`.
pub fn config_file_path(root_dir: &Path) -> PathBuf {
    root_dir.join("config.toml")
}

/// req-0001 · RF-002 · RN-005 · RN-006 · CA-002 — Loads the stored
/// configuration. Existing workspaces and settings are returned unchanged.
pub fn load_app_config(root_dir: &Path) -> Result<AppConfig, WorkspaceAddError> {
    let raw = fs::read_to_string(config_file_path(root_dir))?;
    Ok(toml::from_str(&raw)?)
}

/// req-0001 · RF-002 · RN-005 · RN-006 — Writes the whole configuration with
/// the atomic primitive, so a crash never truncates the workspace list.
pub fn save_app_config(root_dir: &Path, config: &AppConfig) -> Result<(), WorkspaceAddError> {
    let serialized = toml::to_string_pretty(config)?;
    write_atomic_file(&config_file_path(root_dir), &serialized).map_err(add_error_from_save)
}

/// req-0001 · RF-002 · RN-006 — Session-facing variant of `save_app_config`.
pub(crate) fn write_app_config(
    root_dir: &Path,
    config: &AppConfig,
) -> Result<(), WorkspaceSessionError> {
    let serialized = toml::to_string_pretty(config)?;
    write_atomic_file(&config_file_path(root_dir), &serialized).map_err(session_error_from_save)
}

pub(crate) fn add_error_from_save(error: SaveDocError) -> WorkspaceAddError {
    match error {
        SaveDocError::InvalidTargetPath { path } => {
            WorkspaceAddError::Io(std::io::Error::new(std::io::ErrorKind::InvalidInput, path))
        }
        SaveDocError::Io(error) => WorkspaceAddError::Io(error),
        SaveDocError::SerializeToml(error) => WorkspaceAddError::SerializeToml(error),
    }
}

pub(crate) fn session_error_from_save(error: SaveDocError) -> WorkspaceSessionError {
    match error {
        SaveDocError::InvalidTargetPath { path } => {
            WorkspaceSessionError::Io(std::io::Error::new(std::io::ErrorKind::InvalidInput, path))
        }
        SaveDocError::Io(error) => WorkspaceSessionError::Io(error),
        SaveDocError::SerializeToml(error) => WorkspaceSessionError::TomlSerialize(error),
    }
}

/// Visual theme selected by the user (RN-022).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Always use the light palette.
    Light,
    /// Always use the dark palette: the default.
    #[default]
    Dark,
    /// Follow the palette of the operating system.
    System,
}

/// Default time limit of a request, in seconds (RN-014).
pub const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 30;

fn default_request_timeout_secs() -> u64 {
    DEFAULT_REQUEST_TIMEOUT_SECS
}

fn default_mask_secrets_in_debug() -> bool {
    true
}

/// The `[app]` table of `config.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    /// Identifier of the workspace opened on start-up (RN-006).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_workspace_id: Option<String>,
    /// Semantic palette mode (RN-022).
    #[serde(default)]
    pub theme: Theme,
    /// Time limit of a request, in seconds (RN-014).
    #[serde(default = "default_request_timeout_secs")]
    pub request_timeout_secs: u64,
    /// Whether sensitive values are masked in the activity trail (RN-012).
    #[serde(default = "default_mask_secrets_in_debug")]
    pub mask_secrets_in_debug: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            active_workspace_id: None,
            theme: Theme::Dark,
            request_timeout_secs: DEFAULT_REQUEST_TIMEOUT_SECS,
            mask_secrets_in_debug: true,
        }
    }
}

/// One entry of `[[workspaces]]`; its identifier and folder never change (RN-005).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceRef {
    /// Stable identifier, prefixed with `ws_`.
    pub id: String,
    /// Display name shown in the workspace selector.
    pub name: String,
    /// Folder path, relative to the data root or absolute.
    pub path: String,
}

/// The `config.toml` document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    /// Version marker of the document.
    #[serde(default = "crate::schema_version_default")]
    pub schema_version: u32,
    /// Application settings.
    #[serde(default)]
    pub app: AppSettings,
    /// Known workspaces, in order of creation.
    #[serde(default)]
    pub workspaces: Vec<WorkspaceRef>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: crate::SCHEMA_VERSION,
            app: AppSettings::default(),
            workspaces: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ca_002_configuration_round_trips_through_toml() {
        let config = AppConfig {
            schema_version: crate::SCHEMA_VERSION,
            app: AppSettings {
                active_workspace_id: Some("ws_1".to_string()),
                theme: Theme::System,
                request_timeout_secs: 45,
                mask_secrets_in_debug: false,
            },
            workspaces: vec![WorkspaceRef {
                id: "ws_1".to_string(),
                name: "Main".to_string(),
                path: "workspaces/main".to_string(),
            }],
        };

        let text = toml::to_string(&config).expect("the configuration is serialisable");
        let decoded: AppConfig =
            toml::from_str(&text).expect("the configuration is deserialisable");

        assert_eq!(decoded, config);
    }

    #[test]
    fn rn_022_theme_defaults_to_dark_and_accepts_the_three_modes() {
        assert_eq!(Theme::default(), Theme::Dark);
        assert_eq!(AppSettings::default().theme, Theme::Dark);

        for (text, expected) in [
            ("theme = \"light\"", Theme::Light),
            ("theme = \"dark\"", Theme::Dark),
            ("theme = \"system\"", Theme::System),
        ] {
            let settings: AppSettings = toml::from_str(text).expect("the theme is valid");
            assert_eq!(settings.theme, expected);
        }
    }

    #[test]
    fn rn_014_request_timeout_defaults_to_thirty_seconds() {
        let settings: AppSettings = toml::from_str("").expect("an empty table is valid");
        assert_eq!(settings.request_timeout_secs, DEFAULT_REQUEST_TIMEOUT_SECS);

        let custom: AppSettings =
            toml::from_str("request_timeout_secs = 5").expect("a custom timeout is valid");
        assert_eq!(custom.request_timeout_secs, 5);
    }

    #[test]
    fn rn_012_masking_is_enabled_by_default() {
        let settings: AppSettings = toml::from_str("").expect("an empty table is valid");
        assert!(settings.mask_secrets_in_debug);
    }

    #[test]
    fn deterministic_serialization_produces_identical_bytes() {
        let config = AppConfig::default();
        let first = toml::to_string(&config).expect("the configuration is serialisable");
        let second = toml::to_string(&config).expect("the configuration is serialisable");
        assert_eq!(first, second);

        let decoded: AppConfig =
            toml::from_str(&first).expect("the configuration is deserialisable");
        assert_eq!(
            toml::to_string(&decoded).expect("the configuration is serialisable"),
            first
        );
    }

    #[test]
    fn rn_005_saving_a_config_never_alters_existing_workspaces() {
        let directory = crate::storage::test_support::TempDir::new();
        let mut config = AppConfig::default();
        config.workspaces.push(WorkspaceRef {
            id: "ws_alpha".to_string(),
            name: "Alpha".to_string(),
            path: "workspaces/alpha".to_string(),
        });
        save_app_config(&directory.path, &config).expect("the configuration is saved");
        config.workspaces.push(WorkspaceRef {
            id: "ws_beta".to_string(),
            name: "Beta".to_string(),
            path: "workspaces/beta".to_string(),
        });
        save_app_config(&directory.path, &config).expect("the configuration is saved again");

        let reloaded = load_app_config(&directory.path).expect("the configuration is loaded");
        assert_eq!(reloaded.workspaces, config.workspaces);
        assert_eq!(reloaded.workspaces[0].id, "ws_alpha");
        assert_eq!(reloaded.workspaces[1].id, "ws_beta");
    }

    #[test]
    fn rn_006_the_active_workspace_survives_a_reload() {
        let directory = crate::storage::test_support::TempDir::new();
        let mut config = AppConfig::default();
        config.app.active_workspace_id = Some("ws_alpha".to_string());
        save_app_config(&directory.path, &config).expect("the configuration is saved");

        let reloaded = load_app_config(&directory.path).expect("the configuration is loaded");
        assert_eq!(
            reloaded.app.active_workspace_id.as_deref(),
            Some("ws_alpha")
        );
        assert_eq!(reloaded.app.theme, Theme::Dark);
        assert_eq!(
            reloaded.app.request_timeout_secs,
            DEFAULT_REQUEST_TIMEOUT_SECS
        );
    }

    #[test]
    fn ca_002_a_stored_config_round_trips_byte_identically() {
        let directory = crate::storage::test_support::TempDir::new();
        let config = AppConfig {
            schema_version: crate::SCHEMA_VERSION,
            app: AppSettings {
                active_workspace_id: Some("ws_alpha".to_string()),
                theme: Theme::System,
                request_timeout_secs: 45,
                mask_secrets_in_debug: false,
            },
            workspaces: vec![WorkspaceRef {
                id: "ws_alpha".to_string(),
                name: "Alpha".to_string(),
                path: "workspaces/alpha".to_string(),
            }],
        };

        save_app_config(&directory.path, &config).expect("the configuration is saved");
        let bytes = fs::read_to_string(config_file_path(&directory.path)).unwrap();
        let decoded: AppConfig = toml::from_str(&bytes).expect("the document is parsed");
        assert_eq!(decoded, config);
        assert_eq!(toml::to_string_pretty(&decoded).unwrap(), bytes);
    }
}
