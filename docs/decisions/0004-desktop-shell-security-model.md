---
type: decision
title: "ADR-0004 — The desktop shell security model"
description: "Records the security model of the desktop shell: the empty capability set, the content security policy, trail-only secret masking, path containment and the invocation of the git binary."
resource: "./0004-desktop-shell-security-model.md"
status: "Accepted"
stale_after: "2027-12-02"
tags: [adr, decision, security, tauri, req-0001]

sources:
  - type: document
    label: "Business requirement — REST Client MVP"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Command contract — REST Client MVP"
    url: "../requirement/api/api-req-0001.md"
  - type: document
    label: "Executable contract — REST Client MVP"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"

generated:
  by: "Opencode — architecture agent"
  timestamp: "2026-12-02T00:00:00Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T00:00:00Z"
  method: "inspection of the Tauri v2 access control sources in the local cargo registry and of the shell configuration"

domain:
  artifact_id: "ADR-0004"
  title_pt: "The desktop shell security model"
  version: 1.0.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  bundle: "flat"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  requirement_ref: "req-0001"
  spec_ref: "../requirement/spec/req-0001-rest-client-mvp.spec"
  traceability: "req-0001 · RF-004 · RF-008 · RN-012 · RN-019 · RN-020 · RN-022"
  issue: "#2"
---

# ADR-0004 — The desktop shell security model

- **Status:** Accepted
- **Date:** 2026-12-02
- **Requirement traceability:** `req-0001 · RF-004 · RF-008 · RN-012 · RN-019 · RN-020 · RN-022`
- **Related:** `req-0001 · contract-0001-rest-client-mvp` · ADR-0001 · ADR-0002 · ADR-0003 · ADR-0005 · ADR-0006
- **Issue:** #2

> ADR-0001, ADR-0002 and ADR-0003 are authored separately in the same wave (issue #2). This record states only the security model of the desktop shell and does not restate the decisions taken there.

## Context

The shell is a Tauri 2 application. The workspace declares two members, `crates/rest-debug-core` and `src-tauri` (`Cargo.toml:8-36`). The transport dependency is `reqwest` built with `default-features = false` plus `rustls-tls`, and **without** the `system-proxy` feature (`Cargo.toml:8-36`), which the command contract confirms as a deliberate exclusion: no proxy is read from the environment and no proxy argument appears in the command surface (`docs/requirement/api/api-req-0001.md:48`, `docs/requirement/api/api-req-0001.md:315`).

The core crate depends on `directories`, `reqwest`, `serde`, `serde_json`, `thiserror`, `tokio`, `toml` and `url` — there is **no `tauri` dependency** (`crates/rest-debug-core/Cargo.toml:12-20`), and the resolved lockfile stanza for `rest-debug-core` contains no `tauri` entry either (`Cargo.lock:2753-2764`). The dependency direction is therefore strictly one-way: Svelte → Tauri commands → Rust core (`crates/rest-debug-core/src/lib.rs:5-7`, `docs/constituicao.md:50`, `AGENTS.md:23`).

The shell currently registers 23 application commands (`src-tauri/src/lib.rs:14-36`) and calls **no** `.plugin()` anywhere in the builder chain (`src-tauri/src/lib.rs:12-38`). The generated ACL is empty — `src-tauri/gen/schemas/capabilities.json` is `{}` — and that directory is a build artefact, gitignored at `.gitignore:48`. No `src-tauri/capabilities/` directory exists.

**The empty capability set is correct, and this was verified rather than assumed.** In Tauri v2, an application's own `#[tauri::command]` functions are **not** gated by the ACL; the ACL governs plugin commands, which are namespaced with the `plugin:` prefix. The chain of evidence is:

1. `tauri-2.13.0/src/webview/mod.rs:2229-2237` — the rejection gate for a webview call.
2. `plugin_command` is invoked **only** for the `plugin:` prefix.
3. `tauri-utils-2.11.0/src/acl/mod.rs:296-298` — the `__app-acl__` entry.
4. `tauri-build-2.8.0/src/acl.rs:419-425` — no `__app-acl__` is emitted, because the application has no ACL manifest.
5. `acl-manifests.json` therefore contains no `__app-acl__`, and `capabilities.json` is `{}`.
6. `is_local` is `true` in both development and production.

Consequently the shell already exposes exactly the surface it intends to expose: its own 23 commands, and nothing else.

The current Content Security Policy is `default-src 'self'; img-src 'self' asset: http://asset.localhost data:; style-src 'self' 'unsafe-inline'; connect-src 'self' ipc: http://ipc.localhost` (`src-tauri/tauri.conf.json:25`). The `default-src 'self'` fallback already covers `script-src`, `object-src` and `frame-src`, but it does **not** cover `base-uri` or `form-action` — those directives have no fallback and are unrestricted unless declared explicitly.

The shell's error surface is `ShellError { kind, message, path, detail }` (`src-tauri/src/commands.rs:28-39`), matching the error shape of the command contract (`docs/requirement/api/api-req-0001.md:162`).

The business rules that constrain this boundary are exact:

- **RN-012** — "a value flagged as sensitive is replaced by `***REDACTED***` in the activity trail and never in what is transmitted" (`docs/requirement/req-0001-rest-client-mvp.md:131`).
- **RN-019** — "a version-control failure is reported as a readable, structured error and never blocks the window" (`docs/requirement/req-0001-rest-client-mvp.md:138`).
- **RN-020** — "sensitive values and machine-local overrides are excluded from version control by the ignore file produced during the guided first run" (`docs/requirement/req-0001-rest-client-mvp.md:139`).
- **RN-022** — "every colour comes from a shared semantic definition; no screen hard-codes a colour" (`docs/requirement/req-0001-rest-client-mvp.md:141`).

The constitution states the same masking principle independently: "Secrets are masked in diagnostics only: secret values are replaced by the redaction marker in trace output and never in what is actually transmitted" (`docs/constituicao.md:57`), and "No credentials in versioned files" (`docs/constituicao.md:56`).

Server response bodies are attacker-controlled content that will be displayed in the interface.

## Decision

### D1 — The capability set stays empty

The shell registers no plugin, so there is no plugin surface to authorise. **No `src-tauri/capabilities/default.json` is created**, and the generated `capabilities.json` stays `{}`.

The 23 application commands (`src-tauri/src/lib.rs:14-36`) are reachable by the webview precisely because they are application commands, which the ACL does not gate. Adding a capability file that names them would be a no-op that misleads a future reader into believing the capability set is doing work.

If a later change needs to listen to application events from the webview, the permission set must be **exactly** `core:event:allow-listen` and `core:event:allow-unlisten`, with a restricted scope — and never `core:default`.

### D2 — The Content Security Policy is the webview's boundary

The policy at `src-tauri/tauri.conf.json:25` is tightened as follows:

| Directive | Value | Rationale |
| --- | --- | --- |
| `default-src` | `'self'` | unchanged — the baseline deny-by-default for every unlisted fetch directive |
| `script-src` | `'self'` | declared **explicitly** rather than left to the `default-src` fallback, so the restriction is visible to a reviewer reading the policy literally |
| `object-src` | `'none'` | plugin content is never used; `'none'` is stricter than the inherited `'self'` |
| `frame-src` | `'none'` | the interface never frames external content |
| `base-uri` | `'none'` | `base-uri` has **no** `default-src` fallback, so it is unrestricted unless declared; a `<base>` tag in injected content could repoint every relative URL |
| `form-action` | `'none'` | `form-action` likewise has **no** fallback; the interface never submits a form to a remote origin |
| `connect-src` | `'self' ipc: http://ipc.localhost` | unchanged — the Tauri IPC endpoints only; **no external origin is added** |

`style-src 'self' 'unsafe-inline'` is left as it stands (`src-tauri/tauri.conf.json:25`); this ADR does not change it, so the style directive remains the one relaxed directive of the policy.

### D3 — Server response bodies are rendered as escaped text

A response body is displayed as **escaped text**, never as HTML, and never through a mechanism that interprets it (`innerHTML`, `{@html}`, Markdown-to-HTML without sanitisation). The requirement that a structured answer is displayed formatted (`RN-016`, `docs/requirement/req-0001-rest-client-mvp.md:135`) is satisfied by formatting the text and then escaping it — the formatting step never re-introduces a markup interpretation step.

### D4 — Secret masking applies to the activity trail only

A value flagged as sensitive is replaced by `***REDACTED***` **in the activity trail and in any diagnostic output**, and is **never** masked in what is transmitted (RN-012, `docs/constituicao.md:57`). Masking the transmitted value would break RN-012 and the acceptance criterion CA-007.

### D5 — The environment document is written with file mode `0o600`

An environment document holds the values that RN-020 protects from version control, so the file is created with mode `0o600` on the platforms where the mode is meaningful. This is a defence in depth behind RN-020: the ignore file excludes the file from version control, and the mode restricts it to the owner on the local filesystem.

### D6 — The version-control bridge spawns `git` directly, never through a shell

The bridge invokes the `git` binary as an **argument vector**, using a direct process spawn — never `sh -c`, never a string command line. Consequences that follow from this and are part of the decision:

- An end-of-options separator `--` is passed before any user-influenced path argument, so a path that begins with `-` cannot be reinterpreted as an option.
- The child process runs with hooks disabled, so a repository checked out from elsewhere cannot execute code on commit. The accepted mechanism is `core.hooksPath` pointed at an empty directory for the child process.
- The child process runs with `GIT_TERMINAL_PROMPT=0`, so the operation can never wait for credentials — this is contracted in the core bridge task (`planning/001-rest-client-mvp.md:602`).
- The operation runs off the interface thread, so a failure is reported as a readable structured error and never blocks the window (RN-019, `planning/001-rest-client-mvp.md:611`).

### D7 — `ShellError.path` is relative to the data root

The `path` field of the error payload (`src-tauri/src/commands.rs:28-39`) carries a path **relative to the data root** only. An absolute path never crosses the shell boundary into the interface, so the interface cannot leak the user's home directory or the absolute layout of the chosen folder.

## Consequences

### Positive

- The attack surface is the webview's own 23 commands and nothing more; the empty capability set is not an omission but the intended state (D1).
- The policy is deny-by-default for the directives that were previously unbounded — `base-uri` and `form-action` had no fallback and are now `'none'` (D2).
- A malicious server cannot turn a response body into script in the interface, because the body is escaped text (D3).
- The user's real secret reaches the service they are testing, while the activity trail — which is the artefact most likely to be shared, copied or screenshotted — shows only `***REDACTED***` (D4).
- The version-control bridge cannot be turned into arbitrary command execution by a hostile repository or a hostile file name (D6).
- The interface never learns the absolute location of the data root (D7).

### Negative / accepted costs

- **D2** makes the policy longer and more explicit; every future addition to the interface must respect `connect-src`, so a feature that legitimately needs a remote origin will require a policy change and a review.
- **D2** keeps `style-src 'self' 'unsafe-inline'`; the style directive stays the relaxed one, and this ADR accepts that cost rather than attempting to remove `'unsafe-inline'` in the same change.
- **D5** is a Unix-like guarantee. On Windows the semantics of `0o600` do not map onto an access-control list, so the file inherits the protection of the user's profile directory. The accepted cost is that Windows users rely on the per-user location of the data root rather than on the mode.
- **D6** disables hooks for every commit the application makes. A user whose own workflow depends on a `pre-commit` hook will find it not run through the application. The accepted cost is that the stored collection is machine-generated content that the application owns, and an executing hook is a code-execution vector that RN-019's "never blocks the window" and the general safety posture do not justify.
- **D6** depends on the `git` program being installed on the machine, which is the contract's own position (`docs/requirement/api/api-req-0001.md:48`) — a missing binary surfaces as a structured `spawn_failed` error.
- **D7** means an error message cannot be pasted verbatim into a shell to reproduce a path; the relative path must be resolved against the data root, which the interface knows.
- **D1** means the security of the 23 commands rests on the correctness of the command implementations themselves rather than on a declarative allow-list. A defect in a handler is not contained by a capability file.

### Not yet implemented

None of the following exists in the tree at the time of this record. Each item names the plan task that creates it.

| Item | Current state | Planned in |
| --- | --- | --- |
| The tightened CSP of D2 (`script-src`, `object-src`, `frame-src`, `base-uri`, `form-action`) | the current policy is the one at `src-tauri/tauri.conf.json:25`, without the explicit `script-src` and without `object-src`/`frame-src`/`base-uri`/`form-action` | `T-003` — the Tauri 2 shell scaffold (`planning/001-rest-client-mvp.md:246`) |
| The 12 core module files, including `git.rs`, `interpolate.rs` and `environment.rs` | `crates/rest-debug-core/src/lib.rs:1-12` carries the crate documentation and the traceability header only; no module file exists | `T-002` — core crate module skeleton (`planning/001-rest-client-mvp.md:237`); the contract enumerates the candidate files at `docs/requirement/contract/contract-0001-rest-client-mvp.md:61`–`:71` |
| The `0o600` mode on the environment document | the environment slice does not exist | `T-002` for the module, `T-022` for the environment persistence (`planning/001-rest-client-mvp.md:383`) |
| The ignore file that excludes sensitive values and machine-local overrides (RN-020) | not present | `T-024` — first-run commit, ignore file and idempotency (`planning/001-rest-client-mvp.md:401`) |
| The `git` bridge with argument-vector spawn, `--` separator, hooks disabled and `GIT_TERMINAL_PROMPT=0` | not present | `T-060` — version-control bridge in the core (`planning/001-rest-client-mvp.md:602`) |
| The four git handlers running off the interface thread | the registered handlers exist (`src-tauri/src/lib.rs:31-34`) but every handler returns `ShellError::not_implemented(...)` (`src-tauri/src/commands.rs:12-13`) | `T-061` — git commands in the shell, off the interface thread (`planning/001-rest-client-mvp.md:611`); the non-git handlers land in `T-040` (`planning/001-rest-client-mvp.md:493`) |
| The escaped-text rendering of the response body (D3) | the response viewer does not exist | `T-046` — `ResponseViewer.svelte` (`planning/001-rest-client-mvp.md:547`); the Design Gate that reviews the rendered surface is `T-050` (`planning/001-rest-client-mvp.md:583`) |
| The redaction of sensitive values in the displayed trail entries (D4) | the trail model does not exist | `T-011` for the masking helpers and `T-047` — `DebugConsole.svelte` (`planning/001-rest-client-mvp.md:556`) |
| The semantic colour tokens and the check that no screen hard-codes a colour (RN-022) | `src/lib/theme/` exists but the token set and the checker do not | `T-006` and `T-042` (`planning/001-rest-client-mvp.md:273`, `planning/001-rest-client-mvp.md:511`) |
| A capability file | deliberately absent (D1) | none — this is the intended end state |

## Alternatives considered

| Alternative | Why it was rejected |
| --- | --- |
| A broad Tauri capability set, granting the interface permissions over the whole shell for convenience | It widens the attack surface for no benefit: no plugin is registered, so there is no plugin surface to authorise, and the application's own commands are not ACL-gated in Tauri v2. A capability set that names nothing is a false sense of control; one that names something would authorise a surface that does not exist. |
| `core:default` for event listening | It grants far more than the two permissions actually needed. The requirement is to listen and to stop listening; `core:default` also opens the window, the menu, the filesystem and the rest of the core surface for no reason. The permission set must be exactly `core:event:allow-listen` and `core:event:allow-unlisten` with a restricted scope. |
| Frontend-issued HTTP, letting the webview call the service under test directly | It violates the CSP's `connect-src` (`src-tauri/tauri.conf.json:25`), which admits only `'self'`, `ipc:` and `http://ipc.localhost` — no external origin. It would also put the credentials in the webview, where the core's masking (`RN-012`, `docs/constituicao.md:57`) has no reach, and it would break the one-way dependency direction (`docs/constituicao.md:50`). |
| Masking the transmitted secret | It breaks RN-012 ("never in what is transmitted", `docs/requirement/req-0001-rest-client-mvp.md:131`) and the acceptance criterion CA-007. The application would send `***REDACTED***` to the service under test and the request would fail — the exact opposite of the requirement's intent. |
| Rendering responses as HTML | A response body is attacker-controlled content. Rendering it as HTML is a cross-site-scripting vector, and it would sit inside a webview whose CSP allows `'self'` scripts, so an injected inline payload would execute in the application's own origin. The response is data, and data is displayed as escaped text. |

## References

- `AGENTS.md:12`, `AGENTS.md:23`, `AGENTS.md:24` — repository working rules: i18n catalogs, dependency direction, semantic theming.
- `docs/constituicao.md:50`, `docs/constituicao.md:56`, `docs/constituicao.md:57`, `docs/constituicao.md:58` — one-way dependencies, no credentials in versioned files, masking in diagnostics only, no blocking-thread network calls.
- `docs/requirement/req-0001-rest-client-mvp.md:131`, `:135`, `:138`, `:139`, `:141` — RN-012, RN-016, RN-019, RN-020, RN-022.
- `docs/requirement/api/api-req-0001.md:48`, `:162`, `:315` — proxy exclusion, error shape, proxy clarification entry.
- `docs/requirement/contract/contract-0001-rest-client-mvp.md:61`–`:71` — candidate core source files.
- `Cargo.toml:8-36` — workspace members and the `reqwest` feature set.
- `crates/rest-debug-core/Cargo.toml:12-20`, `Cargo.lock:2753-2764` — the core's dependency set, with no `tauri`.
- `crates/rest-debug-core/src/lib.rs:1-12` — the core crate documentation and traceability header.
- `src-tauri/src/lib.rs:14-36` — the 23 registered application commands.
- `src-tauri/src/commands.rs:12-13`, `src-tauri/src/commands.rs:28-39` — the `not_implemented` placeholder and the `ShellError` shape.
- `src-tauri/tauri.conf.json:25` — the Content Security Policy.
- `src-tauri/gen/schemas/capabilities.json` (`{}`), `.gitignore:48` — the generated, gitignored ACL.
- Tauri sources: `tauri-2.13.0/src/webview/mod.rs:2229-2237`, `tauri-utils-2.11.0/src/acl/mod.rs:296-298`, `tauri-build-2.8.0/src/acl.rs:419-425` — the ACL chain that makes the empty capability set sufficient.
- `planning/001-rest-client-mvp.md:237`, `:246`, `:273`, `:383`, `:401`, `:493`, `:511`, `:547`, `:556`, `:583`, `:602`, `:611` — the plan tasks referenced above.
- ADR-0005 — the execution model that runs the transport outside the interface thread.
- ADR-0006 — the frontend adapter boundary that keeps the interface away from the transport.
