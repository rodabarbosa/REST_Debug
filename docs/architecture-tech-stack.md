---
type: architecture
title: "Architecture and Technology Stack — REST Debug"
description: "Registry of the layers, technology stack, version pins and integrations adopted by the REST Debug project."
resource: "./architecture-tech-stack.md"
tags: [architecture, stack, registry]

sources:
  - type: document
    label: "Project README"
    url: "../README.md"
  - type: document
    label: "Repository governance rules"
    url: "../AGENTS.md"
  - type: document
    label: "Product demand source (phased roadmap)"
    url: "../temp/project.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-02T11:55:34Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T11:55:34Z"
  method: "inspection of repository sources and locally installed toolchain"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "architecture-tech-stack"
  title_pt: "Architecture and Technology Stack — REST Debug"
  version: 1.5.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
---

# Architecture and Technology Stack — REST Debug

## 1. Layering

Dependencies point in one direction only:

```mermaid
flowchart LR
    UI["Svelte UI<br/>src/"] --> CMD["Tauri commands<br/>src-tauri/src/"]
    CMD --> CORE["Domain core<br/>crates/rest-debug-core/src/"]
    CORE --> DISK[("Local TOML documents<br/>data root")]
    CORE --> NET["Remote HTTP servers"]
    CORE --> GIT["git binary"]
```

* The **domain core** is pure domain code: models, variable interpolation, the HTTP executor, on-disk storage and the version-control bridge. It never imports the UI.
* The **shell** (`src-tauri`) exposes the core as desktop commands and owns the process lifecycle.
* The **UI** (`src`) consumes an adapter interface, never the desktop bridge directly, so the same interface can run in a browser tab against a mock adapter.

## 2. Technology Stack

| Layer | Technology | Version pin | Verification command |
| :--- | :--- | :--- | :--- |
| Core | Rust | edition 2021, `rust-version = "1.99"`; toolchain 1.99.1 (`rustc --version` → `rustc 1.99.1 (58cf8f9c3 2026-10-13)`) | `cargo test --workspace --all-features` |
| Desktop shell | Tauri | `tauri 2.13.0`, `tauri-build 2.8.0` (`Cargo.lock`) | `cargo build --workspace` |
| Shell CLI / API | npm `@tauri-apps/cli`, `@tauri-apps/api` | `2.13.0` | `npm run build` |
| Shell CLI launcher | `npm run tauri` | reports `tauri-cli 2.13.0` (`npm run tauri -- --version`) | `npm run tauri -- --version` |
| UI | Svelte | `5.59.2` | `npm run check` |
| UI language | TypeScript | `6.0.3` (not 7.x: `svelte-check@4.7.9` peer-requires `typescript ^5 \|\| ^6`) | `npm run check` |
| UI build | Vite | `8.4.1` | `npm run build` |
| Svelte plugin | `@sveltejs/vite-plugin-svelte` | `7.3.2` | `npm run build` |
| Svelte checker | `svelte-check` | `4.7.9` | `npm run check` |
| Browser tests | `@playwright/test` | `1.64.0` | `npm run e2e` |
| HTTP client | `reqwest` | `0.12.28` with `rustls-tls` | `cargo test --workspace --all-features` |
| Async runtime | `tokio` | `1.54.1` with `full` features | `cargo test --workspace --all-features` |
| Serialization | `serde` (derive), `serde_json`, `toml` | `1.0.229`, `1.0.154`, `1.2.3` | `cargo test --workspace --all-features` |
| Error model | `thiserror` | `2.0.21` | `cargo clippy --workspace --all-targets --all-features -- -D warnings` |
| User paths | `directories` | `5.0.1` | `cargo test --workspace --all-features` |
| URL handling | `url` | `2.5.9` | `cargo test --workspace --all-features` |
| Version control bridge | the `git` binary invoked as a child process | system binary (`git version 2.56.1` in the reference environment) | `cargo test --workspace --all-features` |
| Frontend toolchain | Node.js, npm | `v26.13.1`, `12.2.3` (`node --version`, `npm --version`) | `npm run check` |

> **TypeScript version note.** The version pair is pinned deliberately: `svelte-check@4.7.9` declares a peer dependency on `typescript ^5 || ^6`, so TypeScript 7.x cannot be used without breaking `npm run check`.

> **Version source.** The Rust versions are the ones resolved in `Cargo.lock`; the frontend versions are the ones declared in `package.json`; the toolchain versions are the ones of the reference environment.

## 3. Workspace Layout

```text
Cargo.toml                       # Rust workspace manifest (virtual workspace, resolver 2)
crates/rest-debug-core/          # Pure domain crate (models, interpolation, HTTP, storage, git)
src-tauri/                       # Tauri shell crate (rest-debug-shell): commands and lifecycle
src/                             # Svelte + TypeScript frontend
scripts/                         # Verification scripts: i18n key parity, design tokens, icon source
tests/e2e/                       # Playwright browser acceptance tests
docs/                            # Requirement set, architecture registry, project constitution
```

The workspace is a virtual manifest: `Cargo.toml` declares `resolver = "2"`, `edition = "2021"`, `rust-version = "1.99"` and the two members `crates/rest-debug-core` and `src-tauri`. The frontend is a separate npm project rooted at `package.json`; `npm run e2e` starts the Vite development server on `127.0.0.1:1420` through the `webServer` block of `playwright.config.ts`.

## 4. Integration Points

| Integration | Direction | Mechanism | Notes |
| :--- | :--- | :--- | :--- |
| Local data root | bidirectional | Plain-text TOML documents written atomically (temp file + flush + rename) | One document per significant entity under the data root chosen in the first-run wizard; see Section 4.1 and the data dictionary of the requirement |
| Remote HTTP server | outbound | `reqwest` over TLS via `rustls-tls` | Asynchronous; per-request timeout; response body, headers, status and elapsed time captured |
| Version control | outbound | `git` binary as a child process, executed off the interface thread | System credential helpers are reused; interactive prompts are disabled |
| Operating system paths | outbound | `directories` / `dirs` | Platform-independent resolution; no hard-coded separators |

### 4.1 Stored format on disk

The first-run wizard creates a **data root** chosen by the user. The layout below is the format persisted by the implementation; the full field list is in the data dictionary of `./requirement/did/did-req-0001.md`:

```text
<data-root>/
  config.toml
  .gitignore
  workspaces/
    <workspace-slug>/
      workspace.toml
      collections/
        <collection-slug>.toml
      environments/
        <environment-slug>.toml
```

* `config.toml` sits at the data root and holds `active_workspace_id`, `theme`, `request_timeout_secs`, the workspace list and the git settings captured by the wizard.
* `workspaces/<slug>/workspace.toml` holds the endpoint list and the `[git]` configuration. `collections/` and `environments/` contain one file per document; the slug, not the display name, is the file name (`req-0001 · RF-002 · RF-003 · RF-004 · RN-009`).
* Every persisted document writes `schema_version`, a `u32` with current value `1`; maps are `BTreeMap` and requests carry an explicit `order`, so serialization is deterministic.
* `write_atomic_file` (`storage.rs:52`) creates the parent, reserves a unique `.{name}.{pid}.{seq}.tmp` sibling from an `AtomicU64` counter, opens it with `create_new(true)`, writes, `sync_all`s and renames. On error the temporary file is removed and the previous document keeps its exact bytes. Environment documents use mode `0o600` on Unix (`storage.rs:69-76`, `OpenOptionsExt::mode` under `#[cfg(unix)]`) before the rename.
* `contained_path` (`storage.rs:36`, `storage.rs:202`) requires `Normal` components at every level, canonicalizes the root, checks `symlink_metadata` on each prefix, refuses symlinks and I/O errors and tolerates `NotFound` only on the last component. `is_safe_stem` allows only `^[A-Za-z0-9_-]+$`.
* The wizard's first-run commit checks `config_file_path(&root).exists()` before writing anything (`wizard.rs:311-314`), so a second run is idempotent (`CA-001`).
* The wizard writes `.gitignore` with `*.local.toml` and `.env.local` at the data root so machine-local overrides stay out of version control (`RN-020`, `RSK-01`; see Section 6, "Secret hygiene").

### 4.2 Shell command surface, state ownership and adapter selection

The desktop shell and the interface are now implemented against the integration points above. The observations below record the delivered surface.

* **Command surface:** `src-tauri/src/commands.rs` exposes 23 Tauri commands — 19 non-git commands plus 4 git commands (`git_status`, `git_stage`, `git_commit`, `git_pull`). Failures are typed as `ShellError { kind, message, path, detail }`.
* **State ownership:** `src-tauri/src/state.rs` holds the data root, the active environment, the theme, the activity trail, the `RunnerController` and a `reqwest::Client`, each behind a lock. The data root resolves from `$XDG_CONFIG_HOME/rest-debug/data-root`, falling back to `$HOME/.config/rest-debug/data-root`.
* **Git bridge:** git commands run through `spawn_blocking` with `GIT_TERMINAL_PROMPT=0` and hooks disabled, so they never block the interface thread or open an interactive credential prompt.
* **Adapter selection:** the interface depends on the typed adapter in `src/lib/api/` (`adapter.ts`, `tauri-adapter.ts`, `mock-adapter.ts`, `index.ts`), which exposes 23 camelCase methods. `index.ts` selects the Tauri-backed adapter inside the desktop shell and the mock adapter in a plain browser, so the same seven components (`Wizard`, `WorkspaceSwitcher`, `RequestEditor`, `ResponseViewer`, `DebugConsole`, `GitPanel`, `ThemeSwitcher`) run in both. Four i18n catalogs (`en`, `pt`, `es`, `it`) carry 153 identical keys; themes follow light/dark/system through semantic tokens.
* **Deletion boundary:** both `delete_collection` (`commands.rs:410`) and `delete_environment` (`commands.rs:449`) call `safe_delete_target` (`commands.rs:385`) before any `fs::remove_file`. The helper applies three checks in order: the stem must match the `storage::is_safe_stem` allowlist `^[A-Za-z0-9_-]+$` (`commands.rs:390`), the target must pass `storage::contained_path` canonicalization with per-component `symlink_metadata` and symlink refusal (`commands.rs:399`), then the file may be removed. A crafted stem, a path outside the root or a symlinked component maps to `SaveDocError::InvalidTargetPath` → `ShellError { kind: "invalid_target_path", ... }` (`req-0001 · RF-001..RF-009 · CA-001..CA-014`). Three tests record the boundary: seven unsafe stems are refused and the file is kept (`commands.rs:714-728`), the canonical path is removed with its sibling kept (`commands.rs:730-757`), and a symlinked subdir is refused (`commands.rs:760-770`).
* **Content security policy:** `src-tauri/tauri.conf.json:25` preserves the original directives and appends `object-src 'none'`, `frame-src 'none'`, `base-uri 'none'` and `form-action 'none'`. No external HTTP origin is permitted and `script-src` inherits `default-src 'self'`. The configuration is strict JSON and cannot carry an inline traceability tag without breaking the schema, so the reference is recorded here instead of in the file (`req-0001 · RF-008 · RN-019 · RN-020 · CA-008`).

Known, non-blocking gaps in this surface:

* `git_commit` and `git_pull` return synthetic stdout because the corresponding core functions return unit; the commands succeed but do not surface a real git output string.
* `set_active_environment` keeps the active environment slug in session only; it is not persisted to `config.toml` yet.
* The locale is not persisted across restarts; issue #8 stays open.
* The response viewer prettifies JSON only; XML/HTML highlighting and authorization modes are absent; issue #3 stays open.

## 5. Verification Commands

These are the deterministic observations used by the CI pipeline (`.github/workflows/ci.yml`) and by the acceptance criteria of every requirement in this project:

| Command | Purpose | Job step in `.github/workflows/ci.yml` |
| :--- | :--- | :--- |
| `cargo fmt --all -- --check` | Formatting gate | line 68 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Lint gate | line 73 |
| `cargo test --workspace --all-features` | Test gate | line 78 |
| `npm run check` | Type and template check of the frontend | line 130 |
| `npm run build` | Frontend production build gate | line 135 |
| `npm run check:i18n` | Locale key-parity check across `en`, `pt`, `es` and `it` | line 140 |
| `npm run check:tokens` | Raw colour literal gate outside the token file | line 145 |
| `npm run e2e` | Browser acceptance tests | line 155 |

Alongside the eight gates, `npm run tauri -- --version` reports `tauri-cli 2.13.0` and `npm run tauri dev` is invocable, satisfying the literal criterion of issue #1. The desktop window was not launched in this environment because no display was available; the CLI version and script availability are the verified observations.

Both manifests exist — `Cargo.toml` at the root and `package.json` at the root — and the eight commands are declared in them: the three Rust gates in the workspace manifest and the npm scripts in the `scripts` block of `package.json` (lines 9–14). The pipeline therefore runs the eight commands against the real scaffold; the skip notice emitted at `.github/workflows/ci.yml` lines 82 and 159 is a fallback for a checkout in which a manifest is absent, not the current behaviour. The authoritative setup steps are published in `README.md`, "Getting started".

## 6. Quality and Continuous Integration

* **Code health:** the project is registered on SonarCloud as `rodabarbosa_REST_Debug` in organization `rodabarbosa`; the quality gate, coverage and code smells are the authoritative signals (`README.md`, "CI/CD").
* **Review:** pull requests target `main`, which is protected; direct and force pushes are blocked. Review conversations must be resolved before merging.
* **Action pinning:** third-party actions in `.github/workflows/ci.yml` are pinned to commit SHAs — `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2` and `actions/setup-node@v4` (lines 24, 44, 63, 89 and 109) — and each job declares `permissions: contents: read`.
* **Secret hygiene:** `.gitignore` ignores `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `credentials*`, `*.token`, `.playwright-mcp/` and `.vscode/`; credentials stay out of the repository. In the application data root, the wizard writes a separate `.gitignore` containing `*.local.toml` and `.env.local` so machine-local overrides are not committed (`RN-020`, `RSK-01`; Section 4.1). Stored environment documents are additionally created with mode `0o600` on Unix (`storage.rs:69-76`).
* **Documentation synchronization:** any change that alters behavior must update the affected documentation in the same change; when no documentation applies, that fact is stated explicitly with evidence.

## 7. Design Tokens and Internationalization

* **Theming:** light, dark and system themes are driven by semantic tokens in `src/lib/theme/tokens.css`, aligned to the Stitch "Tactile Studio" design system: warm paper surfaces, terracotta primary (`#9B2F00` light / `#FFB59D` dark) and teal selection, with a 3-column workbench shell (left rail 240px, flexible centre, right rail 300px at ≥1024px). Typography uses Instrument Sans for UI and Source Code Pro for code; Material Symbols Outlined for icons. The file defines a six-step type scale, success/warning/info status tones with soft and hover variants, `--color-text-on-accent`, `--color-text-on-danger`, `--color-border-control` and `--color-accent-text`, a high-contrast focus ring, `color-scheme` per appearance and `color-mix()`-derived shadows. Contrast is measured at ≥4.5:1 for text and ≥3:1 for controls in both appearances. Every colour literal lives in `tokens.css`; `scripts/check-design-tokens.mjs` enforces that over `src/**` and `index.html` through `npm run check:tokens`. Components must not hard-code colors (`AGENTS.md`, "Working rules").
* **Shell semantics:** navigation in `src/App.svelte` uses real `<button>` controls with `aria-current`; `document.documentElement.lang` follows the active locale (`src/lib/i18n/index.ts:66-69`); `index.html:7-12` carries an inline SVG data-URI favicon and a `theme-color` meta that tracks the theme.
* **Internationalization:** interface languages are English, Portuguese, Spanish and Italian. User-facing strings live in translation catalogs and never inline in components; a missing key falls back to English (`AGENTS.md`, "Working rules"; `README.md`, "Internationalization and theming").
* **Normative visual standard:** `docs/design-system/padrao-visual.md` (owner: `designer`) is the visual contract for wave 4; this registry does not duplicate it.

## 8. Architecture Decision Records

The registry above encodes six architectural decisions. Each decision is recorded in its own record under `docs/decisions/`; the table points from each decision to the section of this registry that carries it and to the requirement identifiers it serves. The series is `docs/decisions/0001`…`0006`: [ADR-0001](./decisions/0001-vertical-slice-organisation.md) through [ADR-0006](./decisions/0006-frontend-adapter-boundary.md). The records are owned by the `architecture` agent and are not modified in this registry.

| Decision | Decision in one line | Carried by | Requirement traceability |
| :--- | :--- | :--- | :--- |
| [ADR-0001 — Vertical slice organisation and one-way dependency direction](./decisions/0001-vertical-slice-organisation.md) | The codebase is organised as vertical slices and the dependency points in one direction only, from the interface to the desktop commands to the domain core | Section 1, Layering | `req-0001 · RF-003 · RN-007 · RN-009` |
| [ADR-0002 — TOML persistence under a user-chosen data root](./decisions/0002-toml-persistence.md) | The stored documents are plain-text TOML files, replaced atomically and carrying a `schema_version`, under a data root the user chooses during the first run | Section 4, Integration Points and Section 4.1, Stored format on disk; Section 3, Workspace Layout | `req-0001 · RF-001 · RF-002 · RN-002 · RN-005 · RN-006 · RN-009 · RN-020` |
| [ADR-0003 — Transport and TLS posture](./decisions/0003-transport-and-tls.md) | Plain HTTP over TLS provided by a pure-Rust stack; no native TLS dependency and no proxy support | Section 2, Technology Stack; Section 4, Integration Points | `req-0001 · RF-006 · RN-013 · RN-014 · RN-015` |
| [ADR-0004 — The desktop shell security model](./decisions/0004-desktop-shell-security-model.md) | The shell exposes no additional capability, restricts the content security policy, masks secrets only in the activity trail and confines every path to the data root | Section 1, Layering; Section 4, Integration Points | `req-0001 · RF-004 · RF-008 · RN-012 · RN-019 · RN-020 · RN-022` |
| [ADR-0005 — Execution model: the runner controller and the activity trail](./decisions/0005-execution-model-runner-and-trail.md) | The request runs in the background under an asynchronous runner controller, and the trail records one outgoing and one incoming entry per request | Section 1, Layering | `req-0001 · RF-006 · RF-007 · RN-013 · RN-014 · RN-015 · RN-017 · RN-018` |
| [ADR-0006 — The frontend adapter boundary and the mock adapter](./decisions/0006-frontend-adapter-boundary.md) | The interface talks to a typed adapter that has a desktop-backed implementation and a stand-in one, so the same interface runs in a plain browser | Section 1, Layering | `req-0001 · RF-009 · RN-021 · RN-022` |

The requirement that consumes these decisions is [REQ-0001 — REST Client MVP](./requirement/req-0001-rest-client-mvp.md), whose Section 11.1 carries the same mapping; the executable brief is [CONTRACT-0001 — REST Client MVP](./requirement/contract/contract-0001-rest-client-mvp.md), whose Section 3.3 points each decision to the slice of the implementation it governs.

## Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial architecture and technology stack registry |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Synchronised with the foundation scaffold: version pins replaced by the resolved versions, workspace layout completed and the verification set expanded from five to the eight commands executed by the continuous integration |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Section 8 added: the six architecture decision records of issue #2 are listed with the decision, the section of this registry that carries it and the requirement identifiers it serves |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Synchronised with the wave-0 fixes: semantic token system and shell semantics (Section 7), `tauri` launcher and its CLI version (Sections 2 and 5), SHA-pinned CI actions and secret-ignore patterns (Section 6), and the explicit `docs/decisions/0001`…`0006` series pointer (Section 8) |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.3.0 | Added Section 4.1 with the persisted stored format (data root, `config.toml`, per-document collection and environment files, `schema_version`, atomic write, `0o600`, path containment and first-run idempotency) and placed the wizard ignore-file rules next to the secret-hygiene rule in Section 6 |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.4.0 | Added Section 4.2 with the delivered shell surface (23 commands, `ShellError`), state ownership and data-root resolution, the git bridge configuration, adapter selection with the mock adapter and seven components, plus the four known non-blocking gaps; bumped `domain.version` |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.5.0 | Post-security sync in Section 4.2: the validated deletion boundary (`safe_delete_target`, allowlist → canonicalization → symlink refusal, `invalid_target_path` and three tests) and the hardened content security policy with four appended directives; bumped `domain.version` |
