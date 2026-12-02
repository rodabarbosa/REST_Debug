# Plano 001 — REST Debug MVP

- **Status:** IN_PROGRESS
- **Data:** 2026-12-02
- **Autor:** planner
- **Tipo:** Feature
- **Escopo:** `req-0001` / `contract-0001` — REST Debug MVP: guided first run, workspaces, collections and requests, environments, variable interpolation, request execution, activity trail, version-control bridge, appearance and localization.

> **Format:** the canonical 12-section layout of `skills/create-implementation-plan/SKILL.md` (*Plan Format*), written in English per `AGENTS.md:11` (repository rule: all project documentation in English). The coverage matrix lives in **section 6** of this file (canonical location, `SKILL.md` §*Coverage / Traceability Matrix*); `planning/001-rest-client-mvp.coverage-matrix.md` is a pointer to it, never a second copy of the table.
>
> **Traceability separator:** `·` (U+00B7) — `req-0001 · RF-003 · RN-009 · CA-011` (`AGENTS.md` §6.3).

---

## 1. Contexto e diagnóstico (Context and diagnosis)

### 1.1 Demand

The repository is a green-field rebuild of a retired Qt/C++ prototype into a cross-platform API client (REST first). The MVP is specified by `req-0001` and contracted by `contract-0001`; the executable command surface is fixed by `api-req-0001`.

| Claim | Evidence |
| --- | --- |
| Business requirement exists with stable identifiers `RF-001`..`RF-009` | `docs/requirement/req-0001-rest-client-mvp.md:108` |
| Business rules `RN-001`..`RN-022` | `docs/requirement/req-0001-rest-client-mvp.md:120` |
| Acceptance criteria `CA-001`..`CA-014` | `docs/requirement/req-0001-rest-client-mvp.md:145` |
| Risks `RSK-01`..`RSK-05` | `docs/requirement/req-0001-rest-client-mvp.md:346` |
| Executable contract, Spec Readiness Gate `PASS` (`domain.readiness_gate`) | `docs/requirement/contract/contract-0001-rest-client-mvp.md:40` |
| Readiness verdict `**Result:** PASS`, checks `R-01`..`R-07` all `PASS` | `docs/requirement/contract/contract-0001-rest-client-mvp.md:224`, `:226` |
| Binary per-criterion verification table (one command + expected observation + failure condition per CA) | `docs/requirement/contract/contract-0001-rest-client-mvp.md:171`–`:184` |
| Candidate core source files and their symbols (11 modules) | `docs/requirement/contract/contract-0001-rest-client-mvp.md:61`–`:71` |
| Candidate core integration-test files (7 files) | `docs/requirement/contract/contract-0001-rest-client-mvp.md:77`–`:83` |
| Command contract: **23** Tauri commands (4 version-control + 19 others) and the matching camelCase adapter methods | `docs/requirement/api/api-req-0001.md:47`, `:76`–`:102`, `:94`, `:100`, `:247`, `:261` |
| Adapter boundary is a verification-grade constraint (UI never calls the shell directly) | `docs/requirement/spec/req-0001-rest-client-mvp.spec:287` |
| Persistence model, module map, request-execution flow | `docs/requirement/spec/req-0001-rest-client-mvp.spec:251`, `:324`, `:349` |

**Consequence:** implementation is unblocked (readiness `PASS`). This plan turns the contract into executable tasks; it does not re-negotiate scope.

### 1.2 Current state of the repository

| Claim | Evidence |
| --- | --- |
| No Cargo workspace, package manifest, CI workflow or build/test/lint/typecheck config exists yet — the scaffold is issue #1 | `AGENTS.md:16` |
| `main` is protected: pull request required, direct pushes blocked → the work lands through a topic branch and a PR | `AGENTS.md:17` |
| Architecture rule: vertical slices; dependency direction Svelte → Tauri commands → Rust core; the core never imports the UI | `AGENTS.md:23` |
| User-facing strings live in i18n catalogs (`en`, `pt`, `es`, `it`), never inline in components | `AGENTS.md:12` |
| Theming rule: semantic tokens for light/dark/system, no hard-coded colors | `AGENTS.md:24` |
| Documentation synchronization in the same change is mandatory | `AGENTS.md:26` |
| Real lint/type-check/test output is required before declaring a change done | `AGENTS.md:27` |
| CI auto-detects the manifests and emits skip notices while they are absent | `AGENTS.md:28`, `.github/workflows/ci.yml` |
| Working branch of this plan | `planning/001-rest-client-mvp.progress.md:21` (`feat/rest-client-mvp`) |
| Wave 0 was dispatched to `implementer` in parallel with the authoring of this plan | `planning/001-rest-client-mvp.progress.md:22` |
| The architectural decision records are **in production** — the ADR series `docs/decisions/0001-vertical-slice-organisation.md`, `0002-toml-persistence.md`, `0003-transport-and-tls.md`, `0004-desktop-shell-security-model.md`, `0005-execution-model-runner-and-trail.md`, `0006-frontend-adapter-boundary.md` is being authored in this wave by `architecture` (repository issue #2) | `planning/001-rest-client-mvp.progress.md:38`–`:39`, `:163` |

### 1.3 Verified environment facts (ledger, read-only)

| Fact | Value | Evidence |
| --- | --- | --- |
| Rust toolchain | `rustc 1.99.1`, `cargo 1.99.1` | `planning/001-rest-client-mvp.progress.md:32` |
| Rust lint/format | `rustfmt 1.10.0-stable`, `clippy 0.1.99` | `planning/001-rest-client-mvp.progress.md:33` |
| Node/npm | `v26.13.1`, `12.2.3` | `planning/001-rest-client-mvp.progress.md:34` |
| Tauri system dependencies | `webkit2gtk-4.1 OK`, `gtk3 OK` | `planning/001-rest-client-mvp.progress.md:35` |
| Registries reachable | crates + npm | `planning/001-rest-client-mvp.progress.md:36`, `:37` |
| Git | `2.56.1` | `planning/001-rest-client-mvp.progress.md:38` |
| Stack probe (scratch project) | `npm run check` → 0 errors/0 warnings; `npm run build` → built in 278 ms; Tauri 2 Rust compile OK | `planning/001-rest-client-mvp.progress.md:44`–`:46` |
| Version pins | tauri 2.13.0, @tauri-apps/cli+api 2.13.0, svelte 5.59.2, vite 8.4.1, svelte-check 4.7.9, **typescript 6.0.3 (not 7.x)**, reqwest 0.12 (rustls-tls), tokio 1, serde/serde_json 1, toml 1.x, thiserror 2 | `planning/001-rest-client-mvp.progress.md:48`–`:63` |

### 1.4 Measured gap that shapes the task breakdown

A read-only probe of an empty virtual workspace proved that the Rust command set is **invalid until the workspace has at least one member package**:

```
$ cargo test --workspace --all-features   # virtual manifest, no members
error: manifest path `...` contains no package: The manifest is virtual, and the workspace has no members.   → exit 101
$ cargo fmt --all -- --check               # same workspace
Failed to find targets                                                                                   → exit 1
$ cargo clippy --workspace --all-targets --all-features -- -D warnings                                   → exit 101
```

**Consequence:** the root-manifest task cannot be verified on its own — `T-001` therefore creates the root manifest **and** the `rest-debug-core` package in the same atomic change, so that the deterministic observation is valid from the first task onwards. This is a plan-level correction of a naive decomposition, derived from the probe above (not from assumption).

### 1.5 Open items carried into the plan

| Item | Owner | Blocking? |
| --- | --- | --- |
| `⏳ PENDENTE [aprovação do cliente] — dono: usuário` (formal sign-off of `req-0001`) | user | No — does not change scope, rules or acceptance criteria (`planning/001-rest-client-mvp.progress.md:67`) |
| `⏳ PENDENTE [README.md da raiz ainda não sincronizado com o scaffold] — dono: writer` | `writer` | No for W0–W4; blocking for delivery closure → task `T-007` / `T-049` |
| `npm run check:i18n`, `npm run check:tokens`, `npm run e2e` do not exist yet | `implementer` | No — created by `T-005`, `T-006` and `T-048` (`docs/requirement/contract/contract-0001-rest-client-mvp.md:261`) |

---

## 2. Decisões de arquitetura (Architecture decisions)

> **Identifier namespace.** The `PD-###` identifiers below are **plan-internal decision identifiers** (`PD` = *plan decision*). They are **not** architectural decision records of this repository and they are **not** file numbers. The architectural decision records of this repository live in `docs/decisions/` under a **separate series**: `0001-vertical-slice-organisation.md`, `0002-toml-persistence.md`, `0003-transport-and-tls.md`, `0004-desktop-shell-security-model.md`, `0005-execution-model-runner-and-trail.md`, `0006-frontend-adapter-boundary.md` — the series is **in production** (authored in this wave by `architecture`, repository issue #2; `planning/001-rest-client-mvp.progress.md:38`–`:39`, `:163`). The governance identifiers of the agent kit (`AD-6`, `AD-8`, `AD-11a`, `ADR-0009`, `AD-205`, `AD-219`) keep their own namespace and are never plan decisions. The mapping between the plan decisions and the ADR series is in §2.1.

| ID | Decision | Justification / evidence |
| --- | --- | --- |
| PD-001 | Rust workspace at the repository root with two members: `crates/rest-debug-core` (pure domain, no UI dependency) and `src-tauri` (the `rest-debug-shell` package: Tauri 2 shell + commands). Rust edition 2021. | Contract crate names `rest-debug-core` / `rest-debug-shell` (`contract-0001-rest-client-mvp.md:55`–`:95`); layering UI→CMD→CORE (`docs/architecture-tech-stack.md`); `AGENTS.md:23`. |
| PD-002 | Frontend at the repository root `src/`: Svelte 5.59.2 + TypeScript 6.0.3 + Vite 8.4.1; `package.json`, `svelte.config.js`, `vite.config.ts`, `tsconfig.json` at the root. | `planning/001-rest-client-mvp.progress.md:48`–`:63`; `typescript` must stay on 6.0.3 — `svelte-check@4.7.9` rejects `typescript ^7` (`planning/001-rest-client-mvp.progress.md:58`). |
| PD-003 | Vertical slices (`workspace`, `collection`, `environment`, `http`, `debug`, `git`); each slice owns its model, transport binding, Tauri command and UI; the core never imports the UI. | `AGENTS.md:23`. |
| PD-004 | The UI talks to the backend **only** through the `RestDebugAdapter` interface. Adapter selection is at runtime: Tauri IPC when the shell is present, in-memory mock otherwise, so the whole UI runs in a plain browser against the Vite dev server. | `docs/requirement/api/api-req-0001.md:247`–`:267`; `docs/requirement/spec/req-0001-rest-client-mvp.spec:287`; `contract-0001-rest-client-mvp.md:104`, `:106`. |
| PD-005 | The deterministic verification set is exactly: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `npm run check`, `npm run build`, plus the per-CA commands of the contract and the three npm scripts `check:i18n`, `check:tokens`, `e2e`. No other command is claimed anywhere in this plan. | `planning/001-rest-client-mvp.progress.md:14`; `contract-0001-rest-client-mvp.md:171`–`:184`. |
| PD-006 | Persistence is TOML, one file per collection and per environment, written atomically (unique temporary name + `rename`), with a `schema_version` marker in every stored document. | `contract-0001-rest-client-mvp.md:61`; `docs/requirement/spec/req-0001-rest-client-mvp.spec:251`; determinism/reliability requirements (`req-0001-rest-client-mvp.md:145` region, quality section). |
| PD-007 | The version-control bridge invokes the **system `git` binary** in the workspace directory (`GIT_TERMINAL_PROMPT=0`), never a vendored VCS library; every operation runs off the interface thread. | `AGENTS.md:23` (no external dependency without justification); `contract-0001-rest-client-mvp.md:69`; `req-0001-rest-client-mvp.md:138` (`RN-019`). |
| PD-008 | Sensitive values are masked **only** in the activity trail (`***REDACTED***`); the transmitted value is never altered. The first run writes an ignore file that excludes machine-local overrides. | `RN-012` (`req-0001-rest-client-mvp.md:131`), `RN-020` (`:139`), `RSK-01` (`:346`). |
| PD-009 | Error taxonomy: each core slice owns its error enum (contract symbols) and `crates/rest-debug-core/src/error.rs` owns the **shared shell-facing taxonomy** that maps every slice error to the `kind` values of the command contract (`empty_root_dir`, `not_a_repository`, `empty_commit_message`, `http`, …). One mapping point, no duplicated error strings in the shell. | `contract-0001-rest-client-mvp.md:61`–`:71`; `docs/requirement/api/api-req-0001.md:211`–`:212`. |
| PD-010 | The core owns request preparation and response capture. Structured (JSON) answer bodies are formatted by the core helper `pretty_print_json`; the captured response keeps the raw body **and** the display body, and the shell returns the display body (`RN-016`). The UI never re-implements formatting. | `RN-016` (`req-0001-rest-client-mvp.md:135`); `contract-0001-rest-client-mvp.md:67` (`CapturedResponse`); `api-req-0001.md` `response { status, headers, body, elapsed_ms }`. |
| PD-011 | i18n key parity across `en`, `pt`, `es`, `it` is enforced mechanically by `npm run check:i18n`; raw colour literals outside `src/lib/theme/tokens.css` are rejected mechanically by `npm run check:tokens`. | `CA-009`, `CA-013` (`contract-0001-rest-client-mvp.md:179`, `:183`); `AGENTS.md:12`, `:24`. |
| PD-012 | Requests run on a background task (`tokio`), never on the interface thread; the trail always receives exactly one `OUT` event before the request leaves and one `IN` event after the answer arrives, including on failure and timeout. | `RN-014`, `RN-017` (`req-0001-rest-client-mvp.md:133`, `:136`); `contract-0001-rest-client-mvp.md:68`, `:71`. |
| PD-013 | The plan is written in English with the canonical 12-section structure; the coverage matrix lives in section 6 of this file and the sibling file `planning/001-rest-client-mvp.coverage-matrix.md` is a pointer only. | `AGENTS.md:11`; `skills/create-implementation-plan/SKILL.md` §*Coverage / Traceability Matrix* ("do not duplicate the format elsewhere"). |
| PD-014 | The `npm run e2e` script entry is materialized together with its runner (`playwright.config.ts` + specs) in `T-048`, not in the frontend scaffold, so that no script in the tree can fail before it is runnable. | `contract-0001-rest-client-mvp.md:101` lists the six scripts; `:261` states that `npm run e2e` does not exist yet. Rationale: a declared-but-failing script would break the "CI remains green" entry condition of W0. |
| PD-015 | The application ships an **empty Tauri capability set**: no `src-tauri/capabilities/` directory and no capability file are created. In Tauri v2 the ACL governs **plugin** commands (the `plugin:` namespace); an application's own `#[tauri::command]` functions are **not** ACL-gated, so an application without an ACL manifest keeps its own commands invocable from the local origin. **Forward rule:** if a later wave ever needs to listen to application events, the permission set must be **exactly** `core:event:allow-listen` and `core:event:allow-unlisten` with a restricted scope — **never `core:default`**. | Ten-link chain: `tauri-2.13.0/src/webview/mod.rs:2229-2237` (rejection gate: `plugin_command.is_some() \|\| has_app_acl_manifest \|\| !is_local`) → `tauri-2.13.0/src/webview/mod.rs:2221-2227` (`plugin_command` is `Some` only for the `plugin:` prefix) → `tauri-utils-2.11.0/src/acl/mod.rs:296-298` (`has_app_manifest` ⇔ the manifest map contains `__app-acl__`) → `tauri-build-2.8.0/src/acl.rs:419-425` (no `__app-acl__` is emitted when the application declares no permission manifest) → `src-tauri/gen/schemas/acl-manifests.json` (keys `core`, `core:app`, `core:event`, … — **no** `__app-acl__`) → `src-tauri/gen/schemas/capabilities.json` = `{}` → `is_local` is true in dev (`http://localhost:1420`) and in production (`tauri://localhost`). Wave 0 security gate verdict `PASS` and the recorded forward rule: `planning/001-rest-client-mvp.progress.md:165`–`:181`. |

### 2.1 Plan decision → ADR mapping

The ADR series is authored in parallel (`architecture`, repository issue #2), so this mapping is **by subject**: a plan decision is listed under an ADR only when the ADR's declared subject covers it. When the ADR bodies land, every row below is confirmed against the text; a mismatch is a correction, never a silent edit.

| Plan decision | Subject | ADR (by subject) |
| --- | --- | --- |
| PD-001 | Workspace members (`crates/rest-debug-core`, `src-tauri`) and the dependency direction | `docs/decisions/0001-vertical-slice-organisation.md` |
| PD-002 | Frontend stack and placement at the repository root | `docs/decisions/0001-vertical-slice-organisation.md` |
| PD-003 | Vertical slices own model, transport binding, command and UI | `docs/decisions/0001-vertical-slice-organisation.md` |
| PD-004 | Adapter boundary and runtime selection (Tauri IPC or mock) | `docs/decisions/0006-frontend-adapter-boundary.md` |
| PD-005 | The deterministic verification set | — (no ADR of the current series covers this subject) |
| PD-006 | TOML persistence, atomic write, `schema_version` marker | `docs/decisions/0002-toml-persistence.md` |
| PD-007 | Version-control bridge through the system `git` binary | — (no ADR of the current series covers this subject) |
| PD-008 | Secret masking in the trail and the first-run ignore file | `docs/decisions/0004-desktop-shell-security-model.md` |
| PD-009 | Shared shell-facing error taxonomy | — (no ADR of the current series covers this subject) |
| PD-010 | Core owns request preparation, capture and display formatting | `docs/decisions/0003-transport-and-tls.md` |
| PD-011 | i18n key parity and design-token checks | — (no ADR of the current series covers this subject) |
| PD-012 | Background execution and the paired trail events | `docs/decisions/0005-execution-model-runner-and-trail.md` |
| PD-013 | Plan language and the location of the coverage matrix | — (plan governance, not an architectural decision) |
| PD-014 | `npm run e2e` materialized together with its runner | — (no ADR of the current series covers this subject) |
| PD-015 | Empty Tauri capability set and the forward event-permission rule | `docs/decisions/0004-desktop-shell-security-model.md` |

**Basis notes.** `PD-002` — the *placement* of the frontend inside the workspace organisation is covered by the organisation ADR; the version pins themselves are not an architectural decision and live in `docs/architecture-tech-stack.md`. `PD-007`, `PD-009`, `PD-010` and `PD-012` are mapped by subject only — the ADR bodies are the authority and are being authored in this wave.

---

## 3. Escopo (Scope)

### 3.1 In scope

- Guided first run: data-folder choice, optional version-control step, registered addresses, first workspace (`RF-001`, `RN-001`..`RN-004`).
- Workspace management: add, list, switch, active workspace persisted and restored, per-workspace isolation (`RF-002`, `RN-005`..`RN-007`).
- Collections and requests: stable identity, preserved order, per-parameter enable/disable, headers, four body kinds (`RF-003`, `RN-008`..`RN-011`).
- Environments and variables: named values, sensitive flag, one active environment (`RF-004`, `RN-007`).
- Variable substitution `{{VAR}}` in address, parameters, headers and body; unresolved placeholders stay literal and are reported (`RF-005`, `RN-012`, `RN-013`).
- Request execution in the background under a time limit, with capture of status, elapsed milliseconds, headers and body, formatted display of structured answers (`RF-006`, `RN-014`..`RN-016`).
- Activity trail: structured outgoing/incoming entries, clear, filter, copy, redaction of sensitive values (`RF-007`, `RN-017`, `RN-018`).
- Version-control bridge through the system `git` program: status, commit, pull, push, structured readable failures (`RF-008`, `RN-019`, `RN-020`).
- Appearance and languages: light/dark/system from shared semantic colour definitions; all visible text from catalogs with English fallback (`RF-009`, `RN-021`, `RN-022`).

### 3.2 Out of scope

gRPC, SOAP/WSDL, OpenAPI/WSDL import, request history, cookie jar, authentication helpers, template generation, packaging and release (`docs/requirement/req-0001-rest-client-mvp.md`, *Out of scope*; `contract-0001-rest-client-mvp.md:49`).

### 3.3 Explicit non-goals for this plan

- No new external dependency beyond the versions already pinned in `planning/001-rest-client-mvp.progress.md:48`–`:63` (`directories`, `reqwest`, `tokio`, `serde`, `serde_json`, `toml`, `thiserror`).
- No behaviour is introduced that is not traceable to `req-0001` / `contract-0001`; anything discovered outside this boundary becomes a new task with a plan update, never a silent expansion (`AGENTS.md` §2.2).

---

## 4. Grafo de dependências (Dependency graph)

### 4.1 Wave chain (fixed)

```
W0 Foundation ──► W1 Core domain ──► W2 Storage ──► W3 HTTP ──┬──► W4 Shell + UI
                                                               └──► W5 Git
```

### 4.2 Task-level graph

```
── W0 ─────────────────────────────────────────────────────────────────────────
T-001 ──► T-002 ──► T-003
T-004 ──► T-005
      └─► T-006
T-005 ──┐
T-006 ──┴──► T-007

── W1 ─────────────────────────────────────────────────────────────────────────
T-002 ──► T-010 ──┬──► T-011 ──┐
                  ├──► T-012 ──┤
                  └──► T-013 ──┤
                           T-011 ──► T-014
                           T-013 ──► T-014
T-014 ──► T-015

── W2 ─────────────────────────────────────────────────────────────────────────
T-020 ──┬──► T-021 ──┬──► T-023 ──► T-024
        │            └──► T-024
        └──► T-022 ──────► T-024
T-024 ──► T-025 ──► T-026

── W3 ─────────────────────────────────────────────────────────────────────────
T-011 ──► T-030 ──► T-031 ──► T-032 ──► T-033 ──► T-034

── W4 ─────────────────────────────────────────────────────────────────────────
T-003 ──► T-040 ──┐
T-004 ──► T-041 ──┼──► T-042 ──┬──► T-043 ──┐
T-005 ──┘         │           └──► T-044 ──┤
T-006 ────────────┘                        │   │
T-041 ──────────────────────────────┬───────┘   │
                                   ├──► T-045 ─┤
                                   ├──► T-046 ─┤
                                   └──► T-047 ─┴──► T-048 ──► T-049 ──► T-050

── W5 ─────────────────────────────────────────────────────────────────────────
T-021 ──► T-060 ──┬──► T-061 ──► T-062 ◄── T-041   (single cross-wave edge)
                  └──► T-063 ◄── T-061
                          ▲
                          └── T-048
T-063 ──► T-064
```

### 4.3 Parallelizable independent pairs

| Pair | Condition for parallelism | Shared surface |
| --- | --- | --- |
| `T-005` ∥ `T-006` | both in W0 | different files (`src/lib/i18n/*` vs `src/lib/theme/*`, different scripts) |
| `T-010` ∥ `T-012` ∥ `T-013` | all in W1, all inside `crates/rest-debug-core/src` | different modules — one writer (`implementer`) sequenced to avoid concurrent writes; parallelization requires distinct owners, so in practice they are executed sequentially |
| `T-020` ∥ `T-021` | both in W2 | `storage.rs` vs `config.rs`/`workspace.rs` — different files, same owner |
| `T-060` ∥ `T-040`/`T-041`/`T-042` | W5 core against W4 | `crates/rest-debug-core/src/git.rs` vs `src-tauri/src/*` vs `src/lib/*` — disjoint files and owners |
| `T-061` ∥ `T-042`..`T-047` | after `T-040` | `src-tauri/src/commands.rs` (git handlers) vs `src/lib/components/*` — disjoint |
| `T-063` ∥ `T-049` | W5 tests vs W4 documentation | `crates/rest-debug-core/tests/git_operations.rs` vs `docs/**` |

**Single cross-wave edge:** `T-062` (GitPanel) depends on `T-041` (adapter layer, W4). Every other W5 task depends only on W0–W2 or on W4 tasks it does not overlap.

**Wave-ordering rule satisfied:** a task in wave *N* depends only on waves ≤ *N* (`T-062` and `T-063` depend on `T-041`/`T-048` in W4 ≤ W5).

---

## 5. Ondas e tarefas (Waves and tasks)

**Global DoD (applies to every task, `AGENTS.md` §7, `skills/create-implementation-plan/gates.md`):**

1. The observation command of the task runs **verbatim** and its real output (trimmed) plus the exit status is recorded in the ledger `## Evidence` — never a paraphrase.
2. Every source artifact listed in section 6 carries the traceability tag `req-0001 · <RF/RN/CA IDs>` (`AGENTS.md` §6.3) — enforced by the Gate de Rastreabilidade. This includes the root configuration files `vite.config.ts`, `svelte.config.js`, `playwright.config.ts` and the scripts `scripts/check-i18n-keys.mjs`, `scripts/check-design-tokens.mjs`, which the gate also extracts from this plan.
3. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` stay green; `npm run check` and `npm run build` stay green once the frontend exists.
4. Documentation that describes the changed behaviour is synchronized in the same cycle (repo `AGENTS.md:26`) — owned by `writer` (`T-007`, `T-015`, `T-026`, `T-034`, `T-049`, `T-064`).
5. No task closes without a `PASS` of its observation, a recorded stop rule and a budget not exceeded (Loop Gate, `gates.md`).
6. A task never edits a test to make a check pass; test artifacts belong to `tester-quality` (`ADR-0009`).

**Global wave exit:** six concurrent `PASS` — Gate de Cobertura + Gate de Rastreabilidade + adversarial verification in fresh context (`AD-8`) + observation of the contract + Design Gate (UI waves) + final security audit (`AGENTS.md` §2.3).

---

### Onda 0 — Foundation

**Entry condition:** Spec Readiness Gate `PASS` (`contract-0001-rest-client-mvp.md:224`); no Cargo workspace and no frontend scaffold exist (`AGENTS.md:16`); working branch `feat/rest-client-mvp` (`planning/001-rest-client-mvp.progress.md:21`).

**Wave contract:** Goal: a buildable Rust workspace, a compilable Tauri 2 shell and a browser-runnable frontend skeleton, with the CI command set green · State: nothing but `docs/` and `planning/` exist · Action boundary: `Cargo.toml`, `crates/rest-debug-core/`, `src-tauri/`, `package.json`, `src/`, `scripts/`, `.github/workflows/ci.yml` · Observation: `cargo fmt --all -- --check` && `cargo clippy --workspace --all-targets --all-features -- -D warnings` && `cargo test --workspace --all-features` && `npm run check` && `npm run build` && `npm run check:i18n` && `npm run check:tokens` → all exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations per task · Evidence: ledger `## Evidence`.

- [ ] **T-001 [P · M · implementer] — Root Cargo workspace manifest and `rest-debug-core` package**
  - **Description:** create the root `Cargo.toml` as a virtual workspace (`resolver = "2"`, edition 2021) with members `crates/rest-debug-core` and `src-tauri`, and create the `rest-debug-core` package (`crates/rest-debug-core/Cargo.toml` + minimal `src/lib.rs`). The core package must be created in the same change because the Rust command set is invalid on a member-less virtual workspace (probe in §1.4).
  - **Acceptance criteria:** the workspace resolves and the Rust command set becomes valid — the observable proof is `cargo test --workspace --all-features` exiting 0 with no failing package and `cargo fmt --all -- --check` exiting 0; no dependency beyond the pinned set (`planning/001-rest-client-mvp.progress.md:48`–`:63`).
  - **Verification:** `cargo test --workspace --all-features` → exit 0 (0 tests) · `cargo fmt --all -- --check` → exit 0.
  - **Dependencies:** — (first task).
  - **Probable files:** `Cargo.toml`, `crates/rest-debug-core/Cargo.toml`, `crates/rest-debug-core/src/lib.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the workspace resolves and the Rust command set becomes valid · State: no manifest exists; `cargo test --workspace` fails with exit 101 · Action boundary: `Cargo.toml`, `crates/rest-debug-core/Cargo.toml`, `crates/rest-debug-core/src/lib.rs` · Observation: `cargo test --workspace --all-features` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (`command → output` + exit status).

- [ ] **T-002 [P · M · implementer] — Core crate module skeleton**
  - **Description:** declare the 12 core modules in `crates/rest-debug-core/src/lib.rs` (`storage`, `config`, `workspace`, `collection`, `environment`, `interpolate`, `http`, `debug`, `git`, `wizard`, `runner`, `error`) with one file per module, each carrying the `req-0001 · <IDs>` traceability header. No behaviour yet — the modules are the file-level skeleton of `contract-0001-rest-client-mvp.md:61`–`:71`.
  - **Acceptance criteria:** every module file exists, is declared in `lib.rs`, carries a `req-0001` tag, and the workspace still compiles and lints clean.
  - **Verification:** `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0 · `cargo test --workspace --all-features` → exit 0.
  - **Dependencies:** T-001.
  - **Probable files:** `crates/rest-debug-core/src/lib.rs`, `crates/rest-debug-core/src/storage.rs`, `crates/rest-debug-core/src/config.rs`, `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/src/environment.rs`, `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/src/http.rs`, `crates/rest-debug-core/src/debug.rs`, `crates/rest-debug-core/src/git.rs`, `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/src/runner.rs`, `crates/rest-debug-core/src/error.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: 12 tagged module files compile clean · State: one empty `lib.rs` exists · Action boundary: `crates/rest-debug-core/src/**` · Observation: `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-003 [P · L · implementer] — Tauri 2 shell scaffold (`rest-debug-shell`)**
  - **Description:** create `src-tauri/` with `Cargo.toml` (package `rest-debug-shell`, `tauri` 2.13.0, `tauri-build` 2.8.0), `build.rs`, `tauri.conf.json` and the application icons; `src/main.rs` delegating to `src/lib.rs`. **No `src-tauri/capabilities/` directory and no capability file are created** — the application ships an empty capability set, which is the correct and sufficient state (`PD-015`). Add the Linux system-dependency install step for the Rust job in `.github/workflows/ci.yml` (webkit2gtk-4.1, gtk-3) so the CI runner does not depend on the image contents (risk `R-002`).
  - **Acceptance criteria:** the shell crate compiles inside the workspace — the observable proof is `cargo clippy --workspace --all-targets --all-features -- -D warnings` exiting 0, which compiles every target of every member (local proof: `webkit2gtk-4.1 OK`, `gtk3 OK` — `planning/001-rest-client-mvp.progress.md:35`); `tauri.conf.json` declares the frontend build command and dev URL; the CI Rust job installs the system libraries explicitly.
  - **Verification:** `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0 (compiles the shell crate) · `cargo test --workspace --all-features` → exit 0.
  - **Dependencies:** T-001.
  - **Probable files:** `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `.github/workflows/ci.yml`. **Not created:** `src-tauri/capabilities/**` (empty capability set — `PD-015`).
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: the Tauri 2 shell compiles in the workspace · State: workspace with the core package only · Action boundary: `src-tauri/**`, `.github/workflows/ci.yml` · Observation: `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations (first Tauri build is slow — the probe took 4m20s) · Evidence: ledger `## Evidence`.

- [ ] **T-004 [P · M · implementer] — Frontend scaffold (Vite + Svelte 5 + TypeScript 6)**
  - **Description:** create the root `package.json` (scripts `dev`, `check`, `build`, `check:i18n`, `check:tokens`; dependencies pinned to the verified matrix — svelte 5.59.2, vite 8.4.1, @sveltejs/vite-plugin-svelte 7.3.2, svelte-check 4.7.9, typescript 6.0.3), `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html`, `src/main.ts`, `src/App.svelte`, `src/app.css`. The `e2e` script is added by `T-048` together with its runner (PD-014).
  - **Acceptance criteria:** `npm run check` reports 0 errors and 0 warnings; `npm run build` produces `dist/`; the dev server serves the app in a plain browser.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0.
  - **Dependencies:** T-001.
  - **Probable files:** `package.json`, `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html`, `src/main.ts`, `src/App.svelte`, `src/app.css`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: a type-checked and buildable frontend shell · State: no `package.json` exists · Action boundary: `package.json`, `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html`, `src/main.ts`, `src/App.svelte`, `src/app.css` · Observation: `npm run check` → 0 errors and 0 warnings, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-005 [P · M · implementer] — i18n catalogs skeleton, loader with English fallback and the key-parity check**
  - **Description:** create `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` with an identical minimal key set, `src/lib/i18n/index.ts` (locale loading with English fallback — `contract-0001-rest-client-mvp.md:109`) and `scripts/check-i18n-keys.mjs`; register `npm run check:i18n` in `package.json`.
  - **Acceptance criteria:** `npm run check:i18n` exits 0 and reports zero missing keys across the four catalogs; a key absent from a catalog resolves to the English text.
  - **Verification:** `npm run check:i18n` → exit 0 (zero missing keys).
  - **Dependencies:** T-004.
  - **Probable files:** `src/lib/i18n/en.json`, `src/lib/i18n/pt.json`, `src/lib/i18n/es.json`, `src/lib/i18n/it.json`, `src/lib/i18n/index.ts`, `scripts/check-i18n-keys.mjs`, `package.json`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: four catalogs with a verified identical key set and an English fallback loader · State: catalogs do not exist · Action boundary: `src/lib/i18n/**`, `scripts/check-i18n-keys.mjs`, `package.json` · Observation: `npm run check:i18n` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-006 [P · M · implementer] — Semantic theme tokens and the design-token check**
  - **Description:** create `src/lib/theme/tokens.css` with semantic tokens for light, dark and system (`contract-0001-rest-client-mvp.md:110`) and `scripts/check-design-tokens.mjs` that rejects raw colour literals outside the token file; register `npm run check:tokens`.
  - **Acceptance criteria:** `npm run check:tokens` exits 0 and reports zero raw colour literals outside `src/lib/theme/tokens.css`; light, dark and system are all reachable through the token file.
  - **Verification:** `npm run check:tokens` → exit 0 (zero raw colour literals).
  - **Dependencies:** T-004.
  - **Probable files:** `src/lib/theme/tokens.css`, `scripts/check-design-tokens.mjs`, `package.json`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: every colour comes from the shared token file · State: no token file or checker exists · Action boundary: `src/lib/theme/tokens.css`, `scripts/check-design-tokens.mjs`, `package.json` · Observation: `npm run check:tokens` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-007 [P · S · writer] — Documentation synchronization after the scaffold**
  - **Description:** update `README.md` (status, workspace layout, the real verification commands — it currently states the project is pre-foundation) and `docs/architecture-tech-stack.md` to match the scaffold; close issue #1 with the evidence of the five commands. Owned by `writer` (`AGENTS.md` §1).
  - **Acceptance criteria:** `README.md` and `docs/architecture-tech-stack.md` describe the actual layout and commands; the pending item `⏳ PENDENTE [README.md da raiz ainda não sincronizado com o scaffold] — dono: writer` is closed in the ledger.
  - **Verification:** `grep -n "cargo test --workspace" README.md` → matches (documentation synchronized with the scaffold that now exists).
  - **Dependencies:** T-005, T-006 (and T-003 for the shell layout).
  - **Probable files:** `README.md`, `docs/architecture-tech-stack.md`, `docs/README.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: the documentation matches the scaffold · State: the scaffold exists, the docs still say "pre-foundation" · Action boundary: `README.md`, `docs/**` (no code) · Observation: `grep -n "cargo test --workspace" README.md` → match present · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (`file:line`).

**Wave 0 closing observation:** `cargo fmt --all -- --check` && `cargo clippy --workspace --all-targets --all-features -- -D warnings` && `cargo test --workspace --all-features` && `npm run check` && `npm run build` && `npm run check:i18n` && `npm run check:tokens` → all exit 0.

---

### Onda 1 — Core domain

**Entry condition:** Wave 0 closing observation PASS (the workspace compiles, lints and tests clean; the frontend builds).

**Wave contract:** Goal: the domain model, the interpolation engine, the trail model and the shared error taxonomy exist as pure, unit-tested Rust code with no I/O · State: 12 empty core modules · Action boundary: `crates/rest-debug-core/src/**` and `crates/rest-debug-core/tests/**` · Observation: `cargo fmt --all -- --check` && `cargo clippy --workspace --all-targets --all-features -- -D warnings` && `cargo test --workspace --all-features` && `cargo test -p rest-debug-core --test interpolation` → all exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations per task · Evidence: ledger `## Evidence`.

- [ ] **T-010 [P · L · implementer] — Domain models: configuration, workspace, collection and environment**
  - **Description:** implement the serializable documents in `config.rs` (`AppConfig`, `AppSettings`, `WorkspaceRef`), `workspace.rs` (`WorkspaceDoc`, `GitConfig`, `EndpointEntry`), `collection.rs` (`CollectionDoc`, `RequestDoc`, `QueryParam`, `RequestBody`) and `environment.rs` (`EnvironmentDoc`, `EnvVariableDoc`), each with a `schema_version` marker, deterministic ordering (`BTreeMap` for maps, `order` field for requests) and the `req-0001 · <IDs>` tags (`contract-0001-rest-client-mvp.md:62`–`:65`).
  - **Acceptance criteria:** the documents round-trip through TOML; an unchanged document serializes to byte-identical output; a request keeps its identifier across rename/reorder (`RN-008`); the secret flag of a variable survives serialization (`RN-012`).
  - **Verification:** `cargo test --workspace --all-features` → exit 0 (unit tests of the models) · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-002.
  - **Probable files:** `crates/rest-debug-core/src/config.rs`, `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/src/environment.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: the four document groups exist as deterministic serializable models · State: empty modules · Action boundary: `crates/rest-debug-core/src/{config,workspace,collection,environment}.rs` · Observation: `cargo test --workspace --all-features` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-011 [P · L · implementer] — Interpolation, masking and request preparation helpers**
  - **Description:** implement `crates/rest-debug-core/src/interpolate.rs` exactly as contracted: `interpolate`, `mask_secret_headers`, `mask_secret_body`, `build_final_url`, `resolve_body`, `apply_resolved_body` (`contract-0001-rest-client-mvp.md:66`). `build_final_url` appends only the **enabled** query parameters (`RN-010`); an unresolved `{{PLACEHOLDER}}` stays literal and is collected as a missing variable (`RN-013`); the masking helpers replace sensitive values with `***REDACTED***` for the trail only (`RN-012`).
  - **Acceptance criteria:** `{{A}}/{{B}}` resolves to `<value of A>/{{B}}` with `B` reported as missing; a disabled query parameter never reaches the URL; masking never changes the value to be transmitted.
  - **Verification:** `cargo test -p rest-debug-core --test interpolation` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-010.
  - **Probable files:** `crates/rest-debug-core/src/interpolate.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: the substitution engine resolves, reports and masks exactly as contracted · State: models exist, no interpolation code · Action boundary: `crates/rest-debug-core/src/interpolate.rs` · Observation: `cargo test -p rest-debug-core --test interpolation` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-012 [P · S · implementer] — Activity trail model**
  - **Description:** implement `crates/rest-debug-core/src/debug.rs` with the `DebugEvent` enum (`Out`, `In`) carrying timestamp, direction and payload, and the invariant that a request always produces exactly one `Out` before leaving and one `In` after the answer arrives, including on failure (`RN-017`, `contract-0001-rest-client-mvp.md:68`).
  - **Acceptance criteria:** the model can represent an outgoing entry (method, URL, headers, body) and an incoming entry (status, headers, body, elapsed) or an incoming failure entry (no status, error message, elapsed).
  - **Verification:** `cargo test --workspace --all-features` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-010.
  - **Probable files:** `crates/rest-debug-core/src/debug.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: the trail model can represent both directions and the failure case · State: empty module · Action boundary: `crates/rest-debug-core/src/debug.rs` · Observation: `cargo test --workspace --all-features` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-013 [P · M · implementer] — Shared error taxonomy and the runner controller**
  - **Description:** implement `crates/rest-debug-core/src/error.rs` as the **shared shell-facing taxonomy** (PD-009): one `ErrorCode`/`ErrorPayload` pair that maps every slice error to the `kind` values of the command contract (`docs/requirement/api/api-req-0001.md:211`–`:212`), while each slice keeps its own enum. Implement `crates/rest-debug-core/src/runner.rs` with `RunnerController`, `UiRunnerMessage`, `trigger_request` and `poll_ui_messages` — a `tokio::sync::mpsc` channel drained with `try_recv`, never `blocking_recv` on the interface thread (`contract-0001-rest-client-mvp.md:71`, `RN-014`).
  - **Acceptance criteria:** every `kind` listed in the command contract is reachable from the taxonomy; the runner queue can be polled without blocking and without losing messages.
  - **Verification:** `cargo test --workspace --all-features` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-010.
  - **Probable files:** `crates/rest-debug-core/src/error.rs`, `crates/rest-debug-core/src/runner.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: one error mapping point and a non-blocking runner queue · State: empty modules, per-slice enums still to come · Action boundary: `crates/rest-debug-core/src/{error,runner}.rs` · Observation: `cargo test --workspace --all-features` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-014 [P · M · tester-quality] — Acceptance tests for interpolation and for the request document**
  - **Description:** create the core integration tests `crates/rest-debug-core/tests/interpolation.rs` (CA-005) and `crates/rest-debug-core/tests/collection_persistence.rs` (CA-003 at document level: identity, order, disabled parameter, body kind). Test artifacts belong to `tester-quality` (`ADR-0009`); the implementer does not write them.
  - **Acceptance criteria:** `cargo test -p rest-debug-core --test interpolation` passes with the case of `contract-0001-rest-client-mvp.md:175`; `cargo test -p rest-debug-core --test collection_persistence` passes the CA-003 document assertions (the file-level CA-011 assertions are added by `T-025`).
  - **Verification:** `cargo test -p rest-debug-core --test interpolation` → exit 0 · `cargo test -p rest-debug-core --test collection_persistence` → exit 0.
  - **Dependencies:** T-011, T-013 (and the models from T-010).
  - **Probable files:** `crates/rest-debug-core/tests/interpolation.rs`, `crates/rest-debug-core/tests/collection_persistence.rs`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the interpolation and document criteria are covered by executable tests · State: implementation exists, no test artifacts yet · Action boundary: `crates/rest-debug-core/tests/**` (read-only on `src/**`) · Observation: `cargo test -p rest-debug-core --test interpolation` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-015 [P · S · writer] — Data-model documentation alignment**
  - **Description:** align `docs/requirement/did/did-req-0001.md` and the persistence section of the specification with the implemented documents (fields, `schema_version` marker, ordering rules). Owner: `writer`.
  - **Acceptance criteria:** the documented document model matches the implemented structures field by field; any divergence is listed as a correction task rather than silently accepted.
  - **Verification:** `grep -n "schema_version" docs/requirement/did/did-req-0001.md` → matches (documentation describes the implemented version marker).
  - **Dependencies:** T-010, T-014.
  - **Probable files:** `docs/requirement/did/did-req-0001.md`, `docs/requirement/spec/req-0001-rest-client-mvp.spec`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: the documented model equals the implemented model · State: implementation exists, docs predate it · Action boundary: `docs/**` (no code) · Observation: `grep -n "schema_version" docs/requirement/did/did-req-0001.md` → match present · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (`file:line`).

**Wave 1 closing observation:** `cargo fmt --all -- --check` && `cargo clippy --workspace --all-targets --all-features -- -D warnings` && `cargo test --workspace --all-features` && `cargo test -p rest-debug-core --test interpolation` → all exit 0.

---

### Onda 2 — Storage

**Entry condition:** Wave 1 closing observation PASS.

**Wave contract:** Goal: atomic persistence, workspace lifecycle, collection/environment files and the first-run wizard exist and are proven by the acceptance tests · State: pure models only, no file I/O · Action boundary: `crates/rest-debug-core/src/**`, `crates/rest-debug-core/tests/**` · Observation: `cargo test -p rest-debug-core --test wizard_first_run` && `cargo test -p rest-debug-core --test workspace_session` && `cargo test -p rest-debug-core --test collection_persistence` && `cargo test -p rest-debug-core --test environment_variables` → all exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations per task · Evidence: ledger `## Evidence`.

- [ ] **T-020 [P · M · implementer] — Atomic writes, slug and path helpers**
  - **Description:** implement `crates/rest-debug-core/src/storage.rs`: `write_atomic_file` (unique temporary name `<name>.<pid>.<seq>.tmp`, `create_new`, `sync_all`, `rename` — the previous valid file survives a failed write, `RSK-03`), `read_toml_files` (per-file warning tolerance), `slugify`, `collection_file_path` and `environment_file_path` (`contract-0001-rest-client-mvp.md:61`).
  - **Acceptance criteria:** a failed write leaves no `.tmp` residue and the previous file keeps its exact bytes; paths are deterministic for the same inputs.
  - **Verification:** `cargo test --workspace --all-features` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-002.
  - **Probable files:** `crates/rest-debug-core/src/storage.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: no interrupted write can corrupt a stored file · State: models exist, no persistence · Action boundary: `crates/rest-debug-core/src/storage.rs` · Observation: `cargo test --workspace --all-features` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-021 [P · L · implementer] — Workspace lifecycle and configuration persistence**
  - **Description:** implement `config.rs` (`load_app_config`, `save_app_config`) and `workspace.rs` (`add_workspace_to_config`, `set_active_workspace`, `load_workspace_by_id`, `load_active_workspace`, `switch_workspace`, `LoadedWorkspace`) with sorted, deterministic listing, per-file warning tolerance and strict workspace isolation — a collection or environment of one workspace is never visible from another (`RN-007`, `CA-014`).
  - **Acceptance criteria:** adding a workspace never alters the existing ones (`RN-005`); the active workspace is persisted and restored (`RN-006`); switching exposes only the current workspace's collections and environments.
  - **Verification:** `cargo test -p rest-debug-core --test workspace_session` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-020.
  - **Probable files:** `crates/rest-debug-core/src/config.rs`, `crates/rest-debug-core/src/workspace.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: workspaces are added, listed, switched and persisted with isolation · State: models and storage helpers exist · Action boundary: `crates/rest-debug-core/src/{config,workspace}.rs` · Observation: `cargo test -p rest-debug-core --test workspace_session` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-022 [P · L · implementer] — Collection and environment persistence**
  - **Description:** implement `save_collection_doc` and `save_environment_doc` with the ordering rules (`requests` sorted by `order`, maps as `BTreeMap`), the secret flag preserved (`RN-012`), one file per collection and per environment (`RN-009`, `RSK-04`) and the guarantee that saving one collection rewrites only that file.
  - **Acceptance criteria:** a sibling collection, a sibling environment and `workspace.toml` keep identical bytes after a save; no temporary file remains under the tree (`CA-011`).
  - **Verification:** `cargo test -p rest-debug-core --test collection_persistence` → exit 0 · `cargo test -p rest-debug-core --test environment_variables` → exit 0.
  - **Dependencies:** T-020, T-010.
  - **Probable files:** `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/src/environment.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: a save touches exactly one file and preserves determinism · State: storage helpers exist, no document persistence · Action boundary: `crates/rest-debug-core/src/{collection,environment}.rs` · Observation: `cargo test -p rest-debug-core --test collection_persistence` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-023 [P · M · implementer] — First-run wizard state and validation**
  - **Description:** implement `crates/rest-debug-core/src/wizard.rs` with `WizardState`, `WizardStep`, `GitWizardMode` and the validation rules: an empty root path, a path pointing to a file, a missing folder without the creation permission, an empty workspace name and an address that does not start with `http://` or `https://` are each refused with a structured error and write nothing (`RN-002`, `RN-004`, `CA-010`).
  - **Acceptance criteria:** each invalid input returns the matching structured error; validation performs no file write.
  - **Verification:** `cargo test -p rest-debug-core --test wizard_first_run` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-021.
  - **Probable files:** `crates/rest-debug-core/src/wizard.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: invalid first-run input is refused with a structured error and no write · State: workspace lifecycle exists, no wizard · Action boundary: `crates/rest-debug-core/src/wizard.rs` · Observation: `cargo test -p rest-debug-core --test wizard_first_run` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-024 [P · L · implementer] — First-run commit, ignore file and idempotency**
  - **Description:** implement `commit_wizard` and `configure_git` in `wizard.rs`: create the data root when permitted, write `config.toml`, `workspaces/<slug>/workspace.toml` and the initial environment file, write the ignore file (`*.local.toml`, `.env.local`) so machine-local overrides and sensitive values never reach the shared repository (`RN-020`, `RSK-01`), initialise or reuse the repository only when the version-control step is not skipped (`RN-003`), and never re-create or duplicate anything on a second run (`RN-001`, `CA-001`).
  - **Acceptance criteria:** the first run creates `config.toml`, the workspace document and the initial environment file; a second run creates no additional file and no duplicate workspace; skipping the version-control step creates no repository.
  - **Verification:** `cargo test -p rest-debug-core --test wizard_first_run` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-020, T-022, T-023.
  - **Probable files:** `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/src/config.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: the first run is complete, idempotent and excludes local overrides from version control · State: validation exists, no commit path · Action boundary: `crates/rest-debug-core/src/wizard.rs` · Observation: `cargo test -p rest-debug-core --test wizard_first_run` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-025 [P · L · tester-quality] — Acceptance tests for storage, workspaces, wizard and environments**
  - **Description:** create `crates/rest-debug-core/tests/wizard_first_run.rs` (CA-001, CA-010), `workspace_session.rs` (CA-002, CA-014), extend `collection_persistence.rs` with the file-level CA-011 assertions and `environment_variables.rs` (CA-004), using a temporary data root under `std::env::temp_dir()` removed on drop (`contract-0001-rest-client-mvp.md:138` region, dependencies).
  - **Acceptance criteria:** each of the four test binaries passes with the expected observation of `contract-0001-rest-client-mvp.md:171`–`:184`; the temporary data root leaves no residue.
  - **Verification:** `cargo test -p rest-debug-core --test wizard_first_run` → exit 0 · `cargo test -p rest-debug-core --test workspace_session` → exit 0 · `cargo test -p rest-debug-core --test collection_persistence` → exit 0 · `cargo test -p rest-debug-core --test environment_variables` → exit 0.
  - **Dependencies:** T-021, T-022, T-024.
  - **Probable files:** `crates/rest-debug-core/tests/wizard_first_run.rs`, `crates/rest-debug-core/tests/workspace_session.rs`, `crates/rest-debug-core/tests/collection_persistence.rs`, `crates/rest-debug-core/tests/environment_variables.rs`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: CA-001, CA-002, CA-004, CA-010, CA-011 and CA-014 are covered by executable tests · State: implementation exists, file-level tests missing · Action boundary: `crates/rest-debug-core/tests/**` (read-only on `src/**`) · Observation: the four `cargo test -p rest-debug-core --test …` commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-026 [P · S · writer] — Stored-format documentation**
  - **Description:** document the stored layout (data root, `config.toml`, `workspaces/<slug>/`, one file per collection and environment), the version marker, the atomic-write guarantee and the ignore file in `docs/requirement/spec/req-0001-rest-client-mvp.spec` and `docs/architecture-tech-stack.md`. Owner: `writer`.
  - **Acceptance criteria:** the stored format documented matches the implementation; the ignore-file rules are documented next to the privacy requirement.
  - **Verification:** `grep -n "gitignore" docs/requirement/spec/req-0001-rest-client-mvp.spec` → match present.
  - **Dependencies:** T-025.
  - **Probable files:** `docs/requirement/spec/req-0001-rest-client-mvp.spec`, `docs/architecture-tech-stack.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: the stored format is documented as implemented · State: implementation exists, docs predate it · Action boundary: `docs/**` (no code) · Observation: `grep -n "gitignore" docs/requirement/spec/req-0001-rest-client-mvp.spec` → match present · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (`file:line`).

**Wave 2 closing observation:** the four per-CA cargo test commands of this wave plus `cargo fmt --all -- --check` && `cargo clippy --workspace --all-targets --all-features -- -D warnings` → all exit 0.

---

### Onda 3 — HTTP

**Entry condition:** Wave 2 closing observation PASS.

**Wave contract:** Goal: a request is prepared, executed in the background under a time limit, captured with status/elapsed/headers/body and traced in the trail · State: storage and wizard proven; no network code · Action boundary: `crates/rest-debug-core/src/{http,interpolate,debug,runner}.rs`, `crates/rest-debug-core/tests/http_execution.rs` · Observation: `cargo test -p rest-debug-core --test http_execution` → exit 0 (plus the workspace-wide commands) · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations per task · Evidence: ledger `## Evidence`.

- [ ] **T-030 [P · M · implementer] — Request preparation (URL, parameters, headers, body kind)**
  - **Description:** implement the preparation step of `crates/rest-debug-core/src/http.rs`: from a `RequestSpec` (method, URL, query parameters with an `enabled` flag, headers, body of exactly one kind) build the final URL (only the enabled parameters, `RN-010`), collect the headers, resolve the body (`none`/`json`/`raw`/`form`, `RN-011`) with the `application/json` content-type fallback, and refuse an invalid method, URL or header with the structured errors `invalid_method`, `invalid_url`, `invalid_header` (`docs/requirement/api/api-req-0001.md:211`). Reuse the helpers of `interpolate.rs` — no duplicated substitution logic.
  - **Acceptance criteria:** a disabled parameter never reaches the URL; the body kind is exactly one; invalid input returns the matching error kind and sends nothing.
  - **Verification:** `cargo test --workspace --all-features` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-011.
  - **Probable files:** `crates/rest-debug-core/src/http.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: a request specification becomes a valid, complete outgoing request · State: interpolation helpers exist, no preparation · Action boundary: `crates/rest-debug-core/src/http.rs` · Observation: `cargo test --workspace --all-features` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-031 [P · L · implementer] — Asynchronous executor with capture, time limit and trail events**
  - **Description:** implement `execute_request` in `crates/rest-debug-core/src/http.rs` on `reqwest` 0.12 with `rustls-tls` and `tokio` (no OpenSSL system dependency): send in the background under the configured time limit (`RN-014`), capture the status, the elapsed milliseconds, the response headers and the body (`RN-015`), emit exactly one `OUT` event before the request leaves and one `IN` event after the answer arrives — including the refused-connection case (`status = null`, error message) and the timeout case (error event plus recorded elapsed time) (`RN-017`, `CA-006`, `CA-012`) — and leave no task running after a timeout.
  - **Acceptance criteria:** the window stays usable while the request runs; a refused connection produces an `IN` event with no status while the `OUT` event survives; a request beyond the time limit ends with an error event and a recorded elapsed time.
  - **Verification:** `cargo test -p rest-debug-core --test http_execution` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-030, T-012, T-013.
  - **Probable files:** `crates/rest-debug-core/src/http.rs`, `crates/rest-debug-core/src/debug.rs`, `crates/rest-debug-core/src/runner.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: a request executes in the background and always leaves a complete trail · State: preparation exists, no transport · Action boundary: `crates/rest-debug-core/src/{http,debug,runner}.rs` · Observation: `cargo test -p rest-debug-core --test http_execution` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-032 [P · S · implementer] — Structured-answer formatting**
  - **Description:** implement the pure helper `pretty_print_json` in `crates/rest-debug-core/src/http.rs` (PD-010): a JSON body is formatted for display, any other body is returned exactly as received (`RN-016`). The captured response keeps the raw body and the display body; the shell returns the display body.
  - **Acceptance criteria:** a JSON body is formatted with stable indentation; a non-JSON body is byte-identical to the received bytes.
  - **Verification:** `cargo test -p rest-debug-core --test http_execution` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-031.
  - **Probable files:** `crates/rest-debug-core/src/http.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: structured answers are displayed formatted, others verbatim · State: capture exists, no formatting · Action boundary: `crates/rest-debug-core/src/http.rs` · Observation: `cargo test -p rest-debug-core --test http_execution` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-033 [P · L · tester-quality] — Acceptance tests for execution, trail and timeout**
  - **Description:** create `crates/rest-debug-core/tests/http_execution.rs` (CA-006, CA-007 Rust part, CA-012) with an in-process server bound to `127.0.0.1` for the success case and a silent target for the timeout case, plus the refused-connection case; assert that the secret header value appears as `***REDACTED***` in the `OUT` event while the transmitted header keeps the original value (`contract-0001-rest-client-mvp.md:176`–`:177`, `:182`).
  - **Acceptance criteria:** the three cases pass with the expected observation of the contract; the test server is bound to the loopback interface only and is shut down at the end of the test.
  - **Verification:** `cargo test -p rest-debug-core --test http_execution` → exit 0.
  - **Dependencies:** T-031, T-032.
  - **Probable files:** `crates/rest-debug-core/tests/http_execution.rs`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: execution, redaction and timeout are covered by executable tests · State: implementation exists, no test artifact · Action boundary: `crates/rest-debug-core/tests/http_execution.rs` · Observation: `cargo test -p rest-debug-core --test http_execution` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-034 [P · S · writer] — HTTP behaviour documentation**
  - **Description:** document the execution behaviour (time limit, capture set, trail pairing, formatting, redaction) in the specification and in the architecture document. Owner: `writer`.
  - **Acceptance criteria:** the documented behaviour matches the implementation, including the timeout and the failure trail.
  - **Verification:** `grep -n "request_timeout_secs" docs/requirement/spec/req-0001-rest-client-mvp.spec` → match present.
  - **Dependencies:** T-033.
  - **Probable files:** `docs/requirement/spec/req-0001-rest-client-mvp.spec`, `docs/architecture-tech-stack.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: the documented execution behaviour equals the implemented behaviour · State: implementation exists, docs predate it · Action boundary: `docs/**` (no code) · Observation: `grep -n "request_timeout_secs" docs/requirement/spec/req-0001-rest-client-mvp.spec` → match present · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (`file:line`).

**Wave 3 closing observation:** `cargo test -p rest-debug-core --test http_execution` → exit 0, together with `cargo fmt --all -- --check` && `cargo clippy --workspace --all-targets --all-features -- -D warnings` && `cargo test --workspace --all-features`.

---

### Onda 4 — Shell and UI

**Entry condition:** Wave 3 closing observation PASS.

**Wave contract:** Goal: the 23 contracted commands are exposed by the shell and the whole workbench runs in a browser against the mock adapter · State: core proven, no shell command, no UI · Action boundary: `src-tauri/src/**`, `src/lib/**`, `src/App.svelte`, `tests/e2e/**`, `playwright.config.ts`, `.github/workflows/ci.yml` · Observation: `npm run check && npm run build && npm run check:i18n && npm run e2e` → exit 0 (the CA-009 command) plus `cargo test -p rest-debug-shell` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations per task · Evidence: ledger `## Evidence`.

- [ ] **T-040 [P · L · implementer] — Tauri shell: state and the 19 non-git commands**
  - **Description:** implement `src-tauri/src/state.rs` (data root, active workspace, runner controller), `src-tauri/src/lib.rs` (command registration) and `src-tauri/src/commands.rs` with the 19 non-git commands of `docs/requirement/api/api-req-0001.md:80`–`:102` — bootstrap, wizard, workspaces, collections, environments, execution, trail and theme. Every handler is asynchronous and never blocks the interface thread; the error payload is the tagged object `{kind, message, path?, detail?}` mapped from the core taxonomy (`docs/requirement/api/api-req-0001.md:211`). The 4 git commands (`git_status`, `git_commit`, `git_pull`, `git_push`) are added by `T-061` in the same file (same owner, sequential) — 19 + 4 = the 23 contracted commands.
  - **Acceptance criteria:** `cargo test -p rest-debug-shell` exits 0 (the shell crate compiles and links); every registered command name matches the command contract exactly; no handler blocks the interface thread.
  - **Verification:** `cargo test -p rest-debug-shell` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-003, T-031 (the executor), T-024 (the wizard and first-run data).
  - **Probable files:** `src-tauri/src/state.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: the contracted command surface exists in the shell without blocking the interface · State: shell scaffold compiles, no commands · Action boundary: `src-tauri/src/**` · Observation: `cargo test -p rest-debug-shell` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-041 [P · M · implementer] — Adapter layer with a browser-runnable mock**
  - **Description:** implement `src/lib/api/adapter.ts` (the `RestDebugAdapter` interface, one camelCase method per contract command — `docs/requirement/api/api-req-0001.md:247`–`:267`), `src/lib/api/tauri-adapter.ts`, `src/lib/api/mock-adapter.ts` (in-memory, returning the same error objects including `kind`) and `src/lib/api/index.ts` (runtime selection: Tauri IPC when the shell is present, mock otherwise). No component may import Tauri directly (`contract-0001-rest-client-mvp.md:104`).
  - **Acceptance criteria:** the interface exposes exactly the 23 contracted methods; the mock returns the documented shapes and the documented error kinds; the app runs in a plain browser against the mock.
  - **Verification:** `npm run check` → exit 0 (no component imports Tauri directly — enforced by review plus the type check) · `npm run build` → exit 0.
  - **Dependencies:** T-004.
  - **Probable files:** `src/lib/api/adapter.ts`, `src/lib/api/tauri-adapter.ts`, `src/lib/api/mock-adapter.ts`, `src/lib/api/index.ts`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the UI can run against a mock with the contracted shapes and error kinds · State: frontend scaffold exists, no adapter · Action boundary: `src/lib/api/**` · Observation: `npm run check` → 0 errors, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-042 [P · M · implementer] — i18n and theme wiring, application store and appearance switcher**
  - **Description:** expand the four catalogs to the full key set used by the workbench, implement `src/lib/stores/app.svelte.ts` (Svelte 5 runes: bootstrap state, active workspace, active environment, theme, locale, trail), `src/lib/theme/theme.ts` (light/dark/system resolution against the token file) and `src/lib/components/ThemeSwitcher.svelte`; wire both into `src/App.svelte`. A missing key falls back to English (`RN-021`, `CA-009`).
  - **Acceptance criteria:** `npm run check:i18n` reports zero missing keys with the full set; the three appearance modes are reachable; every visible string resolves through the catalog.
  - **Verification:** `npm run check:i18n` → exit 0 · `npm run check` → exit 0 · `npm run build` → exit 0.
  - **Dependencies:** T-005, T-006, T-040, T-041.
  - **Probable files:** `src/lib/i18n/en.json`, `src/lib/i18n/pt.json`, `src/lib/i18n/es.json`, `src/lib/i18n/it.json`, `src/lib/stores/app.svelte.ts`, `src/lib/theme/theme.ts`, `src/lib/components/ThemeSwitcher.svelte`, `src/App.svelte`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the workbench reads every string from the catalogs and every colour from the tokens · State: catalogs are a skeleton, no store · Action boundary: `src/lib/i18n/**`, `src/lib/stores/**`, `src/lib/theme/**`, `src/lib/components/ThemeSwitcher.svelte`, `src/App.svelte` · Observation: `npm run check:i18n` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-043 [P · M · implementer] — `Wizard.svelte` (guided first run)**
  - **Description:** implement the five-step wizard of the wireframe: data folder with the "create if missing" permission, the optional version-control step (skip / use existing / initialise new), the registered addresses, the first workspace and the summary; the validation errors of the core are displayed as readable messages (`CA-001`, `CA-010`, `RN-001`..`RN-004`).
  - **Acceptance criteria:** an invalid address is refused and nothing is written; a successful run creates the data root once and the workbench appears; no repository is created when the step is skipped.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0 (behavioural proof arrives with `T-048`).
  - **Dependencies:** T-042.
  - **Probable files:** `src/lib/components/Wizard.svelte`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the first run is guided, validated and non-destructive · State: store and adapter exist, no wizard UI · Action boundary: `src/lib/components/Wizard.svelte` · Observation: `npm run check` → 0 errors, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-044 [P · M · implementer] — `WorkspaceSwitcher.svelte`**
  - **Description:** implement the workspace list, the add-workspace form and the switch action, including the environment selector in the top bar; the active workspace is restored from the backend on start (`RN-006`, `CA-002`, `CA-014`).
  - **Acceptance criteria:** the list shows every workspace of the configuration; switching exposes only the collections and environments of the selected workspace; the selection survives a reload.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0.
  - **Dependencies:** T-042.
  - **Probable files:** `src/lib/components/WorkspaceSwitcher.svelte`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the user can list, add and switch workspaces with isolation visible · State: store and adapter exist, no switcher UI · Action boundary: `src/lib/components/WorkspaceSwitcher.svelte` · Observation: `npm run check` → 0 errors, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-045 [P · L · implementer] — `RequestEditor.svelte`**
  - **Description:** implement the request editor: method, URL, query parameters with an individual on/off switch (`RN-010`), headers, the body kind selector (`none`/`json`/`raw`/`form`, `RN-011`), the collection tree with drag-free ordering, and the send action that never blocks the window (`RN-014`); the unresolved-placeholder warning is displayed without preventing the send (`RN-013`).
  - **Acceptance criteria:** the editor reflects the request document and its identity is stable across rename/reorder (`RN-008`); the send action leaves the interface responsive; the placeholder warning is visible and non-blocking.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0.
  - **Dependencies:** T-041, T-042.
  - **Probable files:** `src/lib/components/RequestEditor.svelte`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: a request can be edited and sent without blocking the window · State: adapter and store exist, no editor UI · Action boundary: `src/lib/components/RequestEditor.svelte` · Observation: `npm run check` → 0 errors, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-046 [P · M · implementer] — `ResponseViewer.svelte`**
  - **Description:** implement the answer panel: status, elapsed milliseconds, response headers and the body — structured content formatted, any other content exactly as received (`RN-015`, `RN-016`).
  - **Acceptance criteria:** the panel shows the four captured elements; a JSON body is displayed formatted; a non-JSON body is displayed verbatim.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0.
  - **Dependencies:** T-045.
  - **Probable files:** `src/lib/components/ResponseViewer.svelte`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the captured answer is fully visible and correctly formatted · State: editor exists, no viewer UI · Action boundary: `src/lib/components/ResponseViewer.svelte` · Observation: `npm run check` → 0 errors, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-047 [P · M · implementer] — `DebugConsole.svelte`**
  - **Description:** implement the activity console: the structured outgoing and incoming entries with timestamp, direction, details, elapsed time and error, plus **clear**, **filter** and **copy** (`RN-018`), and the redaction of sensitive values in the displayed entries (`RN-012`).
  - **Acceptance criteria:** clear empties the trail, filter narrows it by direction or text, copy places the trail in the clipboard; a sensitive value is never visible in the console.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0.
  - **Dependencies:** T-041, T-042.
  - **Probable files:** `src/lib/components/DebugConsole.svelte`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the trail is structured, redacted and operable · State: adapter and store exist, no console UI · Action boundary: `src/lib/components/DebugConsole.svelte` · Observation: `npm run check` → 0 errors, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-048 [P · L · tester-quality] — End-to-end suite and the `npm run e2e` harness**
  - **Description:** create `playwright.config.ts` and the six specifications `tests/e2e/wizard.spec.ts`, `workspace.spec.ts`, `request.spec.ts`, `debug-console.spec.ts`, `theme-i18n.spec.ts` and `git.spec.ts` (the last one is completed by `T-063`); register the `e2e` script and the Playwright dependency in `package.json` (PD-014) and add the browser-install step and the e2e job to `.github/workflows/ci.yml`. The suite runs against the Vite dev server with the mock adapter — no network and no Tauri shell.
  - **Acceptance criteria:** `npm run e2e` exits 0; the specifications cover the wizard, the workspace switching, the request/answer cycle, the trail (clear/filter/copy and redaction), the theme switching and the English fallback (CA-007, CA-009).
  - **Verification:** `npm run e2e` → exit 0 · `npm run check && npm run build && npm run check:i18n && npm run e2e` → exit 0 (the CA-009 command).
  - **Dependencies:** T-043, T-044, T-045, T-046, T-047.
  - **Probable files:** `playwright.config.ts`, `tests/e2e/wizard.spec.ts`, `tests/e2e/workspace.spec.ts`, `tests/e2e/request.spec.ts`, `tests/e2e/debug-console.spec.ts`, `tests/e2e/theme-i18n.spec.ts`, `tests/e2e/git.spec.ts`, `package.json`, `.github/workflows/ci.yml`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: the workbench is proven in a real browser · State: components exist, no browser harness · Action boundary: `tests/e2e/**`, `playwright.config.ts`, `package.json`, `.github/workflows/ci.yml` (read-only on `src/**`) · Observation: `npm run e2e` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-049 [P · S · writer] — UI behaviour, adapter contract and i18n key documentation**
  - **Description:** document the workbench behaviour, the adapter contract and the i18n key set in the specification and in the architecture document; update `README.md` with the user-facing description of the application. Owner: `writer`.
  - **Acceptance criteria:** the documented UI behaviour and the documented key set match the implementation; the README describes the runnable commands.
  - **Verification:** `grep -n "npm run e2e" README.md` → match present.
  - **Dependencies:** T-048.
  - **Probable files:** `README.md`, `docs/requirement/spec/req-0001-rest-client-mvp.spec`, `docs/architecture-tech-stack.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: the UI behaviour and the key set are documented as implemented · State: UI exists, docs predate it · Action boundary: `README.md`, `docs/**` (no code) · Observation: `grep -n "npm run e2e" README.md` → match present · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (`file:line`).

- [ ] **T-050 [P · M · designer] — Design Gate in fresh context**
  - **Description:** the `designer` reviews the workbench in **fresh context** (`AD-8`), never in the commit that implemented it, and produces the three mandatory observations: (a) a real screenshot of each surface saved under `temp/revisao-visual-20261202-rest-client-mvp/` and **displayed in the AD-6 envelope**; (b) the Standardization Constants Audit with `file:line` for each deviation and proof that the values trace to the tokens of `src/lib/theme/tokens.css`; (c) Playwright verification of overlap, clipping and alignment per viewport (mobile, tablet, desktop, wide) with `getComputedStyle` compared against the tokens. A deviation becomes a task with an ID, not a retake.
  - **Acceptance criteria:** the three observations are present in the AD-6 envelope and the verdict is `PASS`; otherwise a correction task is created and the wave does not close.
  - **Verification:** `find "temp/revisao-visual-20261202-rest-client-mvp" -maxdepth 1 -type f -name '*.png' -print` → at least one image listed, and the image is displayed in the AD-6 envelope.
  - **Dependencies:** T-049.
  - **Probable files:** `temp/revisao-visual-20261202-rest-client-mvp/**` (capture evidence only; no production code changes by the designer).
  - **Agent:** `designer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the visual surface is reviewed by an independent reviewer against the design standard · State: the workbench exists and passes the e2e suite · Action boundary: `temp/revisao-visual-20261202-rest-client-mvp/**` and the review report (no production code) · Observation: the screenshot is displayed in the AD-6 envelope and the token audit cites `file:line` → verdict `PASS` · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (image + `file:line` + Playwright output).

**Wave 4 closing observation:** `npm run check && npm run build && npm run check:i18n && npm run e2e` → exit 0 (CA-009), `cargo test -p rest-debug-shell` → exit 0, plus the Design Gate verdict `PASS` (T-050).

---

### Onda 5 — Git

**Entry condition:** Wave 2 closing observation PASS (the workspace path and the repository layout exist). W5 runs in parallel with W4 except for the two edges declared in §4.3.

**Wave contract:** Goal: the version-control bridge works through the system `git` program, off the interface thread, with structured readable failures · State: storage proven, no version-control code · Action boundary: `crates/rest-debug-core/src/git.rs`, `crates/rest-debug-core/tests/git_operations.rs`, `src-tauri/src/commands.rs` (git handlers only), `src/lib/components/GitPanel.svelte`, `tests/e2e/git.spec.ts` · Observation: `cargo test -p rest-debug-core --test git_operations` → exit 0 and `npm run e2e -- tests/e2e/git.spec.ts` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations per task · Evidence: ledger `## Evidence`.

- [ ] **T-060 [P · L · implementer] — Version-control bridge in the core**
  - **Description:** implement `crates/rest-debug-core/src/git.rs` exactly as contracted: `GitOpError`, `ensure_git_repo` (`git rev-parse --is-inside-work-tree`), `run_git` (with `GIT_TERMINAL_PROMPT=0` so the operation can never wait for credentials), `git_status` (`--porcelain=v1 -b`), `git_commit` (an empty message is refused with `empty_commit_message`), `git_pull` and `git_push` (`contract-0001-rest-client-mvp.md:69`).
  - **Acceptance criteria:** a path that is not a repository returns the structured "not a repository" error; an empty commit message is refused before the command runs; a missing `git` binary returns a spawn error instead of a generic failure.
  - **Verification:** `cargo test -p rest-debug-core --test git_operations` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-021 (the workspace path resolution).
  - **Probable files:** `crates/rest-debug-core/src/git.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: the version-control operations are structured and never interactive · State: no version-control code · Action boundary: `crates/rest-debug-core/src/git.rs` · Observation: `cargo test -p rest-debug-core --test git_operations` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-061 [P · M · implementer] — Git commands in the shell, off the interface thread**
  - **Description:** add the four git handlers (`git_status`, `git_commit`, `git_pull`, `git_push`) to `src-tauri/src/commands.rs` and register them in `src-tauri/src/lib.rs`; each handler executes the operation off the interface thread (`spawn_blocking`) and returns the structured error payload with the kinds `not_a_repository`, `empty_commit_message`, `spawn_failed` and `command_failed` (`docs/requirement/api/api-req-0001.md:212`).
  - **Acceptance criteria:** the interface stays responsive during a long version-control operation (`RN-019`); the failures reach the UI as readable structured errors.
  - **Verification:** `cargo test -p rest-debug-shell` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-060, T-040.
  - **Probable files:** `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the version-control failures are structured and never block the window · State: core bridge exists, no shell binding · Action boundary: `src-tauri/src/{commands,lib}.rs` · Observation: `cargo test -p rest-debug-shell` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-062 [P · M · implementer] — `GitPanel.svelte`**
  - **Description:** implement the version-control panel: the status list, the commit message field, the commit action, pull and push with the remote/branch selection, and the readable rendering of the structured failures (no generic "something went wrong") (`RN-019`).
  - **Acceptance criteria:** the panel shows the repository status, submits a commit only with a non-empty message, and displays the structured error message for a non-repository path.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0.
  - **Dependencies:** T-061, T-041 (the single cross-wave edge).
  - **Probable files:** `src/lib/components/GitPanel.svelte`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: the version-control operations are usable and their failures readable · State: shell binding exists, no panel UI · Action boundary: `src/lib/components/GitPanel.svelte` · Observation: `npm run check` → 0 errors, exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-063 [P · L · tester-quality] — Acceptance tests for the version-control bridge**
  - **Description:** create `crates/rest-debug-core/tests/git_operations.rs` (the "not a repository" case, the empty commit message case, the status parsing against a temporary repository) and complete `tests/e2e/git.spec.ts` with the structured-error scenario (`contract-0001-rest-client-mvp.md:178`).
  - **Acceptance criteria:** `cargo test -p rest-debug-core --test git_operations` exits 0; the browser specification observes the structured error in the panel while the interface stays usable.
  - **Verification:** `cargo test -p rest-debug-core --test git_operations` → exit 0 · `npm run e2e -- tests/e2e/git.spec.ts` → exit 0.
  - **Dependencies:** T-060, T-061, T-048 (the e2e harness).
  - **Probable files:** `crates/rest-debug-core/tests/git_operations.rs`, `tests/e2e/git.spec.ts`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 6 · tokens 50000.
  - **Loop contract:** Goal: CA-008 is covered by a core test and a browser test · State: implementation exists, no test artifacts · Action boundary: `crates/rest-debug-core/tests/git_operations.rs`, `tests/e2e/git.spec.ts` (read-only on `src/**`) · Observation: `cargo test -p rest-debug-core --test git_operations` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 iterations · Evidence: ledger `## Evidence`.

- [ ] **T-064 [P · S · writer] — Version-control behaviour documentation**
  - **Description:** document the version-control behaviour (the system `git` program, the non-interactive environment, the structured failures, the ignore file) and the bridge surface in the specification and the architecture document. Owner: `writer`.
  - **Acceptance criteria:** the documented behaviour matches the implementation, including the failure kinds and the ignore-file rules.
  - **Verification:** `grep -n "GIT_TERMINAL_PROMPT" docs/requirement/spec/req-0001-rest-client-mvp.spec` → match present.
  - **Dependencies:** T-063.
  - **Probable files:** `docs/requirement/spec/req-0001-rest-client-mvp.spec`, `docs/architecture-tech-stack.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: the version-control behaviour is documented as implemented · State: implementation exists, docs predate it · Action boundary: `docs/**` (no code) · Observation: `grep -n "GIT_TERMINAL_PROMPT" docs/requirement/spec/req-0001-rest-client-mvp.spec` → match present · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 iterations · Evidence: ledger `## Evidence` (`file:line`).

**Wave 5 closing observation:** `cargo test -p rest-debug-core --test git_operations` → exit 0 and `npm run e2e -- tests/e2e/git.spec.ts` → exit 0.

---

## 6. Matriz de rastreabilidade / cobertura (Coverage matrix)

> Canonical location of the matrix (`skills/create-implementation-plan/SKILL.md` §*Coverage / Traceability Matrix*). The pointer file `planning/001-rest-client-mvp.coverage-matrix.md` refers to this section; it does not repeat the table.
>
> **Status semantics:** `coberto` requires a real artifact **and** real evidence (`file:line` or `command → output`) — `AD-11a` rule 2. At plan-authoring time no task has produced evidence yet, therefore every row is `pendente` and carries the `⏳ PENDENTE [cobertura]` marker; the marker is what makes the Gate de Cobertura report the row as not yet covered instead of a false `PASS`. The status flips to `coberto` as the executor records the real output in the ledger `## Evidence`.

| ID | Tarefa(s) | Artefato(s) implementado(s) | Evidência (`file:line` / comando) | Status |
| -- | --------- | --------------------------- | --------------------------------- | ------ |
| RF-001 | T-023, T-024, T-043 | `crates/rest-debug-core/src/wizard.rs`, `src/lib/components/Wizard.svelte` | `cargo test -p rest-debug-core --test wizard_first_run` · `npm run e2e -- tests/e2e/wizard.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-002 | T-021, T-044 | `crates/rest-debug-core/src/config.rs`, `crates/rest-debug-core/src/workspace.rs`, `src/lib/components/WorkspaceSwitcher.svelte` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-003 | T-010, T-022, T-045 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/RequestEditor.svelte` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-004 | T-010, T-022 | `crates/rest-debug-core/src/environment.rs` | `cargo test -p rest-debug-core --test environment_variables` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-005 | T-011, T-030 | `crates/rest-debug-core/src/interpolate.rs` | `cargo test -p rest-debug-core --test interpolation` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-006 | T-030, T-031, T-045, T-046 | `crates/rest-debug-core/src/http.rs`, `src/lib/components/ResponseViewer.svelte` | `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-007 | T-012, T-031, T-047 | `crates/rest-debug-core/src/debug.rs`, `src/lib/components/DebugConsole.svelte` | `cargo test -p rest-debug-core --test http_execution` · `npm run e2e -- tests/e2e/debug-console.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-008 | T-060, T-061, T-062 | `crates/rest-debug-core/src/git.rs`, `src/lib/components/GitPanel.svelte` | `cargo test -p rest-debug-core --test git_operations` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-009 | T-005, T-006, T-042 | `src/lib/i18n/index.ts`, `src/lib/theme/tokens.css`, `src/lib/theme/theme.ts` | `npm run check:i18n` · `npm run check:tokens` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-001 | T-024 | `crates/rest-debug-core/src/wizard.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-002 | T-023, T-024 | `crates/rest-debug-core/src/wizard.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-003 | T-024 | `crates/rest-debug-core/src/wizard.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-004 | T-023 | `crates/rest-debug-core/src/wizard.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-005 | T-021 | `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/src/config.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-006 | T-021 | `crates/rest-debug-core/src/config.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-007 | T-021, T-022 | `crates/rest-debug-core/src/workspace.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-008 | T-010, T-022 | `crates/rest-debug-core/src/collection.rs` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-009 | T-020, T-022 | `crates/rest-debug-core/src/storage.rs` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-010 | T-011, T-030, T-045 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/src/http.rs` | `cargo test -p rest-debug-core --test interpolation` · `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-011 | T-010, T-030 | `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/src/http.rs` | `cargo test -p rest-debug-core --test collection_persistence` · `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-012 | T-011, T-022, T-031 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/src/environment.rs` | `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-013 | T-011 | `crates/rest-debug-core/src/interpolate.rs` | `cargo test -p rest-debug-core --test interpolation` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-014 | T-013, T-031, T-040 | `crates/rest-debug-core/src/runner.rs`, `crates/rest-debug-core/src/http.rs` | `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-015 | T-031, T-046 | `crates/rest-debug-core/src/http.rs`, `src/lib/components/ResponseViewer.svelte` | `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-016 | T-032, T-046 | `crates/rest-debug-core/src/http.rs`, `src/lib/components/ResponseViewer.svelte` | `cargo test -p rest-debug-core --test http_execution` · `npm run e2e -- tests/e2e/request.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-017 | T-012, T-031 | `crates/rest-debug-core/src/debug.rs` | `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-018 | T-047 | `src/lib/components/DebugConsole.svelte` | `npm run e2e -- tests/e2e/debug-console.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-019 | T-060, T-061, T-062 | `crates/rest-debug-core/src/git.rs`, `src-tauri/src/commands.rs`, `src/lib/components/GitPanel.svelte` | `cargo test -p rest-debug-core --test git_operations` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-020 | T-024 | `crates/rest-debug-core/src/wizard.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-021 | T-005, T-042, T-049 | `src/lib/i18n/index.ts`, `src/lib/i18n/en.json`, `src/lib/i18n/pt.json`, `src/lib/i18n/es.json`, `src/lib/i18n/it.json` | `npm run check:i18n` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-022 | T-006, T-042 | `src/lib/theme/tokens.css`, `src/lib/theme/theme.ts` | `npm run check:tokens` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| CA-001 | T-024, T-025, T-043 | `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/tests/wizard_first_run.rs`, `src/lib/components/Wizard.svelte` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-002 | T-021, T-025, T-044 | `crates/rest-debug-core/src/config.rs`, `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/tests/workspace_session.rs`, `src/lib/components/WorkspaceSwitcher.svelte` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-003 | T-010, T-014, T-022, T-025 | `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/tests/collection_persistence.rs` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-004 | T-022, T-025 | `crates/rest-debug-core/src/environment.rs`, `crates/rest-debug-core/tests/environment_variables.rs` | `cargo test -p rest-debug-core --test environment_variables` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-005 | T-011, T-014, T-030 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/tests/interpolation.rs` | `cargo test -p rest-debug-core --test interpolation` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-006 | T-030, T-031, T-032, T-033, T-045, T-046 | `crates/rest-debug-core/src/http.rs`, `crates/rest-debug-core/tests/http_execution.rs`, `src/lib/components/ResponseViewer.svelte` | `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-007 | T-011, T-012, T-031, T-033, T-047, T-048 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/src/debug.rs`, `crates/rest-debug-core/tests/http_execution.rs`, `src/lib/components/DebugConsole.svelte`, `tests/e2e/debug-console.spec.ts` | `cargo test -p rest-debug-core --test http_execution` AND `npm run e2e -- tests/e2e/debug-console.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-008 | T-060, T-061, T-062, T-063 | `crates/rest-debug-core/src/git.rs`, `crates/rest-debug-core/tests/git_operations.rs`, `src-tauri/src/commands.rs`, `src/lib/components/GitPanel.svelte` | `cargo test -p rest-debug-core --test git_operations` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-009 | T-005, T-006, T-041, T-042, T-048 | `package.json`, `src/lib/i18n/en.json`, `src/lib/i18n/pt.json`, `src/lib/i18n/es.json`, `src/lib/i18n/it.json`, `src/lib/api/mock-adapter.ts`, `playwright.config.ts` | `npm run check && npm run build && npm run check:i18n && npm run e2e` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-010 | T-023, T-024, T-025 | `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/tests/wizard_first_run.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-011 | T-020, T-022, T-025 | `crates/rest-debug-core/src/storage.rs`, `crates/rest-debug-core/tests/collection_persistence.rs` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-012 | T-031, T-033 | `crates/rest-debug-core/src/http.rs`, `crates/rest-debug-core/tests/http_execution.rs` | `cargo test -p rest-debug-core --test http_execution` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-013 | T-006, T-042, T-050 | `src/lib/theme/tokens.css`, `scripts/check-design-tokens.mjs`, `src/lib/theme/theme.ts` | `npm run check:tokens` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-014 | T-021, T-025, T-044 | `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/tests/workspace_session.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |

### 6.1 Task → requirement reverse index (every task maps to ≥1 CA, or is marked infrastructure)

| Task | Nature | Maps to |
| --- | --- | --- |
| T-001 | infrastructure (workspace manifest, toolchain) | — (enables all CAs) |
| T-002 | infrastructure (module skeleton) | — (enables all CAs) |
| T-003 | infrastructure (Tauri shell scaffold) | — (enables all CAs) |
| T-004 | infrastructure (frontend scaffold) | — (enables CA-009, CA-013) |
| T-005 | feature | CA-009 · RN-021 |
| T-006 | feature | CA-013 · RN-022 |
| T-007 | infrastructure (documentation synchronization, repo `AGENTS.md:26`) | — |
| T-010 | feature | CA-003 · CA-004 |
| T-011 | feature | CA-005 · CA-007 |
| T-012 | feature | CA-007 |
| T-013 | feature | CA-006 |
| T-014 | test | CA-003 · CA-005 |
| T-015 | infrastructure (documentation alignment) | — |
| T-020 | feature | CA-011 |
| T-021 | feature | CA-002 · CA-014 |
| T-022 | feature | CA-003 · CA-004 · CA-011 |
| T-023 | feature | CA-010 |
| T-024 | feature | CA-001 · CA-010 |
| T-025 | test | CA-001 · CA-002 · CA-003 · CA-004 · CA-010 · CA-011 · CA-014 |
| T-026 | infrastructure (documentation synchronization) | — |
| T-030 | feature | CA-005 · CA-006 |
| T-031 | feature | CA-006 · CA-007 · CA-012 |
| T-032 | feature | CA-006 |
| T-033 | test | CA-006 · CA-007 · CA-012 |
| T-034 | infrastructure (documentation synchronization) | — |
| T-040 | feature | CA-001 · CA-002 · CA-006 |
| T-041 | feature | CA-009 |
| T-042 | feature | CA-009 · CA-013 |
| T-043 | feature | CA-001 · CA-010 |
| T-044 | feature | CA-002 · CA-014 |
| T-045 | feature | CA-003 · CA-005 · CA-006 |
| T-046 | feature | CA-006 |
| T-047 | feature | CA-007 |
| T-048 | test | CA-007 · CA-009 |
| T-049 | infrastructure (documentation synchronization) | — |
| T-050 | verification (Design Gate) | CA-013 |
| T-060 | feature | CA-008 |
| T-061 | feature | CA-008 |
| T-062 | feature | CA-008 |
| T-063 | test | CA-008 |
| T-064 | infrastructure (documentation synchronization) | — |

### 6.2 Resumo de cobertura (Coverage summary)

- **Total de itens:** 45 (`RF-001`..`RF-009` = 9, `RN-001`..`RN-022` = 22, `CA-001`..`CA-014` = 14)
- **Mapeados para pelo menos uma tarefa:** 45/45 (100 %) — **CA-001..CA-014: 14/14**
- **Cobertos (artefato real + evidência real):** 0 (0 %) — a execução ainda não começou; nenhum comando foi executado neste plano
- **Pendentes/bloqueados:** 45 (100 %), todos com `⏳ PENDENTE [cobertura] — dono: implementer` (feature) ou `— dono: tester-quality` (acceptance criteria)
- **Veredito do Gate de Cobertura:** `FAIL` **by design** at plan-authoring time — the gate is re-run at every wave closure and reaches `PASS` only when the real command output lands in the ledger `## Evidence`

**Gate de Cobertura (canonical recipe, `skills/create-implementation-plan/gates.md`):**

```bash
grep -oE '\b(RF|RN|CA)-[0-9]+\b' docs/requirement/contract/contract-0001-rest-client-mvp.md | sort -u > temp/spec-ids.txt
grep -E '^\| *(RF|RN|CA)-[0-9]+' planning/001-rest-client-mvp.md \
  | grep -v 'PENDENTE' \
  | awk -F'|' '{gsub(/ /,"",$2); print $2}' | sort -u > temp/covered-ids.txt
comm -23 temp/spec-ids.txt temp/covered-ids.txt
```

**Gate de Rastreabilidade (canonical recipe, `skills/create-implementation-plan/gates.md`):**

```bash
grep -oE '`[A-Za-z0-9_./-]+\.(ts|tsx|js|mjs|cs|rs|go|py|java|kt|vue|svelte)`' \
  planning/001-rest-client-mvp.md | tr -d '`' | sort -u > temp/tracked-src.txt
: > temp/untagged.txt
while read -r f; do
  if [ -f "$f" ] && ! grep -qE 'req-[0-9]{4}' "$f"; then
    echo "$f" >> temp/untagged.txt
  fi
done < temp/tracked-src.txt
cat temp/untagged.txt
```

### 6.3 IDs sem cobertura (`FAIL` — expected before execution)

| ID | Motivo | `⏳ PENDENTE [origem] — dono` |
| -- | ------ | ---------------------------- |
| RF-001, RF-002, RF-003, RF-004, RF-005, RF-006, RF-007, RF-008, RF-009 | artefato planejado; evidência de execução ausente | `⏳ PENDENTE [cobertura] — dono: implementer` |
| RN-001, RN-002, RN-003, RN-004, RN-005, RN-006, RN-007, RN-008, RN-009, RN-010, RN-011, RN-012, RN-013, RN-014, RN-015, RN-016, RN-017, RN-018, RN-019, RN-020, RN-021, RN-022 | artefato planejado; evidência de execução ausente | `⏳ PENDENTE [cobertura] — dono: implementer` |
| CA-001 | artefato planejado (`crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/tests/wizard_first_run.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-002 | artefato planejado (`crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/tests/workspace_session.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-003 | artefato planejado (`crates/rest-debug-core/src/collection.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-004 | artefato planejado (`crates/rest-debug-core/src/environment.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-005 | artefato planejado (`crates/rest-debug-core/src/interpolate.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-006 | artefato planejado (`crates/rest-debug-core/src/http.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-007 | artefato planejado (`crates/rest-debug-core/src/debug.rs`, `src/lib/components/DebugConsole.svelte`); dois comandos ainda não executados | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-008 | artefato planejado (`crates/rest-debug-core/src/git.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-009 | artefato planejado (`package.json`, `src/lib/i18n/*.json`, `playwright.config.ts`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-010 | artefato planejado (`crates/rest-debug-core/src/wizard.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-011 | artefato planejado (`crates/rest-debug-core/src/storage.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-012 | artefato planejado (`crates/rest-debug-core/src/http.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-013 | artefato planejado (`src/lib/theme/tokens.css`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| CA-014 | artefato planejado (`crates/rest-debug-core/src/workspace.rs`); comando ainda não executado | `⏳ PENDENTE [cobertura] — dono: tester-quality` |

---

## 7. Riscos e mitigações (Risks and mitigations)

| ID | Wave | Risk | Impact | Mitigation | Residual / owner |
| --- | --- | --- | --- | --- | --- |
| R-001 | W0 | The Rust command set is invalid while the workspace has no member package (probe in §1.4) — a manifest-only task could never be verified | Wave 0 blocked at the first observation | `T-001` creates the root manifest **and** the `rest-debug-core` package in one change (`PD-001` in §1.4) | Closed by design · `implementer` |
| R-002 | W0 | The Linux CI runner may not provide `libwebkit2gtk-4.1-dev` / `libgtk-3-dev`; the workspace-wide clippy/test would then fail in CI while it passes locally (`webkit2gtk-4.1 OK`, `gtk3 OK` — `planning/001-rest-client-mvp.progress.md:35`) | CI red on the first push | `T-003` adds an explicit system-dependency install step to the Rust job of `.github/workflows/ci.yml`, removing the dependence on the runner image contents | `⏳ PENDENTE [CI runner system deps] — dono: orchestrator` (non-blocking: the mitigation is applied by `T-003`; the pending item is the verification that the workflow step works on the runner) |
| R-003 | W0 | `typescript@7` would break `svelte-check@4.7.9` (`planning/001-rest-client-mvp.progress.md:58`) | Build blocked in W0/W4 | `T-004` pins `typescript` to `6.0.3` exactly | Closed by design · `implementer` |
| R-004 | W0 | The `e2e` script declared before its runner exists would fail and break the "CI remains green" entry condition | Wave 0 entry condition broken | PD-014: the script is materialized with its runner in `T-048` | Closed by design · `implementer` |
| R-005 | W1 | Non-deterministic serialization (map iteration order) would break the byte-identical determinism requirement and the CA-011 assertions | Data files churn, false test failures | `BTreeMap` for every map and an explicit `order` field for requests (`T-010`, `T-022`) | Low residual · `implementer` |
| R-006 | W2 | An interrupted write could corrupt a stored file (`RSK-03`) | User loses work | `write_atomic_file` with a unique temporary name, `sync_all` and `rename` (`T-020`); the previous valid file survives a failed write | Low residual · `implementer` |
| R-007 | W2 | Credentials leak into the shared repository through a committed environment file (`RSK-01`) | Security incident | Masking in the trail (`RN-012`) plus the ignore file produced by the first run (`RN-020`) — `T-024`; the secret flag is preserved in the document (`T-022`) | Medium residual (a user can force-add a file) · `implementer` + final security audit |
| R-008 | W2 | Two people editing the same shared collection overwrite each other (`RSK-04`) | Silent data loss | One file per collection and stable identifiers (`RN-008`, `RN-009`) — `T-022` | Accepted by the requirement · `writer` (documented) |
| R-009 | W3 | A long or unreachable request freezes the window (`RSK-02`) | Unusable application | Background execution under a time limit (`RN-014`), the `RunnerController` never blocks (`T-013`, `T-031`), and the timeout produces an error event with the elapsed time (`CA-012`) | Low residual · `implementer` |
| R-010 | W3 | `reqwest` with the default TLS backend would add an OpenSSL system dependency absent from the environment | Build blocked in W3/CI | `reqwest` 0.12 with `rustls-tls` (`planning/001-rest-client-mvp.progress.md:59`) | Closed by design · `implementer` |
| R-011 | W3 | The test server could bind a non-loopback interface | Security | The in-process server binds `127.0.0.1` only (`T-033`) | Closed by design · `tester-quality` |
| R-012 | W4 | The UI could import Tauri directly and break the browser verification | E2E impossible | The adapter boundary is the only import path (`PD-004`); the e2e suite runs in a plain browser (`T-041`, `T-048`) | Low residual · `code-reviewer` |
| R-013 | W4 | The e2e suite could become flaky against a real network | Unstable gate | The suite runs against the deterministic mock adapter — no network, no Tauri shell (`T-041`, `T-048`) | Low residual · `tester-quality` |
| R-014 | W4 | The visual surface could drift from the design standard | Inconsistent UI, rework | Design Gate in fresh context with screenshot, token audit and per-viewport layout proof (`T-050`) | Low residual · `designer` |
| R-015 | W5 | The `git` binary is absent on the user's machine, or the repository has no identity configured | Version-control feature unusable | Structured `spawn_failed` / `git_command` errors instead of a generic failure (`T-060`, `T-061`); `GIT_TERMINAL_PROMPT=0` prevents any credential prompt | Low residual · `implementer` |
| R-016 | W5 | A long version-control operation could block the window (`RN-019`) | Unusable application | The operations run off the interface thread (`spawn_blocking`) — `T-061` | Low residual · `implementer` |
| R-017 | all | `main` is protected: direct pushes are blocked (`AGENTS.md:17`) | The delivery cannot land | All work happens on `feat/rest-client-mvp` and lands through a pull request | Closed by design · `orchestrator` |
| R-018 | all | Unfinished work must be filed as a GitHub issue (`AGENTS.md:19`) | Silent loss of scope | Any task that cannot be completed inside the plan becomes an issue with a clear English description and a plan task ID | Open · `orchestrator` |

---

## 8. Changes (Added / Modified / Removed)

### 8.1 Planned additions

| Path | Wave | Task |
| --- | --- | --- |
| `Cargo.toml` | W0 | T-001 |
| `crates/rest-debug-core/Cargo.toml`, `crates/rest-debug-core/src/lib.rs` | W0 | T-001, T-002 |
| `crates/rest-debug-core/src/storage.rs`, `crates/rest-debug-core/src/config.rs`, `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/src/environment.rs`, `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/src/http.rs`, `crates/rest-debug-core/src/debug.rs`, `crates/rest-debug-core/src/git.rs`, `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/src/runner.rs`, `crates/rest-debug-core/src/error.rs` | W0–W1 | T-002, T-010..T-013, T-020..T-024, T-030..T-032, T-060 |
| `crates/rest-debug-core/tests/wizard_first_run.rs`, `crates/rest-debug-core/tests/workspace_session.rs`, `crates/rest-debug-core/tests/collection_persistence.rs`, `crates/rest-debug-core/tests/environment_variables.rs`, `crates/rest-debug-core/tests/interpolation.rs`, `crates/rest-debug-core/tests/http_execution.rs`, `crates/rest-debug-core/tests/git_operations.rs` | W1–W5 | T-014, T-025, T-033, T-063 |
| `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/state.rs` | W0, W4 | T-003, T-040, T-061 |
| `package.json`, `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html` | W0 | T-004 |
| `src/main.ts`, `src/App.svelte`, `src/app.css` | W0, W4 | T-004, T-042 |
| `src/lib/api/adapter.ts`, `src/lib/api/tauri-adapter.ts`, `src/lib/api/mock-adapter.ts`, `src/lib/api/index.ts` | W4 | T-041 |
| `src/lib/i18n/{en,pt,es,it}.json`, `src/lib/i18n/index.ts` | W0, W4 | T-005, T-042 |
| `src/lib/theme/tokens.css`, `src/lib/theme/theme.ts` | W0, W4 | T-006, T-042 |
| `src/lib/stores/app.svelte.ts` | W4 | T-042 |
| `src/lib/components/Wizard.svelte`, `src/lib/components/WorkspaceSwitcher.svelte`, `src/lib/components/RequestEditor.svelte`, `src/lib/components/ResponseViewer.svelte`, `src/lib/components/DebugConsole.svelte`, `src/lib/components/GitPanel.svelte`, `src/lib/components/ThemeSwitcher.svelte` | W4–W5 | T-042..T-047, T-062 |
| `scripts/check-i18n-keys.mjs`, `scripts/check-design-tokens.mjs` | W0 | T-005, T-006 |
| `playwright.config.ts`, `tests/e2e/{wizard,workspace,request,debug-console,git,theme-i18n}.spec.ts` | W4–W5 | T-048, T-063 |
| `docs/decisions/0001-vertical-slice-organisation.md`, `docs/decisions/0002-toml-persistence.md`, `docs/decisions/0003-transport-and-tls.md`, `docs/decisions/0004-desktop-shell-security-model.md`, `docs/decisions/0005-execution-model-runner-and-trail.md`, `docs/decisions/0006-frontend-adapter-boundary.md` | W0 | — (architectural baseline, repository issue #2 — owner `architecture`; **in production**, authored in this wave; the plan decisions map to these ADRs in §2.1) |

### 8.2 Planned modifications

| Path | Wave | Task |
| --- | --- | --- |
| `.github/workflows/ci.yml` | W0, W4 | T-003 (system dependencies), T-048 (e2e job and the new scripts) |
| `README.md` | W0, W4 | T-007, T-049 |
| `docs/architecture-tech-stack.md`, `docs/requirement/spec/req-0001-rest-client-mvp.spec`, `docs/requirement/did/did-req-0001.md` | W1–W5 | T-015, T-026, T-034, T-049, T-064 |

### 8.3 Planned removals

None. The retired Qt/C++ prototype files (`RESTFUL_Debug.pro`, `main.cpp`, `mainwindow.cpp`, `mainwindow.h`, `mainwindow.ui`) are already absent from the working tree and must not be restored (repository `AGENTS.md`, *What this repository is*).

---

## 9. Open Questions

| ID | Question | Status | Resolution / owner |
| --- | --- | --- | --- |
| OQ-001 | When is the `npm run e2e` script entry created — in the frontend scaffold or with its runner? | Resolved | PD-014: with its runner, in `T-048`, so no script in the tree can fail before it is runnable. |
| OQ-002 | Does the Linux CI runner image provide `libwebkit2gtk-4.1-dev` and `libgtk-3-dev`? | Open — non-blocking | `⏳ PENDENTE [CI runner system deps] — dono: orchestrator`. The local environment has both (`planning/001-rest-client-mvp.progress.md:35`); `T-003` adds an explicit install step, so the outcome does not depend on the image. |
| OQ-003 | Does the response panel display the raw body or the formatted body? | Resolved | PD-010: the core formats structured bodies and returns the display body; the captured response keeps the raw body for the trail. |
| OQ-004 | Is the design-token audit enough to prove "no hard-coded colour" for values inside inline styles or SVG attributes? | Open — non-blocking | `⏳ PENDENTE [coverage] — dono: tester-quality`: the checker script must cover inline styles and attribute values, not only stylesheet declarations. Verified in `T-006` and audited in the CA-013 gate. |
| OQ-005 | Does a later wave need to listen to application events (push) instead of polling the runner? | Open — conditional, non-blocking | The application ships an empty capability set, which is correct for the polling architecture (`PD-015`): app-defined commands are not ACL-gated in Tauri v2 (`planning/001-rest-client-mvp.progress.md:165`–`:181`). **If** a wave migrates the runner to push events, the permission set must be exactly `core:event:allow-listen` + `core:event:allow-unlisten` with a restricted scope — **never `core:default`**. Owner: `architecture` + `security-reviewer` at the wave that introduces the change. |

---

## 10. Clarification Log

| ID | Question / decision | Answer | Impact |
| --- | --- | --- | --- |
| CL-001 | Which language is the plan written in? | English. The repository rule requires English for all project documentation (`AGENTS.md:11`); the canonical 12-section structure of `skills/create-implementation-plan/SKILL.md` is preserved. | Section titles are English; IDs, commands and paths are unchanged. |
| CL-002 | The handoff lists `error.rs` among the core files; the contract lists only per-slice error enums. | `error.rs` holds the **shared shell-facing taxonomy** (one `ErrorCode`/`ErrorPayload` mapping to the `kind` values of the command contract); the per-slice enums stay in their own modules. | PD-009; the shell maps errors in exactly one place. |
| CL-003 | Where does the coverage matrix live? | In section 6 of this plan (canonical location). `planning/001-rest-client-mvp.coverage-matrix.md` is a pointer only — the format is not duplicated (`SKILL.md` §*Coverage / Traceability Matrix*). | PD-013. |
| CL-004 | Is the client approval an open question for this plan? | No — it is a non-blocking pendência already registered by the `writer` (`planning/001-rest-client-mvp.progress.md:67`); it does not change scope, rules or acceptance criteria. | Execution is not blocked. |
| CL-005 | Is the README synchronization pending? | Yes — closed by `T-007` (scaffold) and `T-049` (UI). | `planning/001-rest-client-mvp.progress.md:68` is resolved at the end of W4. |
| CL-006 | Does CA-007 need one command or two? | Two — the contract fixes `cargo test -p rest-debug-core --test http_execution` **and** `npm run e2e -- tests/e2e/debug-console.spec.ts` (`contract-0001-rest-client-mvp.md:177`). Both must pass. | `T-033` and `T-048` are both mapped to CA-007. |
| CL-007 | Why are all matrix rows `pendente` instead of `coberto`? | `coberto` requires a real artifact **and** real evidence (`AD-11a` rule 2); no task has executed yet. The `⏳ PENDENTE [cobertura]` marker prevents a false `PASS` of the Gate de Cobertura. | The coverage gate returns `FAIL` until the execution evidence lands — expected, not a defect. |
| CL-008 | Can the git wave start before the UI wave? | Yes — W5 depends on W2 and on the adapter task `T-041` only (`§4.3`); the orchestrator may dispatch W5 core in parallel with W4. | Shorter total elapsed time. |

---

## 11. Métricas (per wave)

| Wave | Planned tasks | Done | New tasks | Rework | Divergences |
| --- | --- | --- | --- | --- | --- |
| W0 — Foundation | 7 | 0 | — | — | — |
| W1 — Core domain | 6 | 0 | — | — | — |
| W2 — Storage | 7 | 0 | — | — | — |
| W3 — HTTP | 5 | 0 | — | — | — |
| W4 — Shell + UI | 11 | 0 | — | — | — |
| W5 — Git | 5 | 0 | — | — | — |
| **Total** | **41** | **0** | — | — | — |

**Planned effort:** 176 hours · ≈ 1.39 M tokens (sum of the per-task estimates).

---

## 12. Registro de execução (Execution log)

> Filled by the `planner` as tasks complete, using the evidence returned by the executors and recorded in `planning/001-rest-client-mvp.progress.md`. A task is `DONE` only with an `Evidências` row in the ledger (`command → output` + exit status, or `file:line`).

| Task | Wave | Status | Evidence (ledger reference) | Deviation |
| --- | --- | --- | --- | --- |
| T-001 | W0 | PENDING | — | — |
| T-002 | W0 | PENDING | — | — |
| T-003 | W0 | PENDING | — | — |
| T-004 | W0 | PENDING | — | — |
| T-005 | W0 | PENDING | — | — |
| T-006 | W0 | PENDING | — | — |
| T-007 | W0 | PENDING | — | — |
| T-010 | W1 | PENDING | — | — |
| T-011 | W1 | PENDING | — | — |
| T-012 | W1 | PENDING | — | — |
| T-013 | W1 | PENDING | — | — |
| T-014 | W1 | PENDING | — | — |
| T-015 | W1 | PENDING | — | — |
| T-020 | W2 | PENDING | — | — |
| T-021 | W2 | PENDING | — | — |
| T-022 | W2 | PENDING | — | — |
| T-023 | W2 | PENDING | — | — |
| T-024 | W2 | PENDING | — | — |
| T-025 | W2 | PENDING | — | — |
| T-026 | W2 | PENDING | — | — |
| T-030 | W3 | PENDING | — | — |
| T-031 | W3 | PENDING | — | — |
| T-032 | W3 | PENDING | — | — |
| T-033 | W3 | PENDING | — | — |
| T-034 | W3 | PENDING | — | — |
| T-040 | W4 | PENDING | — | — |
| T-041 | W4 | PENDING | — | — |
| T-042 | W4 | PENDING | — | — |
| T-043 | W4 | PENDING | — | — |
| T-044 | W4 | PENDING | — | — |
| T-045 | W4 | PENDING | — | — |
| T-046 | W4 | PENDING | — | — |
| T-047 | W4 | PENDING | — | — |
| T-048 | W4 | PENDING | — | — |
| T-049 | W4 | PENDING | — | — |
| T-050 | W4 | PENDING | — | — |
| T-060 | W5 | PENDING | — | — |
| T-061 | W5 | PENDING | — | — |
| T-062 | W5 | PENDING | — | — |
| T-063 | W5 | PENDING | — | — |
| T-064 | W5 | PENDING | — | — |

**Preconditions satisfied before execution:** Spec Readiness Gate `PASS` (`docs/requirement/contract/contract-0001-rest-client-mvp.md:224`); version matrix verified (`planning/001-rest-client-mvp.progress.md:48`–`:63`); branch `feat/rest-client-mvp` (`planning/001-rest-client-mvp.progress.md:21`).

**Wave 0 was dispatched to the `implementer` in parallel with the authoring of this plan** (`planning/001-rest-client-mvp.progress.md:22`); this plan is the authoritative decomposition from W0 onwards, and the ledger remains owned by the `orchestrator`.
