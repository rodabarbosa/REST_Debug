//! req-0001 · RF-001..RF-009 — Tauri shell of the REST Debug application.
//!
//! The shell owns the process lifecycle and exposes the domain core as the
//! command surface contracted in `docs/requirement/api/api-req-0001.md`. The
//! dependency direction is one-way: the shell depends on `rest-debug-core`,
//! the core depends on neither the shell nor the user interface.

pub mod commands;
pub mod state;

use state::AppState;

/// Builds and runs the desktop application.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap_state,
            commands::run_wizard,
            commands::list_workspaces,
            commands::add_workspace,
            commands::load_active_workspace,
            commands::switch_workspace,
            commands::set_active_workspace,
            commands::list_collections,
            commands::save_collection,
            commands::delete_collection,
            commands::list_environments,
            commands::save_environment,
            commands::delete_environment,
            commands::set_active_environment,
            commands::send_request,
            commands::get_debug_events,
            commands::clear_debug_events,
            commands::git_status,
            commands::git_commit,
            commands::git_pull,
            commands::git_push,
            commands::get_theme,
            commands::set_theme,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the REST Debug application");
}
