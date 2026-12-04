# Progress Ledger — 001 REST Client MVP

> Owner: `orchestrator` (evidence of the executor). Reconciled by `implementer` (AD-10/012, AD-214).
> Plan owner: `planner` → `planning/001-rest-client-mvp.md`.
> Requirement: `docs/requirement/req-0001-rest-client-mvp.md` · Executable contract: `docs/requirement/contract/contract-0001-rest-client-mvp.md`.

## Loop contract (AD-219)

| Field | Content |
| --- | --- |
| **Goal** | Deliver the REST Debug MVP described in `temp/project.md` (phases 1–5) as a working desktop app: Rust core (`crates/rest-debug-core`) + Tauri 2 shell (`src-tauri`) + Svelte 5 UI (`src/`), with `req-0001` + `contract-0001` documentation, i18n (`en`, `pt`, `es`, `it`), semantic theme tokens, and all deterministic gates PASS. |
| **State** | This ledger (`## Current state`, `## Evidence`). Plan + coverage matrix: `planning/001-rest-client-mvp.md` (owner `planner`). |
| **Action** | Writing boundary per wave: W0 scaffold → W1 core domain → W2 storage → W3 HTTP → W4 shell/UI → W5 git. Single owner per artifact (AGENTS.md §1). |
| **Observation** | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features -- -D warnings`; `cargo test --workspace --all-features`; `npm run check`; `npm run build`. Wave observation = CA-# of `contract-0001` executed by the command named in the contract. |
| **Stop** | `PASS` of the declared observation \| budget exhausted (L/XL = 5 iterations per task) \| 2 consecutive iterations without evidence delta (diagnose/escalate) \| human block \| scope discovered outside the declared boundary (replan, never silent expansion). |
| **Budget** | 5 iterations per task (waves W0–W5). Teto, not target: one iteration suffices when the observation passes first time. |
| **Evidence** | `## Evidence` section below — every entry is `command → output` or `file:line`. |

## Current state

- **Branch:** `feat/rest-client-mvp` (cut from `ci-cicd`, which is 4 commits ahead of `main`).
- **Plan:** `planning/001-rest-client-mvp.md` (owner `planner`) — 6 waves, 41 tasks (`T-001`…`T-064`), coverage matrix in §6 (45 rows: 9 RF + 22 RN + 14 CA), reverse index in §6.1, coverage gate recipe in §6.2, uncovered-IDs table in §6.3. Pointer file: `planning/001-rest-client-mvp.coverage-matrix.md`.
- **Phase:** implementation — wave 0 observation PASS; wave 1 (`T-002`, `T-010`…`T-013`) in flight with `implementer`; four wave 0 gates in flight (`tester-quality`, `designer`, `security-reviewer`, `writer`).
- **Spec Readiness Gate:** `PASS` — `docs/requirement/contract/contract-0001-rest-client-mvp.md:226` (R-01…R-07) and `domain.readiness_gate: "PASS"` at `:40`. Implementation is therefore unblocked.
- **Next:** wave 0 gate verdicts (AD-6) → reconcile → wave 1 observation → waves W2–W5 per the plan.

## In flight — parallel dispatch (2026-12-02)

Five owners were dispatched concurrently. Disjoint write boundaries, so no ownership overlap:

| Owner | Scope | Write boundary |
| --- | --- | --- |
| `implementer` | wave 1 core domain: `T-002` (12 module skeleton), `T-010` models, `T-011` interpolation/masking/prep, `T-012` trail model, `T-013` error taxonomy + runner | `crates/rest-debug-core/src/**` only |
| `tester-quality` | wave 0 acceptance gate (AD-8 adversarial, coverage matrix audit, traceability audit, DoD re-run) + takeover of the e2e suite (`T-048` pulled forward) | `tests/e2e/**`, `docs/quality/**` |
| `designer` | Design Gate on the wave 0 surface (screenshot, Standardization Constants Audit, viewport measurements) | `docs/design-system/padrao-visual.md`, `temp/revisao-visual-20261202-w0-foundation/` |
| `security-reviewer` | security gate on the wave 0 surface (capability minimality, CSP, CI supply chain, dependency risk) | read-only |
| `writer` | `T-007` documentation synchronization (README, architecture doc, `analise:70`, JSON traceability exemption, `CA-009` clarification) | `README.md`, `docs/**` — **resumed** (`ses_dc93bbf09ffewGRksMoOZRECU1`) after the first pass hit the step limit with 2 of 9 files applied; the resumed pass widens the boundary to `docs/requirement/spec/req-0001-rest-client-mvp.spec` (lines 703–711 and 781 also carried the obsolete five-command CI list) |
| `architecture` (A) | ADR-0001 vertical slices, ADR-0002 TOML persistence, ADR-0003 transport/TLS | `docs/decisions/000{1,2,3}-*.md` |
| `architecture` (B) | ADR-0004 shell security model, ADR-0005 runner + trail, ADR-0006 frontend adapter boundary | `docs/decisions/000{4,5,6}-*.md` |
| `planner` | plan corrections: command counts, capability mandate, ADR identifier collision, stale "ADRs do not exist" statement | `planning/001-rest-client-mvp.md`, `planning/001-rest-client-mvp.coverage-matrix.md` |

### Ownership clarification — Rust test split (recorded, not a deviation)

The contract §2.1 enumerates the production modules and §2.2 the integration test files, but does not say who writes which kind of test. Resolution:

- `implementer` owns **inline `#[cfg(test)]` unit tests**, because they live inside the production source file it owns. They are the mechanism that makes the wave 1 observation (`cargo test --workspace --all-features`) meaningful.
- `tester-quality` owns **the integration files** under `crates/rest-debug-core/tests/` (§2.2) and the e2e specs under `tests/e2e/` — they are acceptance artifacts bound to `CA-#`.

Consequence: wave 1 cannot close until both owners have delivered; the wave observation is the conjunction of the implementer's inline tests and `tester-quality`'s `T-014` acceptance files. No `tests/**` file is written by the `implementer` under the wave 1 dispatch.

### Why the wave 0 gates run in parallel with wave 1

Wave 0 is infrastructure whose gates are read-only verifications (plus the `designer`'s and `writer`'s own artifacts), so they touch no file the wave 1 dispatch touches. The one cross-cutting risk is the traceability header convention: if the gate rejects it, the fix is one header line per file, which is cheap to apply to wave 1's output. Deferring wave 1 until the gates close would serialise five long verifications in front of the longest implementation for no material safety gain.

### Wave 2 sequencing (planned, not yet dispatched)

Wave 2 (`T-020`…`T-026`) has three owners and one file-set conflict, so it cannot be dispatched in one shot:

| Order | Owner | Tasks | Boundary |
| --- | --- | --- | --- |
| 1 | `implementer` (same session as W1) | `T-020` storage/atomic writes, `T-021` workspace lifecycle + config, `T-022` collection/environment persistence, `T-023` wizard validation, `T-024` first-run commit + ignore file + idempotency | `crates/rest-debug-core/src/**` |
| 2 | `tester-quality` | `T-025` acceptance tests — `wizard_first_run.rs` (CA-001, CA-010), `workspace_session.rs` (CA-002, CA-014), `collection_persistence.rs` (CA-011 file-level), `environment_variables.rs` (CA-004) | `crates/rest-debug-core/tests/**` |
| 3 | `writer` | `T-026` stored-format documentation (data root, `config.toml`, `workspaces/<slug>/`, one file per collection/environment, version marker, atomic-write guarantee, ignore file) | `docs/requirement/spec/req-0001-rest-client-mvp.spec`, `docs/architecture-tech-stack.md` |

Why this order: wave 2's closing observation is the four `cargo test -p rest-debug-core --test …` binaries, which are `tester-quality`'s artifacts. The implementer cannot satisfy that observation alone, and the `tester-quality` acceptance files must be written against a settled API — so the implementation goes first, the acceptance tests second, the documentation of the settled stored format third. `T-025` and `T-026` are therefore **not** eligible to run in parallel with wave 1.

### Wave 2 forward requirements inherited from the wave 0 security gate

- `delete_collection(file_stem)` / `delete_environment(slug)` must reject any input outside `^[A-Za-z0-9_-]+$` (`..`, `/`, `\`, absolute paths), then `canonicalize()` the resolved path and confirm it stays inside the data root; symlinks and TOCTOU must be rejected.
- Environment documents are written with file mode `0o600`.
- The wizard's ignore file (`*.local.toml`, `.env.local`) is the `RSK-01` control: machine-local overrides and sensitive values must never reach the shared repository.

### Cross-artifact contradictions found by the architecture review — routed, not silently fixed

The `architecture` review of issue #2 surfaced six contradictions between the plan, the specification and the tree. Each is routed to its single owner; none is fixed by the orchestrator.

| # | Contradiction | Evidence | Owner | State |
| --- | --- | --- | --- | --- |
| 1 | The plan says the shell exposes **22** commands; the truth is **23** | `planning/001-rest-client-mvp.md:491`, `:493`, `:494` vs `docs/requirement/api/api-req-0001.md:80-102` and `src-tauri/src/lib.rs:14-36` | `planner` | dispatched |
| 2 | `T-040` says "the 18 non-git commands"; the truth is **19** (17 domain + 2 theme) — 4 are git | same as above | `planner` | dispatched |
| 3 | The plan mandates `src-tauri/capabilities/*.json` (`T-003`, probable files and target-file table) but the empty capability set is correct and sufficient: application commands are not ACL-gated in Tauri v2 | `planning/001-rest-client-mvp.md:251`, `:841` vs the ten-link chain `tauri-2.13.0/src/webview/mod.rs:2229-2237` → `tauri-utils-2.11.0/src/acl/mod.rs:296-298` → `tauri-build-2.8.0/src/acl.rs:419-425` → generated `capabilities.json` = `{}` | `planner` | dispatched |
| 4 | The plan cites `AD-009`, `AD-010`, `AD-014` as if they were this repository's ADRs; they are plan-internal decision identifiers and now collide with the real series `docs/decisions/0001..0006` | `planning/001-rest-client-mvp.md:102`, `:103`, `:107`, cited at `:329`, `:457`, `:566`, `:813`, `:870`, `:872`, `:882` | `planner` | dispatched |
| 5 | `docs/requirement/spec/req-0001-rest-client-mvp.spec:75` states `docs/decisions/` = "N/A — ADRs are not created yet (roadmap issue #2)"; the ADR series is being produced in this wave | `spec:75` | `writer` | queued behind `T-007` |
| 6 | `src-tauri/src/state.rs` is listed by the contract (`contract-0001:95`) and the API doc (`api-req-0001.md:280`) but does not exist yet | `contract-0001:95`, `api-req-0001.md:280` | `implementer` | planned in wave 4 (`T-040`) — not a defect, recorded so no agent treats it as an omission |

**Orchestrator's independent recount** (the plan's numbers were not taken on trust): 23 commands = 19 non-git + 4 git — `git_status`, `git_commit`, `git_pull`, `git_push` are the version-control set; `get_theme` and `set_theme` are non-git. Verified against `docs/requirement/api/api-req-0001.md:80-102`.

## Plan reconciliation — wave 0 dispatch vs. plan tasks

The wave 0 dispatch to `implementer` was issued while the plan was still being authored, so its decomposition does not match the plan's task boundaries one-to-one. Mapping:

| Plan task | Covered by the wave 0 dispatch |
| --- | --- |
| `T-001` root workspace + `rest-debug-core` package | yes |
| `T-002` core module skeleton (12 tagged files) | **not yet** — the dispatch was deliberately limited to a compiling `lib.rs`; `T-002` remains open and is the entry condition of wave 1 |
| `T-003` Tauri 2 shell + CI system deps | yes |
| `T-004` frontend scaffold | yes |
| `T-005` i18n catalogs + key-parity check | yes |
| `T-006` theme tokens + token check | yes |
| `T-007` documentation synchronization | **not yet** — owner `writer`, dispatched after wave 0 closes so the README describes the tree that actually exists |

**Deliberate re-sequencing:** the e2e harness (`playwright.config.ts`, `tests/e2e/smoke.spec.ts`, the `@playwright/test` devDependency, the `e2e` npm script, and the CI step that installs the Chromium browser) was pulled forward from the plan's wave 4 (`T-048`/`T-049`) into wave 0. Reason: `contract-0001` §4.1 makes `npm run e2e` part of `CA-009`, and the CI job that must install the Playwright browser is cheaper to wire while the CI file is already being edited for the Tauri system dependencies. The six domain e2e specs stay in wave 4 as planned.

## Governance notes

- **`tests/e2e/**` ownership transfer.** The wave 0 dispatch asks the `implementer` to create `tests/e2e/smoke.spec.ts`, because `npm run e2e` fails with a non-zero exit code when no spec exists and the wave 0 observation depends on that command passing. An end-to-end spec is a test artifact owned by `tester-quality` (AGENTS.md §1, ADR-0009), so this is a deliberate, recorded deviation: the wave 0 file is a scaffold, and plan task `T-048` transfers the whole `tests/e2e/` directory to `tester-quality`, who authors the six domain specs and rewrites the smoke spec in wave 4. The harness configuration (`playwright.config.ts`) is a configuration artifact and stays with the `implementer`.
- **AD-210.** The plan stays in "execution pending" status; `COMPLETED` is only declared after a `PASS` from `tester-quality`.

## Wave 0 — decisions, deviations and evidence

### Resolved by evidence (no user question needed)

| Item | Resolution | Evidence |
| --- | --- | --- |
| HTTP proxy support | **Out of scope.** `reqwest` keeps `default-features = false` with `["charset","http2","json","rustls-tls"]`; the `system-proxy` feature is not enabled. | `grep -rniE 'proxy' temp/project.md docs/requirement/req-0001-rest-client-mvp.md docs/requirement/spec/req-0001-rest-client-mvp.spec` → no match. A capability nobody mentions in the demand, the requirement or the specification is not contracted. |
| Number of shell commands | **23**, not 22. The shell registers all 23. | `docs/requirement/api/api-req-0001.md:80-102` enumerates 23 rows (`get_bootstrap_state` … `set_theme`). The "22" in the prose of §1 is an arithmetic slip in a writer-owned document → routed to `writer` for correction. |
| `tauri` version line | **2.x** (2.13.0 / tauri-build 2.8.0). `tauri 3.0.0-alpha` is prerelease and excluded. | crates.io index, verified 2026-12-02. |
| `reqwest` default features | Disabled, because `reqwest` 0.12's `default` includes `default-tls` (native TLS), which would violate the "no native TLS" constraint. | crates.io index, verified 2026-12-02. |
| `@playwright/test` version | Pinned to **1.64.0** — the version whose Chromium revision (1248) is already installed in `~/.cache/ms-playwright`. 1.65.2 would require revision 1255, which is absent, and would force a browser download. | `browsers.json` from the playwright-core 1.64.0 package; `ls ~/.cache/ms-playwright` → chromium-1248 present. |

### Deviations carried by the wave 0 scaffold

- `ShellError.kind == "not_implemented"` — the wave 0 command handlers return a temporary error kind that is not in the error table of `api-req-0001.md` §4.2. It is replaced by the real core errors in waves 1–3.
- `crates/rest-debug-core/src/lib.rs` carries the crate doc and the traceability header only; the 12 module files are plan task `T-002`, still open.

### Wave 0 — Foundation — observation PASS

Executor: `implementer`. Branch `feat/rest-client-mvp`. All eight commands exited 0 on the final run.

| Command | Exit | Output (verbatim) |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | (no output) |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 2.10s` |
| `cargo test --workspace --all-features` | 0 | `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| `npm run check` | 0 | `svelte-check found 0 errors and 0 warnings` |
| `npm run build` | 0 | `✓ 120 modules transformed.` / `✓ built in 382ms` / `dist/assets/index-*.js 41.98 kB │ gzip: 13.29 kB` |
| `npm run check:i18n` | 0 | `i18n: OK — 4 catalogs carry the same 14 keys` |
| `npm run check:tokens` | 0 | `tokens: OK — 7 source files scanned, no raw colour literal outside src/lib/theme/tokens.css` |
| `npm run e2e` | 0 | `3 passed (5.7s)` — chromium-1248 already present in `~/.cache/ms-playwright`, no download |

Additional: `cargo build -p rest-debug-shell` → `Finished 'dev' profile ... in 19.75s` (exit 0). **A debug build does not require `../dist`** — only `tauri build`/release embeds `frontendDist`, and `beforeBuildCommand` already runs `npm run build`.

Dependency direction verified: `cargo tree -p rest-debug-core --depth 1` → `directories v5.0.1, reqwest v0.12.28, serde v1.0.229, serde_json v1.0.154, thiserror v2.0.21, tokio v1.54.1, toml v1.2.3, url v2.5.9` — **no `tauri`, no UI dependency**. `cargo tree -p rest-debug-shell --depth 1` → `rest-debug-core, serde, serde_json, tauri v2.13.0` (build-dep `tauri-build v2.8.0`).

Frontend dependency set: `@playwright/test 1.64.0, @sveltejs/vite-plugin-svelte 7.3.2, @tauri-apps/api 2.13.0, @tauri-apps/cli 2.13.0, @tsconfig/svelte 5.0.9, @types/node 26.6.11, svelte 5.59.2, svelte-check 4.7.9, typescript 6.0.3, vite 8.4.1`.

Icons generated: `src-tauri/icons/{32x32.png,64x64.png,128x128.png,128x128@2x.png,icon.png,icon.icns,icon.ico}` via `scripts/generate-icon-source.mjs` + `npx tauri icon`; the temporary source was removed and the mobile/store variants were deleted (desktop-only project).

### Working tree — changed surface

`git status --porcelain` → 25 entries. New: `Cargo.toml`, `Cargo.lock`, `crates/`, `src-tauri/`, `package.json`, `package-lock.json`, `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html`, `src/`, `scripts/`, `tests/`, `playwright.config.ts`, `docs/`, `planning/`. Modified: `.github/workflows/ci.yml`, `.gitignore`.

**Pre-existing deletions, not produced by this delivery:** `RESTFUL_Debug.pro`, `main.cpp`, `mainwindow.cpp`, `mainwindow.h`, `mainwindow.ui` — the tracked Qt prototype files. The repository `AGENTS.md` states they are absent from the working tree and must **not** be restored; they were already deleted before this work started. The security gate must not read them as a destructive change.

### Wave 0 gates

| Gate | Owner | State |
| --- | --- | --- |
| Acceptance + adversarial (AD-8) + coverage matrix audit | `tester-quality` | **PARCIAL** — adversarial verdict, DoD re-run and traceability audit delivered; the `docs/quality/` artifact and the `CA-009` e2e proof were closed in a second pass (in flight) |
| Design Gate (token standard + placeholder shell) | `designer` | dispatched |
| Security audit (always executed) | `security-reviewer` | **PASS** — see below |
| Documentation synchronization (plan task `T-007`) | `writer` | first session spent its budget on investigation only — **no edit applied**; re-dispatched in a fresh session with the verified edit map |
| Architectural baseline (repository issue #2) | `architecture` | dispatched — ADRs `0001`…`0006` |

### Security gate — **PASS** (2026-12-02)

The decisive result is the Tauri v2 ACL semantics, closed with a ten-link citation chain into the pinned `tauri 2.13.0` / `tauri-utils 2.11.0` / `tauri-build 2.8.0` / `tauri-codegen 2.8.0` sources in the local cargo registry:

| # | Evidence | Fact |
| --- | --- | --- |
| 1 | `tauri-2.13.0/src/webview/mod.rs:2229-2237` | The rejection gate: `if (plugin_command.is_some() \|\| has_app_acl_manifest \|\| !is_local) && cmd != FETCH_CHANNEL_DATA_COMMAND && invoke.acl.is_none() { reject }` |
| 2 | `tauri-2.13.0/src/webview/mod.rs:2221-2227` | `plugin_command` is `Some` only for the `plugin:` prefix |
| 3 | `tauri-2.13.0/src/ipc/authority.rs:120,132-134` + `tauri-utils-2.11.0/src/acl/resolved.rs:250` + `src/acl/mod.rs:296-298` | `has_app_acl_manifest` ⇔ the manifest map contains `__app-acl__` |
| 4 | `tauri-build-2.8.0/src/acl.rs:419-425` | `__app-acl__` only enters the map when the app declares its own permission manifest; our `build.rs` calls `tauri_build::build()` with no attributes → **no app manifest** |
| 5 | `target/debug/build/rest-debug-shell-*/out/acl-manifests.json` | Keys are `core`, `core:app`, `core:event`, `core:image`, `core:menu`, `core:path`, `core:resources`, `core:tray`, `core:webview`, `core:window` — **no `__app-acl__`** |
| 6 | `target/debug/build/rest-debug-shell-*/out/capabilities.json` | `{}` — the resolved capability set is empty |
| 7 | `tauri-2.13.0/src/webview/mod.rs:2108-2135` + `src/manager/mod.rs:369-383` | `is_local` is `true` in dev (`devUrl` → `http://localhost:1420`) and in production (`tauri://localhost`) |

**Conclusion:** app-defined commands are **not** ACL-gated under these conditions. The 23 commands registered at `src-tauri/src/lib.rs:13-37` stay invocable from the local origin in both dev and production. **No `src-tauri/capabilities/default.json` is required.** The empty capability set is not minimalism by omission — it is the correct and sufficient state for the documented architecture: the frontend talks only through `invoke()` of the app commands; the runner polling is exposed as app commands (`get_debug_events` / `clear_debug_events`, `src-tauri/src/lib.rs:29-30`), so `core:event` is not needed; the window is declared once in `tauri.conf.json`, so `core:window` is not needed; paths are resolved in the Rust core via `directories`, so `core:path` is not needed.

**Forward rule recorded:** if a later wave migrates the runner from polling to push events, the minimum addition is `src-tauri/capabilities/default.json` with `core:event:allow-listen` + `core:event:allow-unlisten` (plus `allow-emit` only if the frontend emits), with a restricted event scope — **never `core:default`**, which bundles `core:path:allow-resolve-external-bin`, 27 `core:window` commands, `core:event:allow-emit-to` and seven further manifests.

**Dependency scan:** `npm audit --audit-level=low` → `found 0 vulnerabilities` (91 dependencies). `cargo audit` is **absent from the toolchain** (`cargo audit --version` → `error: no such command: 'audit'`) and was deliberately **not** installed (read-only boundary). Substitute: an OSV API query over the 459 registry crates of `Cargo.lock` → **one** finding, `RUSTSEC-2026-0543` "chrono is unmaintained" (`chrono@0.4.45`, informational/unmaintained, no CVSS, no categories), and `cargo tree --workspace -i chrono --all-features` → `warning: nothing to print.` — it is a lockfile entry of a non-compiled target, outside the compilable graph. **No known security advisory in the pinned set**, with the honest caveat that the source was the OSV mirror, not `cargo-audit`.

**Blocking assessment of the medium findings:** none of M2 (actions not pinned by SHA), M3 (`Cargo.lock` untracked) and M4 (`.gitignore` has no credential patterns) blocks the wave 0 acceptance — the executable surface is inert, there is no runtime secret, no user data and no distributable artifact build, and the CI runs on `pull_request`/`push` to `main` with `contents: read`, so a compromised action tag could at most exfiltrate a read-only `GITHUB_TOKEN` and mutate the job workspace. **They must be fixed before the pipeline gains any privilege** (`id-token`, `packages: write`) or a persistent cross-branch cache. All three are routed to the `implementer` as one fix task.

### Wave 0 acceptance gate — adversarial findings (owner: `tester-quality`)

The reviewer re-ran all eight commands itself (all exit 0) and proved that `cargo clippy --workspace --all-targets --all-features` really covers both crates and every target via `--message-format=json` (`rest_debug_core|lib`, `rest-debug-shell|rest_debug_shell|lib`, `rest-debug-shell|rest-debug|bin`, `rest-debug-shell|build-script-build|custom-build`). The core crate's isolation was re-proved: `cargo tree -p rest-debug-core --depth 1` → no occurrence of `tauri`, `gtk`, `webkit` or `svelte` anywhere in the tree. The claim that the Rust CI job does not depend on `dist/` was tested by moving `dist/` aside and re-running the suite → exit 0.

**Coverage matrix: 0 of 45 rows `coberto` after wave 0 — and that is the correct result.** Every `RF-`, `RN-` and `CA-` row still points at an artifact that does not exist yet (`wizard.rs`, `http.rs`, `mock-adapter.ts`, the domain e2e specs, the Rust integration tests). No orphan ID was detected: all 45 rows reference IDs that exist in `req-0001`. `CA-009` and `CA-013` are the only rows whose deterministic half already passes; both stay `pendente` because their browser-observation half does not exist.

| # | Divergence | Severity | Owner |
| --- | --- | --- | --- |
| D-1 | `src-tauri/src/state.rs` is listed as `create` by contract §2.3 (`contract-0001:95`) but does not exist | P2 | `implementer` — shell wave (its types depend on the W1 runner controller) |
| D-2 | The four commands whose contract declares a *shape* (`WizardInput`, `NewWorkspaceInput`, `CollectionInput`, `EnvironmentInput`) use the argument name `input`, while `send_request` uses `spec` — the API is not self-consistent (`commands.rs:85,98,131,151`) | P2 | `writer` — fix the argument table |
| D-3 | `ShellError.kind == "not_implemented"` is not in the error table of `api-req-0001.md:175-201` | deviation | already recorded — replaced in waves 1–3 |
| D-4 | `.playwright-mcp/` and `.vscode/` are untracked and **not** gitignored | P2 | `implementer` — same fix task as the security M4 |
| D-5 | Contract §4.2 (`contract-0001:198`) states that `check:i18n`, `check:tokens` and `e2e` "do not exist yet" | P2 | `writer` — already in the T-007 edit map |
| D-6 | The i18n parity check uses `en` as the reference (`scripts/check-i18n-keys.mjs:16`), so a divergence from `en` **and** between `pt`/`es`/`it` is detected | PASS | — |
| D-7 | `scripts/check-design-tokens.mjs:23-31` matches hex / `rgb()` / `hsl()` / `oklch()` / `lab()` / `lch()` / `color()` but **not** named CSS colours, and a 5- or 7-digit hex slips through | P3 | `tester-quality` owns the convention (`OQ-004`); `implementer` applies the checker change |
| D-8 | Contract §2.4 artifacts `src/lib/api/**` do not exist (expected — wave 4) | — | `implementer` |
| D-12 | The ledger recorded `gzip: 13.29 kB` for the frontend bundle; the real value is `16.23 kB` (identical raw size, 41.98 kB) — a captured output from an earlier source state | P3 | corrected in this ledger |
| D-13 | `npm run e2e` runs against the Vite dev server, **not** against a mock adapter — `src/lib/api/mock-adapter.ts` does not exist, so the clause "the e2e run observes the mock adapter" (`contract-0001:107`) is unsatisfied until wave 4 (`T-041`) | P2 | `implementer` — wave 4 |

**Traceability audit: PASS.** All 26 wave 0 files carry `req-0001 · <ID>` in the native header comment, using the `·` separator (U+00B7) and IDs rather than titles. Accepted exceptions, each justified by the format itself: `package.json`, `src-tauri/tauri.conf.json`, `src/lib/i18n/{en,pt,es,it}.json` (strict JSON cannot carry comments), `Cargo.lock`, `package-lock.json`, `src-tauri/gen/schemas/*`, `src-tauri/icons/*`. Three P3 observations on granularity only: `src-tauri/src/lib.rs:1` cites the `RF` range but not the `CA` range although it registers the 23 commands; `src/lib/theme/theme.ts:1` cites only `RF-009` although it also serves `RN-022`/`CA-013`; `scripts/generate-icon-source.mjs:2` cites `RF-009` for an icon artifact.

**The `CA-009` literal clause — analysis and the approved technique.** The current spec only covers a **locale** fallback (`fr-FR` → English), which is a different thing, and `src/lib/i18n/index.ts:7-10` imports the catalogs statically, so a key physically absent from a catalog on disk is impossible — while the static parity check would fail on any such removal. The clause is satisfiable without weakening parity: intercept the catalog module request and serve it **without** the key, leaving the on-disk catalog untouched. On the Vite dev server the JSON is served as an ES module, so the intercepted body must be a module, not raw JSON. The proof must show the **English** text for the missing key while another key of the same catalog still renders in **Portuguese** — that combination distinguishes a *key* fallback from a *locale* fallback. Approved and in flight.

### Security gate — partial report (2026-12-02), evidence accepted

The `security-reviewer` reached its step budget before emitting the AD-6 envelope. The evidence collected is real and is recorded here; the two open items were re-dispatched to the same session (context preserved).

**Established facts**

| Item | Finding | Evidence |
| --- | --- | --- |
| Command surface | 23 handlers, all returning `ShellError{kind:"not_implemented"}`; effective attack surface is nil in this wave. No `unwrap`/`expect`/`panic!` in the handlers. | `src-tauri/src/commands.rs:80-230` |
| Capability set | **Empty and minimal.** No `src-tauri/capabilities/` directory, no `capabilities` key in `tauri.conf.json`, resolved set → `{}`. No plugin registered; `src-tauri/Cargo.toml:22-26` declares only `rest-debug-core`, `serde`, `serde_json`, `tauri`. | `target/debug/build/rest-debug-shell-*/out/capabilities.json` → `{}`; `src-tauri/src/lib.rs:12-38` |
| CSP | Present and reasonably tight. `script-src` is **not** declared → inherits `default-src 'self'` → no `unsafe-inline`/`unsafe-eval` for scripts. `connect-src 'self' ipc:` → the frontend cannot issue arbitrary HTTP; all traffic goes through `reqwest` in the Rust core. | `src-tauri/tauri.conf.json:25` |
| Frontend | No `innerHTML`/`@html`/`eval`/`new Function`. Only `localStorage` use is the theme key, validated by `isTheme()` before use. No embedded secret. No `@tauri-apps/api` import yet. | `src/lib/theme/theme.ts:15,21-23,28,35-38`; `src/App.svelte:42-68` |
| Node scripts | No `child_process`/`exec`/`spawn`; no external input; `generate-icon-source.mjs` writes to an operator-chosen CLI path and is not run by CI. | `scripts/*.mjs` |
| CI — permissions | `permissions: contents: read` at workflow level; no `pull_request_target`, no `workflow_run`. **No `${{ github.event.* }}` interpolation inside any `run:` block** — the only expansions are job-local step outputs → no script injection. | `.github/workflows/ci.yml:15-16` |
| Dependency posture | `reqwest` with `default-features=false` + `rustls-tls` → no native TLS. Dev dependencies pinned to exact versions (no `^`/`~`). | `Cargo.toml:22-27`; `package.json:16-28` |

**Findings ranked (from the partial report)**

| Severity | Finding | Disposition |
| --- | --- | --- |
| Medium | `Cargo.lock` is **untracked** (`git status` → `?? Cargo.lock`). This is an application, not a library: the lockfile must be committed, otherwise CI resolves new versions on every build. | fix at commit time — no file change needed, the file exists and is not ignored |
| Medium | `.gitignore` does not cover `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `credentials*`, `*.token`, nor `.playwright-mcp/`, `.vscode/`. The product will store API credentials in environments. | **queued as a fix task for the `implementer`** |
| Medium | The four CI actions are not pinned to a commit SHA: `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `actions/setup-node@v4`. Mutable tags are a supply-chain surface. | **queued as a fix task for the `implementer`** |
| Medium | `style-src 'self' 'unsafe-inline'` allows CSS injection/exfiltration in the webview. | accepted for this wave; re-checked at the wave 4 Design Gate |
| Low/Medium | `object-src`, `frame-src`, `base-uri`, `form-action` are not declared (they inherit `default-src 'self'`); `img-src` allows `data:`. | accepted for this wave; re-checked at the wave 4 Design Gate |
| Low | OS packages installed without version pinning; `npm ci` runs dependency lifecycle scripts; the Rust cache is written on fork PRs. | accepted, documented |

**Forward-looking findings routed to later waves (not wave 0 blockers)**

| Wave | Requirement | Origin |
| --- | --- | --- |
| W1–W3 | `delete_collection(file_stem)` and `delete_environment(slug)` take a filename fragment from the frontend — path traversal by construction. Validate against `^[A-Za-z0-9_-]+$`, reject `..`, `/`, `\`, absolute prefixes, `canonicalize()` and confirm the result stays inside the data root, reject symlinks (TOCTOU). | `src-tauri/src/commands.rs:138,158` |
| W5 | `git_commit`/`git_pull`/`git_push` pass user strings to the `git` binary as a child process — use `--` before paths, neutralise `core.hooksPath`, never interpolate into a shell. | `src-tauri/src/commands.rs:197-218` |
| W4 | The response viewer must render response bodies as escaped text (never `{@html}`), and the CSP should declare `script-src 'self'` explicitly instead of relying on inheritance. | `src-tauri/tauri.conf.json:25` |
| W1–W3 | `ShellError.path` must carry a path **relative to the data root**, never an absolute filesystem path. | `src-tauri/src/commands.rs:36` |

### SonarCloud consultation (repository `AGENTS.md` requires it before and after every change)

Read-only API query on 2026-12-02, project key `rodabarbosa_REST_Debug`, organization `rodabarbosa`:

| Query | Result |
| --- | --- |
| `GET /api/issues/search?componentKeys=rodabarbosa_REST_Debug` | HTTP 200 — **5 open issues, all of them legacy C++ code smells in `mainwindow.cpp` / `main.cpp`** (`cpp:S5827`, `cpp:S5025` CRITICAL, `cpp:S2209`, …), created 2018, last updated 2026-11-29 |
| `GET /api/project_analyses/search?project=rodabarbosa_REST_Debug` | HTTP 200 — **1 analysis only**, revision `26558374c03ff150d5861864a171ba34c8add980` (= `main`, before this branch) |
| `GET /api/measures/component?metricKeys=alert_status,bugs,vulnerabilities,code_smells,coverage,security_hotspots,reliability_rating` | HTTP 200 — `bugs 0`, `vulnerabilities 0`, `security_hotspots 0`, `code_smells 5`, `reliability_rating 1.0`; **`alert_status` absent → the quality gate has not been evaluated for the new sources** |

**Decision — the 5 open findings are not filed as separate issues.** They are code smells in the retired Qt/C++ prototype, and this delivery's working tree already deletes those files (the repository `AGENTS.md` states they are absent and must not be restored). They are therefore *resolved by* the change, not unresolved. They will survive the next analysis only until the deletion merges into `main`. Action taken instead of filing five noise issues: the finding list is recorded here and will be stated explicitly in the pull-request body, so the reviewer can see that the SonarCloud debt shown before the merge belongs to code the PR removes. The new Rust/Svelte sources have not been analysed yet — the first analysis of this branch will come from `.github/workflows/sonarcloud.yml` on the pull request, and its verdict becomes a gate input.

**Re-check obligation:** after the pull request analysis runs, re-query the same three endpoints and compare `bugs`, `vulnerabilities`, `code_smells`, `coverage` and `alert_status` against this baseline.

## Repository issue mapping — what this delivery closes

The repository `AGENTS.md` makes issues #1–#16 the authoritative outstanding-work list, and requires that work not completed in a session be filed as an issue with a clear English problem description. Read-only API query on 2026-12-02 (`GET /api/repos/rodabarbosa/REST_Debug/issues?state=all`):

| Issue | Title | Relation to this delivery | Disposition |
| --- | --- | --- | --- |
| #1 | Scaffold the Rust + Tauri + Svelte application foundation | **This delivery's wave 0 is exactly this issue.** Its acceptance criteria: `cargo check`/`clippy -- -D warnings`/`fmt --check`/`test` pass; `npm run check` and `npm run build` pass; **`npm run tauri dev` opens a window**; the README documents the prerequisites and the bootstrap commands. | **Gap found:** `package.json` has **no `tauri` script** (scripts are `dev`, `check`, `build`, `check:i18n`, `check:tokens`, `e2e`), so `npm run tauri dev` cannot run. Queued in the implementer fix task. The window cannot be verified on macOS/Windows from this environment — only Linux. |
| #2 | Define and document the vertical-slice architecture baseline | Requires ADRs in `docs/decisions/`. | **Dispatched to `architecture`** — ADRs `0001`…`0006`. The Quality Gate checks architectural conformance, and a deviation without an approved ADR is a blocker; without these ADRs there is no baseline to conform to. |
| #3 | Implement the REST request/response engine | Waves 3 and 4 (request editor, response viewer, transport). | Partially delivered by this MVP; the issue stays open until the wave 4 interface is in. |
| #4 | Implement the gRPC client with protobuf support | **Out of scope of `req-0001`** — not mentioned in the demand, the requirement or the specification. | Remains open, untouched. |
| #5 | Implement the SOAP/WSDL client runtime | Same — out of scope of `req-0001`. | Remains open, untouched. |
| #6 | Implement OpenAPI schema import | Same — out of scope of `req-0001`. | Remains open, untouched. |
| #7 | Implement WSDL schema import | Same — out of scope of `req-0001`. | Remains open, untouched. |
| #8 | Implement internationalization for English, Portuguese, Spanish and Italian | **Delivered by wave 0** — four catalogs with a parity check and an English fallback. | Closed by this delivery (subject to the `CA-009` literal clause being proved). |
| #9 | Implement light and dark theme switching | **Delivered by wave 0** — semantic tokens, light/dark/system, persisted choice. | Closed by this delivery, subject to the Design Gate verdict and to the browser test reaching all three modes. |
| #10 | Create UI prototypes in Google Stitch | Not part of `req-0001`; the demand file says prototypes are made in Google Stitch. | Remains open. |
| #11 | Set up CI/CD quality gates | **Delivered by wave 0** — `ci.yml` now really runs the eight commands, with the Tauri system dependencies and the Playwright browser. | Partially closed: the criteria "wire the resulting status checks into the branch protection rules for `main`" and "a deliberate lint or test failure blocks the merge" require the repository owner (branch protection is owner-only). The remaining owner action is recorded as a pendência. |
| #12 | Define contribution standards and AI usage policy | Requires `CONTRIBUTING.md`. | Remains open, untouched — outside `req-0001`. |
| #13 | Define the test strategy and acceptance-criteria traceability | **Partially delivered** — the three test layers, the `CA-#` convention and the traceability rule are defined in `req-0001` §6.3, the contract §4.1 and the plan §6. | Stays open until the representative test per layer exists (the Rust integration tests land with `T-014`) and the test-strategy document is linked from the README. |
| #14 | Remove the legacy Qt/C++ prototype files from the repository | **This delivery records the deletion** — the five files are deleted in the working tree and will be deleted in `HEAD` by the pull request. | Closed by this delivery. |
| #15 | PR: rewrite README and add repository governance and CI workflows | **An open pull request** — `main` ← `ci-cicd`, 4 commits, 5 files, +310/−2, `mergeable: true`, no review comments. Our branch `feat/rest-client-mvp` was cut from `ci-cicd`. | The final pull request of this delivery must be opened from `feat/rest-client-mvp` and will include the `ci-cicd` commits. The owner merges. |
| #16 | Configure the SONAR_TOKEN secret for SonarCloud analysis | Requires a repository secret the owner must create. | Remains open — owner action, outside the code. |

**Consequence for the delivery closure:** the final pull request body must state, per issue, what it closes and what it leaves open, and it must name the owner-only actions (branch-protection status checks, `SONAR_TOKEN`, the merge itself).

## Evidence

### Environment (read-only verification, before any delegation)

| Check | Command | Result |
| --- | --- | --- |
| Rust toolchain | `rustc --version` / `cargo --version` | `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / `cargo 1.99.1` |
| Rust lint/format | `cargo fmt --version` / `cargo clippy --version` | `rustfmt 1.10.0-stable` / `clippy 0.1.99` |
| Node/npm | `node --version` / `npm --version` | `v26.13.1` / `12.2.3` |
| Tauri system deps | `pkg-config --exists webkit2gtk-4.1` | `webkit2gtk-4.1 OK`, `gtk3 OK` |
| Crates registry reachable | `cargo fetch` (scratch project) | downloaded `reqwest`/`tokio`/`serde`/`toml`/`thiserror` dependency trees |
| npm registry reachable | `npm view …` | `npm:200` |
| Git | `git --version` | `2.56.1` |

### Stack feasibility probe (scratch project outside the repo, `/tmp/opencode/stackprobe`)

| Check | Command | Result |
| --- | --- | --- |
| Svelte 5 + TS 6 + Vite 8 type check | `npm run check` | `svelte-check found 0 errors and 0 warnings` |
| Svelte 5 production build | `npm run build` | `✓ built in 278ms`, `dist/assets/index-FLNvHfAc.js 35.67 kB` |
| Tauri 2 Rust compile | `cargo build` | `Finished dev profile … in 4m 20s` (`tauri v2.13.0`, `tauri-build v2.8.0`, `tao v0.38.0`, `webkit2gtk v3.0.0`) |

Resolved version matrix (verified against the live registries on 2026-12-02):

| Component | Version | Note |
| --- | --- | --- |
| `tauri` / `tauri-build` | `2` (2.13.0 / 2.8.0) | stable line; `tauri 3.0.0-alpha` is prerelease → excluded |
| `@tauri-apps/cli` / `@tauri-apps/api` | 2.13.0 | |
| `svelte` | 5.59.2 | |
| `vite` | 8.4.1 | requires Node `^20.19.0 \|\| >=22.12.0` → met by v26.13.1 |
| `@sveltejs/vite-plugin-svelte` | 7.3.2 | peer `svelte ^5.46.4`, `vite ^8` |
| `svelte-check` | 4.7.9 | peer `typescript ^5 \|\| ^6` |
| `typescript` | 6.0.3 | **not** 7.0.2 — `svelte-check@4.7.9` rejects `typescript ^7` |
| `reqwest` | 0.12 (`rustls-tls`) | |
| `tokio` | 1 (`full`) | |
| `serde` / `serde_json` | 1 | `derive` feature |
| `toml` | 1.x | |
| `thiserror` | 2 | |

## Open items

- `⏳ PENDENTE [aprovação do cliente] — dono: usuário` — formal sign-off of `req-0001` (registered in the requirement's Clarification Log). Non-blocking: does not change scope, rules or acceptance criteria.
- `⏳ PENDENTE [README.md da raiz ainda não sincronizado com o scaffold] — dono: writer` — **CLOSED** by `T-007`. `README.md` is 132 lines with sections Vision, Capabilities, Technology stack, Architecture, Workspace layout, Internationalization and theming, Getting started, Verification, Contributing, CI/CD, Roadmap, License. `grep -n "cargo test --workspace" README.md` → lines 73, 83, 104.
- `⏳ PENDENTE [prosa desatualizada em docs/requirement/analise/analise-req-0001.md:70] — dono: writer` — **CLOSED** by `T-007`. `docs/requirement/analise/analise-req-0001.md:71` now reads "the 23 commands" and cross-references `src-tauri/src/lib.rs:14-36`; the quality report's pendência was closed at `docs/quality/2026-12-02-wave0-quality-gate.md:417`. `grep -rn "22 commands" docs/` → no output, exit 1.
- `⏳ PENDENTE [contagem de comandos corrigida em api-req-0001.md] — dono: writer` — **CLOSED.** `docs/requirement/api/api-req-0001.md:47` now states 23 commands; the HTTP proxy is declared out of scope at `:48` with the evidence that the string "proxy" appears nowhere in the demand, the requirement or the specification; change history at `:300`; Clarification Log at `:313-314`. Validator re-run → `[PASS] Nenhum erro estrutural encontrado.` `EXIT_CODE=0`.
- `⏳ PENDENTE [CI runner sem dependências de sistema do Tauri] — dono: orchestrator` — mitigated by plan task `T-003` (explicit apt step in the CI Rust job).
- `⏳ PENDENTE [convenção do que conta como cor literal em npm run check:tokens] — dono: tester-quality` — **DECIDED** (owner `tester-quality`) at `docs/quality/2026-12-02-wave0-quality-gate.md:341-407`: any expression under `src/` naming a colour is a literal except inside `src/lib/theme/tokens.css`; hex 3/4/5/6/7/8 digits, functional `rgb/rgba/hsl/hsla/hwb/lab/lch/oklab/oklch/color()`, and CSS named colours except `transparent`, `currentColor`, `inherit`. **The checker script was NOT edited by `tester-quality`** — extending `scripts/check-design-tokens.mjs` is queued to `implementer` (it overlaps the Design Gate finding D-14).
- `⏳ PENDENTE [cobertura da matriz] — dono: tester-quality` — all 45 matrix rows start as `pendente`; a row only becomes `coberto` with a real artifact plus evidence in this ledger.
- `⏳ PENDENTE [análise estática do SonarCloud ainda não configurada para Rust/TypeScript] — dono: orchestrator (proposta de solução abaixo)` — `sonar-project.properties` (6 linhas) foi escrito para o protótipo C++: define apenas `projectKey`, `organization`, `host.url`, `sources=.`, `sourceEncoding` e `exclusions`. **Não há** `sonar.rust.coverage.reportPaths`, `sonar.javascript/typescript.lcov.reportPaths` nem `sonar.test.inclusions`, e a pipeline de CI não produz relatório de cobertura (`cargo llvm-cov` / `lcov`). Consequência: a condição de cobertura da quality gate **não é avaliada** — o que não reprova o PR, mas também não produz sinal. **Proposta fundamentada (não executada — ampliação de escopo em relação ao produto pedido):** quando a suíte de testes definitiva existir (onda 4, `T-048`), acrescentar ao `ci.yml` a produção de `lcov` e `cargo llvm-cov`, e ao `sonar-project.properties` os `*.coverage.reportPaths` e `sonar.test.inclusions=**/tests/**,**/crates/*/tests/**`. **Sem `exclusions` novas** — o `AGENTS.md` do repositório proíbe rebaixar o quality gate por exclusão. Bloqueante: **não** — nenhum critério de aceite depende disso; o único impacto é a observabilidade do quality gate no PR.

## Documentation set (owner: `writer`) — delivered and validated

| Artifact | Path | State |
| --- | --- | --- |
| Constitution | `docs/constituicao.md` | created |
| Architecture and technology stack | `docs/architecture-tech-stack.md` | created |
| Business requirement | `docs/requirement/req-0001-rest-client-mvp.md` | RF-001…RF-009, RN-001…RN-022, CA-001…CA-014, RSK-01…RSK-05 |
| Technical specification | `docs/requirement/spec/req-0001-rest-client-mvp.spec` | 40+ target paths, Mermaid class/sequence/flow, adapter boundary, TOML schema, CA→command matrix |
| Executable contract | `docs/requirement/contract/contract-0001-rest-client-mvp.md` | candidate target matrix, dependencies, binary PASS/FAIL table per CA |
| Command contract | `docs/requirement/api/api-req-0001.md` | **23** Tauri commands, argument/result/error shapes |
| Data dictionary | `docs/requirement/did/did-req-0001.md` | DER explicitly `N/A` (no relational store) |
| Cross-artifact analysis | `docs/requirement/analise/analise-req-0001.md` | 10 checks, `APROVADO` |
| Quality checklist | `docs/requirement/checklist/checklist-req-0001.md` | 8/8 dimensions `Pass`, `APROVADO` |
| Root TOC | `docs/README.md` | 9 artifacts + reading order |

### Documentation evidence

- Validator: `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` →
  `=== Validação OKF & Spec-Driven (10 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `EXIT_CODE=0`
- Placeholder sweep over `docs/` → `NO_MARKERS_FOUND`
- Spec Readiness Gate → `PASS` (R-01…R-07), `docs/requirement/contract/contract-0001-rest-client-mvp.md:226`

## Architecture decision records — issue #2 baseline (owner: `architecture`)

Six ADRs were authored for repository issue #2 (ADRs do not exist yet — `docs/decisions/` was to be created by issue #2):

| ADR | File | Decision | Traceability carried |
| --- | --- | --- | --- |
| ADR-0001 | `docs/decisions/0001-vertical-slice-organisation.md` | vertical slices; Svelte → Tauri commands → Rust core | `req-0001 · RF-003 · RN-007 · RN-009` |
| ADR-0002 | `docs/decisions/0002-toml-persistence.md` | TOML persistence under a user-chosen data root | `req-0001 · RF-001 · RF-002 · RN-002 · RN-005 · RN-006 · RN-009 · RN-020` |
| ADR-0003 | `docs/decisions/0003-transport-and-tls.md` | transport and TLS posture (rustls, no native TLS, proxy out of scope) | `req-0001 · RF-006 · RN-013 · RN-014 · RN-015` |
| ADR-0004 | `docs/decisions/0004-desktop-shell-security-model.md` | desktop shell security model | `req-0001 · RF-004 · RF-008 · RN-012 · RN-019 · RN-020 · RN-022` |
| ADR-0005 | `docs/decisions/0005-execution-model-runner-and-trail.md` | runner controller and activity trail | `req-0001 · RF-006 · RF-007 · RN-013 · RN-014 · RN-015 · RN-017 · RN-018` |
| ADR-0006 | `docs/decisions/0006-frontend-adapter-boundary.md` | frontend adapter boundary and mock adapter | `req-0001 · RF-009 · RN-021 · RN-022` |

Each ADR records 4–5 rejected alternatives with reasons, the consequences (including the not-yet-implemented items mapped to the plan task that will implement them) and the evidence citations.

### Documentation validator — first run after the ADR delivery

```bash
node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs; echo "exit=$?"
```

Result: **FAIL (exit 1)** — `=== Validação OKF & Spec-Driven (17 arquivos verificados) ===` with six identical errors:

```
[FAIL] [decisions/0001-vertical-slice-organisation.md] Ausência de frontmatter YAML (---) OKF v0.2
[FAIL] [decisions/0002-toml-persistence.md] Ausência de frontmatter YAML (---) OKF v0.2
[FAIL] [decisions/0003-transport-and-tls.md] Ausência de frontmatter YAML (---) OKF v0.2
[FAIL] [decisions/0004-desktop-shell-security-model.md] Ausência de frontmatter YAML (---) OKF v0.2
[FAIL] [decisions/0005-execution-model-runner-and-trail.md] Ausência de frontmatter YAML (---) OKF v0.2
[FAIL] [decisions/0006-frontend-adapter-boundary.md] Ausência de frontmatter YAML (---) OKF v0.2
```

Root cause, read from the validator source `~/.config/opencode/skills/documentation/scripts/validate-docs.cjs:77-106`: every `.md` under `docs/` except `docs/README.md` must open with a YAML frontmatter block carrying `type:`, `title:`, `resource:`, `status:` and `domain:`, and `domain.author` must name a human being (an agent name is rejected). The ADRs were written with the header metadata as body bullets instead.

**Owner: `architecture`.** Re-dispatched write-only with the exact frontmatter block for each file, plus the three cross-reference corrections the ADRs themselves reported (ADR-0002/0003 title added to the ADR-0004 cross-reference; the unfounded `Related: ADR-0004` removed from ADR-0003, whose relation is to the transport posture rather than to the shell security model).

### Cross-artifact convergence after the ADR series (owner: `writer`)

The ADRs were not reachable from the architecture overview nor from the documentation index, and the `req-0001 ↔ ADR` traceability was invisible. Dispatched to `writer`: an "Architecture decision records" section in `docs/architecture-tech-stack.md`, the `docs/decisions/` group in `docs/README.md` and the reading order, the ADR mapping in the requirement's existing traceability section, and a compact traceability cross-reference in the contract.

### Second sweep finding — "22 commands"

```bash
grep -rn "22 commands" docs/
```

Returns exactly one occurrence: `docs/quality/2026-12-02-wave0-quality-gate.md:411`, a pendência row of the `tester-quality` report quoting the now-corrected prose of `analise-req-0001.md:70`. Routed to `tester-quality` to close the pendência in its own report (the file is its artifact); the row must not keep the literal string.

**Resolved (2026-12-02, `tester-quality`):** the report now marks D-5 `RESOLVED` at `:100-106`, closes the two stale writer pendências at `:416-417`, records the closure at `:73` and bumps `version: 1.2.0` at `:32`. `grep -rn "22 commands" docs/` → no output, exit 1. The only remaining literals are historical records in this ledger (`:328`, `:397`, `:400`), whose original wording is intentionally preserved as the audit trail.

## Design Gate — wave 0 — FAIL (owner: `designer`)

Verdict: **FAIL** — not for missing wave 4 features, but for 17 token-system deviations that would propagate into wave 4. Severity: 4 P1, 9 P2, 4 P3. Screenshots captured in `temp/revisao-visual-20261202-w0-foundation/` (8 PNG, displayed in the AD-6): 1440×900 light/dark, 768×800 dark, dark+focus. Viewports measured at 1440×900 and 768×800 across all three appearance modes (7 states, including system mode against a live dark OS). Zero overlap, zero clipping, zero overflow, zero colour drift from the computed tokens.

The visual standard is written at `docs/design-system/padrao-visual.md` (634 lines, English, 17 sections): §5 colours with measured contrast matrix, §6 six-step type scale, §7 contiguous 4px spacing, §8 17 components × 9 states, §9 motion, §15 the 17 deviations.

Fix list, ordered by damage/effort. Prerequisites for wave 4: D-01, D-02, D-03, D-04, D-07, D-08, D-10. After the fix, the seven screens must be recaptured, the audit re-run and the gate reissued.

| ID | `file:line` | Sev | Fix |
| --- | --- | --- | --- |
| D-01 | `src/app.css:13-23` | P1 | Do not set `font-size` on `html`; use `body` or `px`. Computed root must be 16px (currently 15px → every `rem` measures −6.25%). |
| D-02 | `src/lib/theme/tokens.css:114` | P1 | `--color-text-muted` ≥ 4.5:1 against bg, surface and surface-sunken in both appearances (currently 3.75:1 dark/surface, 4.24 dark/bg, 4.34 light/sunken). |
| D-03 | `src/lib/theme/tokens.css:115` | P1 | Add `--color-text-on-accent` / `--color-text-on-danger` ≥ 4.5:1; retire `--color-text-inverted` in component usage (currently 2.43:1 dark/accent). |
| D-04 | `src/lib/theme/tokens.css:39-40`, `:111-112` | P1 | Add `--color-border-control` ≥ 3:1 against its own surface; apply it to controls (currently border/surface 1.22–1.48). |
| D-05 | `src/lib/theme/tokens.css:37`, `:110` | P2 | `raised` ≠ `surface` in light; `sunken` darker in light and lighter in dark. |
| D-06 | `src/lib/theme/tokens.css:44` | P2 | Declare accent as a fill or add `--color-accent-text` ≥ 4.5:1. |
| D-07 | `src/lib/theme/tokens.css` | P2 | Add the §5–§9 tokens: success/warning/info + soft/hover, on-accent/on-danger/disabled, code-bg, surface-disabled, border-control, selection, scrollbar, border-width, focus-ring-*, control-height-*, duration-*, ease-*, z-*, font-size-xs, line-height-tight/relaxed, font-weight-medium. |
| D-08 | `src/lib/theme/tokens.css:71-73` | P2 | Six-step type scale (xs…2xl). |
| D-09 | `src/App.svelte:120,128,129,140,149` | P2 | Declare and reference `--border-width`, `--focus-ring-width`, `--focus-ring-offset`. |
| D-10 | `src/lib/theme/tokens.css:11`, `:83` | P2 | `color-scheme: light` on `:root`; `color-scheme: dark` in the dark block. |
| D-11 | `index.html:3` | P2 | `document.documentElement.lang` follows the active locale. |
| D-12 | `src/lib/theme/tokens.css:69-76`, `:103-104` | P2 | Symmetric naming; rename primitives that lie in dark (`--palette-white`/`--palette-black`). |
| D-13 | `src/App.svelte:62-65` | P2 | Navigation as real controls with `aria-current`. |
| D-14 | `scripts/check-design-tokens.mjs` | P3 | Cover named colours, `color-mix()`, `hwb()` and scan `index.html` — overlaps OQ-004. |
| D-15 | `src/lib/theme/tokens.css:79-80`, `:125-126` | P3 | Derive shadows from the ramp via `color-mix`. |
| D-16 | `src/lib/theme/tokens.css:71` | P3 | Record the 15px body decision (§6.2) — no code. |
| D-17 | `index.html` | P3 | Favicon and `<meta name="theme-color">` following the appearance. |

Residual documentation pendência from the designer: index `docs/design-system/padrao-visual.md` in `docs/README.md` and reference it from `req-0001` (RF-009 / RN-022). Folded into the convergence pass below.

## Plan corrections (owner: `planner`) — PASS

`planning/001-rest-client-mvp.md` was corrected in place:
1. 22 → 23 commands at `:32`, `:519`, `:521`, `:522`, `:532` (the `T-041` criterion), with 19 non-git + 4 git.
2. Empty capability set — removed the `capabilities/*.json` mandate from `:251`→`:279` and `:841`→`:869`; new `PD-015` at `:111` records the ten-link ACL chain, description at `:275`, new `OQ-005` at `:903`, mapping at `:133`.
3. ID collision — `AD-001..AD-014` renamed to `PD-001..PD-014` (plan-decision namespace); namespace note at `:93`, new §2.1 at `:97-111` mapping subject → the six ADRs with six honest `— (no ADR covers this subject)` rows; citations updated at `:284,:357,:485,:594,:838,:841,:849,:899,:901,:912,:913`.
4. ADR series registered at `:52` and `:879`.

Verification: `grep -nE '22 (contracted )?commands|18 non-git'` → exit 1; `grep -n 'capabilities/\*.json'` → exit 1; `grep -nE '\bAD-0[0-9]{2}\b'` → exit 1. Matrix §6 unchanged (45 rows), 41 task IDs, six waves; the pointer file is byte-identical. Backup: `/tmp/opencode/plan-001-backup/001-rest-client-mvp.md.before`.

## Documentation validator — final state of this pass

`node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` →
`=== Validação OKF & Spec-Driven (18 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `EXIT=0`.
The six ADR frontmatter errors are resolved. **Remaining convergence work:** `req-0001` still needs `domain.version: 1.1.0` and one Clarification Log row; `contract-0001` still needs the §3.3 ADR cross-reference table, `domain.version: 1.1.0` and one Change History row; `docs/README.md` and `docs/architecture-tech-stack.md` already carry the ADR series. The writer agent hit its step ceiling after completing the latter two plus the requirement's §11.1 table; the remaining three edits are re-dispatched write-only.

## ADR cross-artifact convergence — closed (owner: `writer`)

- `docs/requirement/req-0001-rest-client-mvp.md:31` → `version: 1.1.0`; `:413` new Clarification Log row (Convergence, Resolved); §11.1 ADR table already present from the earlier writer pass.
- `docs/requirement/contract/contract-0001-rest-client-mvp.md:31` → `version: 1.1.0`; `:177` new `### 3.3 Governing architecture decisions` with six `../../decisions/<slug>.md` links (the `../decisions/` path from the earlier handoff would have resolved to `docs/requirement/decisions/` and broken the link — corrected by evidence); `:281` new Change History row.
- `docs/architecture-tech-stack.md` §8 and `docs/README.md` §2 already carry the six ADRs from the earlier writer pass.
- Validator: `=== Validação OKF & Spec-Driven (18 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `exit=0`.
- No `RF-`/`RN-`/`CA-` identifier, criterion, command or failure condition was changed.

Residual documentation item — **CLOSED** (`writer`, 2026-12-02). `docs/README.md:45` new Section 3 `Visual standard` with the link at `:49`, sections renumbered, reading-order item 4 at `:68`, ownership convention at `:86`, `version: 1.2.0` at `:12`; `docs/requirement/req-0001-rest-client-mvp.md:373` links `../design-system/padrao-visual.md` from §11.1 for `RF-009` / `RN-022`, `version: 1.2.0` at `:31`, Clarification Log at `:417`. Validator → `=== Validação OKF & Spec-Driven (18 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `exit=0`. No `RF-`/`RN-`/`CA-` identifier changed.

## Model change (explicit user instruction, 2026-12-02)

The user wrote verbatim: *"houve uma troca de modelo, aplique e aplique nos subagentes tambem"*. Session model is `opencode-go/hy4-flash`; the same model is now passed explicitly on every new `subagent` dispatch and on follow-ups to still-active agents. There is no `model` field in the runner config; `tools.opencode.models({provider:"opencode-go"})` confirms the model is active.

## Wave 1 — Core domain — observation PASS (2026-12-02)

Owner: `implementer` (`ses_dc93d8832ffeMhYdfzQ0mLx161`). Boundary respected: `crates/rest-debug-core/src/**` only; no `tests/**`, no other owner's file. The first agent run reached its step ceiling after writing the modules; a fresh-context follow-up with a three-command brief closed the observation.

| Command | Output | Exit |
| --- | --- | --- |
| `cargo fmt --all -- --check` | empty | 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `cargo clippy: No issues found` | 0 |
| `cargo test --workspace --all-features` | `cargo test: 39 passed (5 suites, 0.01s)` | 0 |

**Artifacts (13 files, 2304 lines):** `lib.rs` + the 12 modules `storage`, `config`, `workspace`, `collection`, `environment`, `interpolate`, `http`, `debug`, `git`, `wizard`, `runner`, `error`. The eleventh slice plus the shared `error` module — never describe this as "12 slice modules".

**Inline unit tests (39)** cover: RN-004/005/006/007/008/010/011/012/013/014/015/017/019/022 and CA-002/003/004/005/006/007/008/014. The API §4.2/§4.3 error taxonomy is covered by `every_kind_of_the_command_contract_is_reachable` (26 kinds).

**Corrections made inside the final observation:** `runner.rs` — `Duration` moved into `#[cfg(test)]`, `F: ... + Send + 'static`, `std::mem::drop` on the `JoinHandle`s; `interpolate.rs` — `sort_by_key(Reverse(len))` and pushing `&rest[start..]` instead of `rest` (the old branch duplicated the prefix, evidenced by `"  {{OPEN"`); `environment.rs` — `..EnvironmentDoc::default()` in the two tests.

**Deliberate deviations:** the seven error enums live in `error.rs` and are re-exported by their slices (reconciles the single-taxonomy brief with the §2.1 paths); `ErrorCode` exposes both `serialize_toml` and `toml_serialize`; `trigger_request` takes an injected closure because the transport is wave 3; `LoadedWorkspace` and `ExecutionResult` use manual `Serialize` to inject the `kind` discriminator.

**Not in wave 1 (owner tasks recorded, not defects):** `storage.rs` helpers → T-020; `config.rs`/`workspace.rs` lifecycle → T-021; `save_collection_doc`/`save_environment_doc` → T-022; `wizard.rs` state and commit → T-023/T-024; `execute_request`/`pretty_print_json` → T-030; git operations → wave 5.

**Pendências opened by this wave:**
- `⏳ PENDENTE [T-014 · integração] — dono: tester-quality` — `tests/interpolation.rs` (CA-005), `tests/collection_persistence.rs` (CA-003 document level). Wave 1 closing observation requires `cargo test -p rest-debug-core --test interpolation` → exit 0.
- `⏳ PENDENTE [T-015 · documentação de dados] — dono: writer` — align `did-req-0001.md` and the spec persistence section with the implemented fields, `schema_version` and ordering.

## Wave 2 — entry condition met

Wave 1 closing observation is **not yet complete** — `T-014` is still pending. `T-020`…`T-024` (implementer, `crates/rest-debug-core/src/**`) and `T-025` (tester-quality, `crates/rest-debug-core/tests/**`) are dispatched in parallel with `T-014` because their write boundaries are disjoint; the wave 2 closing observation waits for all four acceptance test files.

## Design Gate fixes (owner: `implementer`) — PASS

Session `ses_dc92d5d08ffevc0sB9oEaEhPZO`, model `opencode-go/hy4-flash` — the surgical redispatch after the first session exhausted its budget before any edit. All 17 deviations D-01…D-17 and the five infrastructure findings were closed in one iteration. Nine commands, all exit 0:

| Command | Output | Exit |
| --- | --- | --- |
| `cargo fmt --all -- --check` | empty | 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `Finished dev profile ... in 1.23s` | 0 |
| `cargo test --workspace --all-features` | `39 passed; 0 failed` | 0 |
| `npm run check` | `svelte-check found 0 errors and 0 warnings` | 0 |
| `npm run build` | `120 modules transformed` / `built in 465ms` / `index.css 8.63 kB`, `index.js 51.08 kB` | 0 |
| `npm run check:i18n` | `4 catalogs carry the same 14 keys` | 0 |
| `npm run check:tokens` | `8 source files scanned, no raw colour literal outside src/lib/theme/tokens.css` | 0 |
| `npm run e2e` | `5 passed (8.2s)` | 0 |
| `npm run tauri -- --version` | `tauri-cli 2.13.0` | 0 |

**Negative proof of the extended auditor:** injected `src/__token_probe.svelte` with `#ff0000` → `tokens: FAILED — 1 raw colour literal(s) outside src/lib/theme/tokens.css`, `NEG_EXIT=1`; after revert → `tokens: OK`, `EXIT=0`. This closes OQ-004 and D-14 with the implementer's own evidence.

**Measured contrast applied:** muted light `#475569` → 7.24 bg / 7.58 surface / 6.15 sunken; muted dark `#94a3b8` → 7.87 / 6.96 / 5.71; `--color-border-control` light 4.76 surface / 4.55 bg, dark 3.75 / 4.27; `--color-text-on-accent` light `#ffffff` 4.53:1, dark `#020617` 7.93:1; `--color-text-on-danger` light 4.83:1, dark 7.29:1; **new focus ring** `#0f172a` light (17.6:1 vs surface, 3.69:1 vs border) and `#ffffff` dark (18.4:1 / 4.76:1) — the previous blue ring measured ~1.05:1 against the new border, which would have made focus invisible; status tones success/warning/info light 5.02/5.02/7.90, dark 10.25/10.69/7.02.

**File evidence per deviation:** D-01 `src/lib/theme/tokens.css:1-213` + `scripts/check-design-tokens.mjs:23-77,:112-153`; D-02 `tokens.css:21,:54,:148,:182`; D-03 `tokens.css:56-57,:184-185` + `src/App.svelte:85-87,:175-179`; D-04 `tokens.css:52,:180` + `App.svelte:151,:198`; focus ring `tokens.css:75,:203`; D-05 `tokens.css:47-48,:174-176`; D-06 `tokens.css:62,:190`; D-07/D-08 `tokens.css:66-79,:101-132,:194-207` + `src/app.css:11,:31-34`; D-09 `tokens.css:116-118` + `App.svelte:152,:163-165,:198`; D-10 `tokens.css:12,:140`; D-11 `src/lib/i18n/index.ts:66-69` + `App.svelte:34,:46`; D-12 `tokens.css:26-27,:154-155,:46,:55,:56`; D-13 `App.svelte:24-29,:80-92,:169-180`; D-14 `scripts/check-design-tokens.mjs:23-77,:110-153`; D-15 `tokens.css:135-136,:210-211`; D-16 `src/app.css:25-29`; D-17 `index.html:7-12` + `App.svelte:31-43`.

**Infrastructure evidence:**
- `package.json:10` now has `"tauri": "tauri"` — issue #1's literal criterion is invocable (`npm run tauri -- --version` → 2.13.0). The window itself was not launched (no verified display).
- `.gitignore:59-68` gained `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `credentials*`, `*.token`, `.playwright-mcp/`, `.vscode/` — security M4 and tester D-4 closed.
- `Cargo.lock` exists and is not ignored (`git status --short` → `?? Cargo.lock`). **Still untracked** — adding it to the index is an orchestrator/PR action, not a code change.
- `.github/workflows/ci.yml:24,:44,:63,:89,:109` — all four actions pinned by SHA obtained via `git ls-remote` (never invented): `actions/checkout@v4` → `11d5960a326750d5838078e36cf38b85af677262`; `dtolnay/rust-toolchain@stable` → `39008827e6b4319a349e9a42dfc90579dd25f1ca` (`refs/heads/stable`; no `stable` tag exists); `Swatinem/rust-cache@v2` → `e9d7b9f1e587218970671bac74e5511ed9506e6a`; `actions/setup-node@v4` → `49933ea5288caeca8642d1e84afbd3f7d6820020`. Security M2 closed.

**Pendências from this delivery:**
- `⏳ PENDENTE [D-17 / favicon] — dono: orchestrator` — **CLOSED by evidence:** `ls static/icons/` → `No such file or directory`; the favicon is a self-contained inline SVG data URI at `index.html:9-12`, so there is no missing binary asset to point to. No action required.
- `⏳ PENDENTE [D-05 / rampa] — dono: designer` — `--palette-slate-600` repeats `#94a3b8` in dark to avoid inventing a colour; the re-audit must decide whether a distinct step is needed.
- `⏳ PENDENTE [D-03 / aplicação futura] — dono: implementer (wave 4)` — `--color-text-on-danger` is declared but has no consumer yet; no destructive button exists in the shell. Not a deviation today.
- `⏳ PENDENTE [sincronização documental pós-fixo] — dono: writer` — README, architecture doc and the ADRs do not describe the new tokens, the `tauri` script or the pinned CI actions. Routed below.
- `⏳ PENDENTE [SonarCloud pré/pós-verificação] — dono: orchestrator` — external access was out of the implementer's boundary; no new finding was produced by this code change.

**Next gate:** the Design Gate must be reissued by the `designer` in fresh context (AD-8) — the surface changed (nav controls, focus ring, theme-color, favicon), so the implementer cannot judge its own fix. Seven screens must be recaptured into a new `temp/revisao-visual-20261202-w0-foundation-fix/`.

## Wave 1 — T-014 acceptance tests (owner: `tester-quality`) — PASS

Owner `tester-quality`, session `ses_dc92ba5ceffeebaCOP80QKJcPT`, model `opencode-go/hy4-flash`. Boundary `crates/rest-debug-core/tests/**` only; no production file touched.

| Command | Output | Exit |
| --- | --- | --- |
| `cargo test -p rest-debug-core --test interpolation` | `4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` | 0 |
| `cargo test -p rest-debug-core --test collection_persistence` | `2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` | 0 |
| `rustfmt --edition 2021 --check crates/rest-debug-core/tests/{interpolation,collection_persistence}.rs` | no output | 0 |
| `cargo clippy -p rest-debug-core --tests -- -D warnings` | `Finished dev profile ... in 14.84s` | 0 |

Tests, all with `req-0001 · CA-00X` headers:
- `crates/rest-debug-core/tests/interpolation.rs:36` — `ca_005_missing_placeholder_stays_literal_is_reported_and_request_is_still_built`
- `crates/rest-debug-core/tests/interpolation.rs:59` — `ca_005_rn_010_disabled_query_parameter_never_reaches_the_final_url`
- `crates/rest-debug-core/tests/interpolation.rs:90` — `ca_005_rn_012_secret_values_are_masked_in_the_trail_only`
- `crates/rest-debug-core/tests/interpolation.rs:122` — `ca_005_body_placeholders_resolve_and_report_missing`
- `crates/rest-debug-core/tests/collection_persistence.rs:44` — `ca_003_document_reflects_edits_and_keeps_request_identity`
- `crates/rest-debug-core/tests/collection_persistence.rs:103` — `ca_003_rn_011_every_body_kind_round_trips_through_the_document`

Coverage gained: CA-005 (missing placeholder stays literal, is reported once, request still built; body resolution), RN-010 (disabled query parameter absent from the final URL), RN-012 / `contract:175` (trail-only `***REDACTED***`, transmitted value unchanged, `Content-Type` preserved), CA-003 at document level (name/order edits, identity preserved, `enabled`/`body.kind` in TOML, exact round-trip, four `BodyKind` variants). None of these clauses now rely solely on inline unit tests.

**Still out of scope (correctly deferred to `T-025`, wave 2):** CA-011 at file level (sibling bytes, no `.tmp` residue) and CA-003 effective disk writes — `save_collection_doc` does not exist in wave 1.

**Pendência:** `⏳ PENDENTE [plano T-014 · referência ao contrato] — dono: planner` — `contract-0001-rest-client-mvp.md:175` points to the sensitivity rule rather than the CA-005 case at `:202`. Both readings are covered by the tests; non-blocking, no acceptance impact. Fold into the next planner pass; do not edit the contract from here (owner `writer`).

**Wave 1 status:** the wave 1 observation plus the T-014 integration tests now close the wave. The `tester-quality` wave verdict is `PASS` for the acceptance artifacts authored so far; the coverage matrix rows for CA-003/CA-005 may move from `pendente` to `coberto` only when `tester-quality` audits the matrix (AD-205) — the orchestrator does not edit the matrix.

## Security re-gate (owner: `security-reviewer`) — PASS

Owner `security-reviewer`, session `ses_dc93de48bffeZ8lg8hkkEYTi22`, model `opencode-go/hy4-flash`. Read-only: no repository file changed.

- **M2 — CLOSED.** `.github/workflows/ci.yml:24`, `:89` = `actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4`; `:44` = `dtolnay/rust-toolchain@39008827e6b4319a349e9a42dfc90579dd25f1ca # stable`; `:63` = `Swatinem/rust-cache@e9d7b9f1e587218970671bac74e5511ed9506e6a # v2`; `:109` = `actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4`. Independently verified with `git ls-remote` against refs/tags/v4, refs/heads/stable, refs/tags/v2 and refs/tags/v4 — byte-for-byte matches. `permissions: contents: read` intact at `:15-16`; no `pull_request_target`, no `workflow_run`, no `${{ github.event.* }}` inside `run:`; `npm ci` at `:117`.
- **M3 — OPEN only as working-tree state, non-blocking.** `git status --short → ?? Cargo.lock`; `git ls-files --error-unmatch Cargo.lock → exit=1`; `git check-ignore -v Cargo.lock → exit=1` (not ignored). The whole scaffold is still untracked, which is the expected pre-commit state. Owner of the staging/commit: `orchestrator`. Verify after commit with `git ls-files Cargo.lock → Cargo.lock`.
- **M4 — CLOSED.** `.gitignore:59-68` contains `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `credentials*`, `*.token`, `.playwright-mcp/`, `.vscode/`. `git diff -- .gitignore → 1 file changed, 25 insertions(+)`, zero deletions: all pre-existing patterns intact (`temp/` `:44`, `target/` `:47`, `src-tauri/gen/schemas/` `:48`, `node_modules/` `:51`, `dist/` `:52`, `.svelte-kit/` `:53`, `test-results/` `:56`, `playwright-report/` `:57`).
- **New surface — no blocking finding.** `package.json:10` resolves to the local `@tauri-apps/cli@2.13.0` and is never invoked by CI (`ci.yml:125` only probes `check`, `build`, `check:i18n`, `check:tokens`, `e2e`). `index.html:9-12` is a static inline SVG data URI with `#` encoded as `%23`, no `javascript:` — permitted by `img-src … data:`. `index.html:8` is an empty meta filled at runtime from the semantic token `--color-bg` only (`src/App.svelte:36-43`). `src/lib/i18n/index.ts:66-69` writes `document.documentElement.lang` from a `Locale` constrained to `en|pt|es|it` (`:13-16`, `:22`, `:28-30`, `:37-49`) with `en` fallback. `scripts/check-design-tokens.mjs:13-15,94` derives `ROOT` from `import.meta.url` — no `process.argv` steer.
- **LOW residual (pre-existing):** `scripts/check-design-tokens.mjs:84-86,102` follows symlinks; impact limited to one line on `console.error`, and an actor able to add the symlink can already execute code via `npm run build`. Non-blocking.
- **Capabilities:** minimal — no capability declared, no `src-tauri/capabilities/` directory, no Tauri plugin registered; the 23 app commands do not depend on ACL (chain verified in the first gate).
- **CSP:** adequate for the inert shell; still insufficient for wave 4 until `object-src`/`frame-src`/`base-uri`/`form-action` are explicit and response bodies are escaped. Requirement stands, not re-litigated.
- **Severity:** CRITICAL none; HIGH none; MEDIUM M1 (wave 4 CSP), M2 CLOSED, M3 open as tree state, M4 CLOSED, M5/M6 deferred to waves 1–3; LOW L1–L8 plus the symlink note, all informational.

**Pendências:** `⏳ PENDENTE [commit — Cargo.lock ainda untracked] — dono: orchestrator`; `⏳ PENDENTE [wave 4 — CSP explícita e escaping da resposta] — dono: implementer`; `⏳ PENDENTE [waves 1–3 — allowlist/canonicalização de paths, symlink TOCTOU e argv de git] — dono: implementer`.

**Gate verdict:** `PASS`. Wave 0 now has all six concurrent closes: coverage (honest 0/45 at foundation), traceability, adversarial, contract observation, Design Gate re-audit pending, security re-gate PASS.

## Post-fix documentation sync (owner: `writer`) — PASS

Owner `writer`, session `ses_dc9293c54ffe5uJyFRizLpnb7c`, model `opencode-go/hy4-flash`. Write boundary: `README.md`, `docs/architecture-tech-stack.md`, `docs/README.md`. Verified after the security re-gate PASS, so the documentation reflects the verified code.

- `README.md:34` stack row for theming; `:44` pointer to ADR-0001…ADR-0006 and issue #2; `:58-64` internationalisation and theming (semantic tokens, six-step scale, status tones, ≥4.5:1 / ≥3:1 contrast, `check:tokens`, favicon and `theme-color`); `:72`, `:78` the `tauri` launcher with the honest note that the GUI window was not launched; `:95` note that the launcher is not a CI gate; `:112-113` SHA-pinned actions and secret patterns in `.gitignore`; `:143` new Change History section.
- `docs/architecture-tech-stack.md:34` `version: 1.2.0`; `:68` launcher row; `:126` CLI/GUI caveat; `:134-135` action pinning and secret hygiene; `:140-143` Section 7 rewritten around the real token system and shell semantics; `:147` explicit pointer to `docs/decisions/0001`…`0006`; `:167` Change History row.
- `docs/README.md:12` `version: 1.3.0`; `:30` updated architecture description; `:87` convention for `npm run tauri`; `:97` Change History row.

**Verification:** `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → `=== Validação OKF & Spec-Driven (18 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `EXIT=0`. `grep -n 'npm run tauri' README.md docs/architecture-tech-stack.md` → `README.md:72,78,95`, `docs/architecture-tech-stack.md:68,126`.

**Pendências from the envelope — both CLOSED by orchestrator evidence:**
- ⏳ PENDENTE [estrutura README — no frontmatter] — the root `README.md` is intentionally outside `./docs` and carries no OKF frontmatter; the writer recorded the change in a new Change History section at `README.md:143` instead. The validator covers `./docs` only and passed. Non-blocking; closed.
- ⏳ PENDENTE [security re-gate status unknown at dispatch time] — **CLOSED**: the security re-gate returned `PASS` in the same window (section above). No rework needed.
- The writer flagged that the visual-standard entry at `docs/README.md:49` was not re-added; independent check `grep -n -i 'padrao-visual|visual standard|design-system' docs/README.md` → `:45` Section 3 heading, `:49` the table entry, `:68` reading order, `:86` convention, `:96` Change History 1.2.0, `:97` Change History 1.3.0. The entry was **already present and unchanged**; there is no loss. Closed.

No RF/RN/CA identifier was renumbered; no coverage row was removed; no ADR was altered (owner `architecture`).

## T-015 — data-model alignment (owner: `writer`) — PASS

Owner `writer`, session `ses_dc928249affe99jaC53Qwgh4x5` (completion of the seven edits left by the budget-exhausted first session), model `opencode-go/hy4-flash`. Write boundary: `docs/requirement/spec/req-0001-rest-client-mvp.spec` only; the data dictionary was already updated in the first session.

- `spec:256` `LoadedWorkspace --> WorkspaceWarning`; `:260` `RequestDoc --> BodyKind` — Mermaid relations restored.
- `spec:266` note on the `kind` discriminators (`workspace.rs:145`, `http.rs:69`), the `direction` tag (`debug.rs:21`) and the shared taxonomy.
- `spec:297-303` persistence rules: `schema_version = 1` (`lib.rs:29`, `:35`), serde defaults (`git.enabled` / `git.auto_init` → `false`), `BTreeMap` plus explicit `order`, error keys `serialize_toml` / `toml_serialize` (`error.rs:35`, `:37`).
- `spec:402` note on the injected closure in `trigger_request` (`runner.rs:59`), transport bound in wave 3.
- `spec:549-551` output contract: shared taxonomy, canonical key `serialize_toml`, shapes for `WorkspaceWarning` / `LoadedWorkspace` / `ExecutionResult` / `DebugEvent`.
- `spec:796` Change History 1.1.0; `:810-816` five `Resolved` Clarification Log decisions; `:816` points to the dictionary as the owner of the `ErrorCode` pendência without duplicating it.

**Verification:** `grep -n "schema_version" docs/requirement/did/did-req-0001.md` → matches at `:64`, `:71`, `:85`, `:104`, `:128`, `:158`, `:171`, `:188`, `:208`, `:230`, `:239`, `:253`. `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → `=== Validação OKF & Spec-Driven (18 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `EXIT=0`. No RF/RN/CA identifier changed.

**Pendência carried forward, non-blocking:** `⏳ PENDENTE [divergência de código: ErrorCode expõe serialize_toml e toml_serialize] — dono: implementer`. The two kinds are distinct and both are documented (`error.rs:35`, `:37`; `spec:297-303`, `:549-551`; DID §7.1/§8.2). Do not expand scope to "fix" it in a documentation task; fold it into the next core-crate task if a real behavioural defect is shown. The writer deliberately registered it once (dictionary) with a pointer from the spec.

**Wave 1 status:** code PASS, T-014 integration tests PASS, T-015 documentation alignment PASS. The wave is closed for implementation; the coverage matrix rows remain owned by `tester-quality` (AD-205), who audits rather than edits it.

## Wave 2 — Storage — observation PASS (2026-12-02)

**Executor:** `implementer` (`ses_dc92b4b36ffewf7a3dMKjZo4x7`), model `opencode-go/hy4-flash`. The first attempt ended without an AD-6 envelope and the orchestrator's deterministic observation FAILED: `cargo fmt --all -- --check` → `error: this file contains an unclosed delimiter --> crates/rest-debug-core/src/workspace.rs:827:3` / `336 | mod tests {`, EXIT=1. Root cause diagnosed by the orchestrator with a brace scan that strips `//` comments and string literals: a spurious `#[cfg(test)] mod tests {` at `:335-336` enclosed the production declarations at `:340-476`, while the real test module opened at `:479` and closed at `:827`; cumulative balance `-1`. The re-dispatch removed ONLY those two lines; production declarations are back at module level and the real test module moved to `:477`.

### Observation (verbatim, EXIT codes)

| Command | Result | EXIT |
| --- | --- | --- |
| `cargo fmt --all -- --check` | no output | 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `Checking rest-debug-core ... Compiling rest-debug-shell ... Finished dev profile in 2.23s` | 0 |
| `cargo test --workspace --all-features` | lib `77 passed; 0 failed`; `collection_persistence.rs` `2 passed`; `interpolation.rs` `4 passed`; doc-tests `0 passed` | 0 |

### Evidence (`file:line`)

- `storage.rs:36` `is_safe_stem` (`^[A-Za-z0-9_-]+$`), `:52` `write_atomic_file`, `:105` `read_toml_files`, `:166` `slugify`, `:182` `collection_file_path`, `:189` `environment_file_path`, `:202` `contained_path`.
- `config.rs:16` `config_file_path`, `:22` `load_app_config`, `:29` `save_app_config`, `:35` `write_app_config`.
- `workspace.rs:23` `EndpointDraft`, `:32` `NewWorkspaceInput`, `:77` `unique_workspace_identity`, `:107` `add_workspace_to_config`, `:223` `set_active_workspace`, `:245` `resolve_workspace_dir`, `:256` `load_workspace_by_id`, `:315` `load_active_workspace`, `:329` `switch_workspace`.
- `collection.rs:269` `save_collection_doc`; `environment.rs:147` `save_environment_doc`.
- `wizard.rs:26` `WizardStep`, `:63` `GitWizardMode`, `:78` `WizardState`, `:130` `validate` / `add_draft_endpoint`, `:209` `configure_git`, `:308` `commit_wizard`.
- Traceability: `grep -c 'req-0001 ·'` → storage 8, config 5, workspace 11, collection 2, environment 2, wizard 12 (40 occurrences across the six files).

### Design decisions with evidence

- **Atomic write** (`storage.rs:52`): `create_dir_all(parent)` → unique `.{name}.{pid}.{seq}.tmp` via `AtomicU64` → `OpenOptions::create_new(true)` → `write_all` → `sync_all` → `rename`; any error removes the `.tmp` and the previous file keeps its exact bytes.
- **Path containment** (`storage.rs:36`, `:202`): `is_safe_stem` requires `^[A-Za-z0-9_-]+$`; `contained_path` requires every component to be `Normal` (rejects `..`, `.`, absolute, root prefix), canonicalizes the root and walks each prefix with `symlink_metadata`, refusing symlinks and I/O errors and tolerating `NotFound` only on the last component.
- **`0o600`** applied at temporary-file creation (`storage.rs:69-76`, `#[cfg(unix)]` + `OpenOptionsExt::mode(0o600)`) before `rename`, which preserves the inode and therefore the mode. Proven by `rn_012_stored_documents_are_private` and `rn_012_an_environment_file_is_private`.
- **Idempotency** (`wizard.rs:311-314`): `commit_wizard` checks `config::config_file_path(&root).exists()` before any write and returns `load_app_config` unchanged; proven by `rn_001_ca_001_a_second_run_adds_no_file_and_no_workspace`, which compares the whole tree and its bytes before/after.
- **Git initialization** (`wizard.rs:209`): `Command::new("git").args([...]).current_dir(root).output()` — argv only, `--` separator, `-c core.hooksPath=/dev/null`, no shell. `Skip` never invokes git.
- **48 new inline tests**, total 77 in the lib; names registered per RN/CA in the executor's AD-6.

### Closure

No stub remains in the six wave 2 files. `delete_collection` / `delete_environment`, the remaining git surface (status/commit/diff) and the shell bindings are wave 3/5 work and are NOT defects. The wave 2 observation passes; the coverage matrix rows remain `pendente` until `tester-quality` audits `T-025` (AD-205).

## Design Gate — wave 0 — re-audit (2026-12-02) — FAIL

Owner: `designer`, fresh-context session `ses_dc9299841ffehAOCG8QMf3598f`, model `opencode-go/hy4-flash`. The orchestrator verified the artifacts before accepting the report: `docs/design-system/padrao-visual.md:618` holds `### Re-audit — 02/12/2026 (fresh context, generator ≠ judge)` and `:667` holds the 0.1.1 change-history row; `temp/revisao-visual-20261202-w0-foundation-fix/` holds seven PNG captures plus two `measure-*.json` and five `layout-*.json` files; `grep -c` over `src/lib/theme/tokens.css` returned 0 for `--color-border-disabled`, `--ease-emphasized`, `--z-sticky/dropdown/tooltip`, `--space-7/9/10`, `--font-size-md`, `--font-weight-normal/bold`; `grep -rn 'prefers-reduced-motion' src/` → no match.

**Verdict: FAIL — 14 PASS, 2 PARTIAL (D-08, D-12), 1 FAIL (D-07).** Not a visual defect: the seven captures show zero overlap, zero clipping, zero horizontal scroll and zero colour-literal drift across light/dark/system (including live OS dark flip) at 1440×900 and 768×800. Contrast recomputed from `getComputedStyle`: text 17.06/17.85 light, 18.41/16.30 dark; muted 7.24/7.58/6.15 light, 7.87/6.96/5.71 dark; on-accent 4.53/7.93; on-danger 4.83/7.29; border-control 4.76/4.55 light, 3.75/4.24 dark; focus 17.85/3.75 light, 17.85/4.76 dark. All AA thresholds pass. The failure is the token contract of `padrao-visual.md` §§5–9 being incomplete, which wave 4 would inherit.

| Finding | State | Owner | Required action |
| --- | --- | --- | --- |
| D-07 | FAIL | implementer | Declare `--color-border-disabled`, `--ease-emphasized`, `--z-sticky/dropdown/tooltip`, `--space-7/9/10` and a global `prefers-reduced-motion` rule |
| D-08 | PARTIAL | implementer | Add `--font-size-md`; correct `--font-size-sm` from 14px to the 12–13px band in §6 |
| D-12 | PARTIAL | implementer | Replace bare `--font-size`/`--font-weight`; add `--font-weight-normal/bold` |
| N-01 / N-02 | open | implementer | `--radius-lg` 12px → 8px; `--line-height-relaxed` 1.75 → 1.6; align `--ease-standard` to §9 |
| N-03 | P3, non-blocking | — | duplicated `#94a3b8` in the dark ramp is cleanup, not a gate failure |
| N-04 | documentation | designer | §6.2 records a 15px body, measured 16px — decide the recorded value |

**Two questions answered by the designer:** (1) D-05 does NOT need a distinct `--palette-slate-600` step — §5.3:166-167 governs the semantic raised/sunken surfaces, which are distinct and correctly ordered; the duplicate is N-03 only. (2) D-17 is satisfied by the inline SVG data-URI favicon — §12.3:496 requires only that a favicon exist; no binary asset and no `static/icons/` are needed.

**Dispatched:** surgical fix task to the `implementer` (new budget, session `ses_dc92246b3ffe6V3cqLVfATPwKQ`, model `opencode-go/hy4-flash`), write boundary `src/lib/theme/tokens.css`, `src/lib/theme/theme.ts`, `src/app.css`, `src/App.svelte`, `scripts/check-design-tokens.mjs` only. The gate must be re-emitted in fresh context after the fix — the generator is not the judge.

## T-025 — W2 acceptance tests (owner: `tester-quality`) — PASS

Session `ses_dc92311e8ffe1I47hSD2NU9dt0`, model `opencode-go/hy4-flash`. Write boundary `crates/rest-debug-core/tests/**` + `docs/quality/**`; no production code changed.

| Command | Result |
| --- | --- |
| `cargo test -p rest-debug-core --test wizard_first_run` | `7 passed; 0 failed`, EXIT=0 |
| `cargo test -p rest-debug-core --test workspace_session` | `2 passed; 0 failed`, EXIT=0 |
| `cargo test -p rest-debug-core --test collection_persistence` | `5 passed; 0 failed`, EXIT=0 |
| `cargo test -p rest-debug-core --test environment_variables` | `4 passed; 0 failed`, EXIT=0 |
| `cargo fmt --all -- --check` | no output, FMT_EXIT=0 |
| `cargo clippy -p rest-debug-core --all-targets --all-features -- -D warnings` | `No issues found`, CLIPPY_EXIT=0 |

18 integration tests total, all passing. Coverage now executable for CA-001, CA-002, CA-003, CA-004, CA-010, CA-011 and CA-014, plus RN-005, RN-006, RN-007, RN-008, RN-010, RN-011 and RN-012. Verdict in `docs/quality/2026-12-02-wave2-acceptance-verdict.md`. Key cases: `wizard_first_run.rs:93/:129` (first run + idempotency), `:146-225` (four CA-010 refusals with no write), `workspace_session.rs:97` (active workspace survives reload), `:164` (sibling documents never exposed), `collection_persistence.rs:189` (only own file rewritten, no `.tmp` residue), `:305` (unsafe stem refused), `environment_variables.rs:148` (private file mode) and `:168` (environment isolation).

**Wave 2 closes with PASS.** The wave's four per-CA commands plus the two workspace-wide commands all exit 0. No `implementer` action is needed to close wave 2.

### Pendências opened by T-025

- `⏳ PENDENTE [matriz de cobertura ainda pendente] — dono: planner` — the plan's §6 rows for CA-001/002/003/004/010/011/014 and the associated RN are now evidenced; `tester-quality` audits but does not edit `planning/**`. Reconciliation is an `orchestrator`/`planner` action. Non-blocking for delivery.
- `⏳ PENDENTE [delete path: canonicalização/symlink/TOCTOU] — dono: implementer` — `delete_collection`/`delete_environment` remain wave 3/5 work. Non-blocking for T-025; the containment helpers already exist at `storage.rs:202`.

**Next:** `T-026` (stored-format documentation, owner `writer`) is unblocked — its dependency `T-025` has PASS. The documented format must match the implementation, and the ignore-file rules must sit next to the privacy requirement (`spec:270-293`).

### Routed unused-import fix — reported BLOCKED, reclassified as a write-race observation (2026-12-02)

The single-line fix at `crates/rest-debug-core/tests/workspace_session.rs:15` was **already applied** by a prior session: `grep -n "AppConfig" crates/rest-debug-core/tests/workspace_session.rs` → empty, `GREP_EXIT=1`; the targeted test passes (`cargo test -p rest-debug-core --test workspace_session` → `2 passed`, `EXIT=0`). The `tester-quality` session therefore had nothing to edit and returned `BLOCKED` only because the workspace-wide `clippy` gate did not pass.

Its clippy output is **not a test-artifact defect**: `error[E0599]: no method named 'payload' found for struct 'error::ErrorPayload' --> crates/rest-debug-core/src/runner.rs:210:44`, with a second transient `E0063` (`display_body`, `runner.rs:107`) on an earlier run. Both are inside `#[cfg(test)]` modules of `src/runner.rs`, a file owned by the wave 3 `implementer` session (`ses_dc92136c9ffenOht8mOX7R8Jhu`) that is **in flight at this moment**. The `mtime` of `src/runner.rs` (10:10:54) is later than the test file's (10:10:27), confirming a concurrent edit rather than a stable failure. The errors also changed between runs, so retrying or reassigning would violate the two-failures-without-evidence-delta stop rule.

**Decision (orchestrator):** do **not** dispatch a repair. That would write into `crates/rest-debug-core/src/**` while its sole owner is still editing it — an ownership and edit-race violation. The workspace-wide `clippy` observation is re-run by the orchestrator after wave 3 lands; if it still fails on `runner.rs`, it returns to the wave 3 `implementer` as a task with a fresh budget. The unused-import item is closed: `✅` at `workspace_session.rs:15`, no further action.

### Orchestrator re-run of the workspace-wide Rust observation (2026-12-02) — PASS

After the write-race decision above, the orchestrator re-ran the three canonical Rust commands against the settled tree (wave 3 `implementer` had finished editing `src/runner.rs`):

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | no output, EXIT=0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `Finished \`dev\` profile ... in 1.02s`, EXIT=0 |
| `cargo test --workspace --all-features` | lib + 5 integration suites + 4 bins + doc-tests all `ok`, EXIT=0 |

The `runner.rs` errors recorded in the write-race appendix are gone; no repair task was dispatched, which preserves the ownership rule. Current core source is 13 files / 4906 lines (`http.rs` 719 and `runner.rs` 223 now carry the wave 3 implementation). `workspace_session.rs:15` remains free of the `AppConfig` import. This observation closes the routed clippy item and unblocks the fresh-context Design Gate re-emission.

**Next:** re-emit the Design Gate in fresh context (ARTIFACT + CONTRACT only) using the corrected grep `grep -c -- '--color-border-disabled:' src/lib/theme/tokens.css` → 2 and the recaptured screens in `temp/revisao-visual-20261202-w0-foundation-fix/`. The generator of the token fixes is not the judge.

### Wave 3 — HTTP execution — observation PASS (implementer `ses_dc92136c9ffenOht8mOX7R8Jhu`)

Closed in 2 iterations; no third iteration needed. Verbatim: `cargo fmt --all -- --check` → no output, EXIT=0; `cargo clippy --workspace --all-targets --all-features -- -D warnings` → `Finished \`dev\` profile ... in 3.19s`, EXIT=0; `cargo test --workspace --all-features` → all lib/integration/bin/doc-test suites `ok`, EXIT=0. `cargo test -p rest-debug-core --lib` → `85 passed; 0 failed`.

Artifacts (only the three in boundary): `http.rs` (719 lines) — headers at `:1`, `RequestSpec`/`PreparedRequest` at `:32`/`:62`, `CapturedPayload`/`CapturedResponse`/`ExecutionResult` at `:79`/`:92`/`:107`, `pretty_print_json` at `:146`, `prepare_request` at `:154`, `execute_request` at `:222` and `execute_request_configured` at `:352`; `debug.rs` — trail header with RN-012, `REDACTED`, `DebugEvent`; `runner.rs` — `CHANNEL_CAPACITY`, `UiRunnerMessage`, `RunnerController` and the integration test with the real executor. Traceability counts: `http.rs` 11, `debug.rs` 1, `runner.rs` 4 lines carrying `req-0001 ·`.

Design evidence: timeout uses `tokio::spawn` + `tokio::select!`; the timeout branch calls `in_flight.abort()` (`http.rs:254`) then awaits the handle (`http.rs:255`) before emitting the statusless `IN` error — no orphan task. Redaction happens only in trail copies (`http.rs:236-237` outgoing, `:380` incoming); transmitted values stay intact, proved by `ca_007_the_trail_masks_the_secret_header_but_the_transmitted_value_is_untouched` (`http.rs:579`). No new dependency; `reqwest` 0.12 + `rustls-tls` and `tokio` 1 were already declared.

**Pendências opened:**
- `⏳ PENDENTE [W3 · CA-006/CA-007/CA-012 · acceptance file] — dono: tester-quality` — `crates/rest-debug-core/tests/http_execution.rs` does not exist; the executor did NOT create a stub. Exact public API for the acceptance file: `execute_request(client: &reqwest::Client, spec: &RequestSpec, env: &EnvironmentDoc, timeout_secs: u64, tx: &mpsc::Sender<UiRunnerMessage>) -> Result<ExecutionResult, ErrorPayload>`; shortcut `execute_request_configured(client, spec, env, tx)` with `DEFAULT_REQUEST_TIMEOUT_SECS = 30`.
- `⏳ PENDENTE [W3 · sincronização de documentação · CapturedResponse] — dono: writer` — `display_body` (`http.rs:92`) and the public signature at `http.rs:222` must be reconciled with `docs/requirement/did/did-req-0001.md` §7.1.5 and the class diagram in `docs/requirement/spec/req-0001-rest-client-mvp.spec`.

**Next:** `T-033` (http_execution acceptance tests) to `tester-quality`; the doc sync folded into the next `writer` dispatch. Wave 4 binds `send_request` in `src-tauri` to `RunnerController::trigger_request`; wave 5 implements the git slice.

## W3 doc sync — validator PASS (orchestrator, 2026-12-02)
A fresh `writer` session (`ses_dc919e1ffffes432y6SiL21Dyi`) finished the four remaining spec edits after the prior session hit its budget with PARTIAL. Orchestrator re-ran the deterministic checks:
- `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → `=== Validação OKF & Spec-Driven (19 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `VALIDATOR_EXIT=0`.
- `grep -n "divergência formato persistido" docs/requirement/spec/req-0001-rest-client-mvp.spec` → empty, `GREP_EXIT=1` (stale pendência removed).
- `grep -n "display_body" docs/requirement/did/did-req-0001.md` → `:227` (field row), `:250` (change history 1.2.0), `:268` (Clarification Log, Resolved).
- Spec edits: `:724` timeout row, `:725` trail-redaction row, `:829` change history 1.3.0, `:852` Clarification Log Resolved, `:856` `**Resolved 2026-12-02.**` paragraph. The writer preserved four-column table shape by filling the two trailing cells with `—`.
**W3 documentation pendência CLOSED.** The `config.toml` divergence was contradictory prose, not a code defect: `config.rs:89-102` has `mask_secrets_in_debug` and no `[git]`; `GitConfig` lives in `workspace.rs:340-355` / `workspace.toml`. No action for the implementer.

## T-033 — http_execution acceptance tests (owner: tester-quality) — artifact verified, formatting defect routed
Orchestrator deterministic check after the subagent completed without an AD-6 envelope:
- `crates/rest-debug-core/tests/http_execution.rs` exists (15.1K).
- `cargo test -p rest-debug-core --test http_execution` → `4 passed (1 suite, 1.01s)`, EXIT=0 (CA-006, CA-007, CA-012).
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` → `No issues found`, EXIT=0.
- `cargo test --workspace --all-features` → `116 passed (11 suites, 2.02s)`, EXIT=0.
- **`cargo fmt --all -- --check` → EXIT=1** — rustfmt wants to reflow a chain (`.as_deref()` / `.is_some_and(|text| text.contains("timed out"))`) in the timeout assertion. The file is owned by `tester-quality`; routed a 1-iteration write-boundary fix to the same session `ses_dc91cce61ffe2qMA8le2XVYk26` with model `opencode-go/hy4-flash`. **W3 closing observation stays OPEN until fmt is green** — do not dispatch W4 before it passes.

## T-033 formatting closure (owner: tester-quality) — PASS
Follow-up to the same session `ses_dc91cce61ffe2qMA8le2XVYk26`, model `opencode-go/hy4-flash`, one iteration, boundary `crates/rest-debug-core/tests/http_execution.rs` only.

| Command | Result | EXIT |
| --- | --- | --- |
| `cargo fmt --all -- --check` | no output | 0 |
| `cargo test -p rest-debug-core --test http_execution` | 4 passed (CA-006 ×2, CA-007, CA-012) | 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `Finished dev profile ... in 5.85s` | 0 |

Write-boundary proof: a `cargo fmt --all -- --check` immediately before the fix listed a diff **only** in `crates/rest-debug-core/tests/http_execution.rs`; `git status --short` before and after the format is identical. `file:line`: `http_execution.rs:108` CA-006 public API, `:182` CA-006 refused connection, `:233` CA-007 trail-only masking, `:318` CA-012 timeout with no orphan task.

**Orchestrator independent re-run (same tree):** `cargo fmt --all -- --check` → empty, EXIT=0; `cargo clippy --workspace --all-targets --all-features -- -D warnings` → `Finished dev profile ... in 0.67s`, EXIT=0; `cargo test --workspace --all-features` → all suites ok, EXIT=0; `cargo test -p rest-debug-core --test http_execution` → 4 passed, EXIT=0.

**Wave 3 closes with PASS.** T-033 COMPLETED. Entry condition for wave 4 is met.

## T-060 git bridge core (owner: implementer) — PASS
Session `ses_dc91b7fa6ffeLpH2t0PFs4d8Vk`, model `opencode-go/hy4-flash`, boundary `crates/rest-debug-core/src/git.rs` only (8-line stub replaced). No other file written, no new dependency.

| Command | Result | EXIT |
| --- | --- | --- |
| `cargo fmt --all -- --check` | no output | 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `Finished dev profile ...` | 0 |
| `cargo test --workspace --all-features` | all suites ok | 0 |
| `cargo test -p rest-debug-core --lib` | `90 passed; 0 failed` | 0 |
| `cargo test -p rest-debug-core --lib git::tests` | `5 passed; 0 failed` | 0 |
| `cargo test -p rest-debug-core --lib missing_git_binary_returns_spawn_failed -- --nocapture` | 1 passed | 0 |

`file:line`: `git.rs:14` `GitOpError` re-export, `:25` `GitStatusEntry`, `:37` `GitStatus`, `:77` `run_git`, `:109` `ensure_git_repo`, `:124` `parse_status`, `:158` `git_status`, `:172` `git_commit`, `:188` `git_pull`, `:210` `git_push`, `:83` `.env("GIT_TERMINAL_PROMPT", "0")`, `:79` `Command::new("git")`.

Exact argv (always with `current_dir(path)`, `-c core.hooksPath=/dev/null` as two argv tokens at `:80`): `rev-parse --is-inside-work-tree` · `status --porcelain=v1 -b` · `commit -m <message> --` · `pull [-- <remote> [<branch>]]` · `push [-- <remote> [<branch>]]`. No shell, no interpolation of user input into a command string; `--` separates positionals. `GIT_TERMINAL_PROMPT=0` applied once inside `run_git`, therefore in all five operations. Empty/whitespace commit message refused before spawn. Structured `spawn_failed` vs `command_failed` vs `not_a_repository`.

Traceability: `req-0001 · RF-008 · RN-019 · CA-008` on every public symbol (`:14,:23,:35,:76,:108,:157,:171,:187,:209`); module header `:1` adds `RN-020`.

**Orchestrator independent re-run:** all five Rust commands EXIT=0, `git::tests` 5 passed, `http_execution` 4 passed.

Pendências opened: `⏳ PENDENTE [T-061 · shell git handlers] — dono: implementer` — consume the signatures above in `spawn_blocking` and map `GitOpError::payload()`; `⏳ PENDENTE [T-063 · git acceptance tests] — dono: tester-quality` — `crates/rest-debug-core/tests/git_operations.rs` against these signatures; `⏳ PENDENTE [T-064 · doc GIT_TERMINAL_PROMPT] — dono: writer` — sync the specification.

Riscos registrados: (1) `/dev/null` hooksPath is Unix-oriented but contract-fixed; (2) extra `rev-parse` per operation (two invocations in `git_status`) is deliberate for structured errors, no measured bottleneck; (3) signatures are not contract-fixed, so T-061/T-063 must read `git.rs` first; (4) `GIT_TERMINAL_PROMPT=0` does not suppress an SSH agent prompt — out of contracted scope.

## Design Gate re-emission (owner: designer) — PASS / SHIP
Fresh session `ses_dc91c40b1ffeO3z5k70WSVFwzN`, model `opencode-go/hy4-flash`, boundary `docs/design-system/padrao-visual.md` + `temp/revisao-visual-20261202-w0-foundation-final/`. Generator ≠ judge preserved (re-audit after the implementer's token fixes, in a new context).

Three mandatory observations satisfied: (a) 12 real screenshots captured, 7 displayed in the AD-6 (`1440x900-{light,dark,system-light,system-dark-live,dark-focus}.png`, `768x800-{light,dark}.png`); (b) Standardization Constants Audit `EXIT=0` — 0 colour literals outside `tokens.css`, 0 hard-coded scale values, 0 broken token references (122 declared / 63 referenced / 59 reserved for wave 4); (c) Playwright `getComputedStyle` measurements at 1440×900 and 768×800 — zero sibling collisions, zero clipping, no horizontal scroll, `themeContainedInHeader=true` (the earlier "header×theme collision" was a false positive: the theme control is a child of the header), all computed values trace to tokens.

Contrast reproduced exactly from the prior re-audit: text 17.06/17.85 light, 18.41/16.30 dark; muted 7.24/7.58/6.15 light, 7.87/6.96/5.71 dark; on-accent 4.53/7.93; on-danger 4.83/7.29; border-control 4.76/4.55 light, 3.75/4.24 dark; focus 17.85/3.75 light, 17.85/4.76 dark. All AA thresholds met, zero regressions.

`file:line` evidence: `tokens.css:53/:188` `--color-border-disabled` (×2, corrected grep — canonical name), `:128` `--ease-standard` `cubic-bezier(0.2,0,0,1)`, `:129` `--ease-emphasized`, `:90/:92/:93` `--space-7/9/10`, `:98` `--radius-lg` `0.5rem`=8px, `:105` `--font-size-sm` 13px, `:106` `--font-size-md` 15px, `:110-112` `--font-weight-normal/medium/bold`, `:116` `--line-height-relaxed` 1.6, `:134/:136/:139` `--z-sticky/dropdown/tooltip`, `:223-232` global `prefers-reduced-motion` via `app.css:7` → `main.ts:8`; bare aliases `--font-size:`/`--font-size-base:`/`--font-weight:`/`--font-weight-strong:` ×0; `App.svelte:125` uses `--font-weight-bold`. **D-01…D-17: 17/17 closed.**

Remaining: 3 P3 non-blocking — N-03 (duplicated dark ramp), N-04 (reconciled 15px→16px in the standard, no longer a pendência), N-05 (new: stale `theme-color` on live OS dark flip, screenshot `1440x900-system-dark-live.png`). N-03 and N-05 routed to the implementer as named wave 4 hygiene tasks, **without reopening the wave 0 gate**. No doc sync needed from `writer` — the only doc changed is the visual standard, owned by `designer`.

**Veredito: SHIP — wave 0 Design Gate PASS.** Wave 4 is unlocked on this axis (the Rust/HTTP axis was already unlocked by T-033).

## T-064 — git documentation sync (owner: writer) — PASS
Session `ses_dc915ebabffePS939Ayym2gN0k`, model `opencode-go/hy4-flash`, boundary `docs/requirement/spec/req-0001-rest-client-mvp.spec` only. Source of truth `crates/rest-debug-core/src/git.rs:1-215`.

Verbatim: `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → `=== Validação OKF & Spec-Driven (19 arquivos verificados) ===` / `[PASS] Nenhum erro estrutural encontrado.` / `EXIT=0`; `grep -n "GIT_TERMINAL_PROMPT" spec` → matches at `:576` (version-control bridge bullet), `:577` (known limitations), `:729` (Follow row), `:832` (change history 1.4.0), `:843` (Clarification Log question), `:856` (Resolved row).

Edits: `:43` `domain.version` 1.3.0 → 1.4.0; `:576` exact argv per operation, `GIT_TERMINAL_PROMPT=0` (`git.rs:83`), `-c core.hooksPath=/dev/null` (`git.rs:19`), pre-spawn empty-message refusal (`git.rs:173-175`), structured `GitOpError` variants and payload `{kind, message, path?, detail?}`, trace `RF-008 · RN-019 · RN-020 · CA-008`; `:577` two honest limitations (Unix-oriented `/dev/null` hooksPath, SSH-agent prompt not suppressed) plus the deliberate extra `rev-parse`; `:832` change history row; `:856` Clarification Log Resolved row. Every existing row preserved. No file outside the boundary touched. **T-064 CLOSED.**

## T-063 — git acceptance tests (owner: tester-quality) — PASS
Session `ses_dc9160d26ffeGzK12h8v0IINpT`, model `opencode-go/hy4-flash`, boundary `crates/rest-debug-core/tests/git_operations.rs` only. Six tests, all running against real `git` 2.56.1 (no skip path used).

Verbatim: `cargo fmt --all -- --check` → empty, EXIT=0; `cargo clippy --workspace --all-targets --all-features -- -D warnings` → `Finished dev profile ... in 1.01s`, EXIT=0; `cargo test --workspace --all-features` → `git_operations.rs` 6 passed, all other suites ok, doc-tests 0, EXIT=0; `cargo test -p rest-debug-core --test git_operations` → `6 passed; 0 failed`, EXIT=0.

`file:line` (all tagged `req-0001 · RF-008 · RN-019 · CA-008`): `:74` non-repository path → tagged `not_a_repository` from all five operations; `:103` blank/whitespace message refused **before** `ensure_git_repo` (proves the refusal precedes spawn, since the directory is not a repo — a late check would yield `NotARepository`); `:121` real temp repo, branch header + `?? notes.txt` + `A  notes.txt` + real commit + clean tree; `:158` rename parsed from real `R  old.txt -> new.txt`; `:181` `core.hooksPath=/dev/null` effective via `git config --get`, argv without `|`/`;`, structured `CommandFailed` with status/stderr/detail; `:217` pull/push with explicit remote and refspec against a temporary local bare repo — no network, no real remote. Support: `TempRepo` at `:19` (per-test dir, local author identity, `Drop` cleanup on panic), `tagged_kind` at `:64` (reads `kind` from JSON, not `Display`).

**Core half of CA-008 CLOSED.** Two non-blocking pendências: (1) `⏳ PENDENTE [CA-008 · cláusula 'interface thread still responsive'] — dono: orchestrator → tester-quality at T-048/T-062` — UI responsiveness is observable only at the Tauri/Svelte layer, outside this write boundary; the e2e suite must assert it. (2) `⏳ PENDENTE [SonarCloud] — dono: orchestrator/implementer` — repository rules require a SonarCloud check before and after every change; this dispatch was limited to four Rust commands. To be satisfied before wave 5 closes. No production code changed by this task.

## SonarCloud consultation (owner: orchestrator, 2026-12-02) — baseline reconfirmed
Repository rules require a SonarCloud query before and after each change; this is the mid-wave read. Public API, read-only: `GET /api/project_branches/list?project=rodabarbosa_REST_Debug` → HTTP 200, only branch `main`, last analysis `2026-11-29T21:39:37Z` at `2655837`, status `bugs 0 / vulnerabilities 0 / codeSmells 5`. `GET /api/qualitygates/project_status?projectKey=...` → HTTP 200, `status: NONE`, no conditions (no gate configured for the Kotlin-free/C++-era baseline). `GET /api/issues/search?componentKeys=...&ps=100` → HTTP 200, `total: 5`: `cpp:S5827` MAJOR `mainwindow.cpp:100`, `cpp:S5025` CRITICAL `mainwindow.cpp:119`, `cpp:S2209` MAJOR `main.cpp:11`, `cpp:S5025` CRITICAL `mainwindow.cpp:14`, `cpp:S4962` CRITICAL `mainwindow.h:22`, all `OPEN`.

All five findings point exclusively at the retired Qt/C++ prototype files that are deleted in the working tree and must NOT be restored (repo `AGENTS.md`). They are therefore resolved by this delivery's deletion, already tracked as repository issue #14 — no new issue is warranted and no gate was lowered or exclusion added. No Rust/Svelte finding exists because SonarCloud has not analysed the new scaffold branch; the coverage condition remains unevaluated (`sonar-project.properties` has no `*.coverage.reportPaths`, CI emits no coverage report). Repeat the same three queries after the final PR merge analysis; if a Rust/Svelte finding appears, file it as a GitHub issue before closing wave 5.

## Frontend Theme re-export fix (owner: implementer) — PASS
Fresh session `ses_dc91010e4ffep2T7MVYRGIzZaY`, model `opencode-go/hy4-flash`, budget 1 (XS), boundary `src/lib/api/adapter.ts` only. The previous frontend session ended PARTIAL before verification; the orchestrator's mechanical run showed `npm run check` EXIT=1 with two errors (`mock-adapter.ts:25:8`, `tauri-adapter.ts:22:3`) — `Module '"./adapter"' declares 'Theme' locally, but it is not exported`. The fix adds exactly one line at `adapter.ts:7` → `export type { Theme };`, immediately below the preserved `import type { Theme } from "../theme/theme";` at `:6` (needed by `getTheme`/`setTheme` at `:269`/`:270`).

Five commands, all EXIT=0: `npm run check` → `svelte-check found 0 errors and 0 warnings`; `npm run build` → `✓ built in 534ms`; `npm run check:i18n` → `4 catalogs carry the same 153 keys`; `npm run check:tokens` → `20 source files scanned`; `npm run e2e` → `5 passed (3.3s)`. Because `src/` is untracked, proof of the edit is `grep` (`adapter.ts:6-7`), not `git diff`. No behaviour change: the re-export restores the already-documented adapter boundary; `writer` sync is N/A by evidence. No production file outside the boundary touched; `src-tauri/src/**` remains with its concurrent owner.

Frontend surface is now mechanically green on all five npm commands. Remaining wave 4 gates: shell handlers PASS (pending from the other implementer), `T-048` e2e suite covering CA-008 UI responsiveness, `T-049` docs, `T-050` final Design Gate, then final security gate + coverage matrix audit + PR.

## Wave 4/5 final documentation sync (owner: writer) — PASS
Session `ses_dc8f72a20ffejD5QmAZTOeZsdz`, model `opencode-go/hy4-flash`, boundary `README.md` + `docs/architecture-tech-stack.md`. Verified: `grep -n 'not implemented yet' README.md` → empty EXIT=1; `grep -n 'not_implemented' README.md docs/architecture-tech-stack.md` → empty EXIT=1; validator → 20 files, `[PASS]`, EXIT=0. The 21st file (wave 4 quality report) is being written concurrently by `tester-quality`; no edit to `docs/quality/**`.
Edits: `README.md:7` status corrected to the delivered surface (core, 23 real commands, shell, git bridge, eight green gates); `:46` new "Delivered surface" subsection (core + tests, `commands.rs` with `ShellError`, `state.rs` under locks, data root `$XDG_CONFIG_HOME/rest-debug/data-root` → `$HOME/.config/rest-debug/data-root`, git via `spawn_blocking`/`GIT_TERMINAL_PROMPT=0`, adapter boundary with 23 camelCase methods, seven components, four i18n catalogs with 153 identical keys, light/dark/system); `:82` stale "not implemented" paragraph replaced with real test/handler coverage; `:156` Change History 1.1.0. `docs/architecture-tech-stack.md:34` version 1.4.0; `:136` new §4.2 with the command surface (19 non-git + 4 git), state ownership, adapter selection and four honest non-blocking gaps (synthetic stdout in `git_commit`/`git_pull`; session-only `set_active_environment`; locale not persisted — issue #8; JSON-only pretty-printing — issue #3); `:210` Change History 1.4.0. GUI caveat preserved verbatim (`npm run tauri dev` invocable, no window evidenced here).

## Final security gate (owner: security-reviewer) — FAIL → HIGH routed to implementer
Session `ses_dc8f6d550ffecT9GqaD4v27Cp3`, model `opencode-go/hy4-flash`, read-only, 1 of 3 iterations. Verdict FAIL on one HIGH finding, independently confirmed by the orchestrator with `sed -n '378,395p' src-tauri/src/commands.rs` and `sed -n '418,433p'`:
- `src-tauri/src/commands.rs:382-390` `delete_collection(file_stem)` and `:422-429` `delete_environment(slug)` call `storage::collection_file_path` / `storage::environment_file_path` with raw input then `fs::remove_file`, with no `is_safe_stem` and no `contained_path`. `storage.rs:36` allowlist and `:202` `contained_path` exist but are NOT used by the delete call sites. Both commands are registered (`lib.rs:27,:30`) and called by the frontend adapter (`tauri-adapter.ts:60,:68`); app-defined commands are not ACL-gated, so a script injected in the webview could delete arbitrary `.toml` files outside the data root. **HIGH — blocks acceptance.**

Remediation dispatched as a NEW task with a fresh 3-iteration budget to `implementer` session `ses_dc8f50193ffeOSetlpdxFII3qG`, boundary `src-tauri/src/commands.rs` + `src-tauri/tauri.conf.json`: validate both inputs with `is_safe_stem`, resolve with `contained_path`, map the error through `CoreError::payload()` with a data-root-relative path, add inline tests for `../`, absolute, separator, symlink and a valid stem; also append `object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'` to the CSP at `tauri.conf.json:25`.

Remaining requirements CLOSED by the reviewer's evidence: Tauri empty capability set; escaped response rendering (no `{@html}`/`innerHTML`/`javascript:` in `src/`); `script-src` inherits `'self'` and no external HTTP origin in `connect-src`; write-side allowlist + `canonicalize` + symlink rejection (`storage.rs:36,:202,:211-218`); `0o600` before rename (`:68-93`); git argv + `GIT_TERMINAL_PROMPT=0` + hooks off + pre-spawn empty-message refusal (`git.rs:19,:79-83,:173-177`); trail-only redaction (`debug.rs:13`, `http.rs:236-237,:601-602`); `ShellError.path` relative (`commands.rs:149-158,:170,:189,:443`); CI pins + `permissions: contents: read` + no `pull_request_target`; nine `.gitignore` secret patterns; favicon data URI, constrained `document.lang`, token/i18n checkers deriving ROOT from `import.meta.url`; SonarCloud baseline unchanged and 5 legacy findings resolved by deletion; `npm audit` → 0 vulnerabilities.
Non-blocking pendências: CSP hardening (folded into the current fix), `SONAR_TOKEN` (issue #16, owner), coverage report paths (ci-cd-and-automation). The gate must be re-emitted after the fix.

## T-048 e2e acceptance suite (owner: tester-quality) — PASS
Session `ses_dc8f75890ffeZ2QDja1zRutBPK`, model `opencode-go/hy4-flash`, boundary `tests/e2e/**` + `docs/quality/2026-12-02-wave4-e2e-verdict.md`. `npm run e2e` → **23 passed (18.7s)**, EXIT=0 across seven specs: `wizard` (3), `workspace` (2), `request` (4), `debug-console` (3), `git` (3), `theme-i18n` (3), `smoke` (5); `tests/e2e/helpers.ts` shared drivers. All tagged `req-0001 · CA-#`. `npm run check` → 0 errors/0 warnings EXIT=0; validator → **21 files**, `[PASS]`, EXIT=0 — this closes the T-049 pendência about the 21st artifact.

**CA-008 UI half CLOSED:** `tests/e2e/git.spec.ts:42` intercepts the mock-adapter module to keep `gitCommit` pending, requires a `requestAnimationFrame` in <500 ms and that the message field accepts input before resolution — independent of the Rust `T-063` proof. This closes the ledger pendência `⏳ PENDENTE [CA-008 · cláusula 'interface thread still responsive']`. 3 of 5 iterations (two assertion corrections, one test typing fix); no production file changed.

Artifacts: `wizard.spec.ts:13/:24/:33` CA-001/002; `workspace.spec.ts:12/:31` CA-003/005; `request.spec.ts:13/:28/:43/:55` CA-006/010; `debug-console.spec.ts:12/:44/:64` CA-011/012; `git.spec.ts:15/:26/:42` CA-008/014; `theme-i18n.spec.ts:18/:36/:47` + `smoke.spec.ts:43/:60/:71/:97/:109` CA-007/009/013; verdict `docs/quality/2026-12-02-wave4-e2e-verdict.md:1`.

## Final security gate — re-emission (owner: security-reviewer) — PASS
Session `ses_dc8f1ed07ffe5IyGpfPslAw9AD`, model `opencode-go/hy4-flash`, read-only, 2 iterations. **HIGH path-traversal finding CLOSED; no CRITICAL/HIGH remaining.** Evidence: `src-tauri/src/commands.rs:385` `safe_delete_target`, `:390` `is_safe_stem`, `:399` `contained_path`, called by `delete_collection` `:410` and `delete_environment` `:449` BEFORE `fs::remove_file`; `crates/rest-debug-core/src/storage.rs:36` allowlist (`^[A-Za-z0-9_-]+$`), `:202` canonicalization + symlink rejection; tests `commands.rs:714-728` (7 unsafe stems → `kind = invalid_target_path`, file kept), `:730-757` (canonical path removed, sibling kept), `:760-770` (symlinked subdir refused). CSP hardened at `src-tauri/tauri.conf.json:25` with `object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'` appended, original directives preserved, `script-src` inherits `default-src 'self'`, no external HTTP origin.
No new finding: `cargo clippy --workspace --all-targets --all-features -- -D warnings` → `No issues found` EXIT=0; `cargo test -p rest-debug-shell` → `8 passed (3 suites)` EXIT=0; `grep -rnE '{@html}|innerHTML|outerHTML|insertAdjacentHTML|javascript:' src/ src-tauri/src/ index.html` → NO MATCHES; `grep -rn 'core:default' src-tauri --exclude-dir=gen` → no grants (only Tauri-generated schema documentation examples). OWASP ASI N/A — no LLM/agent in the product. Architecture conformance: fix sits at the command boundary delegating to the core `storage` helper, no layer bypass, no new endpoint/flow/dependency. Non-blocking owner actions remain: `SONAR_TOKEN` (issue #16) and coverage report paths.

## W4 design fixes — orchestrator observation and testid diagnosis (2026-12-02)
The design-fix implementer (`ses_dc8f16160ffevAsZ3I0WQfzC7o`) hit its step limit and reported PARTIAL without verification. The orchestrator ran the deterministic checks directly: `npm run check` → `svelte-check found 0 errors and 0 warnings` EXIT=0; `npm run build` → `142 modules`, `23.93 kB` CSS / `119.20 kB` JS, `built in 903ms` EXIT=0; `npm run check:i18n` → 4 catalogs / 153 keys EXIT=0; `npm run check:tokens` → 21 source files, no raw colour literal EXIT=0; **`npm run e2e` → 1 failed / 22 passed EXIT=1**. Traceability grep confirmed tags in all five touched sources, including new `src/lib/trail-redaction.ts:1`.
**Root cause of the single failure (read-only diagnosis):** `tests/e2e/debug-console.spec.ts:17` selects `[data-testid^="debug-event-"]:visible` and expects 2 trail rows; the fix added `data-testid={"debug-event-headers-" + index}` at `DebugConsole.svelte:114` and `debug-event-body-N` at `:117`, sharing the row prefix. Verbatim: `Expected: 2 / Received: 4` on `toHaveCount(2)`. The test is correct; the new testids are a prefix collision. Surgical rename dispatched to a fresh implementer (`ses_dc8edf212ffeGl6cTkDZmNalqi`, budget 2, boundary `DebugConsole.svelte` + `ResponseViewer.svelte`) along with the missing `.viewer__loading`/`.viewer__spinner` styles using existing tokens only. Do not edit `tests/**`.

## Post-security documentation sync (owner: writer) — PASS
Session `ses_dc8f0e554ffe3JjKPwnEnZ0K8J`, model `opencode-go/hy4-flash`, boundary `docs/architecture-tech-stack.md` + spec only. Validator → 21 files `[PASS]` EXIT=0; `grep -n 'invalid_target_path'` → 7 matches in both files. `docs/architecture-tech-stack.md:34` v1.5.0, `:144` deletion boundary (allowlist → canonicalization → symlink refusal, three tests at `commands.rs:714-770`), `:145` four CSP directives, `:213` Change History. Spec `:43` v1.5.0, `:313` §3.3.1 validation sequence, `:578` §5.1 CSP note, `:693` §5.3 `InvalidTargetPath`, `:724` §6.2 practice row, `:836` Change History, `:861` Clarification Log Resolved. All existing RF/RN/CA and Clarification rows preserved. Pipeline step 8 CLOSED.

## Testid collision repair (owner: implementer, session `ses_dc8edf212ffeGl6cTkDZmNalqi`) — PASS
XS loop, 1 iteration. `grep -c 'debug-event-' src/lib/components/DebugConsole.svelte` → 1 (`Console.svelte:104` row only); `:114` = `debug-headers-<index>`, `:117` = `debug-body-<index>`. `npm run check` → 0 errors/0 warnings EXIT=0; `npm run check:tokens` → 21 sources EXIT=0; `npm run e2e` → **23 passed (15.6s)** EXIT=0. `ResponseViewer.svelte` loading CSS added with existing tokens only (`--color-text-muted`, `--color-border-control`, `--color-accent-text`, `--space-2/4/6`, `--border-width`, `--radius-full`) plus `@media (prefers-reduced-motion: reduce) { animation: none }`; no new colour literal. No new traceability tag invented (the brief supplied no `req-*`/RF/RN for this defect fix); pre-existing tags at `DebugConsole.svelte:1` and `ResponseViewer.svelte:1` preserved — §6.3 exception recorded by the implementer.
**Verdict:** the single e2e failure was a prefix collision introduced by the design-fix agent, not a test defect; closed without touching `tests/**`. Design Gate re-emission dispatched in fresh context to `designer` (`ses_dc8ec10e4ffeyaUAlV8pxlEl10`, budget 3) with the three mandatory observations, including 768×800 `scrollWidth === clientWidth`, `bodyOverflowY` not `visible`, and the bearer-token redaction/copy proof.

## Design Gate — wave 4 — FORMAL PASS (owner: designer, session `ses_dc8ec10e4ffeyaUAlV8pxlEl10`, write closure `ses_dc8e615ccffeCBB5Su5oVaoQSJ`)
Fresh-context re-emission with the three mandatory observations: 10 real screenshots displayed in the AD-6 from `temp/revisao-visual-20261202-rest-client-mvp-final/` (1440×900 light/dark, 768×800 light/dark, system live flip, interaction response/console, wizard error, focus ring, loading state); Standardization Constants Audit with `file:line`; Playwright `getComputedStyle` layout/contrast at both viewports. **Zero blocking deviations.** W4-01 P0 CLOSED (`src/lib/trail-redaction.ts:1`, `mock-adapter.ts:358-376/390`, `app.svelte.ts:61/135`, `DebugConsole.svelte:27/38-45/114/117`), W4-02 P1 CLOSED (`App.svelte:196,206-218`, `scrollWidth 768 === clientWidth 768`), W4-03 P2 CLOSED (`src/app.css:14-24,37-40`, `bodyOverflowY hidden`), W4-04 P2 CLOSED (`ResponseViewer.svelte:34-43/112/127`, `role=status`, reduced-motion), N-05 CLOSED (live OS flip sets `theme-color` to `#020617`). Contrast matrix identical to the wave 0 baseline (light text 17.06/17.85, muted 7.24/7.58/6.15, on-accent 4.53, on-danger 4.83, border-control 4.76/4.55, focus 17.85; dark text 18.41/16.30, muted 7.87/6.96/5.71, on-accent 7.93, on-danger 7.29, border-control 3.75/4.24, focus 17.85). All checkers green: check 0 errors, build 142 modules / 24.53 kB CSS / 119.21 kB JS, i18n 4×153 keys, tokens 21 sources, e2e 23 passed. Formal closure: `docs/design-system/padrao-visual.md:679` re-audit row, `:690` Change History 0.1.3; `temp/revisao-visual-20261202-rest-client-mvp-final/standardization-audit.txt` (985 B). Non-blocking pendências: P3 duration literal `0.8s` at `ResponseViewer.svelte:118` (owner `implementer`); N-03 duplicated dark ramp (owner `implementer`). **Wave 4 closes with PASS. All implementation waves W0–W4 are now PASS.**

## Wave 4 — closing state
Every deterministic observation is green on the settled tree: three Rust commands and five npm commands. Final gates still open: (1) coverage matrix audit — `tester-quality` owns the audit but does not edit `planning/**`; (2) final SonarCloud query — orchestrator; (3) commit of the whole scaffold including `Cargo.lock` on `feat/rest-client-mvp`; (4) PR from `feat/rest-client-mvp` to `main`. Open GitHub issues: #1 (GUI not evidenced here), #3 (auth modes, XML/HTML highlighting), #4–#7/#10 (roadmap), #8 (locale not persisted), #11/#16 (owner-only), #14 (Qt files still in `HEAD` until the PR merge). Closed with evidence: #2, #9, #12, #13.

## Final SonarCloud query (owner: orchestrator, 2026-12-02) — no new findings
Public read-only API, three queries: `/api/project_branches/list?project=rodabarbosa_REST_Debug` → HTTP 200, only branch `main`, last analysis `2026-11-29T21:39:37Z` at `2655837`, `bugs 0 / vulnerabilities 0 / codeSmells 5`; `/api/qualitygates/project_status?projectKey=rodabarbosa_REST_Debug` → HTTP 200, `status: NONE`, 0 conditions; `/api/issues/search?componentKeys=rodabarbosa_REST_Debug&ps=100` → HTTP 200, `total: 5`, all `OPEN`: `cpp:S5827` MAJOR `mainwindow.cpp:100`, `cpp:S5025` CRITICAL `mainwindow.cpp:119`, `cpp:S2209` MAJOR `main.cpp:11`, `cpp:S5025` CRITICAL `mainwindow.cpp:14`, `cpp:S4962` CRITICAL `mainwindow.h:22`. All five target retired Qt/C++ files deleted in the working tree and tracked as repo issue #14; none is a Rust/Svelte finding. No gate lowered, no exclusion added, no new issue warranted. Coverage remains unevaluated (`sonar-project.properties` has no `*.coverage.reportPaths`, CI emits no report) — non-blocking pendência with the concrete proposal already recorded (add `cargo llvm-cov`/`lcov` + `*.coverage.reportPaths` + `sonar.test.inclusions` in a later wave, no new exclusions). **SonarCloud condition for wave 5 satisfied by evidence; repeat after the final PR merge analysis.**

## Final coverage matrix audit (owner: tester-quality, `ses_dc8e527d5ffe8jHiIZjiu9MhDB`) — PASS
Independent audit of `planning/001-rest-client-mvp.md:685-731` (45 rows: 9 RF + 22 RN + 14 CA). Verdict `docs/quality/2026-12-02-final-coverage-audit.md:1`: **45 `coberto` / 0 `pendente` / 0 `divergente`**, 0 orphans (`canonical_count=45 found_count=45`, `comm -13` and `comm -23` empty, EXIT=0), 78 tracked source files with 0 untagged (EXIT=0), 14/14 CA with at least one passing acceptance observation. `RSK-01` in `wizard.rs:252` is a risk ID, not an orphan. All eight verification commands EXIT=0: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features` (**130 tests, 0 failed**), `npm run check`, `npm run build`, `npm run check:i18n` (4×153 keys), `npm run check:tokens` (21 sources), `npm run e2e` (**23 passed**, 14.7s). Validator → 22 files `[PASS]`, EXIT=0. Eight non-blocking pendências recorded in report §6: issues #1/#3/#8 and SonarCloud (owner `user`), verification/scope (owners `tester-quality`/`implementer`), and the two P3 cosmetics (owner `implementer`). **Gate de Cobertura CLOSED with PASS.** No edit to `planning/**`, matrix or ledger by the auditor.

## Final commit and pull request (2026-12-02)
All gates CLOSED with PASS. Commit `b0e9ab9` on `feat/rest-client-mvp` (113 files changed, 27,455 insertions, 786 deletions) includes the full scaffold, `Cargo.lock`, documentation, ledger and the five pre-existing Qt prototype deletions. Secret-name grep matched only `scripts/check-design-tokens.mjs` and `src/lib/theme/tokens.css` (filename substrings, not credentials). `git push -u origin feat/rest-client-mvp` → EXIT=0. PR **#17** opened: `https://github.com/rodabarbosa/REST_Debug/pull/17`, base `main`, head `feat/rest-client-mvp`, OPEN; `Closes #14` added to the body. PR #15 (base `main`, head `ci-cicd`) remains open and is superseded in content by #17, which carries its four commits. `gh pr checks` at creation: `Rust checks` / `SonarCloud analysis` / `Svelte checks` all `pending` — no merge until they report and the owner approves. `main` is protected; only the owner can merge.

## CI final observation — PASS
`gh run watch 46900891303 --compact` → `✓ feat/rest-client-mvp CI · 46900891303` / `✓ Rust checks in 8m20s` / `✓ Svelte checks in 43s`, WATCH_EXIT=0. `gh pr checks 17` → `Rust checks pass (8m20s)` / `SonarCloud analysis pass (5s)` / `Svelte checks pass (43s)`. Annotation (non-blocking): GitHub deprecated Node 20 targets for the pinned `actions/checkout@11d5960a…` and `actions/setup-node@49933ea…`, forced to Node 24 on runners — recorded as `⏳ PENDENTE [GitHub Actions Node 20 deprecation] — dono: orchestrator` for a later CI maintenance task; no change to SHA pins in this delivery. PR #17 OPEN/MERGEABLE; merge remains owner-only.

## Pipeline closure
All six waves, all mandatory gates and all eight deterministic verification commands CLOSED with PASS. Final artifacts: commit `b0e9ab9` on `feat/rest-client-mvp`, PR #17, validator over 22 documentation files, coverage audit 45/45. Remaining work is outside this scope: owner-only merge and settings (#11, #16), GUI verification on Linux window/macOS/Windows (#1), advanced auth and XML/HTML highlighting (#3), roadmap features (#4-#7, #10), locale persistence (#8), Qt deletion effective on `main` after merge (#14), and two P3 cosmetic cleanups.

## Governance rule — no C++ or Qt (explicit user instruction, 2026-12-02)
Verbatim user message: **"não usa mais C++ ou QT"**. Recorded as a standing project rule in English in the three governance documents (owner: `writer`, session `ses_dc8d2f150ffeY9Q3Sf6pR4jj2W`, model `opencode-go/hy4-flash`, budget 2): `AGENTS.md:7` (Rust/Tauri/Svelte only; C++ and Qt retired and forbidden, including the five legacy prototype files), `README.md:40` (new bullet under Technology stack — no Conventions section exists, so the specified fallback was used), `CONTRIBUTING.md:19` (Architecture rules; do not introduce C++ or Qt code, build files or documentation). Verification: `grep -niE 'c\+\+|qt' AGENTS.md README.md CONTRIBUTING.md` → 4 matches (the three rule lines plus the unchanged issue #14 row at `README.md:144`), EXIT=0; `git diff --stat` → 4 insertions / 1 deletion in those three files only; the system-update diff confirmed the exact `AGENTS.md:7` replacement byte-for-byte. No C++/Qt file exists in `HEAD` of `feat/rest-client-mvp` (`git ls-tree HEAD --name-only | grep -iE '\.(pro|cpp|h|hpp|ui)$'` → none at `b0e9ab9`) nor in the working tree. **Issue #14 stays OPEN** because `main` still carries the five Qt files until PR #17 is merged, and merge is owner-only. Historical evidence in `docs/quality/2026-12-02-wave0-quality-gate.md:593` intentionally unchanged.

## Governance commit follow-up (owner: orchestrator, 2026-12-02)
User approved the commit-and-push question for the four files left in the working tree after `b0e9ab9`. `git diff --stat -- AGENTS.md CONTRIBUTING.md README.md planning/001-rest-client-mvp.progress.md` → 4 files, 16 insertions, 1 deletion. Commit **`0ecc27f`** on `feat/rest-client-mvp`: `docs: forbid C++/Qt reintroduction and record final pipeline state`. `git push origin feat/rest-client-mvp` → `b0e9ab9..0ecc27f`, EXIT=0; `git status --short` → empty. The no-C++/Qt governance rule is now part of PR #17, not only the working tree. Working tree clean; merge remains owner-only.

## Stitch light/dark themes — publication and visual-standard record (2026-12-03)
Verbatim user demand: **"foi criado varias imagens de prototipos no diretorio temp, mas precisa ter dois temas claro e escuro. no google stich já tem uma ideia em tema claro. Agora preciso que o @designer seja mais criativo e enovador sem perder as caracteristicas do UX. Deve ser sempre algo plausivel para um humano utilizar https://stitch.google.com/projects/17501169541575151351"**, followed by **"utilize o mcp para conectar com o google stitch"**. MCP connection confirmed via `list_projects` / `get_project` on project `17501169541575151351` (Modern API Studio, DESIGN_V2, OWNER, `colorMode: LIGHT`, `customColor: #c85a32`, body GEIST / label JETBRAINS_MONO). Reused the existing design system `assets/canvas_node_node_8465174660404502126` (Tactile API Studio — DESIGN.md already carries light and dark tokens); no new project or design system created. Source screen: `node_9987594949841320487` ("Workspace de Requisição", DESKTOP 1280×1024).
Designer session `ses_dc194e93affe7sg0HE6r3d8mCY` (model `opencode-go/hy4-flash`, budget 3) produced two local variants by token substitution with `temp/revisao-visual-20261203-stitch-temas/build-temas.cjs`: light "Tactile Studio, refined" and dark "Nocturne Workbench", same information architecture and component vocabulary, no invented features, theme switcher Claro/Escuro/Sistema, transport console, endpoint renamed to Pagamentos Core/Homologação. Artifacts verified: `stitch-source.html` (43.3K), `stitch-light.html` (44.4K), `stitch-dark.html` (44K), `stitch-light.png` (140.7K), `stitch-dark.png` (142.1K), both PNGs inspected at 1280×1024 — legible, plausible and recognisably the same product.
Publication checkpoint satisfied by explicit user confirmation: **"Publicar os dois HTMLs (Recomendado)"**. `/home/rodbarbosa/.config/opencode/skills/upload-to-stitch/scripts/upload_to_stitch.py` run twice with `--project-id 17501169541575151351`, `--generated-by 'designer (opencode)'`, titles `REST Debug — Claro` / `REST Debug — Escuro`; both EXIT=0. MCP `list_screens` verification → **3 screens**: the original plus `projects/17501169541575151351/screens/node_8727093388165309464` (label `REST Debug — Claro`, x=1992, 390×884) and `projects/17501169541575151351/screens/node_10531952619827705763` (label `REST Debug — Escuro`, x=2482, 390×884). External MCP state confirms publication; script self-report alone was not accepted.
Visual standard owner `designer` (`ses_dc187c19affeMFiKBDC6fSbK4F`, then `ses_dc186b118ffefQ6p2ozUL4gnUO`, both model `opencode-go/hy4-flash`, write-only briefs): `docs/design-system/padrao-visual.md:692` Change History row `0.2.1`; `:705` §18 "Stitch theme explorations — light and dark"; `:719-721` `### Publication closure — 03/12/2026` with the two screen IDs and MCP count 3, explicitly superseding the earlier "local exploration only" trace. Verification: four grep markers present; `validate-docs.cjs --docs ./docs` → 22 files, `[PASS]`, EXIT=0. No token, RF/RN/CA, `src/**`, `tests/**` or manifest changed; CI green from the pipeline closure remains valid. Working tree: only `M docs/design-system/padrao-visual.md` (ledger append is uncommitted at capture time).
