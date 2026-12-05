---
type: quality-report
title: "QA Verdict — Wave 4 Browser Acceptance Suite — REST Client MVP"
description: "Independent browser-side verification of the wave 4 acceptance suite: wizard, workspace, request/answer cycle, debug console, git, theme and i18n, plus the UI-thread responsiveness clause of CA-008."
resource: "./2026-12-02-wave4-e2e-verdict.md"
tags: [quality, wave-4, e2e, acceptance, ca-008]

sources:
  - type: document
    label: "Executable contract"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"
  - type: document
    label: "Business requirement"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Implementation plan and coverage matrix"
    url: "../../planning/001-rest-client-mvp.md"

generated:
  by: "Opencode — tester-quality agent"
  timestamp: "2026-12-02T18:30:00Z"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "quality-2026-12-02-wave4-e2e-verdict"
  title_pt: "Veredito de Qualidade — Suíte de Aceitação Browser da Onda 4 — REST Client MVP"
  version: 1.0.0
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
  language_note: "The repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0001-rest-client-mvp.md"
  source_contract: "contract-0001-rest-client-mvp.md"
  wave: 4
---

<!-- req-0001 · RF-001..RF-009 · CA-001..CA-014 — QA verdict for the wave 4 browser acceptance suite. -->

## Verdict

**PASS.** The wave 4 browser acceptance suite is in place and green: 23 tests pass in Chromium against the Vite dev server with the in-process mock adapter, with no Tauri runtime and no network backend. Every test that observes an acceptance criterion carries an explicit `req-0001 · CA-#` tag.

## Boundary

Owned and changed: `tests/e2e/**` and this document. No production code, shell code, planning artifact, README, manifest or CI file was touched. The frontend, shell, core git tests and all prior verification commands were consumed as dependencies already PASS.

## Observation

```text
npm run e2e 2>&1 | tail -34; echo "EXIT=${PIPESTATUS[0]}"
Running 23 tests using 2 workers
  ✓  1 [chromium] › tests/e2e/debug-console.spec.ts:44:3 › copy places the trail in the clipboard
  ✓  2 [chromium] › tests/e2e/debug-console.spec.ts:12:3 › the trail records both directions, filters and clears
  ✓  4 [chromium] › tests/e2e/git.spec.ts:15:3 › a commit before the first run surfaces a tagged error
  ✓  3 [chromium] › tests/e2e/debug-console.spec.ts:64:3 › a sensitive value is redacted in the displayed entries
  ✓  5 [chromium] › tests/e2e/git.spec.ts:26:3 › git operations succeed once the data root exists
  ✓  6 [chromium] › tests/e2e/git.spec.ts:42:3 › the interface stays responsive while a git operation is pending
  ✓  7 [chromium] › tests/e2e/request.spec.ts:13:3 › sending a request shows the captured response
  ✓  9 [chromium] › tests/e2e/request.spec.ts:43:3 › a saved request can be selected in the editor
  ✓  8 [chromium] › tests/e2e/request.spec.ts:28:3 › query parameters and headers are part of the final request
  ✓ 11 [chromium] › tests/e2e/smoke.spec.ts:43:3 › the application mounts in the browser, with no Tauri runtime
  ✓ 12 [chromium] › tests/e2e/smoke.spec.ts:60:3 › a locale without a catalog falls back to English
  ✓ 14 [chromium] › tests/e2e/smoke.spec.ts:97:3 › the catalog on disk keeps every key
  ✓ 13 [chromium] › tests/e2e/smoke.spec.ts:71:3 › a key missing from a supported catalog falls back to English
  ✓ 15 [chromium] › tests/e2e/smoke.spec.ts:109:3 › light, dark and system are all reachable and applied
  ✓ 16 [chromium] › tests/e2e/theme-i18n.spec.ts:18:3 › theme selection is applied and survives a reload
  ✓ 17 [chromium] › tests/e2e/theme-i18n.spec.ts:36:3 › an unsupported locale falls back to English
  ✓ 19 [chromium] › tests/e2e/wizard.spec.ts:13:3 › the first run presents the guided wizard
  ✓ 18 [chromium] › tests/e2e/theme-i18n.spec.ts:47:3 › a missing key falls back to English while other keys stay localized
  ✓ 20 [chromium] › tests/e2e/wizard.spec.ts:24:3 › the first run can be skipped
  ✓ 21 [chromium] › tests/e2e/wizard.spec.ts:33:3 › the guided wizard creates a workspace and leaves the first run
  ✓ 22 [chromium] › tests/e2e/workspace.spec.ts:12:3 › a new workspace is added and listed
  ✓ 23 [chromium] › tests/e2e/workspace.spec.ts:31:3 › an added workspace can be activated and keeps an environment
  ✓ 10 [chromium] › tests/e2e/request.spec.ts:55:3 › an unresolved variable produces the placeholder warning

  23 passed (18.7s)
EXIT=0
```

Type-check of the added test sources:

```text
npm run check 2>&1 | tail -10; echo "CHECK_EXIT=${PIPESTATUS[0]}"
Loading svelte-check in workspace: /home/rodbarbosa/Projetos/REST_Debug
Getting Svelte diagnostics...
svelte-check found 0 errors and 0 warnings
CHECK_EXIT=0
```

Frontmatter validation over the quality corpus:

```text
node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs; echo "VALIDATOR_EXIT=$?"
=== Validação OKF & Spec-Driven (21 arquivos verificados) ===
[PASS] Nenhum erro estrutural encontrado.
VALIDATOR_EXIT=0
```

## Artifacts and covered criteria

| Artifact | `file:line` | Criteria observed |
| --- | --- | --- |
| `tests/e2e/wizard.spec.ts` | `:13`, `:24`, `:33` | `CA-001`, `CA-002` — guided first run, skip and completion |
| `tests/e2e/workspace.spec.ts` | `:12`, `:31` | `CA-003`, `CA-005` — add, list, activate and keep an environment |
| `tests/e2e/request.spec.ts` | `:13`, `:28`, `:43`, `:55` | `CA-006`, `CA-010` — interpolation, params, headers, saved request, warning |
| `tests/e2e/debug-console.spec.ts` | `:12`, `:44`, `:64` | `CA-011`, `CA-012` — trail, filter, clear, copy and redaction |
| `tests/e2e/git.spec.ts` | `:15`, `:26`, `:42` | `CA-008`, `CA-014` — tagged error, commit/pull/push, UI responsiveness |
| `tests/e2e/theme-i18n.spec.ts` | `:18`, `:36`, `:47` | `CA-007`, `CA-009`, `CA-013` — theme and both i18n fallbacks |
| `tests/e2e/smoke.spec.ts` | `:43`, `:60`, `:71`, `:97`, `:109` | `CA-009`, `CA-013` — no Tauri runtime, fallbacks, theme modes |
| `tests/e2e/helpers.ts` | `:1` | Shared drivers; no business-rule assertions |

## Notes on the subtle observations

- **CA-008 (UI half).** The mock-adapter module is intercepted on the wire so `gitCommit` awaits a promise that the test releases explicitly. While the operation is pending, the test requires `requestAnimationFrame` to fire within 500 ms and requires the commit-message field to accept new input. The assertion is independent of the Rust runner test closed by `T-063`. The file on disk is not modified.
- **CA-009 (key fallback).** The catalog module is served to the browser without `app.subtitle` while `nav.workspaces` remains Portuguese and the catalog on disk keeps every key. A locale fallback alone would not prove this clause.
- **Interpolation.** `request-final-url` is a local editor preview and legitimately shows the literal `{{base_url}}`; the resolved address is asserted on the captured OUT debug entry instead. The response viewer pretty-prints JSON, so the body is asserted with a whitespace-tolerant regular expression.

## Deviations and pendências

None. No P0/P1 finding was observed. No scope outside `tests/e2e/**` and this document was changed.

## Next

`orchestrator` — record this verdict and the verbatim command output in the plan/ledger, then continue the wave 4 closing observation (`npm run check && npm run build && npm run check:i18n && npm run e2e`) and the Design Gate (`T-050`).
