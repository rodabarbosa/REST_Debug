// req-0001 · RF-001..RF-009 — Desktop entry point of the REST Debug shell.
//
// The whole lifecycle lives in the library so the acceptance tests can drive
// the application without spawning a process.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    rest_debug_shell::run()
}
