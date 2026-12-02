//! req-0001 · RF-002 · RF-006 · RF-007 · RF-008 · RN-006 · RN-014 · RN-017 · RN-022 — Shared shell state.
//!
//! The state owns the data root chosen by the first-run wizard, the in-memory
//! activity trail, the appearance, the HTTP client and the runner controller.
//! Every mutable field sits behind a lock so Tauri can invoke commands from
//! several threads without data races. No secret is stored here: sensitive
//! values are masked by the core before they reach the trail.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rest_debug_core::config::{load_app_config, save_app_config, AppConfig, Theme};
use rest_debug_core::debug::DebugEvent;
use rest_debug_core::runner::RunnerController;

use crate::commands::ShellError;

/// req-0001 · RF-001 · RN-001 — Name of the per-user file that points to the
/// data root chosen in the first-run wizard.
const DATA_ROOT_POINTER: &str = "rest-debug/data-root";

/// req-0001 · RF-001 · RN-001 — Location of the per-user data-root pointer.
fn pointer_path() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .map(|base| base.join(DATA_ROOT_POINTER))
}

/// req-0001 · RF-001 · RN-001 — Reads the data root chosen in a previous run.
fn read_data_root() -> Option<PathBuf> {
    let path = pointer_path()?;
    let value = fs::read_to_string(path).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| PathBuf::from(value))
}

/// req-0001 · RF-002 · RN-006 — Persists the chosen data root after the wizard.
pub fn persist_data_root(root: &Path) -> Result<(), ShellError> {
    let path = pointer_path().ok_or_else(|| {
        ShellError::new("io", "the per-user configuration location is not available")
    })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            ShellError::new(
                "io",
                format!("the configuration folder could not be created: {error}"),
            )
        })?;
    }
    fs::write(&path, root.to_string_lossy().as_bytes()).map_err(|error| {
        ShellError::new(
            "io",
            format!("the chosen data root could not be stored: {error}"),
        )
    })
}

/// req-0001 · RF-002 · RF-006 · RF-007 · RF-008 · RN-006 · RN-014 · RN-017 · RN-022 —
/// State shared by every command of the shell.
pub struct AppState {
    root: Mutex<Option<PathBuf>>,
    active_environment: Mutex<Option<String>>,
    theme: Mutex<Theme>,
    trail: Mutex<Vec<DebugEvent>>,
    runner: Mutex<RunnerController>,
    client: reqwest::Client,
}

impl AppState {
    /// req-0001 · RF-002 · RN-014 — Builds the state from the persisted data root.
    pub fn new() -> Self {
        let root = read_data_root();
        let theme = root
            .as_deref()
            .and_then(|root| load_app_config(root).ok())
            .map(|config| config.app.theme)
            .unwrap_or_default();
        Self::with_root(root, theme)
    }

    /// req-0001 · RF-002 · RN-014 — Builds the state with an explicit root and
    /// appearance; used by the shell tests and by the first-run command.
    pub fn with_root(root: Option<PathBuf>, theme: Theme) -> Self {
        Self {
            root: Mutex::new(root),
            active_environment: Mutex::new(None),
            theme: Mutex::new(theme),
            trail: Mutex::new(Vec::new()),
            runner: Mutex::new(RunnerController::new()),
            client: reqwest::Client::new(),
        }
    }

    /// req-0001 · RF-002 · RN-001 — Chosen data root, absent on the first run.
    pub fn root(&self) -> Option<PathBuf> {
        self.root
            .lock()
            .expect("data-root lock is poisoned")
            .clone()
    }

    /// req-0001 · RF-002 · RN-006 — Chooses the data root for this session.
    pub fn set_root(&self, root: PathBuf) {
        *self.root.lock().expect("data-root lock is poisoned") = Some(root);
    }

    /// req-0001 · RF-002 · RN-006 — Appearance selection of this session.
    pub fn theme(&self) -> Theme {
        *self.theme.lock().expect("theme lock is poisoned")
    }

    /// req-0001 · RF-004 · RN-006 — Environment selected for this session.
    pub fn active_environment(&self) -> Option<String> {
        self.active_environment
            .lock()
            .expect("environment lock is poisoned")
            .clone()
    }

    /// req-0001 · RF-004 · RN-006 — Selects the environment for this session.
    pub fn set_active_environment(&self, slug: String) {
        *self
            .active_environment
            .lock()
            .expect("environment lock is poisoned") = Some(slug);
    }

    /// req-0001 · RF-007 · RN-017 — Snapshot of the session activity trail.
    pub fn trail(&self) -> Vec<DebugEvent> {
        self.trail.lock().expect("trail lock is poisoned").clone()
    }

    /// req-0001 · RF-007 · RN-017 — Adds one exchange to the session trail.
    pub fn record(&self, events: impl IntoIterator<Item = DebugEvent>) {
        self.trail
            .lock()
            .expect("trail lock is poisoned")
            .extend(events);
    }

    /// req-0001 · RF-007 · RN-017 — Empties the session activity trail.
    pub fn clear_trail(&self) {
        self.trail.lock().expect("trail lock is poisoned").clear();
    }

    /// req-0001 · RF-006 · RN-014 — Runner controller used to keep the HTTP
    /// work off the interface thread.
    pub fn runner(&self) -> &Mutex<RunnerController> {
        &self.runner
    }

    /// req-0001 · RF-006 · RN-014 — Shared transport for outgoing requests.
    pub fn client(&self) -> reqwest::Client {
        self.client.clone()
    }

    /// req-0001 · RF-002 · RN-006 — Stores the appearance in `config.toml`.
    pub fn set_theme(&self, theme: Theme) {
        *self.theme.lock().expect("theme lock is poisoned") = theme;
        if let Some(root) = self.root() {
            if let Ok(mut config) = load_app_config(&root) {
                config.app.theme = theme;
                let _ = save_app_config(&root, &config);
            }
        }
    }

    /// req-0001 · RF-002 · RN-006 — Reads the configuration from disk.
    pub fn config(&self) -> Result<(PathBuf, AppConfig), ShellError> {
        let root = self.root().ok_or_else(|| {
            ShellError::new(
                "root_dir_missing",
                "the first-run wizard has not chosen a data root",
            )
        })?;
        let config =
            load_app_config(&root).map_err(|error| crate::commands::core_error(error, &root))?;
        Ok((root, config))
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rn_017_the_trail_starts_empty_and_can_be_drained() {
        let state = AppState::with_root(None, Theme::Dark);
        assert!(state.trail().is_empty());

        state.record([rest_debug_core::debug::DebugEvent::Out {
            timestamp_ms: 1,
            method: "GET".to_owned(),
            url: "http://localhost/users".to_owned(),
            headers: std::collections::BTreeMap::new(),
            body: String::new(),
        }]);
        assert_eq!(state.trail().len(), 1);

        state.clear_trail();
        assert!(state.trail().is_empty());
    }

    #[test]
    fn rf_002_a_root_can_be_set_after_the_first_run() {
        let state = AppState::with_root(None, Theme::System);
        assert!(state.root().is_none());
        state.set_root(PathBuf::from("/tmp/rest-debug-test"));
        assert_eq!(state.root(), Some(PathBuf::from("/tmp/rest-debug-test")));
    }
}
