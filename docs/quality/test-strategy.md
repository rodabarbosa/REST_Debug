---
type: test-strategy
title: "Test Strategy and Acceptance Criteria — REST Debug"
description: "Test layers, ownership, traceability, evidence convention, coverage expectations and the wave-4 CI enforcement proposal for the REST Debug foundation."
resource: "./test-strategy.md"
tags: [quality, test-strategy, acceptance, coverage, traceability]

sources:
  - type: document
    label: "Business requirement"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Executable contract"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"
  - type: document
    label: "Quality gate — wave 0"
    url: "./2026-12-02-wave0-quality-gate.md"
  - type: document
    label: "Implementation plan and coverage matrix"
    url: "../../planning/001-rest-client-mvp.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-02T00:00:00Z"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "quality-test-strategy"
  title_pt: "Estratégia de testes e critérios de aceite — REST Debug"
  version: 1.0.1
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "05/12/2026"
  language: en
  language_note: "The repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0001-rest-client-mvp.md"
  source_contract: "contract-0001-rest-client-mvp.md"
  wave: 0
---

# Test Strategy and Acceptance Criteria — REST Debug

## 1. Purpose and scope

This document defines the test layers, their owners, the traceability convention and the evidence required to close a quality gate. It covers the workspace scaffold of REQ-0001: the Rust domain core, the Tauri shell and the Svelte frontend. The foundation issue #1 is closed, so at least one representative test per layer is required; Section 7 records the current examples. The strategy is approved with `status: draft` until the coverage thresholds of Section 5 are decided by the owner.

## 2. Test layers

| Layer | Owner | Location | Artifact | Example |
| :--- | :--- | :--- | :--- | :--- |
| Domain unit tests | `implementer` | `crates/rest-debug-core/src/**` (inline `#[cfg(test)]` modules) | Source file itself | `crates/rest-debug-core/src/debug.rs:55` — `mod tests` |
| Domain integration tests | `tester-quality` | `crates/rest-debug-core/tests/**` | One file per vertical slice | `crates/rest-debug-core/tests/wizard_first_run.rs:93` — `ca_001_first_run_creates_the_documented_tree` |
| Browser acceptance tests | `tester-quality` | `tests/e2e/**` | Playwright spec | `tests/e2e/smoke.spec.ts:124` — application mounts with no Tauri runtime |
| Quality verdicts | `tester-quality` | `docs/quality/**` | Wave quality report | `docs/quality/2026-12-02-wave0-quality-gate.md` |

Production behaviour is implemented only by the code owner. Tests that satisfy an acceptance criterion are authored by `tester-quality`; a feature is not delivered as "implemented, test later".

## 3. `CA-#` convention and traceability

Business requirements live in `docs/requirement/req-0001-rest-client-mvp.md` as `RF-001`..`RF-009`, `RN-001`..`RN-022` and `CA-001`..`CA-014`. The executable contract is `docs/requirement/contract/contract-0001-rest-client-mvp.md`.

- A test that satisfies an acceptance criterion names its `CA-#` in the function or test title, for example `ca_001_first_run_creates_the_documented_tree`.
- Production symbols carry the source reference with the `·` separator and the identifier only: `req-0001 · RF-003` or `req-0001 · RF-003 · RN-007`. In an update, both the origin and the updating requirement are cited.
- Every requirement and rule in the coverage matrix is mapped to a task, an artifact and evidence. An unmapped `RF-#`, `RN-#` or `CA-#` is a traceability deviation and blocks the quality gate.

## 4. Evidence convention

Evidence is a command with its real output or a file and line. Prose is not evidence.

- Deterministic commands: `<command> → <output>`, for example `cargo test --workspace --all-features → test result: ok`.
- Source and test locations: `<file>:<line>`, for example `crates/rest-debug-core/tests/interpolation.rs:36`.
- Consolidated evidence is recorded in `planning/001-rest-client-mvp.progress.md` under `## Evidência`. A task is marked complete only when its observation passed.
- The eight verification commands are the CI gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `npm run check`, `npm run build`, `npm run check:i18n`, `npm run check:tokens` and `npm run e2e`.

## 5. Coverage expectations and CI enforcement

**Current state, stated honestly:** coverage is not evaluated today. `sonar-project.properties` declares no `*.coverage.reportPaths`, CI emits no coverage report, and `cargo test --workspace --all-features` runs tests without publishing results. The SonarCloud project `rodabarbosa_REST_Debug` therefore has no coverage signal. Do not claim that CI enforces coverage in the current state.

**Expectations:** every new production line added for a requirement has a corresponding acceptance test; every `CA-#` maps to at least one test; no coverage exclusion is added without an approved ADR; the quality gate is never lowered to hide a finding.

**Proposal for wave 4, not yet implemented:**

1. Add `cargo llvm-cov` (or `cargo-llvm-cov`) to the `rust` job to emit an LCOV report for the workspace.
2. Add `sonar.coverage.reportPaths` and `sonar.test.inclusions` to `sonar-project.properties` so SonarCloud reads the Rust report and recognises the test files.
3. Add a frontend coverage report when a unit-test runner is introduced; wire its path in the same file.
4. Enforce the agreed thresholds as a CI check, with no new exclusions and no change to the existing quality gate.

⏳ PENDENTE [wave 4 — coverage threshold] — dono: owner: numeric line and branch thresholds are not defined; they require the owner's decision before wave 4.

## 6. Acceptance gates

A demand closes only when every applicable gate passes. A `FAIL` returns to the executing owner as a new task with a fresh budget.

- **Adversarial verification (`AD-8`):** `tester-quality` validates the artifact in a fresh context using the artifact and its contract only. The generator is not the judge.
- **Quality gate:** coverage of identifiers, traceability of `RF-#`/`RN-#`/`CA-#`, and definition of done with evidence. An architectural deviation without an approved ADR blocks acceptance.
- **Design gate:** mandatory when the change has a visual surface; a fresh-context `designer` reviews a real screenshot, token audit and layout verification.
- **Security gate:** always executed at final delivery; `security-reviewer` audits the changed executable surface, or records `N/A` with evidence when only documentation changed.

## 7. Representative tests per layer

The following references were verified against the working tree; each is a real example of its layer.

| Layer | Reference | What it covers |
| :--- | :--- | :--- |
| Domain unit | `crates/rest-debug-core/src/debug.rs:55` | Inline `#[cfg(test)]` module in the core crate |
| Domain unit | `crates/rest-debug-core/src/error.rs:398` | Inline test module for the tagged error model |
| Integration | `crates/rest-debug-core/tests/wizard_first_run.rs:93` | `CA-001` — first run creates the documented tree |
| Integration | `crates/rest-debug-core/tests/setup_reentry.rs:88` | `CA-029` — wizard re-run/re-entry returns the stored binding without creating a second workspace or file |
| Integration | `crates/rest-debug-core/tests/interpolation.rs:36` | `CA-005` — a missing placeholder stays literal and is reported |
| Integration | `crates/rest-debug-core/tests/http_execution.rs:318` | `CA-012` — timeout reports an error and leaves no orphan task |
| Integration | `crates/rest-debug-core/tests/collection_persistence.rs:189` | `CA-011` — saving one collection rewrites only its own file |
| Browser e2e | `tests/e2e/smoke.spec.ts:124` | The application mounts with no Tauri runtime |
| Browser e2e | `tests/e2e/smoke.spec.ts:186` | Light, dark and system appearances are reachable and applied |

## 8. Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Test strategy created with the layer and ownership map, the `CA-#` and `req-0001 · RF/RN/CA` conventions, the evidence convention, the honest coverage state and the wave-4 CI proposal (issue #13). |
