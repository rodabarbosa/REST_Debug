---
type: quality-report
title: "Wave 2 acceptance verdict — T-025 — REST Client MVP"
description: "Independent acceptance verdict of wave 2 for T-025, recording the four acceptance binaries, their real command output and byte-level file-system effects, with executable coverage of every acceptance clause."
resource: "./2026-12-02-wave2-acceptance-verdict.md"
tags: [quality, wave-2, acceptance, T-025]

sources:
  - type: document
    label: "Executable contract"
    url: "../requirement/contract/contract-0001-rest-client-mvp.md"
  - type: document
    label: "Business requirement"
    url: "../requirement/req-0001-rest-client-mvp.md"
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

generated:
  by: "Opencode — tester-quality agent"
  timestamp: "2026-12-02T00:00:00Z"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "quality-2026-12-02-wave2-acceptance"
  title_pt: "Veredito de Aceitação — Onda 2 (T-025) — REST Client MVP"
  version: 1.0.0
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
  language_note: "The repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5)."
  source_req: "req-0001-rest-client-mvp.md"
  source_contract: "contract-0001-rest-client-mvp.md"
  wave: 2
---

# Wave 2 acceptance verdict — T-025

Date: 2026-12-02 · Owner: `tester-quality` · Contract: `contract-0001-rest-client-mvp.md` · Requirement: `req-0001`

## Verdict

**PASS.** All four wave 2 acceptance binaries exit 0. Every acceptance clause listed for T-025 has executable coverage against the public API, with real file-system effects asserted at byte level.

## Observation

Command (verbatim, from the workspace root):

```bash
for t in wizard_first_run workspace_session collection_persistence environment_variables; do echo "### $t"; cargo test -p rest-debug-core --test $t 2>&1 | tail -15; echo "EXIT=${PIPESTATUS[0]}"; done
```

Result:

| Binary | Output (last lines) | Exit |
| --- | --- | --- |
| `wizard_first_run` | `running 7 tests` … `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` | 0 |
| `workspace_session` | `running 2 tests` … `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s` | 0 |
| `collection_persistence` | `running 5 tests` … `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s` | 0 |
| `environment_variables` | `running 4 tests` … `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s` | 0 |

Supporting gates:

- `cargo fmt --all -- --check` → empty output, `FMT_EXIT=0`.
- `cargo clippy -p rest-debug-core --all-targets --all-features -- -D warnings` → `cargo clippy: No issues found`, `CLIPPY_EXIT=0`.
- Two unused-import warnings found in the first iteration were removed (`wizard_first_run.rs` and `workspace_session.rs`); the re-run above is clean.

## Clause coverage

| Clause | Status | Executable evidence |
| --- | --- | --- |
| CA-001 | Covered | `crates/rest-debug-core/tests/wizard_first_run.rs:93` (documented tree, exact `.gitignore` bytes, active workspace), `:129` (idempotency: before/after byte snapshots) |
| CA-010 | Covered | `crates/rest-debug-core/tests/wizard_first_run.rs:146`, `:164`, `:186`, `:207`, `:225` (five refused inputs; snapshots prove zero writes and zero `.tmp`) |
| CA-002 | Covered | `crates/rest-debug-core/tests/workspace_session.rs:97` (save → load byte-identical config; active workspace survives switch/reload; Alpha folder byte-identical after Beta is added) |
| CA-014 | Covered | `crates/rest-debug-core/tests/workspace_session.rs:164` (switching exposes only the selected workspace's collection/environment; sibling never leaks) |
| CA-011 | Covered | `crates/rest-debug-core/tests/collection_persistence.rs:189`, `:305`; `crates/rest-debug-core/tests/environment_variables.rs:100`, `:168` (one file rewritten, siblings byte-identical, no `.tmp`, unsafe stems refused) |
| CA-003 | Covered | `crates/rest-debug-core/tests/collection_persistence.rs:227` on-disk round-trip (identity, explicit `order`, disabled query parameter, four `BodyKind` values), plus wave 1 document-level cases at `:52` and `:111` |
| CA-004 | Covered | `crates/rest-debug-core/tests/environment_variables.rs:117`, `:148` (secret flag round-trip and `0o600` mode on Unix) |
| RN-005, RN-006, RN-007, RN-008, RN-010, RN-011, RN-012 | Covered | Same artifacts; RN-005/RN-006 at `workspace_session.rs:97`, RN-007 at `workspace_session.rs:164` / `collection_persistence.rs:305` / `environment_variables.rs:100`, RN-008/RN-010/RN-011 at `collection_persistence.rs:227`, RN-012 at `environment_variables.rs:117`/`:148` |

Adversarial checks held: byte snapshots instead of existence checks, assertions on the *absence* of writes on refusal, and assertions on the *absence* of `.tmp` residue after both success and failure. Each test uses a PID + atomic-counter data root removed on `Drop`; the binaries are parallel-safe.

## Gaps / pendências

- `⏳ PENDENTE [planner · matriz de cobertura] — dono: planner` — the coverage matrix rows for the clauses above are still marked `pendente`; `tester-quality` audits but does not edit `planning/**`. Evidence supplied here for reconciliation by `orchestrator`.
- `⏳ PENDENTE [wave 3 · delete path] — dono: implementer` — `delete_collection` / `delete_environment` (canonicalization and symlink/TOCTOU rejection from the wave 0 security gate) are not in wave 2 scope and therefore have no acceptance test yet. Non-blocking for T-025; the write-path refusal `is_safe_stem` is covered.
- `N/A` — no production source or documentation of behaviour changed in this task (test artifacts and this quality note only), so there is no code-behaviour documentation to synchronize from this change. T-026 (stored-format documentation) remains owned by `writer`.
