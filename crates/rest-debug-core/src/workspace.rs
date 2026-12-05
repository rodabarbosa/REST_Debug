//! req-0001 · RF-002 · RN-005 · RN-006 · RN-007 · RN-014 · CA-002 · CA-014 — Workspace document.
//!
//! A workspace owns its collection and environment documents; loading one
//! never exposes another workspace's documents (RN-007). The loaded result is
//! the object returned to the shell and carries the `LoadedWorkspace`
//! discriminator of the command contract.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub use crate::error::{WorkspaceAddError, WorkspaceSessionError};

use crate::collection::CollectionDoc;
use crate::config::{self, AppConfig, WorkspaceRef};
use crate::environment::{save_environment_doc, EnvVariableDoc, EnvironmentDoc};
use crate::storage::{self, read_toml_files, slugify, write_atomic_file};

/// req-0001 · RN-004 — One address typed in a form before it is committed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndpointDraft {
    /// Display name of the endpoint.
    pub label: String,
    /// Absolute `http` or `https` address.
    pub base_url: String,
}

/// req-0001 · RF-002 · RN-005 · RN-006 · CA-002 — Input of `add_workspace`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewWorkspaceInput {
    /// Display name of the new workspace.
    pub name: String,
    /// Optional description.
    pub description: String,
    /// Registered addresses of the new workspace.
    pub endpoints: Vec<EndpointDraft>,
    /// Display name of the initial environment.
    pub initial_env_name: String,
    /// Value of the initial base-URL variable, when supplied.
    pub initial_base_url: Option<String>,
    /// Version-control configuration.
    pub git_config: GitConfig,
    /// Whether the new workspace becomes the active one.
    pub set_as_active: bool,
}

impl NewWorkspaceInput {
    /// req-0001 · RF-002 · RN-005 — Converts the first-run state into the
    /// input of a later "add workspace" operation.
    pub fn from_wizard(state: &crate::wizard::WizardState) -> Self {
        Self {
            name: state.workspace_name.clone(),
            description: state.workspace_description.clone(),
            endpoints: state.endpoints.clone(),
            initial_env_name: state.initial_env_name.clone(),
            initial_base_url: None,
            git_config: GitConfig {
                enabled: state.git_mode != crate::wizard::GitWizardMode::Skip,
                auto_init: state.git_mode == crate::wizard::GitWizardMode::InitNewRepo,
                remote_name: None,
                remote_url: None,
                branch: if state.git_branch.trim().is_empty() {
                    None
                } else {
                    Some(state.git_branch.trim().to_owned())
                },
            },
            set_as_active: true,
        }
    }
}

/// req-0001 · RF-002 · RN-005 — Generates a unique id, slug and relative
/// folder for a display name, suffixing an index on collision.
pub fn unique_workspace_identity(
    name: &str,
    existing: &[WorkspaceRef],
) -> (String, String, String) {
    let base = {
        let slug = slugify(name);
        if slug.is_empty() {
            "workspace".to_owned()
        } else {
            slug
        }
    };
    let mut candidate = base.clone();
    let mut index = 2;
    loop {
        let id = format!("ws_{}", candidate.replace('-', "_"));
        let path = format!("workspaces/{candidate}");
        let taken = existing
            .iter()
            .any(|entry| entry.id == id || entry.path == path);
        if !taken {
            return (id, candidate, path);
        }
        candidate = format!("{base}-{index}");
        index += 1;
    }
}

/// req-0001 · RF-002 · RN-005 · RN-006 · CA-002 — Adds one workspace without
/// changing any existing entry, document or folder.
pub fn add_workspace_to_config(
    root_dir: &Path,
    input: NewWorkspaceInput,
) -> Result<(AppConfig, WorkspaceRef), WorkspaceAddError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(WorkspaceAddError::EmptyName);
    }
    for endpoint in &input.endpoints {
        let url = endpoint.base_url.trim();
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(WorkspaceAddError::InvalidEndpointUrl {
                url: endpoint.base_url.clone(),
            });
        }
    }
    if let Some(url) = input.initial_base_url.as_deref() {
        let url = url.trim();
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(WorkspaceAddError::InvalidEndpointUrl {
                url: url.to_owned(),
            });
        }
    }
    // req-0002 · RF-022 · RN-027 · CA-017 — A remote with embedded credentials
    // would be persisted in `workspace.toml`; refuse it before any write. The
    // wizard applies the same rule through `has_embedded_credentials`.
    if let Some(remote) = input.git_config.remote_url.as_deref() {
        if crate::wizard::has_embedded_credentials(remote) {
            return Err(WorkspaceAddError::InvalidGitRemoteCredentials {
                url: remote.to_owned(),
            });
        }
    }

    let mut config = if config::config_file_path(root_dir).exists() {
        config::load_app_config(root_dir)?
    } else {
        AppConfig::default()
    };
    let (id, _slug, relative_path) = unique_workspace_identity(name, &config.workspaces);
    let workspace_root = root_dir.join(&relative_path);
    fs::create_dir_all(workspace_root.join("collections"))?;
    fs::create_dir_all(workspace_root.join("environments"))?;

    let endpoints: Vec<EndpointEntry> = input
        .endpoints
        .iter()
        .enumerate()
        .map(|(index, endpoint)| EndpointEntry {
            id: format!("ep_{}", index + 1),
            label: endpoint.label.clone(),
            base_url: endpoint.base_url.trim().to_owned(),
        })
        .collect();

    let env_name = {
        let value = input.initial_env_name.trim();
        if value.is_empty() {
            "Dev".to_owned()
        } else {
            value.to_owned()
        }
    };
    let env_slug = {
        let value = slugify(&env_name);
        if value.is_empty() {
            "dev".to_owned()
        } else {
            value
        }
    };
    let default_url = input
        .initial_base_url
        .clone()
        .or_else(|| endpoints.first().map(|endpoint| endpoint.base_url.clone()))
        .unwrap_or_else(|| "http://localhost:8080".to_owned());
    let mut variables = BTreeMap::new();
    variables.insert(
        "BASE_URL".to_owned(),
        EnvVariableDoc {
            value: default_url,
            secret: false,
        },
    );
    let environment = EnvironmentDoc {
        schema_version: crate::SCHEMA_VERSION,
        id: format!("env_{}", env_slug.replace('-', "_")),
        name: env_name,
        variables,
    };
    save_environment_doc(
        &storage::environment_file_path(&workspace_root, &env_slug),
        &environment,
    )
    .map_err(config::add_error_from_save)?;

    let mut document = WorkspaceDoc {
        schema_version: crate::SCHEMA_VERSION,
        id: id.clone(),
        name: name.to_owned(),
        description: input.description.trim().to_owned(),
        default_environment: Some(env_slug),
        git: input.git_config,
        endpoints,
    };
    document.sort_endpoints();
    let serialized = toml::to_string_pretty(&document)?;
    write_atomic_file(&workspace_root.join("workspace.toml"), &serialized)
        .map_err(config::add_error_from_save)?;

    let reference = WorkspaceRef {
        id: id.clone(),
        name: name.to_owned(),
        path: relative_path,
    };
    config.workspaces.push(reference.clone());
    if input.set_as_active {
        config.app.active_workspace_id = Some(id);
    }
    config::save_app_config(root_dir, &config)?;
    Ok((config, reference))
}

/// req-0001 · RF-002 · RN-006 · CA-002 — Persists the selected workspace and
/// returns the updated configuration.
pub fn set_active_workspace(
    root_dir: &Path,
    workspace_id: &str,
) -> Result<AppConfig, WorkspaceSessionError> {
    let path = config::config_file_path(root_dir);
    let raw = fs::read_to_string(&path)?;
    let mut config: AppConfig = toml::from_str(&raw)?;
    if !config
        .workspaces
        .iter()
        .any(|entry| entry.id == workspace_id)
    {
        return Err(WorkspaceSessionError::WorkspaceNotFound {
            id: workspace_id.to_owned(),
        });
    }
    config.app.active_workspace_id = Some(workspace_id.to_owned());
    config::write_app_config(root_dir, &config)?;
    Ok(config)
}

/// req-0001 · RF-002 · RN-007 — Resolves the folder of a workspace reference.
pub fn resolve_workspace_dir(root_dir: &Path, reference: &WorkspaceRef) -> PathBuf {
    let path = PathBuf::from(&reference.path);
    if path.is_absolute() {
        path
    } else {
        root_dir.join(path)
    }
}

/// req-0001 · RF-002 · RN-007 · CA-014 — Loads exactly one workspace: its
/// document, its collections and its environments, never a sibling's.
pub fn load_workspace_by_id(
    root_dir: &Path,
    config: &AppConfig,
    workspace_id: &str,
) -> Result<LoadedWorkspace, WorkspaceSessionError> {
    let reference = config
        .workspaces
        .iter()
        .find(|entry| entry.id == workspace_id)
        .cloned()
        .ok_or_else(|| WorkspaceSessionError::WorkspaceNotFound {
            id: workspace_id.to_owned(),
        })?;

    let relative = Path::new(&reference.path);
    let workspace_root = if relative.is_absolute() {
        resolve_workspace_dir(root_dir, &reference)
    } else {
        storage::contained_path(root_dir, relative).map_err(config::session_error_from_save)?
    };

    let document_path = workspace_root.join("workspace.toml");
    let raw = fs::read_to_string(&document_path)?;
    let mut document: WorkspaceDoc = toml::from_str(&raw)?;
    document.sort_endpoints();

    let mut warnings = Vec::new();
    let mut collections = BTreeMap::new();
    for (_, mut collection) in
        read_toml_files::<CollectionDoc>(&workspace_root.join("collections"), &mut warnings)
    {
        collection.sort_requests();
        collections.insert(collection.id.clone(), collection);
    }

    let environments: BTreeMap<String, EnvironmentDoc> =
        read_toml_files::<EnvironmentDoc>(&workspace_root.join("environments"), &mut warnings)
            .into_iter()
            .collect();

    let active_environment_slug = document
        .default_environment
        .clone()
        .filter(|slug| environments.contains_key(slug))
        .or_else(|| environments.keys().next().cloned());

    Ok(LoadedWorkspace {
        reference,
        root_path: workspace_root.to_string_lossy().into_owned(),
        doc: document,
        collections,
        environments,
        active_environment_slug,
        warnings,
    })
}

/// req-0001 · RF-002 · RN-006 — Loads the workspace marked active in
/// `config.toml`.
pub fn load_active_workspace(
    root_dir: &Path,
    config: &AppConfig,
) -> Result<LoadedWorkspace, WorkspaceSessionError> {
    let active = config
        .app
        .active_workspace_id
        .as_deref()
        .ok_or(WorkspaceSessionError::NoActiveWorkspace)?;
    load_workspace_by_id(root_dir, config, active)
}

/// req-0001 · RF-002 · RN-006 · RN-007 · CA-002 · CA-014 — Selects a workspace
/// and loads it, replacing the previous result in full.
pub fn switch_workspace(
    root_dir: &Path,
    target_workspace_id: &str,
) -> Result<(AppConfig, LoadedWorkspace), WorkspaceSessionError> {
    let config = set_active_workspace(root_dir, target_workspace_id)?;
    let loaded = load_workspace_by_id(root_dir, &config, target_workspace_id)?;
    Ok((config, loaded))
}

/// The `[git]` table of a workspace (RN-019, RN-020).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GitConfig {
    /// Whether version control is enabled for this workspace.
    #[serde(default)]
    pub enabled: bool,
    /// Whether a repository is created when one is missing.
    #[serde(default)]
    pub auto_init: bool,
    /// Name of the remote; `origin` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_name: Option<String>,
    /// URL of the remote; sensitive and excluded from committed files (RN-020).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_url: Option<String>,
    /// Working branch; `main` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

impl GitConfig {
    /// Remote name used when the document omits one.
    pub const DEFAULT_REMOTE_NAME: &'static str = "origin";
    /// Branch used when the document omits one.
    pub const DEFAULT_BRANCH: &'static str = "main";

    /// Effective remote name, including the documented default.
    pub fn effective_remote_name(&self) -> &str {
        self.remote_name
            .as_deref()
            .unwrap_or(Self::DEFAULT_REMOTE_NAME)
    }

    /// Effective branch, including the documented default.
    pub fn effective_branch(&self) -> &str {
        self.branch.as_deref().unwrap_or(Self::DEFAULT_BRANCH)
    }
}

/// One entry of `[[endpoints]]` (RN-004).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndpointEntry {
    /// Stable identifier, prefixed with `ep_` and numbered from one.
    pub id: String,
    /// Display name of the endpoint.
    pub label: String,
    /// Absolute `http` or `https` address.
    pub base_url: String,
}

/// The `workspace.toml` document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceDoc {
    /// Version marker of the document.
    #[serde(default = "crate::schema_version_default")]
    pub schema_version: u32,
    /// Stable identifier, prefixed with `ws_` (RN-005).
    pub id: String,
    /// Display name of the workspace.
    pub name: String,
    /// Optional description of the workspace.
    #[serde(default)]
    pub description: String,
    /// Slug of the environment selected when the workspace opens (RN-006).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_environment: Option<String>,
    /// Version-control configuration.
    #[serde(default)]
    pub git: GitConfig,
    /// Endpoints, sorted by identifier when loaded (RN-004).
    #[serde(default)]
    pub endpoints: Vec<EndpointEntry>,
}

impl WorkspaceDoc {
    /// Sorts endpoints by their stable identifier (RN-004).
    pub fn sort_endpoints(&mut self) {
        self.endpoints.sort_by(|left, right| left.id.cmp(&right.id));
    }
}

/// One warning raised while loading a sibling document (RN-009).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceWarning {
    /// Path of the document that could not be loaded.
    pub path: String,
    /// Reason the document was skipped.
    pub message: String,
}

/// Everything the shell needs after opening one workspace (CA-014).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LoadedWorkspace {
    /// Entry of `config.toml` that identified the workspace.
    pub reference: WorkspaceRef,
    /// Root folder of the workspace on disk.
    pub root_path: String,
    /// The parsed `workspace.toml`.
    pub doc: WorkspaceDoc,
    /// Collections owned by this workspace, keyed by slug.
    pub collections: BTreeMap<String, CollectionDoc>,
    /// Environments owned by this workspace, keyed by slug.
    pub environments: BTreeMap<String, EnvironmentDoc>,
    /// Slug of the active environment, when one is selected.
    pub active_environment_slug: Option<String>,
    /// Warnings collected from malformed sibling documents.
    pub warnings: Vec<WorkspaceWarning>,
}

impl Serialize for LoadedWorkspace {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(Serialize)]
        struct Tagged<'a> {
            kind: &'static str,
            reference: &'a WorkspaceRef,
            root_path: &'a str,
            doc: &'a WorkspaceDoc,
            collections: &'a BTreeMap<String, CollectionDoc>,
            environments: &'a BTreeMap<String, EnvironmentDoc>,
            active_environment_slug: &'a Option<String>,
            warnings: &'a [WorkspaceWarning],
        }

        Tagged {
            kind: "LoadedWorkspace",
            reference: &self.reference,
            root_path: &self.root_path,
            doc: &self.doc,
            collections: &self.collections,
            environments: &self.environments,
            active_environment_slug: &self.active_environment_slug,
            warnings: &self.warnings,
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> WorkspaceDoc {
        WorkspaceDoc {
            schema_version: crate::SCHEMA_VERSION,
            id: "ws_one".to_string(),
            name: "One".to_string(),
            description: String::new(),
            default_environment: None,
            git: GitConfig::default(),
            endpoints: Vec::new(),
        }
    }

    #[test]
    fn rn_005_workspace_identity_survives_a_rename() {
        let mut document = workspace();
        document.name = "Renamed".to_string();

        let text = toml::to_string(&document).expect("the workspace is serialisable");
        let decoded: WorkspaceDoc = toml::from_str(&text).expect("the workspace is deserialisable");

        assert_eq!(decoded.id, "ws_one");
        assert_eq!(decoded.name, "Renamed");
    }

    #[test]
    fn git_configuration_falls_back_to_the_default_remote_and_branch() {
        let defaults = GitConfig::default();
        assert_eq!(defaults.effective_remote_name(), "origin");
        assert_eq!(defaults.effective_branch(), "main");

        let configured = GitConfig {
            remote_name: Some("upstream".to_string()),
            branch: Some("develop".to_string()),
            ..GitConfig::default()
        };
        assert_eq!(configured.effective_remote_name(), "upstream");
        assert_eq!(configured.effective_branch(), "develop");
    }

    #[test]
    fn ca_014_loaded_workspace_exposes_only_its_own_documents() {
        let mut collections = BTreeMap::new();
        collections.insert(
            "main".to_string(),
            CollectionDoc {
                schema_version: crate::SCHEMA_VERSION,
                id: "col_main".to_string(),
                name: "Main".to_string(),
                description: String::new(),
                requests: Vec::new(),
            },
        );
        let mut environments = BTreeMap::new();
        environments.insert(
            "dev".to_string(),
            EnvironmentDoc {
                schema_version: crate::SCHEMA_VERSION,
                id: "env_dev".to_string(),
                name: "Development".to_string(),
                variables: BTreeMap::new(),
            },
        );

        let loaded = LoadedWorkspace {
            reference: WorkspaceRef {
                id: "ws_one".to_string(),
                name: "One".to_string(),
                path: "workspaces/one".to_string(),
            },
            root_path: "/data/workspaces/one".to_string(),
            doc: workspace(),
            collections,
            environments,
            active_environment_slug: Some("dev".to_string()),
            warnings: Vec::new(),
        };

        let json = serde_json::to_value(&loaded).expect("the result is serialisable");
        assert_eq!(json["kind"], "LoadedWorkspace");
        assert_eq!(json["reference"]["id"], "ws_one");
        assert_eq!(
            json["collections"]
                .as_object()
                .expect("collections is an object")
                .len(),
            1
        );
        assert_eq!(
            json["environments"]
                .as_object()
                .expect("environments is an object")
                .len(),
            1
        );
        assert!(json["collections"].get("other").is_none());
        assert_eq!(json["active_environment_slug"], "dev");
    }

    #[test]
    fn workspace_document_round_trips_through_toml() {
        let mut document = workspace();
        document.git.enabled = true;
        document.git.remote_url = Some("https://example.test/repo.git".to_string());
        document.default_environment = Some("dev".to_string());
        document.endpoints.push(EndpointEntry {
            id: "ep_1".to_string(),
            label: "Local".to_string(),
            base_url: "http://localhost:8080".to_string(),
        });

        let text = toml::to_string(&document).expect("the workspace is serialisable");
        let decoded: WorkspaceDoc = toml::from_str(&text).expect("the workspace is deserialisable");

        assert_eq!(decoded, document);
    }

    use crate::collection::{save_collection_doc, CollectionDoc, RequestBody};
    use crate::config::{save_app_config, AppSettings, Theme, DEFAULT_REQUEST_TIMEOUT_SECS};
    use crate::environment::{save_environment_doc, EnvVariableDoc};
    use crate::storage::{collection_file_path, environment_file_path, test_support::TempDir};

    fn new_workspace(name: &str, marker: &str) -> NewWorkspaceInput {
        NewWorkspaceInput {
            name: name.to_owned(),
            description: String::new(),
            endpoints: vec![EndpointDraft {
                label: "Local".to_owned(),
                base_url: format!("http://localhost/{marker}"),
            }],
            initial_env_name: "Dev".to_owned(),
            initial_base_url: None,
            git_config: GitConfig::default(),
            set_as_active: true,
        }
    }

    fn collection(id: &str) -> CollectionDoc {
        CollectionDoc {
            schema_version: crate::SCHEMA_VERSION,
            id: id.to_owned(),
            name: id.to_owned(),
            description: String::new(),
            requests: Vec::new(),
        }
    }

    #[test]
    fn rn_005_adding_a_workspace_never_alters_the_existing_ones() {
        let directory = TempDir::new();
        let mut config = AppConfig {
            app: AppSettings {
                theme: Theme::Light,
                ..AppSettings::default()
            },
            ..AppConfig::default()
        };
        config.workspaces.push(WorkspaceRef {
            id: "ws_alpha".to_owned(),
            name: "Alpha".to_owned(),
            path: "workspaces/alpha".to_owned(),
        });
        config.app.active_workspace_id = Some("ws_alpha".to_owned());
        save_app_config(&directory.path, &config).expect("the first config is saved");

        let (updated, added) =
            add_workspace_to_config(&directory.path, new_workspace("Beta", "beta"))
                .expect("the workspace is added");

        assert_eq!(updated.workspaces.len(), 2);
        assert_eq!(updated.workspaces[0], config.workspaces[0]);
        assert_eq!(updated.workspaces[1], added);
        assert_eq!(updated.app.theme, Theme::Light);
        assert_eq!(
            updated.app.request_timeout_secs,
            DEFAULT_REQUEST_TIMEOUT_SECS
        );
        assert!(directory.join("config.toml").exists());
        assert!(directory.join("workspaces/beta/workspace.toml").exists());
    }

    #[test]
    fn rn_006_the_active_workspace_is_persisted_and_restored() {
        let directory = TempDir::new();
        let (config, alpha) = add_workspace_to_config(&directory.path, new_workspace("Alpha", "a"))
            .expect("the first workspace is added");
        assert_eq!(
            config.app.active_workspace_id.as_deref(),
            Some(alpha.id.as_str())
        );
        let (_, beta) = add_workspace_to_config(&directory.path, new_workspace("Beta", "b"))
            .expect("the second workspace is added");

        let (_config, loaded) = switch_workspace(&directory.path, &alpha.id)
            .expect("the first workspace is switched to");
        let on_disk = config::load_app_config(&directory.path).expect("the config is reloaded");
        assert_eq!(
            on_disk.app.active_workspace_id.as_deref(),
            Some(alpha.id.as_str())
        );
        assert_eq!(loaded.reference.id, alpha.id);
        assert_ne!(loaded.reference.id, beta.id);

        let restored = load_active_workspace(&directory.path, &on_disk)
            .expect("the active workspace is restored");
        assert_eq!(restored.reference.id, alpha.id);
    }

    #[test]
    fn rn_007_ca_014_switching_exposes_only_the_current_documents() {
        let directory = TempDir::new();
        let (_, alpha) = add_workspace_to_config(&directory.path, new_workspace("Alpha", "a"))
            .expect("the first workspace is added");
        let (_, beta) = add_workspace_to_config(&directory.path, new_workspace("Beta", "b"))
            .expect("the second workspace is added");
        let config = config::load_app_config(&directory.path).expect("the config is reloaded");

        let alpha_root = directory.path.join(&alpha.path);
        let beta_root = directory.path.join(&beta.path);
        save_collection_doc(
            &collection_file_path(&alpha_root, "alpha_only"),
            &collection("col_alpha"),
        )
        .expect("the alpha collection is saved");
        save_collection_doc(
            &collection_file_path(&beta_root, "beta_only"),
            &collection("col_beta"),
        )
        .expect("the beta collection is saved");
        let mut extra = EnvironmentDoc {
            id: "env_alpha_prod".to_owned(),
            name: "Production".to_owned(),
            ..EnvironmentDoc::default()
        };
        extra.variables.insert(
            "TOKEN".to_owned(),
            EnvVariableDoc {
                value: "secret".to_owned(),
                secret: true,
            },
        );
        save_environment_doc(&environment_file_path(&alpha_root, "prod"), &extra)
            .expect("the alpha environment is saved");

        let (_, loaded_alpha) = switch_workspace(&directory.path, &alpha.id)
            .expect("the first workspace is switched to");
        assert_eq!(loaded_alpha.collections.len(), 1);
        assert!(loaded_alpha.collections.contains_key("col_alpha"));
        assert!(!loaded_alpha.collections.contains_key("col_beta"));
        assert!(loaded_alpha.environments.contains_key("prod"));
        assert_eq!(loaded_alpha.reference.id, alpha.id);

        let (_, loaded_beta) = switch_workspace(&directory.path, &beta.id)
            .expect("the second workspace is switched to");
        assert_eq!(loaded_beta.collections.len(), 1);
        assert!(loaded_beta.collections.contains_key("col_beta"));
        assert!(!loaded_beta.collections.contains_key("col_alpha"));
        assert!(!loaded_beta.environments.contains_key("prod"));
        assert_eq!(loaded_beta.reference.id, beta.id);
        assert_eq!(config.workspaces.len(), 2);
    }

    #[test]
    fn ca_002_workspace_documents_use_the_documented_layout() {
        let directory = TempDir::new();
        let (_, reference) =
            add_workspace_to_config(&directory.path, new_workspace("My Workspace", "x"))
                .expect("the workspace is added");

        assert_eq!(reference.path, "workspaces/my-workspace");
        let root = directory.path.join(&reference.path);
        assert!(root.join("workspace.toml").exists());
        assert!(root.join("collections").is_dir());
        assert!(root.join("environments").is_dir());
        assert!(root.join("environments/dev.toml").exists());
        assert!(directory.join("config.toml").exists());
        let loaded = load_workspace_by_id(
            &directory.path,
            &config::load_app_config(&directory.path).unwrap(),
            &reference.id,
        )
        .expect("the workspace is loaded");
        assert_eq!(loaded.doc.default_environment.as_deref(), Some("dev"));
        assert_eq!(loaded.active_environment_slug.as_deref(), Some("dev"));
    }

    #[test]
    fn rn_004_endpoints_are_sorted_when_the_workspace_is_loaded() {
        let directory = TempDir::new();
        let (_, reference) = add_workspace_to_config(&directory.path, new_workspace("Sorted", "s"))
            .expect("the workspace is added");
        let mut document = workspace();
        document.id = reference.id.clone();
        document.endpoints = vec![
            EndpointEntry {
                id: "ep_2".to_owned(),
                label: "Second".to_owned(),
                base_url: "https://example.test/2".to_owned(),
            },
            EndpointEntry {
                id: "ep_1".to_owned(),
                label: "First".to_owned(),
                base_url: "http://example.test/1".to_owned(),
            },
        ];
        let root = directory.path.join(&reference.path);
        fs::write(
            root.join("workspace.toml"),
            toml::to_string_pretty(&document).expect("the document is serialisable"),
        )
        .expect("the document is written");

        let config = config::load_app_config(&directory.path).expect("the config is loaded");
        let loaded = load_workspace_by_id(&directory.path, &config, &reference.id)
            .expect("the workspace is loaded");
        assert_eq!(loaded.doc.endpoints[0].id, "ep_1");
        assert_eq!(loaded.doc.endpoints[1].id, "ep_2");
    }

    #[test]
    fn rn_009_a_malformed_sibling_is_reported_and_skipped() {
        let directory = TempDir::new();
        let (_, reference) = add_workspace_to_config(&directory.path, new_workspace("Warned", "w"))
            .expect("the workspace is added");
        let root = directory.path.join(&reference.path);
        save_collection_doc(
            &collection_file_path(&root, "good"),
            &collection("col_good"),
        )
        .expect("the collection is saved");
        fs::write(root.join("collections/broken.toml"), "= not toml =")
            .expect("the broken document is written");

        let config = config::load_app_config(&directory.path).expect("the config is loaded");
        let loaded = load_workspace_by_id(&directory.path, &config, &reference.id)
            .expect("the workspace is loaded");
        assert_eq!(loaded.collections.len(), 1);
        assert!(loaded.collections.contains_key("col_good"));
        assert!(loaded
            .warnings
            .iter()
            .any(|warning| warning.path == "broken.toml"));
    }

    #[test]
    fn rn_011_an_empty_collection_has_a_deterministic_document() {
        let document = collection("col_empty");
        let text = toml::to_string_pretty(&document).expect("the collection is serialisable");
        let decoded: CollectionDoc = toml::from_str(&text).expect("the document is parsed");
        assert_eq!(decoded, document);
        assert!(decoded.requests.is_empty());
        assert_eq!(
            decoded.requests.first().map(|_| RequestBody::default()),
            None
        );
    }
}
