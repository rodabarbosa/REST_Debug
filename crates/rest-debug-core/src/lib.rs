//! req-0001 · RF-001..RF-009 — Pure domain core of the REST Debug application.
//!
//! The crate owns the domain models, the variable interpolation, the request
//! preparation, the activity trail, the shared error taxonomy and the runner
//! controller. It never depends on the desktop shell nor on the user
//! interface: the dependency direction is Svelte UI → Tauri commands → Rust
//! core, as declared in `docs/architecture-tech-stack.md`.
//!
//! Every module is one vertical slice and carries its own traceability header
//! (`req-0001 · RF-… · RN-… · CA-…`). The slices are pure domain code: they
//! hold no user-interface type and perform no I/O of their own.

pub mod collection;
pub mod config;
pub mod debug;
pub mod environment;
pub mod error;
pub mod git;
pub mod http;
pub mod interpolate;
pub mod runner;
pub mod storage;
pub mod wizard;
pub mod workspace;

pub use debug::REDACTED;

/// Version marker carried by every persisted document.
pub const SCHEMA_VERSION: u32 = 1;

/// Default value of the `schema_version` marker of a persisted document.
///
/// Documents written by an older version of the application keep loading
/// because the marker falls back to the current version.
pub(crate) fn schema_version_default() -> u32 {
    SCHEMA_VERSION
}
