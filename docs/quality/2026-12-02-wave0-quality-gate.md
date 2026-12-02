---
type: quality-report
title: "Quality Gate — Wave 0 (Foundation) — REST Client MVP"
description: "Independent acceptance, adversarial and coverage audit of the wave 0 foundation scaffold of REQ-0001, with the divergence list, the traceability deviations, the coverage state of the 45-row matrix and the OQ-004 colour-literal convention."
resource: "./2026-12-02-wave0-quality-gate.md"
tags: [quality, wave-0, gate, adversarial, coverage]

sources:
  - type: document
    label: "Executable contract"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"
  - type: document
    label: "Business requirement"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Command contract"
    url: "../requirement/api/api-req-0001.md"
  - type: document
    label: "Implementation plan and coverage matrix"
    url: "../../planning/001-rest-client-mvp.md"

generated:
  by: "Opencode — tester-quality agent"
  timestamp: "2026-12-02T12:45:00Z"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "quality-2026-12-02-wave0"
  title_pt: "Relatório de Qualidade — Onda 0 (Fundação) — REST Client MVP"
  version: 1.2.0
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
  language_note: "The repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0001-rest-client-mvp.md"
  source_contract: "contract-0001-rest-client-mvp.md"
  wave: 0
---

<!-- req-0001 · CA-001 — Quality gate of the wave 0 foundation scaffold. -->

# Quality Gate — Wave 0 (Foundation) — REST Client MVP

**Subject:** the wave 0 scaffold of `req-0001` (workspace, core crate, Tauri shell, frontend shell, i18n catalogs, theme tokens, verification harness, CI wiring).

**Authority:** `contract-0001` §2.3, §2.4 and §2.5 are the only acceptance authority for this wave. `api-req-0001.md` is the authority for the command surface.

**Method:** independent re-execution of every observation command (the executor's output is a claim, not proof), a hostile read of every artefact, a positive and negative proof of both static checkers, and a coverage audit against the real tree.

**Verdict:** the wave is **accepted as a foundation** (scaffold compiles, lints, builds and serves). It is **not** an acceptance of the product: **0 of the 45 rows** of the coverage matrix reached the `coberto` state, which is the correct outcome for infrastructure.

---

## 1. Adversarial verdict per Scope A item

| Item | Scope | Verdict | Summary |
| --- | --- | --- | --- |
| A.1 | Fresh-context adversarial verification against `contract-0001` §2.3 / §2.4 / §2.5 | **PARTIAL** | The delivered artefacts that exist conform (manifests, dependency isolation, 23 command names, toolchain, i18n parity, token check, CI wiring). Divergences **D-1**…**D-13** are recorded below; none is a P0/P1. |
| A.2 | Coverage matrix audit (45 rows) | **PASS (audit)** | **0 of 45** rows are `coberto`; all 45 correctly stay `pendente`. No orphan ID, no row marked covered on the strength of a file that merely exists. §5. |
| A.3 | Traceability audit (`AGENTS.md` §6.3) | **PASS with deviations** | Every wave source file carries `req-0001 · <RF/RN/CA>` with the `·` separator (U+00B7) and IDs, not titles. Five granularity deviations **T-1**…**T-5**. §4. |
| A.4 | DoD — the eight commands of the ledger | **PASS** | All eight re-executed by the auditor; exit code 0 each; raw logs preserved. One cosmetic divergence in a quoted output (**D-12**). §3. |
| A.5 | Adversarial edge cases | **PASS after closeout** | Clippy really covers both crates and all targets (**D-9**); the e2e run really executes against the browser path (**D-13**); both static checkers were made to fail on a real defect and were restored (**N-1**, **N-2**, §11); the browser key-fallback test was made to fail on a broken resolver, proving it is not vacuous (**N-3**, §11.4); the token checker has a coverage hole (**D-7**), resolved by the **OQ-004** convention in §9. |

---

## 2. Divergences

Severity follows the quality-agent scale: P0 critical, P1 high, P2 medium, P3 low. A deviation of architecture with data or security impact, or a bypass of a documented layer boundary, would be at least P1. **No divergence of this wave reaches P1.**

**Closure pass of 2026-12-02:** the divergences are kept exactly as the audit found them, so the trace survives. One of them — **D-5**, the stale statement in the contract about three verification scripts that do not exist — has since been **closed by the `writer`**; it is marked ✅ in its own section and in §10. The other twelve remain open with the owner named.

### D-1 — `src-tauri/src/state.rs` is absent (P3)

`contract-0001:95` lists `src-tauri/src/state.rs` (data root, active workspace, runner controller) with action `create`. The file does not exist in the tree. The wave ledger records the core slice skeleton (`T-002`) as deliberately deferred, but `state.rs` belongs to the shell, not to the core crate.

**Owner:** `implementer`. **Impact:** the shell has no state to inject into the commands; the wave-1 and wave-4 work needs it.

### D-2 — Argument names of the four shape-typed commands are not fixed by the contract (P2)

`api-req-0001.md:80-102` fixes an argument name for only six of the 23 commands (`workspace_id`, `file_stem`, `slug`, `spec`, `message`, `remote`/`branch`/`set_upstream`, `theme`). For the four commands whose argument is a *shape* (`run_wizard` → `WizardInput`, `add_workspace` → `NewWorkspaceInput`, `save_collection` → `CollectionInput`, `save_environment` → `EnvironmentInput`) the table names a type, not a parameter. The implementation picked `input` (`src-tauri/src/commands.rs:85`, `:98`, `:131`, `:151`).

This is **not** a literal violation of the API document, but it leaves the surface under-specified: a frontend adapter author has no contractual basis to choose `input` versus `wizard_input` versus `payload`.

**Owner:** `writer`. **Recommendation:** add an explicit argument-name column to `api-req-0001.md` §3.2 for the four shape-typed commands.

### D-3 — `ShellError.kind == "not_implemented"` is outside the error table (P3)

`api-req-0001.md:175-201` enumerates the permitted `kind` values; `not_implemented` is not among them. It is a scaffold marker declared in `src-tauri/src/commands.rs:55-62` and it disappears as the domain slices land. Already recorded by the executor; confirmed here.

**Owner:** `implementer` (wave 1–3).

### D-4 — Untracked artefacts that are not ignored (P2)

`git status --porcelain` lists `.playwright-mcp/page-2026-12-02T11-59-44-027Z.yml` (0 bytes) and `.vscode/settings.json`. Neither path is covered by `.gitignore` (`.gitignore:1-57`), so both would be committed by accident. `.playwright-mcp/` is a tool artefact of the visual review; `.vscode/settings.json` is an empty editor configuration.

**Owner:** `implementer`. **Recommendation:** add `.playwright-mcp/` and `.vscode/` to `.gitignore`, or delete `.vscode/settings.json`.

### D-5 — The contract still says three verification scripts do not exist (P2) — ✅ RESOLVED 2026-12-02

`contract-0001:198` stated that `npm run check:i18n`, `npm run check:tokens` and `npm run e2e` "do not exist yet", and `contract-0001:261` still listed them as pending. All three exist (`package.json:12-14`) and all three pass (§3).

**Owner:** `writer`. **Recommendation:** update §4.2 and the Clarification Log row of §6.2 to reflect the delivered scripts.

**Resolution (2026-12-02):** the `writer` closed the divergence under the documentation synchronisation task `T-007`. `contract-0001:200-215` now carries §4.2 "Whole-suite commands already wired into continuous integration" with the eight commands, and the Clarification Log row at `contract-0001:279` is marked `Resolved`. The divergence stays in this list as the historical trace of what the audit found; it is no longer open.

### D-6 — The parity check is static and anchored on `en` (informational)

`scripts/check-i18n-keys.mjs:16` uses `en` as the reference catalog and `:56-57` compares every other catalog against it, reporting missing and extra keys. A divergence against `en` **and** a divergence between `pt`, `es` and `it` are therefore both detected. The check is sound.

### D-7 — The token checker does not cover named CSS colours (P2)

`scripts/check-design-tokens.mjs:23-31` rejects hexadecimal, `rgb()`, `rgba()`, `hsl()`, `hsla()`, `oklch()`, `oklab()`, `lab()`, `lch()` and `color()`. It does **not** reject the CSS named colours (`red`, `white`, `rebeccapurple`, …), nor `transparent` / `currentColor`, and a hexadecimal literal of 5 or 7 digits slips through the pattern (the alternatives try 8, 6, 4 and 3 digits, and the trailing lookahead rejects the remainder).

**This is the open question `OQ-004`.** It is decided in §9 with a written convention and the exact checker change.

### D-8 — The mock adapter and the frontend API layer do not exist (P3, expected)

`contract-0001:104-107` lists `src/lib/api/adapter.ts`, `tauri-adapter.ts`, `mock-adapter.ts` and `index.ts`. None exists; the whole `src/lib/api/` directory is absent. `contract-0001:107` states the observation for `index.ts` as "`npm run e2e` observes the mock adapter" — that observation **cannot** be met in wave 0. `App.svelte` imports no adapter at all.

**Owner:** `implementer` (plan task `T-041`, wave 4). **Consequence:** `CA-009` stays `pendente` until then — see §6.

### D-9 — Clippy really covers every crate and every target (informational, PASS)

`cargo clippy --workspace --all-targets --all-features -- -D warnings` was re-run after touching every source file of both crates, with `--message-format=json`. The workspace packages actually linted were:

```
rest_debug_core|lib
rest-debug-shell|rest_debug_shell|lib
rest-debug-shell|rest-debug|bin
rest-debug-shell|build-script-build|custom-build
```

`cargo metadata --no-deps` confirms the workspace has exactly two members (`crates/rest-debug-core`, `src-tauri`). No crate and no target is skipped. **No integration-test target exists yet** (`crates/rest-debug-core/tests/` is absent), which is consistent with the wave plan.

### D-10 — The core crate is isolated from the shell and from the UI (informational, PASS)

`cargo tree -p rest-debug-core --depth 1`:

```
directories v5.0.1, reqwest v0.12.28, serde v1.0.229, serde_json v1.0.154,
thiserror v2.0.21, tokio v1.54.1, toml v1.2.3+spec-1.1.0, url v2.5.9
```

A search of the whole dependency tree for `tauri`, `gtk`, `webkit` and `svelte` returns **no occurrence**. `reqwest` is declared with `default-features = false` and `rustls-tls` (`Cargo.toml:23-28`), so no native TLS stack enters the tree, matching the constraint in `contract-0001:148`. The dependency direction Svelte → Tauri commands → Rust core holds.

### D-11 — The Rust CI job does not need the frontend build (informational, PASS)

The hypothesis was that the `rust` job of `.github/workflows/ci.yml` would fail because `src-tauri/tauri.conf.json:10` sets `frontendDist: "../dist"` while the Rust job never runs `npm run build`. **Tested:** `dist/` was moved out of the tree and `cargo test --workspace --all-features` was re-executed — exit code 0, five suites green. `dist/` was restored. The claim of the wave ledger holds.

### D-12 — The quoted build output does not match byte for byte (P3)

The ledger quotes `dist/assets/index-*.js 41.98 kB │ gzip: 13.29 kB`. The re-execution produces the same raw size (`41.98 kB`) but `gzip: 16.23 kB`. The build succeeds either way; the quoted figure was very likely captured from an earlier state of the sources. **No impact on the gate.**

### D-13 — The e2e suite runs against the browser path, not against the mock adapter (P3)

`npm run e2e` starts the Vite development server (`playwright.config.ts:33-38`) and drives the application in Chromium. The run is real: three tests execute and are reported as `✓`, and the server is torn down afterwards. The application mounts **without** any Tauri runtime, which is the property the browser verification depends on.

What the suite does **not** yet prove is the clause of `contract-0001:107` — "`npm run e2e` observes the mock adapter" — because the adapter layer does not exist (D-8). The mock-adapter observation remains `pendente` until plan task `T-041`.

---

## 3. DoD — the eight observation commands, re-executed by the auditor

The executor's output is a claim. Every command below was run by the auditor against the tree as it stands. Raw logs were captured to files rather than trusted through a summarising pipe.

| # | Command | Exit | Output observed by the auditor |
| --- | --- | --- | --- |
| 1 | `cargo fmt --all -- --check` | 0 | (no output) |
| 2 | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 | `Compiling rest-debug-shell v0.1.0` / `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.89s` |
| 3 | `cargo test --workspace --all-features` | 0 | 5 suites, each `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| 4 | `npm run check` | 0 | `svelte-check found 0 errors and 0 warnings` |
| 5 | `npm run build` | 0 | `✓ 120 modules transformed.` / `✓ built in 297ms` / `dist/assets/index-DWgslZL7.js 41.98 kB │ gzip: 16.23 kB` |
| 6 | `npm run check:i18n` | 0 | `i18n: OK — 4 catalogs carry the same 14 keys` |
| 7 | `npm run check:tokens` | 0 | `tokens: OK — 7 source files scanned, no raw colour literal outside src/lib/theme/tokens.css` |
| 8 | `npm run e2e` | 0 | `3 passed (5.1s)` |

Environment: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`, `node v26.13.1`, `npm 12.2.3`, `git 2.56.1`.

Note on command 3: the suites report **0 tests**. The wave ships a compiling scaffold, not behaviour. A green test run therefore proves *compilation and wiring*, not *correctness* — the correctness evidence is still owed by the later waves.

---

## 4. Traceability deviations (`AGENTS.md` §6.3)

Every file of the wave was inspected. The convention is followed everywhere: the separator is `·` (U+00B7), the references are **IDs** and never titles, and the tag sits in the native header comment of the file (`//` for Rust and TypeScript, `/* */` for CSS, `<!-- -->` for HTML and Svelte).

**Files carrying the tag correctly (no deviation):** `Cargo.toml:1`, `crates/rest-debug-core/Cargo.toml:1`, `crates/rest-debug-core/src/lib.rs:1`, `src-tauri/Cargo.toml:1`, `src-tauri/build.rs:1`, `src-tauri/src/main.rs:1`, `src-tauri/src/lib.rs:1`, `src-tauri/src/commands.rs:1`, `vite.config.ts:1`, `svelte.config.js:1`, `tsconfig.json:1`, `index.html:1`, `src/main.ts:1`, `src/App.svelte:1`, `src/app.css:1`, `src/vite-env.d.ts:4`, `src/lib/i18n/index.ts:1`, `src/lib/theme/theme.ts:1`, `src/lib/theme/tokens.css:1`, `scripts/check-i18n-keys.mjs:2`, `scripts/check-design-tokens.mjs:2`, `scripts/generate-icon-source.mjs:2`, `playwright.config.ts:1`, `tests/e2e/smoke.spec.ts:1`, `.github/workflows/ci.yml:1`, `.gitignore:46`, `.gitignore:50`, `.gitignore:55`.

**Exemptions confirmed as acceptable:** `package.json`, `src-tauri/tauri.conf.json` and the four catalogs `src/lib/i18n/{en,pt,es,it}.json` cannot carry comments (JSON has no comment syntax that survives the parsers in use); `Cargo.lock`, `package-lock.json`, `src-tauri/gen/schemas/*` and `src-tauri/icons/*` are generated.

### Deviations

| ID | Location | Deviation | Severity |
| --- | --- | --- | --- |
| T-1 | `src-tauri/src/lib.rs:1` | The file that registers the 23 commands of the command surface carries only `req-0001 · RF-001..RF-009`. It should also name the acceptance criteria the surface serves, as `src-tauri/src/commands.rs:1` does (`CA-001..CA-014`). | P3 |
| T-2 | `src-tauri/src/commands.rs:1` | Carries the full range `CA-001..CA-014` although no acceptance criterion is implemented yet. The contract asks exactly this (`contract-0001:94`), so it is **conforming**; the imprecision is inherited from the contract, not introduced by the implementation. | accepted |
| T-3 | `src/lib/theme/theme.ts:1` | Carries only `req-0001 · RF-009`, while the same file serves `RN-022` and `CA-013` — `src/lib/theme/tokens.css:1` names them. Granularity is below what the sibling file provides. | P3 |
| T-4 | `scripts/generate-icon-source.mjs:2` | Carries `req-0001 · RF-009` for an icon generator. The icon belongs to the shell identity (`RF-001..RF-009` in `contract-0001:89-90`), so the reference is imprecise. | P3 |
| T-5 | `src/vite-env.d.ts:4` | The traceability header sits **after** the two `/// <reference … />` directives, so it is not the first line of the file. TypeScript requires the triple-slash directives to precede any statement, so this placement is forced and correct. | accepted |

**No deviation of format.** All five findings are granularity, not structure.

---

## 5. Coverage matrix audit — 45 rows

Source of truth: `planning/001-rest-client-mvp.md` §6 (rows at lines 659–703), §6.1 reverse index, §6.3 uncovered-IDs table.

| Group | Rows | State after wave 0 | Reason |
| --- | --- | --- | --- |
| `RF-001`…`RF-009` | 9 | **all `pendente`** | Every row points at a domain slice (`wizard.rs`, `workspace.rs`, `collection.rs`, `environment.rs`, `interpolate.rs`, `http.rs`, `debug.rs`, `git.rs`) or at a component (`Wizard.svelte`, `WorkspaceSwitcher.svelte`, `RequestEditor.svelte`, `ResponseViewer.svelte`, `DebugConsole.svelte`, `GitPanel.svelte`, `ThemeSwitcher.svelte`) that wave 0 did not create. The rows `RF-009` (pointing at `src/lib/i18n/index.ts`, `src/lib/theme/tokens.css`, `src/lib/theme/theme.ts`) are the closest: the three files exist, but the row's declared observation is the *behaviour* of the i18n loader and of the theme, which only the browser test can observe — and only partly, see §6. |
| `RN-001`…`RN-022` | 22 | **all `pendente`** | Every rule is bound to a domain module or to a component that does not exist. No rule is implemented, therefore no rule is covered. |
| `CA-001`…`CA-008`, `CA-010`, `CA-011`, `CA-012`, `CA-014` | 13 | **all `pendente`** | Each of these rows names `cargo test -p rest-debug-core --test <suite>` as its observation. The directory `crates/rest-debug-core/tests/` **does not exist**; the wave ships zero Rust test files. The command cannot even be named, let alone executed. |
| `CA-009` | 1 | **`pendente`** | Three of the four commands of the criterion pass (`npm run check`, `npm run build`, `npm run check:i18n`), and the fourth (`npm run e2e`) passes as well — but the criterion carries **two** clauses, and the second one ("the browser test observes the English text for a key absent from a catalog") was not observable in wave 0. See §6. |
| `CA-013` | 1 | **`pendente`** | `npm run check:tokens` passes, but the criterion also requires that "light, dark and system are all reachable in the browser test". No browser test reached the appearance switch in wave 0. See §6 and the closeout section. |

### Result

**0 of 45 rows are `coberto`. 45 of 45 correctly remain `pendente`.**

This is the correct outcome, and the important part of the audit is that it was reached by *reading the tree*, not by reading the matrix. Specifically:

* **No row was marked covered because a file exists.** A file existing is not an observation. `crates/rest-debug-core/src/lib.rs` exists and carries the crate documentation, yet it satisfies no `RF-` or `RN-` row, because the 12 module files it announces do not exist.
* **No orphan ID.** Every one of the 45 identifiers (`RF-001`…`RF-009`, `RN-001`…`RN-022`, `CA-001`…`CA-014`) exists in `req-0001` and in `contract-0001` §4.1, and every matrix row resolves to at least one task in the plan. The audit found no identifier that is referenced by the matrix and missing from the requirement, and none that is in the requirement and missing from the matrix.
* **The matrix itself is honest.** `planning/001-rest-client-mvp.md:783-802` (§6.3) already declares all 45 identifiers as uncovered, with an owner per row. The auditor's independent reading of the tree agrees with that table. **No correction to the matrix is required**, and the auditor did not edit the plan (owned by `planner`).

---

## 6. The `CA-009` clause analysis

`contract-0001:179` states, for `CA-009`:

> the key-parity check reports zero missing keys across `en`, `pt`, `es` and `it`; **the browser test observes the English text for a key absent from a catalog**

and names the failure condition: "a missing key does not fall back to English".

### Why the wave 0 scaffold did not satisfy it

The scaffold asserted a **locale** fallback (`fr-FR` → English). That is a different property: it proves that an *unsupported locale* selects the English catalog, not that a *missing key inside a supported catalog* falls back to English.

The clause is nonetheless **satisfiable**, and the obstacle is mechanical rather than conceptual. `src/lib/i18n/index.ts:7-10` imports the four catalogs statically:

```ts
import en from "./en.json";
import es from "./es.json";
import it from "./it.json";
import pt from "./pt.json";
```

Two consequences follow:

1. A key cannot be *physically* absent from a catalog on disk without breaking the static parity check — `npm run check:i18n` would fail, which is exactly what the criterion requires to stay green.
2. The catalogs are compile-time module dependencies, so the browser cannot be given a different catalog by any means other than intercepting the network response.

The resolution is therefore to intercept the **network response** and leave the **on-disk** catalog untouched: the browser receives a catalog without the key, the files on disk keep the full key set, and the static parity check stays green. The two properties are independent, so neither is weakened.

### The mechanism that was used

On the Vite development server a JSON import is served as an **ES module**, not as raw JSON. Verified against the running server:

```
$ curl -s -D - "http://127.0.0.1:1420/src/lib/i18n/pt.json?import"
HTTP/1.1 200 OK
Content-Type: text/javascript

export default {
  "app.title": "REST Debug",
  "app.subtitle": "Explore, teste e depure suas APIs",
  ...
}
```

The plain request without `?import` returns `Content-Type: application/json` with the raw JSON body. The browser requests the `?import` variant, because Vite's import analysis rewrites the relative import of a JSON asset.

The interception therefore:

1. matches the URL whose **path** ends with `/src/lib/i18n/pt.json` (the query string is ignored, so both variants are caught);
2. calls `route.fetch()` to obtain the genuine module body;
3. extracts the JSON object literal from the module wrapper, deletes one key, and re-emits `export default { … }` with `Content-Type: text/javascript`;
4. fulfils the route with that body.

The mechanism is deliberately **not** a hand-written literal: the module is parsed out of the real response, so the test stays valid if Vite changes the wrapper's whitespace or key order.

### Why the assertion proves a *key* fallback and not a *locale* fallback

The test drives the locale to `pt-BR` — a locale the application **does** support — and then removes `app.subtitle` from the Portuguese catalog only. It then asserts **both** halves:

* the subtitle renders the **English** string `"Explore, test and debug your APIs"`, because the Portuguese catalog has no entry for that key;
* another key of the **same** catalog — `nav.workspaces` — still renders the **Portuguese** string `"Espaços de trabalho"`.

If the mechanism were a locale fallback, the second assertion would fail, because a locale fallback would render *every* key in English. The combination is what distinguishes the two behaviours. The static parity check is untouched and remains green, because the file on disk never changes.

### Verdict

**The literal clause of `CA-009` is satisfied.** `tests/e2e/smoke.spec.ts` observes the English text for a key that is absent from a catalog, through the mechanism described above, and the observation is not vacuous: the negative control **N-3** breaks the English key fallback in the resolver and the test duly fails (§11).

The criterion `CA-009` as a whole nevertheless **remains `pendente`** in the coverage matrix, for one reason that is outside wave 0: `contract-0001:107` requires the browser test to observe **the mock adapter**, and the frontend API layer does not exist yet (D-8, plan task `T-041`, wave 4). The clause that wave 0 could discharge — the browser verification of the interface, the key parity and the English fallback — is discharged.

---

## 7. Theme reachability and the second clause of `CA-013`

`contract-0001:183` requires of `CA-013`: "the command exits with code 0 and reports zero raw colour literals outside `src/lib/theme/tokens.css`; **light, dark and system are all reachable in the browser test**".

The wave 0 scaffold never touched the appearance switch, so the second clause was unobserved.

The application already exposes the required mechanism (`src/lib/theme/theme.ts`):

* `loadStoredTheme()` (`:35-39`) reads the preference from the local storage under the key `rest-debug.theme`, defaulting to `system`;
* `resolveTheme()` (`:46-52`) maps `system` onto the operating-system preference through the media query `(prefers-color-scheme: dark)`;
* `applyTheme()` (`:55-59`) writes the resolved appearance on the `data-theme` attribute of the root element;
* `src/App.svelte:48-57` exposes a `<select data-testid="theme-switch">` whose `onchange` handler updates the selection.

The browser test therefore drives the selection through the control the user actually has, and observes the applied appearance through the `data-theme` attribute of `<html>`. The `system` mode is made deterministic by emulating the `prefers-color-scheme: dark` media feature, so the assertion does not depend on the machine that runs the suite.

### Verdict

**All three appearance modes are reachable in the browser test.** The test walks `system` → `light` → `dark` → `system`, asserting the applied `data-theme` after each step, and asserts that the selection survives a reload (the preference is persisted under `rest-debug.theme`). The second clause of `CA-013` is therefore discharged.

`CA-013` as a whole nevertheless **remains `pendente`** in the coverage matrix, for the reason stated in §9: the token checker does not yet reject named CSS colours, and the fix specified in §9 is owed by the `implementer`.

---

## 8. Negative proofs of the static checkers

A checker that never fails proves nothing. Both checkers were made to fail on a real defect, and the tree was restored afterwards. The verbatim outputs are in the closeout section of this document.

| Proof | Injection | Expected | Observed |
| --- | --- | --- | --- |
| N-1 | a raw colour literal `#ff0000` added to `src/app.css` | `npm run check:tokens` exits non-zero | **exit 1**, `tokens: src/app.css:30 — hexadecimal colour outside the token file (#ff0000)` |
| N-2 | the key `nav.collections` removed from `src/lib/i18n/it.json` | `npm run check:i18n` exits non-zero | **exit 1**, `i18n: the catalog "it" diverges from "en"` / `missing: nav.collections` |
| N-3 | the English key fallback removed from `src/lib/i18n/index.ts` (negative control for the browser test) | the key-fallback browser test must fail | **exit 1**, the key-fallback test failed with `Received: "app.subtitle"` while the locale-fallback test still passed |

All three injections were reverted and verified byte-exact with `cmp` and `md5sum`; §11 records the verbatim outputs and the final tree state.

---

## 9. `OQ-004` — what counts as a raw colour literal (decision)

**Owner:** `tester-quality`. **Status:** decided.

### The convention

> A **raw colour literal** is any expression in a source file under `src/` that names a colour, except in `src/lib/theme/tokens.css`, which is the single place where colours are declared.
>
> A colour is named by:
>
> 1. **any hexadecimal notation**, of **3, 4, 5, 6, 7 or 8 hexadecimal digits** — `#fff`, `#ffff`, `#fffff`, `#ffffff`, `#fffffff`, `#ffffffff` — optionally preceded by the `#` and with the digits in either case;
> 2. **any functional colour notation**: `rgb()`, `rgba()`, `hsl()`, `hsla()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`, `color()`;
> 3. **any CSS named colour** — the full CSS Color Module Level 4 keyword set: `aliceblue`, `antiquewhite`, `aqua`, `aquamarine`, `azure`, `beige`, `bisque`, `black`, `blanchedalmond`, `blue`, `blueviolet`, `brown`, `burlywood`, `cadetblue`, `chartreuse`, `chocolate`, `coral`, `cornflowerblue`, `cornsilk`, `crimson`, `cyan`, `darkblue`, `darkcyan`, `darkgoldenrod`, `darkgray`, `darkgreen`, `darkgrey`, `darkkhaki`, `darkmagenta`, `darkolivegreen`, `darkorange`, `darkorchid`, `darkred`, `darksalmon`, `darkseagreen`, `darkslateblue`, `darkslategray`, `darkslategrey`, `darkturquoise`, `darkviolet`, `deeppink`, `deepskyblue`, `dimgray`, `dimgrey`, `dodgerblue`, `firebrick`, `floralwhite`, `forestgreen`, `fuchsia`, `gainsboro`, `ghostwhite`, `gold`, `goldenrod`, `gray`, `green`, `greenyellow`, `grey`, `honeydew`, `hotpink`, `indianred`, `indigo`, `ivory`, `khaki`, `lavender`, `lavenderblush`, `lawngreen`, `lemonchiffon`, `lightblue`, `lightcoral`, `lightcyan`, `lightgoldenrodyellow`, `lightgray`, `lightgreen`, `lightgrey`, `lightpink`, `lightsalmon`, `lightseagreen`, `lightskyblue`, `lightslategray`, `lightslategrey`, `lightsteelblue`, `lightyellow`, `lime`, `limegreen`, `linen`, `magenta`, `maroon`, `mediumaquamarine`, `mediumblue`, `mediumorchid`, `mediumpurple`, `mediumseagreen`, `mediumslateblue`, `mediumspringgreen`, `mediumturquoise`, `mediumvioletred`, `midnightblue`, `mintcream`, `mistyrose`, `moccasin`, `navajowhite`, `navy`, `oldlace`, `olive`, `olivedrab`, `orange`, `orangered`, `orchid`, `palegoldenrod`, `palegreen`, `paleturquoise`, `palevioletred`, `papayawhip`, `peachpuff`, `peru`, `pink`, `plum`, `powderblue`, `purple`, `rebeccapurple`, `red`, `rosybrown`, `royalblue`, `saddlebrown`, `salmon`, `sandybrown`, `seagreen`, `seashell`, `sienna`, `silver`, `skyblue`, `slateblue`, `slategray`, `slategrey`, `snow`, `springgreen`, `steelblue`, `tan`, `teal`, `thistle`, `tomato`, `turquoise`, `violet`, `wheat`, `white`, `whitesmoke`, `yellow`, `yellowgreen`.
>
> The three keyword values **`transparent`**, **`currentColor`** and **`inherit`** are **not** raw colour literals: they do not name a palette entry, they defer to another declaration or to the cascade. They are allowed anywhere under `src/`.

### Rationale

* **Named colours must be banned.** A checker that only understands the functional notations accepts `color: red;` in a component while rejecting `#ff0000` in the same component — an arbitrary and indefensible line. The whole point of `CA-013` is that the palette has a single source of truth, and a named colour bypasses the palette exactly as a hexadecimal literal does.
* **The three exceptions are semantically different.** `transparent` is an alpha of zero, not a hue; `currentColor` is an indirection to the inherited colour; `inherit` is a cascade keyword. None of them can introduce a colour that is not already declared in the token file, so none of them weakens the single source of truth.
* **Hexadecimal notations of 5 and 7 digits must be rejected.** The current pattern tries 8, 6, 4 and 3 digits with a trailing "no alphanumeric follows" lookahead; a 5-digit or 7-digit literal is therefore not matched at all. They are not valid CSS colours today, but they are exactly the shape an accidental or obfuscated literal would take, and a checker whose hole is a matter of digit count is not a checker.
* **Scope stays where the palette lives.** The rule applies to `src/` only. `src/lib/theme/tokens.css` remains the single file allowed to declare colours; nothing in this convention changes that.

### The exact checker change the convention implies

`scripts/check-design-tokens.mjs` is owned by the `implementer`; the auditor does not edit it. The change is specified here so that it can be applied without re-deriving it.

**1. Extend the hexadecimal pattern to every digit count.** Replace the entry at `scripts/check-design-tokens.mjs:25-27`:

```js
  {
    name: "hexadecimal colour",
    source: "(?<![A-Za-z0-9{_-])#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{4}|[0-9a-fA-F]{3})(?![0-9a-zA-Z_])",
  },
```

with:

```js
  {
    name: "hexadecimal colour",
    source: "(?<![A-Za-z0-9{_-])#(?:[0-9a-fA-F]{3,8})(?![0-9a-zA-Z_])",
  },
```

`{3,8}` accepts every hexadecimal notation from 3 to 8 digits, which covers 3, 4, 6 and 8 (the valid CSS forms) and additionally rejects the invalid 5-digit and 7-digit forms that previously slipped through. The lookbehind and the trailing lookahead are kept unchanged.

**2. Add the named-colour pattern.** Add one entry to the `PATTERNS` array, after the `color()` entry at `scripts/check-design-tokens.mjs:30`:

```js
  {
    name: "named CSS colour",
    source:
      "\\b(?:aliceblue|antiquewhite|aqua|aquamarine|azure|beige|bisque|black|blanchedalmond|blue|blueviolet|brown|burlywood|cadetblue|chartreuse|chocolate|coral|cornflowerblue|cornsilk|crimson|cyan|darkblue|darkcyan|darkgoldenrod|darkgray|darkgreen|darkgrey|darkkhaki|darkmagenta|darkolivegreen|darkorange|darkorchid|darkred|darksalmon|darkseagreen|darkslateblue|darkslategray|darkslategrey|darkturquoise|darkviolet|deeppink|deepskyblue|dimgray|dimgrey|dodgerblue|firebrick|floralwhite|forestgreen|fuchsia|gainsboro|ghostwhite|gold|goldenrod|gray|green|greenyellow|grey|honeydew|hotpink|indianred|indigo|ivory|khaki|lavender|lavenderblush|lawngreen|lemonchiffon|lightblue|lightcoral|lightcyan|lightgoldenrodyellow|lightgray|lightgreen|lightgrey|lightpink|lightsalmon|lightseagreen|lightskyblue|lightslategray|lightslategrey|lightsteelblue|lightyellow|lime|limegreen|linen|magenta|maroon|mediumaquamarine|mediumblue|mediumorchid|mediumpurple|mediumseagreen|mediumslateblue|mediumspringgreen|mediumturquoise|mediumvioletred|midnightblue|mintcream|mistyrose|moccasin|navajowhite|navy|oldlace|olive|olivedrab|orange|orangered|orchid|palegoldenrod|palegreen|paleturquoise|palevioletred|papayawhip|peachpuff|peru|pink|plum|powderblue|purple|rebeccapurple|red|rosybrown|royalblue|saddlebrown|salmon|sandybrown|seagreen|seashell|sienna|silver|skyblue|slateblue|slategray|slategrey|snow|springgreen|steelblue|tan|teal|thistle|tomato|turquoise|violet|wheat|white|whitesmoke|yellow|yellowgreen)\\b",
  },
```

The word boundaries on both sides prevent the pattern from firing inside a longer identifier (`red` must not match `bordered`, `colored`, `predicate`). The three permitted keyword values (`transparent`, `currentColor`, `inherit`) are deliberately **absent** from the list, which is how the exception is expressed.

**3. Keep the scope of the scan unchanged.** The scan already covers `src/` recursively for the extensions `.ts`, `.js`, `.svelte` and `.css` (`scripts/check-design-tokens.mjs:20`, `:40-55`), and `src/lib/theme/tokens.css` is skipped at `:61-63`. No change is required there.

**4. Verify.** After the change, `npm run check:tokens` must still exit 0 on the current tree, and the negative proof N-1 must still fail the check. Because the named-colour list includes `white` and `black`, the auditor notes that `src/lib/theme/tokens.css` — which declares `--palette-white: #ffffff;` and `--palette-black: #000000;` — is exempt by the existing skip rule, so the change does not break the token file.

**Owner of the fix:** `implementer`.

---

## 10. Pending items

The table lists the open pendências of the wave **and** the items that have been closed since the audit. A row marked **✅ RESOLVED** keeps its original statement, names the artefact and the line that closes it, and is no longer an open pendência.

| Item | Owner | Blocking? |
| --- | --- | --- |
| `⏳ PENDENTE [src-tauri/src/state.rs absent — contract §2.3] — dono: implementer` | `implementer` | No — wave 1 entry condition |
| `⏳ PENDENTE [argument names of the four shape-typed commands are not fixed by the API document] — dono: writer` | `writer` | No — the implementation is self-consistent |
| ✅ RESOLVED 2026-12-02 — the pendência was *contract §4.2 still states that check:i18n, check:tokens and e2e do not exist*. Closed by `writer` under the documentation synchronisation task `T-007`. Evidence: `docs/requirement/contract/contract-0001-rest-client-mvp.md:200-215` now carries §4.2 "Whole-suite commands already wired into continuous integration" with the eight commands of the verification set, and the Clarification Log row at `contract-0001:279` is marked `Resolved`. | `writer` (closed) | No — closed; no longer an open pendência |
| ✅ RESOLVED 2026-12-02 — the pendência was *the prose of `docs/requirement/analise/analise-req-0001.md` undercounts the command surface*. Closed by `writer`. Evidence: `docs/requirement/analise/analise-req-0001.md:71` now states that `api-req-0001.md` documents **the 23 commands** and that *the shell registers the same 23 names (`src-tauri/src/lib.rs`, lines 14–36)*; the consistency checklist row 5 is marked `OK`. The enumeration now matches the shell. | `writer` (closed) | No — closed; no longer an open pendência |
| `⏳ PENDENTE [.playwright-mcp/ and .vscode/ are untracked and not ignored] — dono: implementer` | `implementer` | No — hygiene, but it will pollute the commit |
| `⏳ PENDENTE [token checker does not reject named CSS colours nor 5/7-digit hexadecimal] — dono: implementer` | `implementer` | No — the convention is decided in §9; the fix is specified there |
| `⏳ PENDENTE [the frontend API layer and the mock adapter do not exist] — dono: implementer` | `implementer` | No — plan task `T-041`, wave 4 |
| `⏳ PENDENTE [the core crate ships zero test files] — dono: implementer` | `implementer` | No — the wave plan allocates them to waves 1–3 |
| `⏳ PENDENTE [formal client sign-off of req-0001] — dono: usuário` | repository owner | No — non-blocking, registered in the Clarification Log |

---

## 11. Closeout — the three open items

### 11.1 The rewritten browser suite

`tests/e2e/smoke.spec.ts` was rewritten. It now carries five observations instead of three:

| Test | What it observes |
| --- | --- |
| `the application mounts in the browser, with no Tauri runtime` | The shell mounts, the heading, the subtitle and the empty state render, and the globals `__TAURI__` / `__TAURI_INTERNALS__` are **absent** — the browser path does not depend on the desktop IPC. |
| `a locale without a catalog falls back to English` | An unsupported locale (`fr-FR`) selects the English catalog. |
| `a key missing from a supported catalog falls back to English` | **The literal clause of `CA-009`.** See §6. |
| `the catalog on disk keeps every key` | The stored Portuguese catalog still carries the complete key set — the interception changed the wire, not the repository. |
| `light, dark and system are all reachable and applied` | **The second clause of `CA-013`.** See §7. |

Verbatim run:

```
$ npm run e2e
Running 5 tests using 2 workers

  ✓  1 [chromium] › tests/e2e/smoke.spec.ts:140:3 › wave 0 — foundation › a locale without a catalog falls back to English (880ms)
  ✓  2 [chromium] › tests/e2e/smoke.spec.ts:124:3 › wave 0 — foundation › the application mounts in the browser, with no Tauri runtime (1.0s)
  ✓  4 [chromium] › tests/e2e/smoke.spec.ts:175:3 › wave 0 — foundation › the catalog on disk keeps every key (16ms)
  ✓  3 [chromium] › tests/e2e/smoke.spec.ts:150:3 › wave 0 — foundation › a key missing from a supported catalog falls back to English (935ms)
  ✓  5 [chromium] › tests/e2e/smoke.spec.ts:186:3 › wave 0 — foundation › light, dark and system are all reachable and applied (1.3s)

  5 passed (4.4s)
EXIT_e2e=0
```

The suite is deterministic: it drives the appearance switch through the control the user has, and it emulates `prefers-color-scheme: dark` so that the resolution of the `system` mode does not depend on the machine that runs it. It passes with `npm run e2e` from a clean tree, and the type checker accepts it (`npm run check` → `svelte-check found 0 errors and 0 warnings`).

### 11.2 Negative proof N-1 — the token checker fails on a raw colour literal

```
$ printf '\n/* negative proof N-1: temporary raw colour literal */\n.probe { color: #ff0000; }\n' >> src/app.css
$ npm run check:tokens
tokens: src/app.css:30 — hexadecimal colour outside the token file (#ff0000)
tokens: FAILED — 1 raw colour literal(s) outside src/lib/theme/tokens.css
EXIT_tokens=1
```

Reverted, byte-exact:

```
$ cmp /tmp/opencode/app.css.bak src/app.css && echo "cmp: IDENTICAL"
cmp: IDENTICAL
$ md5sum src/app.css
ea743701dac1512a86a8e9ad64c89c5d src/app.css
$ npm run check:tokens
tokens: OK — 7 source files scanned, no raw colour literal outside src/lib/theme/tokens.css
EXIT_tokens=0
```

### 11.3 Negative proof N-2 — the parity checker fails on a missing key

```
$ node -e '… delete c["nav.collections"] …' src/lib/i18n/it.json
$ npm run check:i18n
i18n: the catalog "it" diverges from "en"
  missing: nav.collections
i18n: FAILED — 1 of 4 catalogs diverge from "en"
EXIT_i18n=1
```

Reverted, byte-exact:

```
$ cmp /tmp/opencode/it.json.bak src/lib/i18n/it.json && echo "cmp: IDENTICAL"
cmp: IDENTICAL
$ md5sum src/lib/i18n/it.json
fb687a9004c60273d5e3f8ec35a287a0 src/lib/i18n/it.json
$ npm run check:i18n
i18n: OK — 4 catalogs carry the same 14 keys
EXIT_i18n=0
```

### 11.4 Negative proof N-3 — the key-fallback browser test is not vacuous

The claim of §6 is that the browser test really distinguishes a **key** fallback from a **locale** fallback. That claim is falsifiable, so it was falsified: the English key fallback was removed from the resolver (`src/lib/i18n/index.ts:58`).

```
$ node -e '… replace "?? catalogs[FALLBACK_LOCALE]?.[key]" with "" …'
$ grep -n "return catalogs" src/lib/i18n/index.ts
58:  return catalogs[locale]?.[key] ?? key;
$ npm run e2e
  ✓  1 [chromium] › … › the application mounts in the browser, with no Tauri runtime (1.3s)
  ✓  2 [chromium] › … › a locale without a catalog falls back to English (1.3s)
  ✓  4 [chromium] › … › the catalog on disk keeps every key (13ms)
  ✓  5 [chromium] › … › light, dark and system are all reachable and applied (1.1s)
  ✘  3 [chromium] › … › a key missing from a supported catalog falls back to English (5.8s)

  1) [chromium] › tests/e2e/smoke.spec.ts:150:3 › wave 0 — foundation › a key missing from a supported catalog falls back to English

    Error: expect(locator).toHaveText(expected) failed

    Locator:  getByTestId('app-subtitle')
    Expected: "Explore, test and debug your APIs"
    Received: "app.subtitle"

      > 164 |     await expect(page.getByTestId("app-subtitle")).toHaveText(ENGLISH_SUBTITLE);

  1 failed
EXIT_e2e=1
```

Two conclusions, and they are the point of this proof:

* the key-fallback test **fails** when the fallback is broken — it observes the behaviour, it does not merely observe the presence of a Portuguese catalog;
* the locale-fallback test **still passes** — because a locale fallback resolves to the `en` catalog, whose entry exists. The two clauses are genuinely different behaviours, and the suite discriminates between them.

Reverted, byte-exact:

```
$ cmp /tmp/opencode/i18n-index.ts.bak src/lib/i18n/index.ts && echo "cmp: IDENTICAL"
cmp: IDENTICAL
$ md5sum src/lib/i18n/index.ts
80192ab771a7c2248c6aa3c96088c484 src/lib/i18n/index.ts
$ npm run e2e
  5 passed (4.4s)
EXIT_e2e=0
```

### 11.5 Final tree state

The three injected files are byte-identical to their pre-injection state. The artefacts of the negative control run (`test-results/`) were removed. The only files written by this audit are the two artefacts it owns:

```
$ find docs/quality -type f
docs/quality/2026-12-02-wave0-quality-gate.md
$ find tests -type f
tests/e2e/smoke.spec.ts
```

`git status --porcelain`:

```
 M .github/workflows/ci.yml
 M .gitignore
 M README.md
 D RESTFUL_Debug.pro
 D main.cpp
 D mainwindow.cpp
 D mainwindow.h
 D mainwindow.ui
?? .playwright-mcp/
?? .vscode/
?? Cargo.lock
?? Cargo.toml
?? crates/
?? docs/
?? index.html
?? package-lock.json
?? package.json
?? planning/
?? playwright.config.ts
?? scripts/
?? src-tauri/
?? src/
?? svelte.config.js
?? tests/
?? tsconfig.json
?? vite.config.ts
```

Twenty-six entries. The wave ledger records twenty-five; the extra one is `M README.md`, which is the **documentation synchronisation task `T-007` dispatched to the `writer`** — its diff rewrites the status banner and adds the version table of the new workspace layout. It is not an artefact of this audit.

The five deletions (`RESTFUL_Debug.pro`, `main.cpp`, `mainwindow.cpp`, `mainwindow.h`, `mainwindow.ui`) are the **pre-existing deletions of the retired Qt prototype**, explicitly declared by the repository `AGENTS.md` as absent and not to be restored. They are not part of this delivery and are not a destructive change.

No file outside `docs/quality/**` and `tests/e2e/**` was modified by this audit.

---

## 12. Recommendations

1. **Do not treat a green `cargo test` as behaviour.** Five suites, zero tests. The wave proves the scaffold compiles and wires; the correctness evidence is owed by waves 1–3.
2. **Give the token checker the named-colour rule** (§9) before the first component lands, so the palette stays a single source of truth from the first screen.
3. **Fix the argument names in the API document** before the frontend adapter is written (§2, D-2), so the adapter is not authored against an inference.
4. **Keep the e2e harness out of the implementation boundary.** `tests/e2e/**` is a test artefact owned by `tester-quality` (ADR-0009); `playwright.config.ts` is a configuration artefact and stays with the `implementer`.
5. **Update the contract's §4.2** when the documentation synchronisation task runs, so the executable contract stops describing a state that no longer exists.
6. **Do not mark a matrix row covered on the strength of a file.** The wave-0 outcome of 0/45 is the correct reading of the tree; it should not be "helped" by an optimistic reading.

---

## 13. Change history

| Date | Author | Version | Change |
| --- | --- | --- | --- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Quality gate of the wave 0 foundation created: adversarial verdict, 13 divergences, DoD re-execution, traceability audit, coverage audit of the 45-row matrix, `CA-009` analysis and the `OQ-004` colour-literal convention. |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.1.0 | Closeout: the browser suite rewritten (the literal `CA-009` clause discharged, the second clause of `CA-013` discharged), three negative proofs recorded with their verbatim outputs, `OQ-004` decided with the exact checker change specified. |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.2.0 | Pendência closure: the two `writer` pendências that the documentation synchronisation task `T-007` closed are marked resolved with their evidence — the stale enumeration in `analise-req-0001.md` (now `docs/requirement/analise/analise-req-0001.md:71`) and the stale §4.2 of the contract (now `contract-0001:200-215`, Clarification Log `:279` marked `Resolved`). D-5 is marked closed in §2. The historical trace of every divergence and pendência is preserved. |
