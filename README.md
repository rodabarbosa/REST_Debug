# REST Debug

A cross-platform desktop client for exploring, testing and debugging APIs — REST, gRPC and SOAP/WSDL — inspired by Insomnia.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) · [Issues](https://github.com/rodabarbosa/REST_Debug/issues) · [SonarCloud](https://sonarcloud.io/project/overview?id=rodabarbosa_REST_Debug)

> **Status:** the Rust + Tauri + Svelte workspace is delivered. The domain core, the twenty-three desktop commands, the interface shell and the version-control bridge are implemented and covered by tests; the eight [verification commands](#verification) run in continuous integration and pass. Items still in progress are listed in the [Roadmap](#roadmap) as open issues. Run the verification commands before claiming a change is done.

## Vision

One workspace for every API style. Define a request once, reuse variables and environments across protocols, import existing API descriptions instead of retyping them, and inspect responses with the same ergonomics regardless of the transport.

## Capabilities

- **REST** — method, URL, query parameters, headers, bodies and authorization modes, with a response viewer for status, timing, headers and formatted body.
- **gRPC** — load `.proto` files or use server reflection, invoke unary and streaming methods, edit metadata and inspect status details.
- **SOAP/WSDL** — build SOAP envelopes, call SOAP endpoints and surface faults as structured errors.
- **Schema import** — import OpenAPI/Swagger and WSDL documents (including external schemas) and generate editable request templates.
- **Workspaces** — collections, environments and variables shared across all protocol slices.

Capabilities above describe the target product. Each one is tracked as an issue in the [Roadmap](#roadmap).

## Technology stack

| Layer | Technology | Version |
| --- | --- | --- |
| Core | Rust | edition 2021, toolchain 1.99.1 |
| Desktop shell | Tauri | 2.13.0 |
| UI | Svelte with TypeScript | Svelte 5.59.2, TypeScript 6.0.3, Vite 8.4.1 |
| HTTP client | `reqwest` over `rustls-tls` | 0.12.28 |
| Async runtime | `tokio` | 1.54.1 |
| Persistence | `serde` / `serde_json` / `toml` | 1.0.229 / 1.0.154 / 1.2.3 |
| Error model | `thiserror` | 2.0.21 |
| Theming | semantic CSS tokens in `src/lib/theme/tokens.css` | six-step type scale, status tones and measured contrast |
| Prototyping | Google Stitch | — |
| License | MIT | — |

The complete registry of layers, version pins and integrations is [`docs/architecture-tech-stack.md`](docs/architecture-tech-stack.md).

- C++ and Qt are retired: this project uses Rust, Tauri and Svelte only. The legacy Qt prototype is not part of the repository and must not be restored.

## Architecture

The codebase follows **vertical slices** combined with **clean code**, **DRY** and **KISS**. Each feature owns its model, transport binding, Tauri command and UI components; dependencies point one way: Svelte UI → Tauri commands → Rust core. The core never depends on the UI. Shared primitives (transports, schema parsers, i18n catalogs, theme tokens) live in common modules so slices stay small without becoming coupled.

The six architecture decision records live under `docs/decisions/`, from [ADR-0001](docs/decisions/0001-vertical-slice-organisation.md) to ADR-0006; the baseline is issue [#2](issues/2).

### Delivered surface

- **Domain core** (`crates/rest-debug-core/`) — models, variable interpolation, HTTP execution, atomic TOML storage and the git bridge, with unit and integration tests exercised by `cargo test --workspace --all-features`.
- **Desktop shell** (`src-tauri/`) — `src-tauri/src/commands.rs` exposes 23 real Tauri commands (19 non-git plus 4 git), each returning a typed `ShellError { kind, message, path, detail }` on failure. `src-tauri/src/state.rs` owns the data root, active environment, theme, activity trail, `RunnerController` and a `reqwest::Client` behind locks. The data root resolves to `$XDG_CONFIG_HOME/rest-debug/data-root`, falling back to `$HOME/.config/rest-debug/data-root`. Git commands run through `spawn_blocking` with `GIT_TERMINAL_PROMPT=0` and hooks disabled.
- **Interface** (`src/`) — the UI depends on a typed adapter in `src/lib/api/` (`adapter`, `tauri-adapter`, `mock-adapter`, `index`) with 23 camelCase methods. A desktop shell selects the Tauri-backed adapter; a plain browser selects the mock adapter, so the same eight components (`WorkbenchHeader`, `Wizard`, `WorkspaceSwitcher`, `RequestEditor`, `ResponseViewer`, `DebugConsole`, `GitPanel`, `ThemeSwitcher`) run in both. `WorkbenchHeader` shows the active workspace, the observed Git context (repository state, branch and changed-file count when available) and a persistence indicator (`unsaved changes`, `saved, not committed`, `committed`, `version control unavailable`, exposed as stable `data-testid` state). The wizard commit is idempotent on re-run/re-entry (it returns the existing configuration without creating a second workspace or repository) and validates git remotes before any file is written: embedded credentials are rejected, while credential-free HTTP(S), SSH (`ssh://`) and SCP-style (`user@host:path`) remotes are accepted (T-204). Four i18n catalogs (`en`, `pt`, `es`, `it`) carry 153 identical keys, and themes follow light/dark/system through semantic tokens.

## Workspace layout

```text
Cargo.toml                  # Rust workspace manifest (virtual workspace, resolver 2)
crates/rest-debug-core/     # Pure domain crate: models, interpolation, HTTP, storage, git
src-tauri/                  # Tauri shell crate (rest-debug-shell): commands and lifecycle
src/                        # Svelte + TypeScript frontend
scripts/                    # Verification scripts (i18n key parity, design tokens, icon source)
tests/e2e/                  # Playwright browser acceptance tests
docs/                       # Requirement set, architecture registry and project constitution
```

## Internationalization and theming

- Interface languages: English, Portuguese, Spanish and Italian. UI strings live in i18n catalogs, never inline in components; missing keys fall back to English. `document.documentElement.lang` follows the active locale (`src/lib/i18n/index.ts`). See issue [#8](issues/8).
- Themes: light, dark and system, driven by semantic tokens in `src/lib/theme/tokens.css`. The palette follows the Stitch "Tactile Studio" design system: warm paper surfaces, terracotta primary (`#9B2F00` light / `#FFB59D` dark) and teal selection, with a 3-column workbench shell (left rail 240px, flexible centre, right rail 300px at ≥1024px). Typography uses Instrument Sans for UI and Source Code Pro for code; Material Symbols Outlined for icons. The set keeps a six-step type scale, success/warning/info status tones with soft and hover variants, `--color-text-on-accent`, `--color-text-on-danger`, `--color-border-control`, `--color-accent-text`, a high-contrast focus ring, `color-scheme` per appearance and `color-mix()`-derived shadows. Measured contrast is at least 4.5:1 for text and 3:1 for controls in both appearances. Every colour literal lives in `tokens.css`; `npm run check:tokens` enforces that over `src/**` and `index.html`. See issue [#9](issues/9). The normative visual standard is `docs/design-system/padrao-visual.md`.
- The document head carries an inline SVG data-URI favicon and a `theme-color` meta that tracks the active theme (`index.html`).

## Getting started

Prerequisites: a stable Rust toolchain (1.99 or later), Node.js 22 or later with npm, and the [Tauri system dependencies](https://tauri.app/start/prerequisites/) for your platform.

```bash
npm install
npm run dev          # frontend on http://127.0.0.1:1420
cargo build --workspace
npm run tauri -- --version   # reports tauri-cli 2.13.0
npm run e2e          # browser acceptance tests (Playwright starts the dev server)
```

The domain core and shell ship unit and integration tests exercised by `cargo test --workspace --all-features`, and the shell commands call real handlers. Use `npm run dev` to work on the interface in a browser without the desktop shell.

`npm run tauri dev` is invocable and satisfies the literal criterion of issue #1. The desktop window was not launched in this environment: no display was available, so GUI behaviour is not verified here. `npm run tauri -- --version` reports `tauri-cli 2.13.0`.

## Verification

Eight commands. All of them exist in the workspace manifests and all of them are executed by the continuous-integration pipeline:

| Command | Purpose |
| --- | --- |
| `cargo fmt --all -- --check` | Formatting gate |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Lint gate |
| `cargo test --workspace --all-features` | Test gate |
| `npm run check` | Type and template check of the frontend |
| `npm run build` | Frontend production build gate |
| `npm run check:i18n` | Locale key-parity check across `en`, `pt`, `es` and `it` |
| `npm run check:tokens` | Raw colour literal gate outside the token file |
| `npm run e2e` | Browser acceptance tests |

The eight commands above are the continuous-integration gates. `npm run tauri -- --version` is an additional capability check, not a CI gate; it reports `tauri-cli 2.13.0`.

## Contributing

- **Language:** all code, comments, commit messages, documentation and issue descriptions are written in English.
- **Branches:** `main` is the default and protected branch. Work in a topic branch and open a pull request. Direct pushes, force pushes and deletions on `main` are blocked, and all conversations must be resolved. Only the repository owner has write access, so only the owner can merge pull requests. Merge requests do not exist on GitHub; the equivalent is a pull request.
- **Tags and releases:** the `Owner-only tags` ruleset allows only the repository owner to create or delete tags. Publishing a release requires write access, which only the owner holds. Do not grant write access to other collaborators.
- **Style:** vertical slices, clean code, DRY and KISS. Keep changes surgical and update documentation in the same change when behavior changes.
- **AI-assisted work:** allowed. Generated code must meet the same verification and review rules as human-written code and must follow these conventions.
- **Verification:** run the eight [verification commands](#verification) and report the real output before declaring a change complete. Self-reporting is not evidence.
- **Pending work:** anything not handled in a session is filed as a GitHub issue with a clear English description of the problem.

Detailed contribution rules are in [CONTRIBUTING.md](CONTRIBUTING.md) (issue [#12](issues/12)).

## CI/CD

- `.github/workflows/ci.yml` runs the eight [verification commands](#verification) on pull requests and pushes to `main`: `cargo fmt --all -- --check` (line 68), `cargo clippy --workspace --all-targets --all-features -- -D warnings` (line 73), `cargo test --workspace --all-features` (line 78), `npm run check` (line 130), `npm run build` (line 135), `npm run check:i18n` (line 140), `npm run check:tokens` (line 145) and `npm run e2e` (line 155). The skip notice emitted when a manifest is absent is a fallback for a checkout without the scaffold, not the current behaviour.
- **Action pinning:** third-party actions in `.github/workflows/ci.yml` are pinned to commit SHAs — `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2` and `actions/setup-node@v4` (lines 24, 44, 63, 89 and 109) — and every job runs with `permissions: contents: read`.
- **Secret hygiene:** `.gitignore` ignores `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `credentials*`, `*.token`, `.playwright-mcp/` and `.vscode/`; credentials are never stored in the repository.
- **Code quality:** this project is registered on [SonarCloud](https://sonarcloud.io/project/overview?id=rodabarbosa_REST_Debug) as project `rodabarbosa_REST_Debug` in organization `rodabarbosa`. It is the authoritative source for code health: open issues, code smells, duplication, coverage and quality gate status. Review it before starting a fix and after verification on every change; file unresolved findings as GitHub issues with clear English descriptions.
- `.github/workflows/sonarcloud.yml` scans that SonarCloud project and waits for the quality gate. It requires the repository secret `SONAR_TOKEN`, set with `gh secret set SONAR_TOKEN` (issue [#16](issues/16)). The scan is skipped on pull requests from forks and while no analyzable sources exist. Analysis settings live in `sonar-project.properties`.
- Copilot code review runs on pull requests targeting `main` through the `Copilot code review` repository ruleset (including pushes to PR branches). Do not weaken the ruleset without explicit approval.
- Required status checks are not wired into branch protection yet; that is tracked in issue [#11](issues/11).

## Roadmap

| # | Work item | Issue |
| --- | --- | --- |
| 1 | Rust + Tauri + Svelte foundation | [#1](issues/1) |
| 2 | Vertical-slice architecture baseline | [#2](issues/2) |
| 3 | REST request/response engine | [#3](issues/3) |
| 4 | gRPC client with protobuf support | [#4](issues/4) |
| 5 | SOAP/WSDL client runtime | [#5](issues/5) |
| 6 | OpenAPI schema import | [#6](issues/6) |
| 7 | WSDL schema import | [#7](issues/7) |
| 8 | Internationalization (en, pt, es, it) | [#8](issues/8) |
| 9 | Light and dark themes | [#9](issues/9) |
| 10 | Google Stitch UI prototypes | [#10](issues/10) |
| 11 | CI/CD quality gates | [#11](issues/11) |
| 12 | Contribution standards and AI policy | [#12](issues/12) |
| 13 | Test strategy and acceptance criteria | [#13](issues/13) |
| 14 | Remove legacy Qt/C++ prototype files | [#14](issues/14) |
| 16 | Configure `SONAR_TOKEN` for SonarCloud analysis | [#16](issues/16) |

The test strategy, test layers and coverage expectations are documented in [docs/quality/test-strategy.md](docs/quality/test-strategy.md) (issue [#13](issues/13)).

## License

Released under the [MIT License](LICENSE).

## Change History

| Date | Author | Version | Change |
| --- | --- | --- | --- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Documented the wave-0 visual and infrastructure fixes: semantic token system, `tauri` launcher, SHA-pinned CI actions, secret-ignore patterns and the ADR series reference |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Replaced the stale "not implemented" status with the delivered surface: 23 real shell commands, core tests, state ownership and data root, the frontend adapter boundary with its mock implementation, seven components, four i18n catalogs, theme modes and the git bridge |
| 05/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Documented Wave 1 REQ-0002 delivered behavior: `WorkbenchHeader` workspace/Git context plus persistence indicator (CA-030 states), idempotent wizard re-run/re-entry (no duplicate workspace/repository), and credential-safe git remote validation (embedded credentials rejected before write; credential-free HTTP(S)/SSH/SCP remotes accepted per T-204). |
