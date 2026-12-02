---
type: quality-report
title: "Final coverage matrix audit — REST Client MVP"
description: "Independent, read-only acceptance audit of the 45-row coverage matrix in planning/001-rest-client-mvp.md §6, classifying every RF/RN/CA as coberto, pendente or divergente with file:line and verbatim command evidence, and sweeping for orphan IDs."
resource: "./2026-12-02-final-coverage-audit.md"
tags: [quality, coverage-matrix, traceability, acceptance, final-audit]

sources:
  - type: document
    label: "Executable contract"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"
  - type: document
    label: "Business requirement"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Implementation plan — coverage matrix §6 and reverse index §6.1"
    url: "../../planning/001-rest-client-mvp.md"
  - type: test
    label: "Acceptance test — wizard first run"
    url: "../../crates/rest-debug-core/tests/wizard_first_run.rs"
  - type: test
    label: "Acceptance test — workspace session"
    url: "../../crates/rest-debug-core/tests/workspace_session.rs"
  - type: test
    label: "Acceptance test — collection persistence"
    url: "../../crates/rest-debug-core/tests/collection_persistence.rs"
  - type: test
    label: "Acceptance test — environment variables"
    url: "../../crates/rest-debug-core/tests/environment_variables.rs"
  - type: test
    label: "Acceptance test — interpolation"
    url: "../../crates/rest-debug-core/tests/interpolation.rs"
  - type: test
    label: "Acceptance test — HTTP execution"
    url: "../../crates/rest-debug-core/tests/http_execution.rs"
  - type: test
    label: "Acceptance test — git operations"
    url: "../../crates/rest-debug-core/tests/git_operations.rs"
  - type: test
    label: "Browser acceptance — smoke"
    url: "../../tests/e2e/smoke.spec.ts"
  - type: test
    label: "Browser acceptance — theme and i18n"
    url: "../../tests/e2e/theme-i18n.spec.ts"
  - type: document
    label: "Prior wave 2 acceptance verdict (frontmatter reference)"
    url: "./2026-12-02-wave2-acceptance-verdict.md"

generated:
  by: "Opencode — tester-quality agent"
  timestamp: "2026-12-02T00:00:00Z"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "quality-2026-12-02-final-coverage-audit"
  title_pt: "Auditoria final da matriz de cobertura — REST Client MVP"
  version: 1.0.0
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
  language_note: "The repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0001-rest-client-mvp.md"
  source_contract: "contract-0001-rest-client-mvp.md"
  wave: "final"
---

# Final coverage matrix audit — REST Client MVP

## 1. Verdict

**PASS.** All 45 rows of the coverage matrix are `coberto`; there are **0 `pendente` rows, 0 `divergente` rows and 0 orphan IDs**. All 14 acceptance criteria (CA-001..CA-014) have at least one passing acceptance observation. Eight known, non-blocking pendências are recorded in §6; none of them flips a row to `pendente`.

| Metric | Count |
| ------ | ----- |
| Rows audited | 45 (`RF-001..RF-009` = 9, `RN-001..RN-022` = 22, `CA-001..CA-014` = 14) |
| `coberto` | 45 |
| `pendente` | 0 |
| `divergente` | 0 |
| Orphan IDs in artifacts but absent from matrix | 0 |
| Canonical IDs absent from artifacts | 0 |
| CA with ≥1 passing acceptance observation | 14 / 14 |
| Non-blocking pendências (tracked, not coverage gaps) | 8 (of which 2 are P3 cosmetic) |

## 2. Scope, boundary and method

- Audited source of truth: `planning/001-rest-client-mvp.md:685-731` (the 45-row table), `:733-777` (reverse index §6.1), `:779-830` (summary and §6.3). The plan, matrix and ledger were **not** edited by this audit.
- Write boundary honoured: only this report under `docs/quality/`; no writes to `planning/**`, other `docs/**`, `src/**`, `tests/**`, `src-tauri/**`, manifests or CI.
- Method: (a) one read of the matrix + reverse index and one read of the reference frontmatter; (b) `grep` sweep of `RF|RN|CA` tags over `crates/rest-debug-core/{src,tests}`, `src`, `tests/e2e`, `src-tauri/src` and `docs`; (c) shell set-comparison for orphans; (d) fresh execution of every verification command; (e) OKF frontmatter validation of `./docs`.
- Status semantics applied verbatim from `planning/001-rest-client-mvp.md:683`: `coberto` requires a real artifact **and** real evidence (`file:line` or `command → output`). The plan-authoring `⏳ PENDENTE [cobertura]` markers are stale now that the waves have landed; the classification below reflects the settled tree, not the authoring-time table.

## 3. Verification observations (verbatim, EXIT codes)

Each observation was executed on the settled tree during this audit. Row classifications in §5 reference these IDs.

| Obs | Command | Result (verbatim) | EXIT |
| --- | --- | --- | --- |
| OBS-01 | `cargo fmt --all -- --check` | no output (clean) | 0 |
| OBS-02 | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 2.15s` | 0 |
| OBS-03 | `cargo test --workspace --all-features` | 90+5+4+6+4+4+7+2+8 tests — every suite `test result: ok. … 0 failed` (130 tests total) | 0 |
| OBS-04 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | 0 |
| OBS-05 | `npm run build` | `✓ built in 806ms` | 0 |
| OBS-06 | `npm run check:i18n` | `i18n: OK — 4 catalogs carry the same 153 keys` | 0 |
| OBS-07 | `npm run check:tokens` | `tokens: OK — 21 source files scanned, no raw colour literal outside src/lib/theme/tokens.css` | 0 |
| OBS-08 | `npm run e2e` | `23 passed (14.7s)` | 0 |
| OBS-09 | orphan set-comparison (shell, see §4) | `canonical_count=45 found_count=45`; both `comm` outputs empty | 0 |
| OBS-10 | rastreabilidade sweep (shell) | `tracked_src_files= 78 untagged= 0` | 0 |
| OBS-11 | `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` | `[PASS] Nenhum erro estrutural encontrado.` over 22 files (see §7) | 0 |

## 4. Orphan sweep

Canonical set built from the matrix IDs (`RF-001..009`, `RN-001..022`, `CA-001..014`); found set built from `grep -rhoE '\b(RF|RN|CA)-[0-9]{3}\b'` over `crates/rest-debug-core/src`, `crates/rest-debug-core/tests`, `src`, `tests/e2e`, `src-tauri/src` and `docs`.

```
canonical_count=45 found_count=45
=== ORPHANS (found but not in matrix set) ===
[orphans_end]
=== CANONICAL IDS NEVER SEEN IN ARTIFACTS ===
[missing_end]
EXIT=0
```

**Result: zero orphans, zero missing IDs.** The only non-RF/RN/CA identifier encountered is `RSK-01` at `crates/rest-debug-core/src/wizard.rs:252`, a risk identifier from the plan's risk matrix, not a requirement/acceptance ID — therefore not an orphan of this family.

## 5. Row-by-row classification

Every row carries at least one real `file:line` artifact reference plus the observation that proves its behaviour. `OBS-nn` IDs resolve to §3.

### 5.1 Functional requirements (RF) — 9/9 `coberto`

| ID | Artifact evidence (`file:line`) | Observation | Class |
| -- | ------------------------------- | ----------- | ----- |
| RF-001 | `crates/rest-debug-core/src/wizard.rs:1`; `crates/rest-debug-core/tests/wizard_first_run.rs:1`; `src/lib/components/Wizard.svelte:1` | OBS-03, OBS-08 | coberto |
| RF-002 | `crates/rest-debug-core/src/workspace.rs:1`; `crates/rest-debug-core/src/config.rs:1`; `crates/rest-debug-core/tests/workspace_session.rs:1` | OBS-03, OBS-08 | coberto |
| RF-003 | `crates/rest-debug-core/src/collection.rs:1`; `crates/rest-debug-core/tests/collection_persistence.rs:1`; `src/lib/components/RequestEditor.svelte:1` | OBS-03, OBS-08 | coberto |
| RF-004 | `crates/rest-debug-core/src/environment.rs:1`; `crates/rest-debug-core/tests/environment_variables.rs:1` | OBS-03, OBS-08 | coberto |
| RF-005 | `crates/rest-debug-core/src/interpolate.rs:1`; `crates/rest-debug-core/tests/interpolation.rs:1` | OBS-03, OBS-08 | coberto |
| RF-006 | `crates/rest-debug-core/src/http.rs:1`; `crates/rest-debug-core/tests/http_execution.rs:1`; `src/lib/components/ResponseViewer.svelte:1` | OBS-03, OBS-08 | coberto |
| RF-007 | `crates/rest-debug-core/src/debug.rs:1`; `crates/rest-debug-core/tests/http_execution.rs:1`; `tests/e2e/debug-console.spec.ts:1` | OBS-03, OBS-08 | coberto |
| RF-008 | `crates/rest-debug-core/src/git.rs:1`; `crates/rest-debug-core/tests/git_operations.rs:1`; `src-tauri/src/commands.rs:86`; `src/lib/components/GitPanel.svelte:1` | OBS-03, OBS-08 | coberto |
| RF-009 | `src/lib/i18n/index.ts:1`; `src/lib/theme/tokens.css:1`; `src/lib/theme/theme.ts:1`; `tests/e2e/theme-i18n.spec.ts:1` | OBS-06, OBS-07, OBS-08 | coberto |

### 5.2 Business rules (RN) — 22/22 `coberto`

| ID | Artifact evidence (`file:line`) | Observation | Class |
| -- | ------------------------------- | ----------- | ----- |
| RN-001 | `crates/rest-debug-core/src/wizard.rs:24`; `crates/rest-debug-core/tests/wizard_first_run.rs:1` | OBS-03, OBS-08 | coberto |
| RN-002 | `crates/rest-debug-core/src/wizard.rs:157`; `crates/rest-debug-core/tests/wizard_first_run.rs:1` | OBS-03 | coberto |
| RN-003 | `crates/rest-debug-core/src/wizard.rs:61`, `:207`, `:262`; `crates/rest-debug-core/tests/wizard_first_run.rs:1` | OBS-03 | coberto |
| RN-004 | `crates/rest-debug-core/src/wizard.rs:131`; `crates/rest-debug-core/src/workspace.rs:21`; `crates/rest-debug-core/tests/wizard_first_run.rs:1` | OBS-03, OBS-08 | coberto |
| RN-005 | `crates/rest-debug-core/src/workspace.rs:30`; `crates/rest-debug-core/src/config.rs:15`; `crates/rest-debug-core/tests/workspace_session.rs:1` | OBS-03, OBS-08 | coberto |
| RN-006 | `crates/rest-debug-core/src/config.rs:34`; `crates/rest-debug-core/src/workspace.rs:221`; `crates/rest-debug-core/tests/workspace_session.rs:1` | OBS-03, OBS-08 | coberto |
| RN-007 | `crates/rest-debug-core/src/workspace.rs:244`; `crates/rest-debug-core/src/storage.rs:31`; `crates/rest-debug-core/tests/environment_variables.rs:1` | OBS-03 | coberto |
| RN-008 | `crates/rest-debug-core/src/collection.rs:61`, `:72`, `:98`; `crates/rest-debug-core/tests/collection_persistence.rs:48` | OBS-03 | coberto |
| RN-009 | `crates/rest-debug-core/src/collection.rs:93`; `crates/rest-debug-core/src/storage.rs:43`; `src-tauri/src/commands.rs:133` | OBS-03 | coberto |
| RN-010 | `crates/rest-debug-core/src/interpolate.rs:1`; `crates/rest-debug-core/src/http.rs:30`; `crates/rest-debug-core/tests/interpolation.rs:56` | OBS-03 | coberto |
| RN-011 | `crates/rest-debug-core/src/collection.rs:14`, `:29`; `crates/rest-debug-core/src/http.rs:43`; `crates/rest-debug-core/tests/interpolation.rs:1` | OBS-03 | coberto |
| RN-012 | `crates/rest-debug-core/src/environment.rs:13`; `crates/rest-debug-core/src/interpolate.rs:89`; `crates/rest-debug-core/src/debug.rs:12`; `tests/e2e/debug-console.spec.ts:63` | OBS-03, OBS-08 | coberto |
| RN-013 | `crates/rest-debug-core/src/interpolate.rs:37`, `:116`; `crates/rest-debug-core/src/http.rs:35`; `crates/rest-debug-core/tests/interpolation.rs:33` | OBS-03, OBS-08 | coberto |
| RN-014 | `crates/rest-debug-core/src/runner.rs:17`; `crates/rest-debug-core/src/http.rs:144`; `crates/rest-debug-core/tests/http_execution.rs:315` | OBS-03 | coberto |
| RN-015 | `crates/rest-debug-core/src/http.rs:77`, `:90`; `src/lib/components/ResponseViewer.svelte:1` | OBS-03, OBS-08 | coberto |
| RN-016 | `crates/rest-debug-core/src/http.rs:99`, `:144`; `src/lib/components/ResponseViewer.svelte:1`; `tests/e2e/request.spec.ts:1` | OBS-03, OBS-08 | coberto |
| RN-017 | `crates/rest-debug-core/src/debug.rs:15`; `crates/rest-debug-core/src/runner.rs:20`; `src/lib/trail-redaction.ts:1`; `src-tauri/src/commands.rs:508` | OBS-03, OBS-08 | coberto |
| RN-018 | `src/lib/components/DebugConsole.svelte:1`; `tests/e2e/debug-console.spec.ts:1` | OBS-08 | coberto |
| RN-019 | `crates/rest-debug-core/src/git.rs:1`; `src-tauri/src/commands.rs:86`; `crates/rest-debug-core/tests/git_operations.rs:1` | OBS-03, OBS-08 | coberto |
| RN-020 | `crates/rest-debug-core/src/wizard.rs:252`; `crates/rest-debug-core/src/git.rs:1` | OBS-03 | coberto |
| RN-021 | `src/lib/i18n/index.ts:1`; `src/lib/i18n/en.json`, `pt.json`, `es.json`, `it.json` | OBS-06, OBS-08 | coberto |
| RN-022 | `src/lib/theme/tokens.css:1`; `src/lib/theme/theme.ts:1`; `src-tauri/src/commands.rs:642` | OBS-07, OBS-08 | coberto |

### 5.3 Acceptance criteria (CA) — 14/14 `coberto`, each with a passing observation

| ID | Artifact evidence (`file:line`) | Observation (passing) | Class |
| -- | ------------------------------- | --------------------- | ----- |
| CA-001 | `crates/rest-debug-core/tests/wizard_first_run.rs:1`; `crates/rest-debug-core/src/wizard.rs:1`; `src/lib/components/Wizard.svelte:1` | OBS-03 + OBS-08 | coberto |
| CA-002 | `crates/rest-debug-core/tests/workspace_session.rs:1`; `crates/rest-debug-core/src/workspace.rs:1` | OBS-03 | coberto |
| CA-003 | `crates/rest-debug-core/tests/collection_persistence.rs:1`; `crates/rest-debug-core/src/collection.rs:1` | OBS-03 | coberto |
| CA-004 | `crates/rest-debug-core/tests/environment_variables.rs:1`; `crates/rest-debug-core/src/environment.rs:1` | OBS-03 | coberto |
| CA-005 | `crates/rest-debug-core/tests/interpolation.rs:1`; `crates/rest-debug-core/src/interpolate.rs:1` | OBS-03 | coberto |
| CA-006 | `crates/rest-debug-core/tests/http_execution.rs:1`; `crates/rest-debug-core/src/http.rs:1` | OBS-03 | coberto |
| CA-007 | `crates/rest-debug-core/tests/http_execution.rs:1`; `tests/e2e/debug-console.spec.ts:1` | OBS-03 + OBS-08 (both commands required by the matrix) | coberto |
| CA-008 | `crates/rest-debug-core/tests/git_operations.rs:1`; `tests/e2e/git.spec.ts:1`; `src-tauri/src/commands.rs:86` | OBS-03 + OBS-08 | coberto |
| CA-009 | `tests/e2e/smoke.spec.ts:1`; `tests/e2e/theme-i18n.spec.ts:1`; `src/lib/api/mock-adapter.ts:1`; `playwright.config.ts` | OBS-04 + OBS-05 + OBS-06 + OBS-08 | coberto |
| CA-010 | `crates/rest-debug-core/tests/wizard_first_run.rs:1`; `crates/rest-debug-core/src/wizard.rs:157` | OBS-03 | coberto |
| CA-011 | `crates/rest-debug-core/tests/collection_persistence.rs:142`; `crates/rest-debug-core/tests/environment_variables.rs:45` | OBS-03 | coberto |
| CA-012 | `crates/rest-debug-core/tests/http_execution.rs:1`; `tests/e2e/debug-console.spec.ts:63` | OBS-03 + OBS-08 | coberto |
| CA-013 | `src/lib/theme/tokens.css:1`; `scripts/check-design-tokens.mjs` | OBS-07 + OBS-08 | coberto |
| CA-014 | `crates/rest-debug-core/tests/workspace_session.rs:1`; `crates/rest-debug-core/src/workspace.rs:254` | OBS-03 | coberto |

## 6. Non-blocking pendências (recorded without inflating them)

There are **0 `pendente` rows** in §5, so no per-row justification of a `pendente` classification is required. The following pendências are tracked separately: each is a known gap whose declared acceptance clause is nevertheless satisfied by the evidence above, so none changes a row's class.

| # | Pendência | Owner | Why non-blocking |
| - | --------- | ----- | ---------------- |
| 1 | `⏳ PENDENTE [issue #8] — dono: usuário` — locale choice not persisted across restarts | issue #8 | CA-009 / RN-021 observe catalog parity and in-session fallback (`theme-i18n.spec.ts:35`, OBS-06), not cross-restart locale persistence. |
| 2 | `⏳ PENDENTE [issue #1] — dono: usuário` — Tauri GUI window not evidenced in this headless environment | issue #1 | CA-009 is defined as **browser** acceptance (`smoke.spec.ts:1`, `mock-adapter.ts:1`); the desktop window is a separate outstanding item. |
| 3 | `⏳ PENDENTE [issue #3] — dono: usuário` — auth modes and XML/HTML syntax highlighting not implemented | issue #3 | These behaviours are outside the RF/RN/CA set of `contract-0001`; RF-006/RN-016 cover request execution and structured-body formatting (`http.rs:144`), which pass. |
| 4 | `⏳ PENDENTE [verification] — dono: tester-quality` — `git_commit` / `git_pull` return synthetic stdout in `crates/rest-debug-core/tests/git_operations.rs`; the real `git` binary path is exercised by the status case | tester-quality | RN-019 / CA-008 verify off-thread invocation, status rendering and refusal semantics (OBS-03 + OBS-08); stdout provenance does not alter those observations. |
| 5 | `⏳ PENDENTE [scope] — dono: implementer` — `set_active_environment` persists only for the session (`src-tauri/src/commands.rs:453`, `src-tauri/src/state.rs:122`) | implementer | Active **workspace** persistence is covered by CA-002 / CA-014 (OBS-03); the environment scope is not a separate matrix row. |
| 6 | `⏳ PENDENTE [SonarCloud] — dono: usuário` — coverage paths / quality-gate signal unavailable in this environment | usuário | Code health is tracked externally (`sonar-project.properties`); this audit's gate is functional ID coverage, which is complete. |
| 7 | **P3** `⏳ PENDENTE [P3] — dono: implementer` — elapsed duration rendered as a literal at `src/lib/components/ResponseViewer.svelte:118` | implementer | Cosmetic presentation detail; RN-015 / CA-006 observe timing capture and display (`http_execution.rs:1`, OBS-03), not its label text. |
| 8 | **P3** `⏳ PENDENTE [P3 / SonarCloud N-03] — dono: implementer` — duplicated dark ramp outside the token file | implementer | OBS-07 confirms no raw colour literal outside `src/lib/theme/tokens.css`; the finding is duplication only, with no token-traceability or visual deviation. |

The two P3 items (#7 and #8) are recorded as cosmetic polish, **not** as coverage gaps or gate failures; no severity is inflated.

## 7. Frontmatter validation

```
=== OKF FRONTMATTER VALIDATOR ===
=== Validação OKF & Spec-Driven (22 arquivos verificados) ===

[PASS] Nenhum erro estrutural encontrado.
VALIDATOR_EXIT=0
```

The count is 22 files because this report is the 22nd document under `./docs`; before its creation the same validator reported `21 arquivos verificados` with `[PASS]` and EXIT=0.

## 8. Out of scope for this audit

Architecture conformance, the Design Gate and the final security re-gate were already closed by their respective owners in waves W0–W4 and are referenced here only as pre-verified context (`docs/quality/2026-12-02-wave0-quality-gate.md`, `docs/quality/2026-12-02-wave2-acceptance-verdict.md`, `docs/quality/2026-12-02-wave4-e2e-verdict.md`). They were deliberately not re-investigated in this coverage audit, which is bounded to the 45-row matrix, orphan detection and evidence presence.
