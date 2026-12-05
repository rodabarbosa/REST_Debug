# Plano 002 — Workspace, Collection and Workbench Expansion

- **Status:** APPROVED
- **Data:** 2026-12-05
- **Autor:** planner
- **Tipo:** Feature
- **Escopo:** `req-0002`..`req-0006` / `contract-0002`..`contract-0006` — workspace/Git setup wizard persistence, collection navigator with selected-endpoint persistence, collection variables with local sensitive override, simultaneous workbench with documentation side panel, and saved response examples.

> **Format:** the canonical 12-section layout of `skills/create-implementation-plan/SKILL.md` (*Plan Format*), written in English per the repository rule (`AGENTS.md:11` — all project documentation in English). The coverage matrix lives in **section 6** of this file (canonical location); `planning/002-workspace-collection-expansion.coverage-matrix.md` is a pointer to it, never a second copy of the table.
>
> **Traceability separator:** `·` (U+00B7) — `req-0004 · RF-016 · RN-034 · CA-021` (`AGENTS.md` §6.3).
>
> **Relationship to plan 001:** this is a **new plan**, not an edit of `planning/001-rest-client-mvp.md`. Plan 001 (REQ-0001 MVP, waves W0–W4) is complete; this plan consumes its baseline and adds five new requirement slices. Task IDs are `T-101`..`T-145`; risk IDs continue the global `RSK-` series at `RSK-06`..`RSK-21`.

---

## 1. Contexto e diagnóstico (Context and diagnosis)

### 1.1 Demand

The MVP delivered by plan 001 is complete. This plan implements the five approved follow-on requirements. All five executable contracts have `readiness_gate: "PASS"`, so implementation is unblocked and the plan turns the contracts into dependency-ordered tasks; it does not renegotiate their scope or acceptance criteria.

**Scope — IDs DEFINED by each requirement (these are the only coverage-scope IDs):**

| Requirement | Executable contract | Functional (RF) | Business rules (RN) | Acceptance (CA) | Risks (RSK) |
| --- | --- | --- | --- | --- | --- |
| REQ-0002 — Workspace / Git setup wizard | `contract-0002-workspace-collection-setup.md` | `RF-010`, `RF-011`, `RF-022` | `RN-023`, `RN-024`, `RN-025`, `RN-026`, `RN-027` | `CA-015`, `CA-016`, `CA-017`, `CA-029`, `CA-030`, `CA-031` | `RSK-06`, `RSK-07`, `RSK-18` |
| REQ-0003 — Collection navigator and endpoints | `contract-0003-collection-navigator-endpoints.md` | `RF-012`, `RF-013`, `RF-014` | `RN-028`, `RN-029`, `RN-030`, `RN-031`, `RN-032`, `RN-049` | `CA-018`, `CA-019`, `CA-020` | `RSK-08`, `RSK-09`, `RSK-10` |
| REQ-0004 — Collection variables | `contract-0004-collection-variables.md` | `RF-015`, `RF-016`, `RF-017` | `RN-033`, `RN-034`, `RN-035`, `RN-036`, `RN-037`, `RN-038` | `CA-021`, `CA-022`, `CA-023`, `CA-032`, `CA-033` | `RSK-11`, `RSK-12`, `RSK-19` (RSK-10 is a REQ-0003 cross-reference) |
| REQ-0005 — Workbench + documentation side panel | `contract-0005-workbench-documentation-sidepanel.md` | `RF-018`, `RF-019` | `RN-039`, `RN-040`, `RN-041`, `RN-042`, `RN-043`, `RN-052` | `CA-024`, `CA-025` | `RSK-13`, `RSK-14`, `RSK-21` |
| REQ-0006 — Saved response examples | `contract-0006-saved-response-examples.md` | `RF-020`, `RF-021` | `RN-044`, `RN-045`, `RN-046`, `RN-047`, `RN-048`, `RN-050`, `RN-051` | `CA-026`, `CA-027`, `CA-028`, `CA-034`, `CA-035` | `RSK-15`, `RSK-16`, `RSK-17`, `RSK-20` |

**Coverage totals:** `RF-010`..`RF-022` = 13 · `RN-023`..`RN-052` = 30 · `CA-015`..`CA-035` = 21 → **64 coverage rows**. The 16 `RSK-` IDs are tracked as risks in §7, **not** as coverage rows.

**Cross-reference rule:** every contract also cites REQ-0001 baseline IDs (`RF-001`..`RF-009`, `RN-001`..`RN-022`, `CA-001`..`CA-014`) as context or as already-satisfied preconditions. Those IDs belong to plan 001 and are **excluded** from this plan's coverage matrix; the coverage gate in §6.2 filters them out numerically before `comm -23`.

| Claim | Evidence |
| --- | --- |
| All five contracts carry `domain.readiness_gate: "PASS"` | `docs/requirement/contract/contract-0002-workspace-collection-setup.md`, `contract-0003-collection-navigator-endpoints.md`, `contract-0004-collection-variables.md`, `contract-0005-workbench-documentation-sidepanel.md`, `contract-0006-saved-response-examples.md` (verified by the `grep` in §12) |
| Business requirements `req-0002`..`req-0006` and their technical specs exist | `docs/requirement/req-0002-workspace-collection-setup.md` … `docs/requirement/req-0006-saved-response-examples.md`; `docs/requirement/spec/req-0002-*.spec` … `req-0006-*.spec` |
| New persisted fields are already recorded in the data dictionary | `docs/requirement/did/did-req-0001.md:90` (`selected_endpoint_id`), `:100`–`:102` (`documentation_panel`), `:181`, `:184`, `:191`–`:194` |
| The baseline persists without a schema-version bump; new fields use serde defaults | `docs/requirement/did/did-req-0001.md:263`–`:264`, `:289`; decision PD-201 in §2 |
| Architecture direction is fixed: vertical slices, Svelte → Tauri commands → Rust core, core never imports UI | `AGENTS.md:23`, `docs/architecture-tech-stack.md` |
| UI strings come from `en`/`pt`/`es`/`it` catalogs; colors come from semantic tokens | `AGENTS.md:12`, `:24`; `src/lib/i18n/{en,pt,es,it}.json`, `src/lib/theme/tokens.css` |
| The deterministic verification command set exists and is green on the current tree | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `npm run check`, `npm run build`, `npm run check:i18n`, `npm run check:tokens`, `npm run e2e` (plan 001 ledger; no new command is invented in this plan) |
| Plan 001 is complete for REQ-0001 (W0–W4 PASS) | `planning/001-rest-client-mvp.md` (Status `IN_PROGRESS` at authoring; all waves closed in its ledger `planning/001-rest-client-mvp.progress.md`) |

**Consequence:** the work is unblocked. Each wave below is gated by binary acceptance criteria already fixed in the contracts; the plan adds only ordering, ownership, file boundaries and the loop contract.

### 1.2 Current state of the repository (read-only verification, 2026-12-05)

| Claim | Evidence |
| --- | --- |
| Core modules that the new slices extend already exist | `crates/rest-debug-core/src/{collection,config,environment,git,http,interpolate,storage,wizard,workspace}.rs` |
| Tauri command surface exists in three files | `src-tauri/src/{commands,lib,state}.rs` |
| Existing UI components to be extended | `src/lib/components/{GitPanel,RequestEditor,ResponseViewer,Wizard,WorkspaceSwitcher}.svelte`, `src/App.svelte` |
| Adapter, store, i18n and token files exist | `src/lib/api/{adapter,index,mock-adapter,tauri-adapter}.ts`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/{en,es,it,pt}.json`, `src/lib/theme/tokens.css` |
| Existing e2e specs to be extended | `tests/e2e/{git,wizard,workspace}.spec.ts` (plus `debug-console`, `request`, `smoke`, `theme-i18n`, `helpers.ts`) |
| Components that do **not** exist yet and must be created | `CollectionNavigator.svelte`, `CollectionVariablesPanel.svelte`, `DocumentationPanel.svelte`, `WorkbenchHeader.svelte`, the saved-example component |
| New integration-test and e2e files listed in the contracts do not exist yet | `crates/rest-debug-core/tests/{setup_reentry,collection_variables_resolution,collection_variables_persistence,collection_variables_sensitive,saved_examples,saved_examples_masking}.rs`; `tests/e2e/{setup-persistence,navigator,collection-variables,workbench-simultaneous,workbench-doc-panel,saved-examples}.spec.ts` |
| The repository forbids restoring C++/Qt prototypes | repository `AGENTS.md` (*What this repository is*) |
| `main` is protected; delivery requires a topic branch and a PR | repository `AGENTS.md` (*Current state*) |

### 1.3 Proportional triage (AGENTS.md §2.4)

This is **L/XL** work (five features, more than 15 files, multi-wave). Required artifacts: this plan, a ledger owned by `orchestrator`, the coverage matrix in §6, five dependency-ordered waves, and **mandatory adversarial verification in fresh context (`AD-8`) per wave**. Every task carries a loop contract with `Budget: 5` for L/XL tasks (3 for M, 1–3 for S); the per-wave budget is 5 iterations. No `XS/S` shortcut is used.

### 1.4 Open items carried from the contracts (non-blocking)

None of the items below expands scope or changes an acceptance criterion. Each is a detail that the contracts leave implementation-defined; the named owner resolves it inside the already-approved boundary. They are recorded as canonical pendências and must be presented again at closure (`AGENTS.md` §3).

| ID | Pendência | Non-blocking rationale |
| --- | --- | --- |
| P-201 | `⏳ PENDENTE [specification] — dono: writer / architecture` — whether `RF-011` requires a new persisted field or can be derived from existing wizard/workspace state (REQ-0002) | `CA-015`..`CA-017` and `CA-029`..`CA-031` test observable behaviour, not the internal representation; either choice satisfies them. |
| P-202 | `⏳ PENDENTE [verification naming] — dono: implementer / tester-quality` — exact new test file and command names for the REQ-0003 navigator/selection checks | The contract fixes the assertions, not the file name; the candidate name in W2 is verified against the tree before use. |
| P-203 | `⏳ PENDENTE [persisted shape] — dono: writer / spec` — collection-variable field names/defaults and the exact local-sensitive-override shape; DID update (REQ-0004) | The behaviour (resolution, persistence, non-sharing of the override) is fixed by `RN-033`..`RN-038`; the serialized key spelling is an implementation detail. |
| P-204 | `⏳ PENDENTE [verification naming] — dono: implementer / tester-quality` — exact new test file names for REQ-0004 | Same rationale as P-202. |
| P-205 | `⏳ PENDENTE [specification] — dono: writer / spec` — persisted field names/defaults for saved examples and snapshots (REQ-0006) | `CA-026`..`CA-028`, `CA-034`, `CA-035` assert behaviour, not key spelling. |
| P-206 | `⏳ PENDENTE [specification] — dono: writer / spec` — maximum response body size value for `RN-051` | The rule (a bounded maximum exists and is configurable) is fixed; the concrete constant is implementation-defined. |
| P-207 | `⏳ PENDENTE [specification] — dono: designer / writer` — exact snapshot display layout and placement (REQ-0006) | The side-panel/workbench layout is already governed by REQ-0005 tokens and the Design Gate; placement is a design detail, not an acceptance criterion. |
| P-208 | `⏳ PENDENTE [specification] — dono: designer / writer` — response-only secret confirmation UI flow and copy (REQ-0006) | The security rule (do not persist a secret without confirmation) is fixed; the exact dialog copy is localizable via the i18n catalogs. |
| P-209 | `⏳ PENDENTE [specification] — dono: writer / spec` — default constant for `documentation_panel.width` (REQ-0005) | `docs/requirement/did/did-req-0001.md:102`, `:192` mark the default as implementation-defined; `open` defaults to `false` and is fixed. |
| P-210 | `⏳ PENDENTE [decision D3] — dono: writer / orchestrator` — REQ-0001 `RF-004`/`RN-007` (environment variables) revision after collection variables become the only variables | Deferred by an approved decision to a **future wave**; explicitly out of scope here, so it cannot block any current criterion. |

### 1.5 Owner boundaries (AD-205)

| Artifact | Owner |
| --- | --- |
| This plan, its §6 coverage matrix, and the coverage-matrix pointer file | `planner` (sole writer) |
| `planning/002-workspace-collection-expansion.progress.md` (ledger, evidence from executors) | `orchestrator` (created after approval; **not** created by this plan) |
| Production code and inline docs (`crates/**`, `src-tauri/**`, `src/**`) | `implementer` |
| Test artifacts (`crates/rest-debug-core/tests/**`, `tests/e2e/**`) and the quality report | `tester-quality` |
| Visual standard and Design Gate evidence | `designer` |
| Documentation (`docs/**`, `README.md`) and contract updates | `writer` |
| ADRs (`docs/decisions/**`) | `architecture` |

---

## 2. Decisões de arquitetura (Architecture decisions)

> **Identifier namespace.** `PD-###` identifiers are **plan-internal decision identifiers**, not ADR numbers. Plan 001 established `PD-001`..`PD-015`; this plan continues at `PD-201`. Governance identifiers (`AD-6`, `AD-8`, `AD-11b`, `AD-205`, `AD-219`) and ADRs keep their own namespaces.

| ID | Decision | Justification / evidence |
| --- | --- | --- |
| PD-201 | New TOML fields use `#[serde(default)]` on the existing REQ-0001 documents. **No `schema_version` bump.** Old files keep loading; absent fields take their defaults. | Locked decision; `docs/requirement/did/did-req-0001.md:263`–`:264`, `:289`; REQ-0001 baseline is the schema anchor. |
| PD-202 | Endpoint selection is persisted in `workspace.toml` as `selected_endpoint_id: Option<String>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`), restored on reopen, and **saved after every selection** — never batched. | Locked decision; `docs/requirement/did/did-req-0001.md:90`, `:181`, `:289`; `contract-0003` `RF-012`/`RN-031`/`CA-018`. |
| PD-203 | Terminology: an **endpoint** is a relative path (e.g. `/orders`); the **base address** is the root URL (`{{base_url}}`). UI labels, i18n keys and tests use these terms consistently. | Locked decision; contracts REQ-0003/REQ-0004. |
| PD-204 | The documentation side panel is a read-only view of the **existing** `description` field on workspace/collection/request. **No new description field** is added. | Locked decision; `contract-0005`; `docs/requirement/did/did-req-0001.md:263`. |
| PD-205 | Panel state is persisted in `workspace.toml` as `documentation_panel: { open: bool, width: u32 }` with serde defaults (`open` → `false`); absent table means closed. | Locked decision; `docs/requirement/did/did-req-0001.md:100`–`:102`, `:184`, `:191`–`:194`, `:287`. |
| PD-206 | Security C6 / `RSK-18`: `remote_url` **must not** contain embedded credentials. Reject such values before writing to `workspace.toml`; guide the user to credential helpers or SSH keys. | Locked decision; `contract-0002` `RSK-18`; repository `AGENTS.md` (secrets rule). |
| PD-207 | Collection variables are the only variables in this scope. Revision of REQ-0001 `RF-004`/`RN-007` (environment variables) is deferred to a future wave. | Locked decision D3; P-210 in §1.4. |
| PD-208 | Vertical slices remain the unit of change; each new feature owns its model in the core, its Tauri command(s) in the shell and its component(s) in the UI. Dependency direction stays Svelte → Tauri commands → Rust core; the core never imports the UI. | `AGENTS.md:23`; plan 001 `PD-003`; `docs/architecture-tech-stack.md`. |
| PD-209 | The deterministic verification set is exactly the eight commands listed in §1.1 plus the per-CA commands fixed by the contracts. No new command is invented by this plan. | Every listed command exists and is green on the current tree; `AGENTS.md` (*Verification*). |
| PD-210 | Every UI string goes into the four i18n catalogs; every color goes through semantic tokens. REQ-0005's strict-JSON i18n exception is recorded in its contract row, not with an inline tag. | `AGENTS.md:12`, `:24`; `contract-0005`. |
| PD-211 | The plan is in English with the canonical 12-section layout; the matrix lives in §6 and the sibling `*.coverage-matrix.md` is a pointer only. | `AGENTS.md:11`; `SKILL.md` §*Coverage / Traceability Matrix* ("do not duplicate the format elsewhere"). |

### 2.1 Plan decision → ADR mapping

| Plan decision | Subject | ADR (by subject) |
| --- | --- | --- |
| PD-201, PD-202, PD-205 | TOML persistence and serde defaults | `docs/decisions/0002-toml-persistence.md` |
| PD-206 | Secret hygiene in stored remote URLs | `docs/decisions/0004-desktop-shell-security-model.md` |
| PD-208 | Vertical slices and dependency direction | `docs/decisions/0001-vertical-slice-organisation.md` |
| PD-204 | Read-only display of an existing model field | — (no ADR of the current series covers this subject) |
| PD-203, PD-207, PD-209, PD-210, PD-211 | Terminology, scope deferral, verification set, i18n/tokens, plan governance | — (no ADR; recorded here and in the contracts) |

**Basis note:** the ADR series is owned by `architecture` (`AGENTS.md` §1). If a new ADR is required by a wave, it is a delegated task, not a silent edit of this plan.

---

## 3. Escopo (Scope)

### 3.1 In scope

- **REQ-0002:** guided first-run wizard, setup re-entry, workspace/Git settings persistence, credential-free `remote_url` validation (`RF-010`, `RF-011`, `RF-022`; `RN-023`..`RN-027`; `CA-015`, `CA-016`, `CA-017`, `CA-029`, `CA-030`, `CA-031`).
- **REQ-0003:** collection/endpoint navigator, endpoint identity and ordering, `selected_endpoint_id` save-on-selection and reopen restore, invalid-input handling (`RF-012`..`RF-014`; `RN-028`..`RN-032`, `RN-049`; `CA-018`, `CA-019`, `CA-020`).
- **REQ-0004:** collection variables, `{{VAR}}` resolution in requests, local sensitive override that is never shared (`RF-015`..`RF-017`; `RN-033`..`RN-038`; `CA-021`, `CA-022`, `CA-023`, `CA-032`, `CA-033`).
- **REQ-0005:** simultaneous workbench and documentation side panel, read-only `description` display, persisted panel state (`RF-018`, `RF-019`; `RN-039`..`RN-043`, `RN-052`; `CA-024`, `CA-025`).
- **REQ-0006:** saving responses as examples, masking, snapshot display, bounded maximum body size (`RF-020`, `RF-021`; `RN-044`..`RN-048`, `RN-050`, `RN-051`; `CA-026`, `CA-027`, `CA-028`, `CA-034`, `CA-035`).

### 3.2 Out of scope

- Everything in plan 001 / REQ-0001 (already delivered), including its 45 coverage IDs used here only as cross-references.
- Revision of REQ-0001 `RF-004`/`RN-007` (environment variables) — deferred by decision D3 (P-210).
- gRPC, SOAP/WSDL, OpenAPI import, request history, cookie jar, authentication helpers, template generation, packaging and release (repository `AGENTS.md`, plan 001 §3.2).
- Reintroducing any C++/Qt prototype file (repository `AGENTS.md`).

### 3.3 Explicit non-goals for this plan

- No new external dependency; no new verification command; no schema-version bump.
- No new persisted description field for the documentation panel.
- No change to `planning/001-*`, `docs/**` requirements/contracts/specs, or the ledger (owned by `orchestrator`). Documentation synchronization is a `writer` task executed **after** this plan is approved, not by this plan.
- Anything discovered outside this boundary becomes a new task with a plan update, never a silent expansion (`AGENTS.md` §2.2).

---

## 4. Grafo de dependências (Dependency graph)

### 4.1 Wave chain (fixed, dependency-ordered)

```
W1 REQ-0002 wizard/Git persistence ──► W2 REQ-0003 navigator/selection
   ──► W3 REQ-0004 variables ──► W4 REQ-0005 workbench/doc panel
   ──► W5 REQ-0006 saved response examples
```

**Rationale:** W1 establishes the workspace tools and the credential-safe Git path that every later wave reads; W2 needs the persisted workspace document to add `selected_endpoint_id` and needs a collection before variables can attach to it; W3 needs the navigator to expose where variables are edited and the request path for `{{VAR}}` resolution; W4 needs collections/requests for the read-only `description` display and the workbench layout; W5 needs the workbench response surface and the variable masking/interpolation helpers from W3.

### 4.2 Task-level graph

```
── W1 ─────────────────────────────────────────────────────────────────────────
T-101 ──► T-102 ──► T-103 ──► T-104 ──► T-105 ──► T-106
                      ▲
                      └── (Design Gate T-105 is fresh-context, after T-103)

── W2 ─────────────────────────────────────────────────────────────────────────
T-102 ──► T-110 ──► T-111 ──► T-112 ──► T-113 ──► T-114 ──► T-115

── W3 ─────────────────────────────────────────────────────────────────────────
T-111 ──► T-120 ──► T-121 ──► T-122 ──► T-123 ──► T-124 ──► T-125

── W4 ─────────────────────────────────────────────────────────────────────────
T-121 ──► T-130 ──► T-131 ──► T-132 ──► T-133 ──► T-134 ──► T-135

── W5 ─────────────────────────────────────────────────────────────────────────
T-123 ──► T-132 ──► T-140 ──► T-141 ──► T-142 ──► T-143 ──► T-144 ──► T-145
```

**Single cross-wave edge:** W5 additionally depends on the response viewer and workbench layout from W4 (`T-132`) and on variable resolution/masking from W3 (`T-123`). Every other task in wave *N* depends only on waves ≤ *N*. Wave-ordering rule satisfied.

### 4.3 Parallelizable independent pairs

| Pair | Condition | Disjoint surface |
| --- | --- | --- |
| `T-101` ∥ `T-102` (core model vs. persistence + shell commands) | sequential in practice: same `implementer` owner | `crates/rest-debug-core/src/wizard.rs` vs. `workspace.rs`/`storage.rs`/`src-tauri/src/*` |
| `T-104` ∥ `T-105` (tests vs. Design Gate) | Design Gate must use a fresh context and must not be in the implementer's commit | `crates/rest-debug-core/tests/**` + `tests/e2e/**` vs. `temp/revisao-visual-*/` |
| `T-110` ∥ `T-120` | only if dispatched in parallel by `orchestrator` with distinct owners | different core modules (`collection.rs`/`workspace.rs` vs. variable resolution helpers) |
| `T-134` ∥ `T-135` (Design Gate vs. writer docs sync) | Design Gate evidence must precede writer's final sync | `temp/revisao-visual-*/` vs. `docs/**` |

No parallelism is claimed without distinct owners and disjoint files (`AGENTS.md` §1).

---

## 5. Ondas e tarefas (Waves and tasks)

**Global DoD (every task, `AGENTS.md` §7, `skills/create-implementation-plan/gates.md`):**

1. The task's observation command runs **verbatim**; its real trimmed output plus exit status is recorded in the ledger `## Evidence` — never paraphrased.
2. Every source artifact in §6 carries `req-000{2..6} · <RF/RN/CA IDs>` (`AGENTS.md` §6.3), enforced by the Traceability Gate. REQ-0005's strict-JSON i18n exception is recorded in the contract row instead of an inline tag.
3. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `npm run check`, `npm run build`, `npm run check:i18n`, `npm run check:tokens` stay green; `npm run e2e` stays green once the new specs land.
4. Documentation describing changed behaviour is synchronized in the same delivery cycle by `writer` (T-106, T-115, T-125, T-135, T-145) — repository `AGENTS.md:26`.
5. No task closes without a `PASS` observation, a recorded stop rule and an unexceeded budget (Loop Gate).
6. A task never edits a test to make a check pass; test artifacts belong to `tester-quality` (ADR-0009).

**Global wave exit — six concurrent `PASS` (`AGENTS.md` §2.3):**

| Gate | Deterministic observation | Owner |
| --- | --- | --- |
| Coverage (AD-11b) | §6.2 recipe: `comm -23` output empty after filtering baseline IDs | `tester-quality` (audits, never edits) |
| Traceability (§6.3) | §6.2 recipe: no existing source file lacking a `req-[0-9]{4}` tag | `tester-quality` |
| Adversarial `AD-8` | fresh context, `ARTIFACT + CONTRACT only`, Doubt-Driven lens; issues only; each divergence becomes a new `T-###` fix task | `tester-quality` |
| Contract observation | every CA command of the wave exits 0 with the expected output | `tester-quality` |
| Design Gate | screenshot under `temp/revisao-visual-<AAAAMMDD>-<slug>/` **shown in the AD-6**, Standardization Constants Audit with `file:line` + token proof, Playwright overlap/clipping/`getComputedStyle` per viewport | `designer` (fresh context) |
| Final security gate | M/L/XL → `security-reviewer` with the `security-audit` skill (OWASP Web + LLM); `FAIL` returns to execution as a task with ID | `security-reviewer` |

**Gate recipes:** `skills/create-implementation-plan/gates.md` (Coverage, Traceability, Loop Gate, `AD-8`, Design Gate, security). **DoD with evidence:** `command → output` + exit status or `file:line` in the ledger `## Evidence` (AD-7). A gate with no applicable surface records `N/A` **with evidence**, never a silent skip.

**Per-wave entry condition:** the previous wave's six gates are `PASS`; the ledger `## Estado atual` is at the previous wave's closure; no unresolved blocking uncertainty exists.

### Onda 1 — REQ-0002: workspace/Git setup wizard persistence (foundation)

**Entry condition:** Spec Readiness Gate `PASS` on `contract-0002`; plan 001 baseline complete; working branch is a topic branch (repository `AGENTS.md`).

**Wave contract (AD-219):** Goal: wizard first run, setup re-entry, workspace persistence and credential-safe Git settings satisfy `CA-015`, `CA-016`, `CA-017`, `CA-029`, `CA-030`, `CA-031` · State: `planning/002-workspace-collection-expansion.progress.md` → `## Estado atual` (created by `orchestrator`) · Action boundary: `crates/rest-debug-core/src/{wizard,workspace,git,storage,config}.rs`, `crates/rest-debug-core/tests/{wizard_first_run,workspace_session,setup_reentry,git_operations}.rs`, `src-tauri/src/{commands,state,lib}.rs`, `src/lib/components/{Wizard,WorkspaceSwitcher,GitPanel,WorkbenchHeader}.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`, `src/lib/theme/tokens.css`, `tests/e2e/{wizard,workspace,git,setup-persistence}.spec.ts` · Observation: all six wave CA commands + the eight global commands → exit 0 · Stop: PASS | budget exhausted | same failure twice without evidence delta | human block | scope beyond boundary · Budget: **5 iterations per wave** (L/XL tasks 5, M 3, S 2) · Evidence: ledger `## Evidence` (`command → output` + exit status).

- [ ] **T-101 [P · L · implementer] — Wizard first-run and setup re-entry domain**
  - **Description:** extend `crates/rest-debug-core/src/wizard.rs` with the first-run state machine (data-folder choice, optional Git step, registered addresses, first workspace) and idempotent setup re-entry. Tags: `req-0002 · RF-010 · RN-023 · CA-015`; `req-0002 · RF-011 · RN-024 · CA-017`; `req-0002 · CA-029`.
  - **Acceptance criteria (binary):** rerunning setup does not duplicate the workspace; an incomplete first run is resumable; no persisted field is invented for `RF-011` until P-201 is resolved — observable behavior is the criterion.
  - **Verification:** `cargo test -p rest-debug-core --test wizard_first_run` → exit 0 · `cargo test -p rest-debug-core --test setup_reentry` → exit 0.
  - **Dependencies:** — (plan 001 baseline).
  - **Probable files:** `crates/rest-debug-core/src/wizard.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 8 · tokens 60000.
  - **Loop contract:** Goal: wizard and re-entry behavior pass · State: wizard.rs holds MVP-only behavior · Action boundary: `crates/rest-debug-core/src/wizard.rs` · Observation: `cargo test -p rest-debug-core --test wizard_first_run && cargo test -p rest-debug-core --test setup_reentry` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-102 [P · L · implementer] — Workspace/Git persistence, credential-safe remote URL and shell commands**
  - **Description:** extend `workspace.rs`, `storage.rs`, `config.rs`, `git.rs` and `src-tauri/src/{commands,state,lib}.rs` with workspace add/list/switch, active-workspace restore, Git settings, and **rejection of `remote_url` with embedded credentials before writing** (`PD-206`, `RSK-18`).
  - **Acceptance criteria (binary):** active workspace survives reopen; a URL containing `user:password@` is rejected before any write; shell commands report structured errors.
  - **Verification:** `cargo test -p rest-debug-core --test workspace_session` → exit 0 · `cargo test -p rest-debug-core --test git_operations` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-101.
  - **Probable files:** `crates/rest-debug-core/src/{workspace,storage,config,git}.rs`, `src-tauri/src/{commands,state,lib}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 10 · tokens 75000.
  - **Loop contract:** Goal: workspace/Git settings persist and no credential leaks into `workspace.toml` · State: MVP persistence only · Action boundary: core persistence modules + `src-tauri/src/*` · Observation: the two targeted cargo tests + clippy → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-103 [P · L · implementer] — Wizard, workspace switcher, Git panel and workbench header UI**
  - **Description:** create/alter `Wizard.svelte`, `WorkspaceSwitcher.svelte`, `GitPanel.svelte`, `WorkbenchHeader.svelte`; wire `src/lib/api/{adapter,tauri-adapter,mock-adapter}.ts`, `src/lib/stores/app.svelte.ts`, four i18n catalogs and semantic tokens. All user-facing strings in catalogs (`PD-210`).
  - **Acceptance criteria (binary):** the four surfaces render against the mock adapter in a plain browser; no inline user-facing string and no raw color literal.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0 · `npm run check:i18n` → exit 0 · `npm run check:tokens` → exit 0.
  - **Dependencies:** T-102.
  - **Probable files:** `src/lib/components/{Wizard,WorkspaceSwitcher,GitPanel,WorkbenchHeader}.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`, `src/lib/theme/tokens.css`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 10 · tokens 70000.
  - **Loop contract:** Goal: four wired UI surfaces with catalog strings and tokens · State: MVP components only · Action boundary: listed `src/**` files · Observation: four npm commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-104 [P · L · tester-quality] — Acceptance tests and adversarial verification for W1**
  - **Description:** author/extend `crates/rest-debug-core/tests/{wizard_first_run,workspace_session,setup_reentry,git_operations}.rs` and `tests/e2e/{wizard,workspace,git,setup-persistence}.spec.ts` for `CA-015`, `CA-016`, `CA-017`, `CA-029`, `CA-030`, `CA-031`; then run fresh-context `AD-8` against `contract-0002` (Doubt-Driven lens, issues only). Ownership is exclusive (`ADR-0009`).
  - **Acceptance criteria (binary):** all six CA commands exit 0; every AD-8 divergence becomes a new `T-###` task, never a silent fix.
  - **Verification:** the six CA commands of REQ-0002 (§6.2 rows) → exit 0 · `npm run e2e` → exit 0.
  - **Dependencies:** T-103.
  - **Probable files:** `crates/rest-debug-core/tests/{wizard_first_run,workspace_session,setup_reentry,git_operations}.rs`, `tests/e2e/{wizard,workspace,git,setup-persistence}.spec.ts`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 8 · tokens 60000.
  - **Loop contract:** Goal: six CA commands green + AD-8 report · State: no W1 tests yet · Action boundary: listed test files only · Observation: six CA commands + `npm run e2e` → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-105 [P · M · designer] — Design Gate W1 (fresh context)**
  - **Description:** audit the four visual surfaces with fresh context (`AD-8`): real screenshots under `temp/revisao-visual-<AAAAMMDD>-w1-wizard/`, Standardization Constants Audit with `file:line`, and Playwright overlap/clipping/`getComputedStyle` checks per viewport. The implementing agent is not the judge.
  - **Acceptance criteria (binary):** all three evidence types present in the AD-6, screenshot displayed (path alone is not evidence); zero untokened colors or layout defects.
  - **Verification:** `npm run check:tokens` → exit 0 · screenshot + audit table + viewport report attached to the AD-6.
  - **Dependencies:** T-103.
  - **Probable files:** `temp/revisao-visual-<AAAAMMDD>-w1-wizard/` (evidence only, no production code).
  - **Agent:** `designer` · **Estimates:** effort_hours 3 · tokens 20000.
  - **Loop contract:** Goal: Design Gate PASS with three evidence types · State: UI implemented, not audited · Action boundary: evidence directory only · Observation: token check + screenshots + viewport report · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: AD-6 screenshots + ledger `## Evidence`.

- [ ] **T-106 [P · S · writer] — Documentation synchronization W1**
  - **Description:** synchronize `README.md`, `docs/architecture-tech-stack.md` and the DID with the wizard/workspace/Git behavior; close P-201 only if the specification decision is actually recorded.
  - **Acceptance criteria (binary):** `grep -rn "remote_url" docs/` matches the credential rule; P-201 remains open if unresolved.
  - **Verification:** `grep -rn "remote_url" docs/requirement/` → match · `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → exit 0.
  - **Dependencies:** T-104, T-105.
  - **Probable files:** `README.md`, `docs/architecture-tech-stack.md`, `docs/requirement/did/did-req-0001.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: docs match W1 behavior · State: docs describe MVP only · Action boundary: `docs/**`, `README.md` · Observation: two grep/validate commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 2 · Evidence: ledger `## Evidence`.

**Wave 1 closing observation:** all six REQ-0002 CA commands + the eight global commands → exit 0, plus the six concurrent wave-exit gates.

### Onda 2 — REQ-0003: collection navigator and selected-endpoint persistence

**Entry condition:** W1 six gates PASS.

**Wave contract (AD-219):** Goal: navigator, endpoints and `selected_endpoint_id` save-on-selection satisfy `CA-018`, `CA-019`, `CA-020` · State: ledger at W1 closure · Action boundary: `crates/rest-debug-core/src/{collection,workspace,storage,interpolate}.rs`, `src-tauri/src/{commands,state,lib}.rs`, `src/lib/components/{CollectionNavigator,RequestEditor}.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`, `crates/rest-debug-core/tests/{collection_persistence,workspace_session}.rs`, `tests/e2e/{navigator,workspace}.spec.ts` · Observation: three CA commands + eight global commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block | scope beyond boundary · Budget: **5 iterations per wave** · Evidence: ledger `## Evidence`.

- [ ] **T-110 [P · L · implementer] — Collection/endpoint domain and navigator rules**
  - **Description:** extend `collection.rs`, `interpolate.rs` and `workspace.rs` with endpoint identity (relative path per `PD-203`), deterministic ordering and invalid-input rejection. Tags: `req-0003 · RF-012 · RN-028 · CA-018`; `req-0003 · RF-013 · RN-029`; `req-0003 · RF-014 · RN-030 · CA-020`.
  - **Acceptance criteria (binary):** endpoints are relative paths; order is stable across reopen; invalid input produces a structured error.
  - **Verification:** `cargo test -p rest-debug-core --test workspace_session` → exit 0 · `cargo test -p rest-debug-core --test collection_persistence` → exit 0.
  - **Dependencies:** T-102.
  - **Probable files:** `crates/rest-debug-core/src/{collection,workspace,interpolate}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 8 · tokens 60000.
  - **Loop contract:** Goal: navigator domain rules pass · State: MVP collection model only · Action boundary: listed core modules · Observation: two targeted cargo tests → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-111 [P · M · implementer] — Save-on-selection persistence and shell commands**
  - **Description:** add `selected_endpoint_id: Option<String>` with `#[serde(default, skip_serializing_if = "Option::is_none")]` to `WorkspaceDoc`, save after **every** selection (not batched), restore on reopen (`PD-202`), and expose it through `src-tauri/src/{commands,state,lib}.rs`.
  - **Acceptance criteria (binary):** selecting endpoint B after A writes B immediately; reopening restores B; absence of the field restores none.
  - **Verification:** `cargo test -p rest-debug-core --test workspace_session` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-110.
  - **Probable files:** `crates/rest-debug-core/src/{workspace,storage}.rs`, `src-tauri/src/{commands,state,lib}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 6 · tokens 45000.
  - **Loop contract:** Goal: selection persisted on each change and restored · State: no selection field · Action boundary: listed core + shell files · Observation: workspace_session test + clippy → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: ledger `## Evidence`.

- [ ] **T-112 [P · L · implementer] — Collection navigator UI and endpoint selection**
  - **Description:** create `CollectionNavigator.svelte` and wire it into `RequestEditor.svelte`, the adapter, store and four i18n catalogs; use `endpoint`/`base address` wording per `PD-203`.
  - **Acceptance criteria (binary):** navigator renders in the browser against the mock adapter; selection calls the adapter immediately; all strings are catalog keys.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0 · `npm run check:i18n` → exit 0.
  - **Dependencies:** T-111.
  - **Probable files:** `src/lib/components/{CollectionNavigator,RequestEditor}.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 8 · tokens 55000.
  - **Loop contract:** Goal: navigator wired and type-checked · State: no navigator component · Action boundary: listed `src/**` files · Observation: three npm commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-113 [P · L · tester-quality] — Acceptance tests and adversarial verification for W2**
  - **Description:** extend `crates/rest-debug-core/tests/{collection_persistence,workspace_session}.rs` with navigator and selection cases (exact new test-file name remains P-202) and `tests/e2e/{navigator,workspace}.spec.ts`; run fresh-context `AD-8` against `contract-0003`.
  - **Acceptance criteria (binary):** `CA-018`..`CA-020` commands exit 0; AD-8 divergences become fix tasks with IDs.
  - **Verification:** `cargo test -p rest-debug-core --test workspace_session` → exit 0 · `cargo test -p rest-debug-core --test collection_persistence` → exit 0 · `npm run e2e -- tests/e2e/navigator.spec.ts` → exit 0.
  - **Dependencies:** T-112.
  - **Probable files:** `crates/rest-debug-core/tests/{collection_persistence,workspace_session}.rs`, `tests/e2e/{navigator,workspace}.spec.ts`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 7 · tokens 50000.
  - **Loop contract:** Goal: three CA commands green + AD-8 report · State: no W2 tests · Action boundary: listed test files · Observation: three commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-114 [P · M · designer] — Design Gate W2 (fresh context)**
  - **Description:** audit the navigator and endpoint-selection UI under `temp/revisao-visual-<AAAAMMDD>-w2-navigator/` with screenshots, token audit and per-viewport Playwright checks.
  - **Acceptance criteria (binary):** three evidence types in AD-6 with screenshot displayed; no overlap/clipping/off-token value.
  - **Verification:** `npm run check:tokens` → exit 0 · screenshot + audit + viewport report attached.
  - **Dependencies:** T-112.
  - **Probable files:** `temp/revisao-visual-<AAAAMMDD>-w2-navigator/`.
  - **Agent:** `designer` · **Estimates:** effort_hours 3 · tokens 20000.
  - **Loop contract:** Goal: Design Gate PASS · State: navigator implemented · Action boundary: evidence directory · Observation: token check + screenshot + viewport report · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: AD-6 + ledger `## Evidence`.

- [ ] **T-115 [P · S · writer] — Documentation synchronization W2**
  - **Description:** record the save-on-selection behavior in `docs/architecture-tech-stack.md` and confirm the DID entry at `docs/requirement/did/did-req-0001.md:90` matches the implementation.
  - **Acceptance criteria (binary):** grep finds `selected_endpoint_id` in both the DID and the architecture doc.
  - **Verification:** `grep -rn "selected_endpoint_id" docs/requirement/did/ docs/architecture-tech-stack.md` → match · `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → exit 0.
  - **Dependencies:** T-113, T-114.
  - **Probable files:** `docs/architecture-tech-stack.md`, `docs/requirement/did/did-req-0001.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: docs match W2 behavior · State: docs record the field as planned · Action boundary: `docs/**` · Observation: two commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 2 · Evidence: ledger `## Evidence`.

**Wave 2 closing observation:** three REQ-0003 CA commands + eight global commands → exit 0, plus six wave-exit gates.

### Onda 3 — REQ-0004: collection variables and local sensitive override

**Entry condition:** W2 six gates PASS.

**Wave contract (AD-219):** Goal: variables, resolution and non-shared local sensitive override satisfy `CA-021`, `CA-022`, `CA-023`, `CA-032`, `CA-033` · State: ledger at W2 closure · Action boundary: `crates/rest-debug-core/src/{collection,storage,interpolate,http,environment}.rs`, `src-tauri/src/{commands,lib}.rs`, `src/lib/components/CollectionVariablesPanel.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`, `crates/rest-debug-core/tests/collection_variables_*.rs`, `tests/e2e/collection-variables.spec.ts` · Observation: five CA commands + eight global commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block | scope beyond boundary · Budget: **5 iterations per wave** · Evidence: ledger `## Evidence`.

- [ ] **T-120 [P · L · implementer] — Collection variable domain and `{{VAR}}` resolution**
  - **Description:** extend `collection.rs`, `interpolate.rs`, `http.rs` and review `environment.rs` so collection variables apply to URL, parameters, headers and body; unresolved placeholders remain literal and are reported. Tags: `req-0004 · RF-015 · RN-033`; `req-0004 · RF-016 · RN-034 · CA-021`; `req-0004 · CA-023`.
  - **Acceptance criteria (binary):** a variable defined in the collection resolves in all four request parts; an undefined `{{VAR}}` stays literal and is reported.
  - **Verification:** `cargo test -p rest-debug-core --test collection_variables_resolution` → exit 0.
  - **Dependencies:** T-111.
  - **Probable files:** `crates/rest-debug-core/src/{collection,interpolate,http,environment}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 9 · tokens 65000.
  - **Loop contract:** Goal: resolution rules pass · State: interpolation supports the MVP variable set only · Action boundary: listed core modules · Observation: resolution test → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-121 [P · L · implementer] — Variable persistence, local sensitive override and shell commands**
  - **Description:** persist collection variables with serde defaults (`PD-201`), implement the machine-local sensitive override that is never committed (`RSK-19`; exact shape is P-203), and expose it through `src-tauri/src/{commands,lib}.rs`.
  - **Acceptance criteria (binary):** variables survive reopen; a sensitive override is written only to the ignored local file; a committed collection contains no overridden secret.
  - **Verification:** `cargo test -p rest-debug-core --test collection_variables_persistence` → exit 0 · `cargo test -p rest-debug-core --test collection_variables_sensitive` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-120.
  - **Probable files:** `crates/rest-debug-core/src/{collection,storage}.rs`, `src-tauri/src/{commands,lib}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 9 · tokens 65000.
  - **Loop contract:** Goal: variables persist and secrets stay local · State: no variable persistence · Action boundary: listed core + shell files · Observation: two targeted tests + clippy → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-122 [P · L · implementer] — Collection variables panel UI**
  - **Description:** create `CollectionVariablesPanel.svelte`, wire it into the navigator/store/adapters and the four catalogs; mark sensitive values with a dedicated token-based control; no inline strings.
  - **Acceptance criteria (binary):** variables are editable in the browser; a sensitive value is visibly distinguished; all strings are catalog keys.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0 · `npm run check:i18n` → exit 0 · `npm run check:tokens` → exit 0.
  - **Dependencies:** T-121.
  - **Probable files:** `src/lib/components/CollectionVariablesPanel.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 8 · tokens 55000.
  - **Loop contract:** Goal: variables panel wired · State: no panel component · Action boundary: listed `src/**` files · Observation: four npm commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-123 [P · L · tester-quality] — Acceptance tests and adversarial verification for W3**
  - **Description:** author `crates/rest-debug-core/tests/{collection_variables_resolution,collection_variables_persistence,collection_variables_sensitive}.rs` (exact names remain P-204) and `tests/e2e/collection-variables.spec.ts`; run fresh-context `AD-8` against `contract-0004`, including a check that the override is absent from the shared file.
  - **Acceptance criteria (binary):** five CA commands exit 0; AD-8 divergences become fix tasks with IDs.
  - **Verification:** `cargo test -p rest-debug-core --test collection_variables_resolution` → exit 0 · `... --test collection_variables_persistence` → exit 0 · `... --test collection_variables_sensitive` → exit 0 · `npm run e2e -- tests/e2e/collection-variables.spec.ts` → exit 0.
  - **Dependencies:** T-122.
  - **Probable files:** `crates/rest-debug-core/tests/collection_variables_*.rs`, `tests/e2e/collection-variables.spec.ts`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 8 · tokens 60000.
  - **Loop contract:** Goal: five CA commands green + AD-8 report · State: no W3 tests · Action boundary: listed test files · Observation: four commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-124 [P · M · designer] — Design Gate W3 (fresh context)**
  - **Description:** audit the variables panel under `temp/revisao-visual-<AAAAMMDD>-w3-variables/` with screenshots, token audit and per-viewport Playwright checks; verify sensitive-value affordance is distinguishable without relying on color alone.
  - **Acceptance criteria (binary):** three evidence types in AD-6 with screenshot displayed; no untokened value or layout defect.
  - **Verification:** `npm run check:tokens` → exit 0 · screenshot + audit + viewport report attached.
  - **Dependencies:** T-122.
  - **Probable files:** `temp/revisao-visual-<AAAAMMDD>-w3-variables/`.
  - **Agent:** `designer` · **Estimates:** effort_hours 3 · tokens 20000.
  - **Loop contract:** Goal: Design Gate PASS · State: panel implemented · Action boundary: evidence directory · Observation: token check + screenshot + viewport report · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: AD-6 + ledger `## Evidence`.

- [ ] **T-125 [P · S · writer] — Documentation synchronization W3**
  - **Description:** document variable resolution and the local override in `docs/architecture-tech-stack.md` and update the DID with the resolved persisted shape (closing P-203 only when actually resolved).
  - **Acceptance criteria (binary):** grep finds the override in docs; P-204 remains open if naming is unresolved.
  - **Verification:** `grep -rn "sensitive override\|local override" docs/` → match · `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → exit 0.
  - **Dependencies:** T-123, T-124.
  - **Probable files:** `docs/architecture-tech-stack.md`, `docs/requirement/did/did-req-0001.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: docs match W3 behavior · State: docs predate variables · Action boundary: `docs/**` · Observation: two commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 2 · Evidence: ledger `## Evidence`.

**Wave 3 closing observation:** five REQ-0004 CA commands + eight global commands → exit 0, plus six wave-exit gates.

### Onda 4 — REQ-0005: simultaneous workbench and documentation side panel (UI wave)

**Entry condition:** W3 six gates PASS.

**Wave contract (AD-219):** Goal: workbench, simultaneous request/response/panel layout and read-only documentation display satisfy `CA-024`, `CA-025` · State: ledger at W3 closure · Action boundary: `crates/rest-debug-core/src/workspace.rs`, `src-tauri/src/{commands,lib}.rs`, `src/App.svelte`, `src/lib/components/{RequestEditor,ResponseViewer,DocumentationPanel}.svelte`, `src/lib/stores/app.svelte.ts`, `src/lib/api/*`, `src/lib/i18n/*.json`, `src/lib/theme/tokens.css`, `tests/e2e/{workbench-simultaneous,workbench-doc-panel}.spec.ts` · Observation: two CA commands + eight global commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block | scope beyond boundary · Budget: **5 iterations per wave** · Evidence: ledger `## Evidence`.

- [ ] **T-130 [P · M · implementer] — Documentation-panel persistence and read-only description model**
  - **Description:** add `documentation_panel: { open: bool, width: u32 }` to `WorkspaceDoc` with `#[serde(default)]` (`PD-205`; default width remains P-209), and expose a read-only description projection from workspace/collection/request — **no new description field** (`PD-204`).
  - **Acceptance criteria (binary):** an old `workspace.toml` without the table still loads with `open = false`; description text comes from the existing field only.
  - **Verification:** `cargo test -p rest-debug-core --test workspace_session` → exit 0 · `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0.
  - **Dependencies:** T-121.
  - **Probable files:** `crates/rest-debug-core/src/workspace.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 5 · tokens 40000.
  - **Loop contract:** Goal: panel state persists with serde defaults · State: no panel field · Action boundary: `crates/rest-debug-core/src/workspace.rs` · Observation: workspace_session test + clippy → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: ledger `## Evidence`.

- [ ] **T-131 [P · M · implementer] — Shell commands for panel state**
  - **Description:** expose open/width read-write commands in `src-tauri/src/{commands,lib}.rs`; state changes persist immediately through the workspace document.
  - **Acceptance criteria (binary):** toggling open and changing width are persisted and restored on reopen.
  - **Verification:** `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0 · `cargo test --workspace --all-features` → exit 0.
  - **Dependencies:** T-130.
  - **Probable files:** `src-tauri/src/{commands,lib}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 4 · tokens 30000.
  - **Loop contract:** Goal: panel commands wired · State: no commands · Action boundary: `src-tauri/src/*` · Observation: clippy + workspace tests → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: ledger `## Evidence`.

- [ ] **T-132 [P · L · implementer] — Workbench layout and `DocumentationPanel.svelte`**
  - **Description:** restructure `src/App.svelte` so request editor, response viewer and documentation panel are visible **simultaneously**; create `DocumentationPanel.svelte` as a read-only renderer of the existing `description`; wire store, adapters, catalogs and tokens. REQ-0005's i18n exception is recorded in the contract row (`PD-210`).
  - **Acceptance criteria (binary):** all three regions are non-overlapping and visible at once at supported viewports; no description editing control exists.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0 · `npm run check:i18n` → exit 0 · `npm run check:tokens` → exit 0.
  - **Dependencies:** T-131.
  - **Probable files:** `src/App.svelte`, `src/lib/components/{RequestEditor,ResponseViewer,DocumentationPanel}.svelte`, `src/lib/stores/app.svelte.ts`, `src/lib/api/*`, `src/lib/i18n/*.json`, `src/lib/theme/tokens.css`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 12 · tokens 90000.
  - **Loop contract:** Goal: simultaneous layout with read-only panel · State: sequential workbench · Action boundary: listed `src/**` files · Observation: four npm commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-133 [P · L · tester-quality] — Acceptance tests and adversarial verification for W4**
  - **Description:** author `tests/e2e/{workbench-simultaneous,workbench-doc-panel}.spec.ts` proving simultaneous visibility, read-only display, reopen restoration and no overlap/clipping; run fresh-context `AD-8` against `contract-0005`.
  - **Acceptance criteria (binary):** `CA-024` and `CA-025` commands exit 0; AD-8 divergences become fix tasks with IDs.
  - **Verification:** `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` → exit 0 · `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` → exit 0.
  - **Dependencies:** T-132.
  - **Probable files:** `tests/e2e/{workbench-simultaneous,workbench-doc-panel}.spec.ts`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 7 · tokens 50000.
  - **Loop contract:** Goal: two CA commands green + AD-8 report · State: no W4 tests · Action boundary: listed e2e files · Observation: two commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-134 [P · M · designer] — Design Gate W4 (mandatory, fresh context)**
  - **Description:** full Design Gate on the layout: real screenshots under `temp/revisao-visual-<AAAAMMDD>-w4-workbench/`, Standardization Constants Audit with `file:line` for every deviation and proof of token provenance, and Playwright `getComputedStyle`/overlap/clipping checks **per viewport** on request editor, response viewer and documentation panel.
  - **Acceptance criteria (binary):** all three evidence types in AD-6 with screenshot displayed; zero overlap, clipping, off-token color or alignment defect.
  - **Verification:** `npm run check:tokens` → exit 0 · `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` → exit 0 · screenshots + audit + viewport report attached to AD-6.
  - **Dependencies:** T-132.
  - **Probable files:** `temp/revisao-visual-<AAAAMMDD>-w4-workbench/`.
  - **Agent:** `designer` · **Estimates:** effort_hours 4 · tokens 25000.
  - **Loop contract:** Goal: Design Gate PASS for the three-region layout · State: layout implemented · Action boundary: evidence directory only · Observation: token check + e2e + screenshots + per-viewport report · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: AD-6 + ledger `## Evidence`.

- [ ] **T-135 [P · S · writer] — Documentation synchronization W4**
  - **Description:** document the simultaneous workbench, the read-only description source and the persisted panel state; leave P-209 open until a concrete width default is chosen.
  - **Acceptance criteria (binary):** grep finds `documentation_panel` in docs; no new description field is documented.
  - **Verification:** `grep -rn "documentation_panel" docs/requirement/did/ docs/architecture-tech-stack.md` → match · `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → exit 0.
  - **Dependencies:** T-133, T-134.
  - **Probable files:** `docs/architecture-tech-stack.md`, `docs/requirement/did/did-req-0001.md`, `README.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 2 · tokens 15000.
  - **Loop contract:** Goal: docs match W4 behavior · State: docs describe MVP workbench · Action boundary: `docs/**`, `README.md` · Observation: two commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 2 · Evidence: ledger `## Evidence`.

**Wave 4 closing observation:** two REQ-0005 CA commands + eight global commands → exit 0, plus six wave-exit gates.

### Onda 5 — REQ-0006: saved response examples (UI wave)

**Entry condition:** W4 six gates PASS.

**Wave contract (AD-219):** Goal: saving, masking, snapshot display and bounded body size satisfy `CA-026`, `CA-027`, `CA-028`, `CA-034`, `CA-035` · State: ledger at W4 closure · Action boundary: `crates/rest-debug-core/src/{collection,config,http,interpolate}.rs`, `src-tauri/src/{commands,state}.rs`, `src/lib/components/{ResponseViewer,*Example*}.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`, `crates/rest-debug-core/tests/{saved_examples,saved_examples_masking}.rs`, `tests/e2e/saved-examples.spec.ts` · Observation: five CA commands + eight global commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block | scope beyond boundary · Budget: **5 iterations per wave** · Evidence: ledger `## Evidence`.

- [ ] **T-140 [P · L · implementer] — Saved-example domain, masking and bounded body size**
  - **Description:** extend `collection.rs`, `config.rs`, `http.rs`, `interpolate.rs` with example capture, secret masking, snapshot persistence (shape is P-205) and the bounded maximum body size for `RN-051` (value is P-206). Tags: `req-0006 · RF-020 · RN-044 · CA-026`; `req-0006 · RF-021 · RN-045 · CA-027`; `req-0006 · RN-048 · CA-028`; `req-0006 · RN-051`.
  - **Acceptance criteria (binary):** an example round-trips through TOML; a secret is masked in the stored example but not in the transmitted request; a body above the configured maximum is rejected or truncated per the rule.
  - **Verification:** `cargo test -p rest-debug-core --test saved_examples` → exit 0 · `cargo test -p rest-debug-core --test saved_examples_masking` → exit 0.
  - **Dependencies:** T-123 (masking/interpolation), T-132 (workbench response surface).
  - **Probable files:** `crates/rest-debug-core/src/{collection,config,http,interpolate}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 12 · tokens 90000.
  - **Loop contract:** Goal: example domain and masking pass · State: no example model · Action boundary: listed core modules · Observation: two targeted tests → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-141 [P · M · implementer] — Shell commands and state for saved examples**
  - **Description:** expose save/list/delete example commands in `src-tauri/src/{commands,state}.rs`, including the response-only secret confirmation path (flow/copy is P-208).
  - **Acceptance criteria (binary):** no example is written before confirmation when the response contains a secret; commands report structured errors.
  - **Verification:** `cargo clippy --workspace --all-targets --all-features -- -D warnings` → exit 0 · `cargo test --workspace --all-features` → exit 0.
  - **Dependencies:** T-140.
  - **Probable files:** `src-tauri/src/{commands,state}.rs`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 5 · tokens 40000.
  - **Loop contract:** Goal: example commands wired with confirmation · State: no commands · Action boundary: `src-tauri/src/*` · Observation: clippy + workspace tests → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: ledger `## Evidence`.

- [ ] **T-142 [P · L · implementer] — Saved-example and snapshot UI**
  - **Description:** extend `ResponseViewer.svelte` and create the `*Example*` component for saving and displaying examples/snapshots; wire adapters, store, four catalogs and tokens. Placement remains P-207.
  - **Acceptance criteria (binary):** an example can be saved from a response and displayed without leaving the workbench; no inline string and no raw color.
  - **Verification:** `npm run check` → exit 0 · `npm run build` → exit 0 · `npm run check:i18n` → exit 0 · `npm run check:tokens` → exit 0.
  - **Dependencies:** T-141.
  - **Probable files:** `src/lib/components/{ResponseViewer,*Example*}.svelte`, `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/*.json`.
  - **Agent:** `implementer` · **Estimates:** effort_hours 10 · tokens 70000.
  - **Loop contract:** Goal: example UI wired · State: no example component · Action boundary: listed `src/**` files · Observation: four npm commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-143 [P · L · tester-quality] — Acceptance tests and adversarial verification for W5**
  - **Description:** author `crates/rest-debug-core/tests/{saved_examples,saved_examples_masking}.rs` (names are P-205/P-206 territory but candidate names are fixed here) and `tests/e2e/saved-examples.spec.ts`; run fresh-context `AD-8` against `contract-0006`, including a negative check that a secret never lands in an example without confirmation.
  - **Acceptance criteria (binary):** five CA commands exit 0; AD-8 divergences become fix tasks with IDs.
  - **Verification:** `cargo test -p rest-debug-core --test saved_examples && npm run e2e -- tests/e2e/saved-examples.spec.ts` → exit 0 · `cargo test -p rest-debug-core --test saved_examples_masking && npm run e2e -- tests/e2e/saved-examples.spec.ts` → exit 0.
  - **Dependencies:** T-142.
  - **Probable files:** `crates/rest-debug-core/tests/{saved_examples,saved_examples_masking}.rs`, `tests/e2e/saved-examples.spec.ts`.
  - **Agent:** `tester-quality` · **Estimates:** effort_hours 9 · tokens 65000.
  - **Loop contract:** Goal: five CA commands green + AD-8 report · State: no W5 tests · Action boundary: listed test files · Observation: two chained commands + remaining CA variants → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 5 · Evidence: ledger `## Evidence`.

- [ ] **T-144 [P · M · designer] — Design Gate W5 (mandatory, fresh context)**
  - **Description:** audit the example/snapshot UI under `temp/revisao-visual-<AAAAMMDD>-w5-examples/` with screenshots, token audit and per-viewport overlap/clipping/`getComputedStyle` checks; confirm the snapshot does not break the W4 simultaneous layout.
  - **Acceptance criteria (binary):** three evidence types in AD-6 with screenshot displayed; W4 layout remains non-overlapping.
  - **Verification:** `npm run check:tokens` → exit 0 · `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` → exit 0 · screenshots + audit + viewport report attached.
  - **Dependencies:** T-142.
  - **Probable files:** `temp/revisao-visual-<AAAAMMDD>-w5-examples/`.
  - **Agent:** `designer` · **Estimates:** effort_hours 3 · tokens 20000.
  - **Loop contract:** Goal: Design Gate PASS for examples · State: example UI implemented · Action boundary: evidence directory · Observation: token check + e2e + screenshots + viewport report · Stop: PASS | budget exhausted | no progress | human block · Budget: 3 · Evidence: AD-6 + ledger `## Evidence`.

- [ ] **T-145 [P · S · writer] — Documentation synchronization W5 and final traceability closure**
  - **Description:** document saved examples, masking, the maximum body size and the confirmation flow; verify every §6 row has a real artifact and evidence before the final coverage gate.
  - **Acceptance criteria (binary):** grep finds the example rules in docs; the coverage gate `comm -23` output is empty once the executor evidence lands.
  - **Verification:** `grep -rn "saved example\|saved_examples" docs/` → match · `node ~/.config/opencode/skills/documentation/scripts/validate-docs.cjs --docs ./docs` → exit 0.
  - **Dependencies:** T-143, T-144.
  - **Probable files:** `docs/architecture-tech-stack.md`, `docs/requirement/did/did-req-0001.md`, `README.md`.
  - **Agent:** `writer` · **Estimates:** effort_hours 3 · tokens 20000.
  - **Loop contract:** Goal: docs and traceability closed · State: docs predate examples · Action boundary: `docs/**`, `README.md` · Observation: two commands → exit 0 · Stop: PASS | budget exhausted | no progress | human block · Budget: 2 · Evidence: ledger `## Evidence`.

**Wave 5 closing observation:** five REQ-0006 CA commands + eight global commands → exit 0, plus six wave-exit gates and the final security gate.

---

## 6. Matriz de rastreabilidade / cobertura (Coverage matrix)

> Canonical location of the matrix (`SKILL.md` §*Coverage / Traceability Matrix*). `planning/002-workspace-collection-expansion.coverage-matrix.md` is a pointer to this section; it does not repeat the table.
>
> **Status semantics:** `coberto` requires a real artifact **and** real evidence (`AD-11a` rule 2). At authoring time no task has executed, so all 64 rows are `pendente` and carry `⏳ PENDENTE [cobertura] — dono: implementer` (RF/RN) or `— dono: tester-quality` (CA). This prevents a false `PASS` of the coverage gate.
>
> **Scope filter:** only IDs **defined** by REQ-0002..REQ-0006 are rows. REQ-0001 baseline IDs cited as cross-references in the contracts are excluded (see §1.1). `RSK-` IDs are risks (§7), never coverage rows.

| ID | Tarefa(s) | Artefato(s) implementado(s) | Evidência (`file:line` / comando) | Status |
| -- | --------- | --------------------------- | --------------------------------- | ------ |
| RF-010 | T-101, T-103 | `crates/rest-debug-core/src/wizard.rs`, `src/lib/components/Wizard.svelte` | `cargo test -p rest-debug-core --test wizard_first_run` · `npm run e2e -- tests/e2e/wizard.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-011 | T-101, T-102, T-103 | `crates/rest-debug-core/src/{wizard,workspace}.rs`, `src/lib/components/WorkspaceSwitcher.svelte` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-012 | T-110, T-111, T-112 | `crates/rest-debug-core/src/{workspace,storage}.rs`, `src/lib/components/CollectionNavigator.svelte` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-013 | T-110, T-112 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/CollectionNavigator.svelte` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-014 | T-110, T-112 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/RequestEditor.svelte` | `npm run e2e -- tests/e2e/navigator.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-015 | T-120, T-122 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/CollectionVariablesPanel.svelte` | `cargo test -p rest-debug-core --test collection_variables_resolution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-016 | T-120, T-121 | `crates/rest-debug-core/src/{interpolate,http}.rs` | `cargo test -p rest-debug-core --test collection_variables_resolution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-017 | T-121, T-122 | `crates/rest-debug-core/src/{collection,storage}.rs`, `src/lib/components/CollectionVariablesPanel.svelte` | `cargo test -p rest-debug-core --test collection_variables_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-018 | T-132, T-133 | `src/App.svelte`, `src/lib/components/DocumentationPanel.svelte` | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-019 | T-130, T-131, T-132 | `crates/rest-debug-core/src/workspace.rs`, `src-tauri/src/commands.rs`, `src/lib/components/DocumentationPanel.svelte` | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-020 | T-140, T-142 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/ResponseViewer.svelte` | `cargo test -p rest-debug-core --test saved_examples` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-021 | T-140, T-141, T-142 | `crates/rest-debug-core/src/{http,interpolate}.rs`, `src/lib/components/*Example*.svelte` | `cargo test -p rest-debug-core --test saved_examples_masking` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RF-022 | T-102, T-103 | `crates/rest-debug-core/src/{workspace,git}.rs`, `src/lib/components/GitPanel.svelte` | `cargo test -p rest-debug-core --test git_operations` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-023 | T-101 | `crates/rest-debug-core/src/wizard.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-024 | T-101, T-102 | `crates/rest-debug-core/src/{wizard,config}.rs` | `cargo test -p rest-debug-core --test wizard_first_run` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-025 | T-101, T-102 | `crates/rest-debug-core/src/{wizard,workspace}.rs` | `cargo test -p rest-debug-core --test setup_reentry` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-026 | T-102 | `crates/rest-debug-core/src/{workspace,storage}.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-027 | T-102 | `crates/rest-debug-core/src/git.rs`, `src-tauri/src/commands.rs` | `cargo test -p rest-debug-core --test git_operations` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-028 | T-110 | `crates/rest-debug-core/src/collection.rs` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-029 | T-110, T-112 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/CollectionNavigator.svelte` | `npm run e2e -- tests/e2e/navigator.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-030 | T-110, T-112 | `crates/rest-debug-core/src/{collection,interpolate}.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-031 | T-111 | `crates/rest-debug-core/src/{workspace,storage}.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-032 | T-110, T-112 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/CollectionNavigator.svelte` | `npm run e2e -- tests/e2e/navigator.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-033 | T-120, T-121 | `crates/rest-debug-core/src/{collection,storage}.rs` | `cargo test -p rest-debug-core --test collection_variables_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-034 | T-120 | `crates/rest-debug-core/src/{interpolate,http}.rs` | `cargo test -p rest-debug-core --test collection_variables_resolution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-035 | T-120 | `crates/rest-debug-core/src/interpolate.rs` | `cargo test -p rest-debug-core --test collection_variables_resolution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-036 | T-121 | `crates/rest-debug-core/src/{collection,storage}.rs` | `cargo test -p rest-debug-core --test collection_variables_sensitive` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-037 | T-121, T-122 | `src/lib/components/CollectionVariablesPanel.svelte`, `crates/rest-debug-core/src/storage.rs` | `cargo test -p rest-debug-core --test collection_variables_sensitive` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-038 | T-120, T-123 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/tests/collection_variables_resolution.rs` | `cargo test -p rest-debug-core --test collection_variables_resolution` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-039 | T-132, T-133 | `src/App.svelte`, `tests/e2e/workbench-simultaneous.spec.ts` | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-040 | T-130, T-132 | `crates/rest-debug-core/src/workspace.rs`, `src/lib/components/DocumentationPanel.svelte` | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-041 | T-132, T-133 | `src/lib/components/DocumentationPanel.svelte`, `tests/e2e/workbench-doc-panel.spec.ts` | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-042 | T-130, T-131 | `crates/rest-debug-core/src/workspace.rs`, `src-tauri/src/commands.rs` | `cargo test -p rest-debug-core --test workspace_session` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-043 | T-132, T-134 | `src/App.svelte`, `src/lib/theme/tokens.css` | `npm run check:tokens` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-044 | T-140, T-143 | `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/tests/saved_examples.rs` | `cargo test -p rest-debug-core --test saved_examples` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-045 | T-140, T-143 | `crates/rest-debug-core/src/{http,collection}.rs` | `cargo test -p rest-debug-core --test saved_examples` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-046 | T-140, T-142 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/*Example*.svelte` | `npm run e2e -- tests/e2e/saved-examples.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-047 | T-141, T-143 | `src-tauri/src/{commands,state}.rs`, `crates/rest-debug-core/tests/saved_examples.rs` | `cargo test -p rest-debug-core --test saved_examples` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-048 | T-140, T-143 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/tests/saved_examples_masking.rs` | `cargo test -p rest-debug-core --test saved_examples_masking` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-049 | T-110, T-113 | `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/tests/collection_persistence.rs` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-050 | T-140, T-142 | `crates/rest-debug-core/src/collection.rs`, `src/lib/components/*Example*.svelte` | `npm run e2e -- tests/e2e/saved-examples.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-051 | T-140 | `crates/rest-debug-core/src/config.rs` | `cargo test -p rest-debug-core --test saved_examples` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| RN-052 | T-132, T-134 | `src/App.svelte`, `src/lib/components/DocumentationPanel.svelte` | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` → ⏳ PENDENTE [cobertura] — dono: implementer | pendente |
| CA-015 | T-101, T-102, T-103, T-104 | `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/tests/wizard_first_run.rs`, `src/lib/components/Wizard.svelte` | `cargo test -p rest-debug-core --test wizard_first_run && cargo test -p rest-debug-core --test workspace_session && npm run e2e -- tests/e2e/wizard.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-016 | T-102, T-103, T-104 | `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/tests/workspace_session.rs`, `src/lib/components/WorkspaceSwitcher.svelte` | `cargo test -p rest-debug-core --test workspace_session && npm run e2e -- tests/e2e/workspace.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-017 | T-101, T-103, T-104 | `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/tests/wizard_first_run.rs`, `src/lib/components/Wizard.svelte` | `cargo test -p rest-debug-core --test wizard_first_run && npm run e2e -- tests/e2e/wizard.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-018 | T-110, T-111, T-112, T-113 | `crates/rest-debug-core/src/workspace.rs`, `crates/rest-debug-core/tests/workspace_session.rs`, `src/lib/components/CollectionNavigator.svelte` | `cargo test -p rest-debug-core --test workspace_session` (+ selection assertions) → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-019 | T-110, T-111, T-113 | `crates/rest-debug-core/src/{collection,storage}.rs`, `crates/rest-debug-core/tests/collection_persistence.rs` | `cargo test -p rest-debug-core --test collection_persistence` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-020 | T-110, T-112, T-113 | `src/lib/components/CollectionNavigator.svelte`, `tests/e2e/navigator.spec.ts` | `cargo test -p rest-debug-core --test collection_persistence && npm run e2e -- tests/e2e/navigator.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-021 | T-120, T-123 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/tests/collection_variables_resolution.rs` | `cargo test -p rest-debug-core --test collection_variables_resolution` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-022 | T-121, T-123 | `crates/rest-debug-core/src/storage.rs`, `crates/rest-debug-core/tests/collection_variables_persistence.rs` | `cargo test -p rest-debug-core --test collection_variables_persistence` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-023 | T-120, T-123 | `crates/rest-debug-core/src/{interpolate,http}.rs`, `crates/rest-debug-core/tests/collection_variables_resolution.rs` | `cargo test -p rest-debug-core --test collection_variables_resolution` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-024 | T-132, T-133 | `src/App.svelte`, `tests/e2e/workbench-simultaneous.spec.ts` | `npm run e2e -- tests/e2e/workbench-simultaneous.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-025 | T-130, T-132, T-133 | `src/lib/components/DocumentationPanel.svelte`, `tests/e2e/workbench-doc-panel.spec.ts` | `npm run e2e -- tests/e2e/workbench-doc-panel.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-026 | T-140, T-142, T-143 | `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/tests/saved_examples.rs`, `tests/e2e/saved-examples.spec.ts` | `cargo test -p rest-debug-core --test saved_examples && npm run e2e -- tests/e2e/saved-examples.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-027 | T-140, T-142, T-143 | `crates/rest-debug-core/src/{collection,storage}.rs`, `crates/rest-debug-core/tests/saved_examples.rs` | `cargo test -p rest-debug-core --test saved_examples && npm run e2e -- tests/e2e/saved-examples.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-028 | T-140, T-143 | `crates/rest-debug-core/src/interpolate.rs`, `crates/rest-debug-core/tests/saved_examples_masking.rs` | `cargo test -p rest-debug-core --test saved_examples_masking && npm run e2e -- tests/e2e/saved-examples.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-029 | T-101, T-104 | `crates/rest-debug-core/src/wizard.rs`, `crates/rest-debug-core/tests/setup_reentry.rs` | `cargo test -p rest-debug-core --test setup_reentry && npm run e2e -- tests/e2e/wizard.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-030 | T-102, T-103, T-104 | `src-tauri/src/commands.rs`, `tests/e2e/setup-persistence.spec.ts`, `tests/e2e/git.spec.ts` | `npm run e2e -- tests/e2e/setup-persistence.spec.ts tests/e2e/git.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-031 | T-102, T-104 | `crates/rest-debug-core/src/git.rs`, `crates/rest-debug-core/tests/git_operations.rs` | `cargo test -p rest-debug-core --test git_operations && npm run e2e -- tests/e2e/git.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-032 | T-121, T-123 | `crates/rest-debug-core/src/storage.rs`, `crates/rest-debug-core/tests/collection_variables_sensitive.rs` | `cargo test -p rest-debug-core --test collection_variables_sensitive` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-033 | T-122, T-123 | `src/lib/components/CollectionVariablesPanel.svelte`, `tests/e2e/collection-variables.spec.ts` | `npm run e2e -- tests/e2e/collection-variables.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-034 | T-140, T-143 | `crates/rest-debug-core/src/collection.rs`, `crates/rest-debug-core/tests/saved_examples.rs` | `cargo test -p rest-debug-core --test saved_examples && npm run e2e -- tests/e2e/saved-examples.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |
| CA-035 | T-141, T-142, T-143 | `src-tauri/src/commands.rs`, `src/lib/components/ResponseViewer.svelte`, `tests/e2e/saved-examples.spec.ts` | `cargo test -p rest-debug-core --test saved_examples && npm run e2e -- tests/e2e/saved-examples.spec.ts` → ⏳ PENDENTE [cobertura] — dono: tester-quality | pendente |

### 6.1 Task → requirement reverse index (every task maps to ≥1 ID)

| Task | IDs |
| ---- | --- |
| T-101 | RF-010, RF-011, RN-023, RN-024, RN-025, CA-015, CA-017, CA-029 |
| T-102 | RF-011, RF-022, RN-024, RN-025, RN-026, RN-027, CA-015, CA-016, CA-030, CA-031 |
| T-103 | RF-010, RF-011, RF-022, CA-015, CA-016, CA-017, CA-030 |
| T-104 | CA-015, CA-016, CA-017, CA-029, CA-030, CA-031 |
| T-105 | (Design Gate W1 — visual evidence; infrastructure, no RF/RN/CA row) |
| T-106 | (documentation sync W1 — infrastructure) |
| T-110 | RF-012, RF-013, RF-014, RN-028, RN-029, RN-030, RN-032, RN-049 |
| T-111 | RF-012, RN-031, CA-018, CA-019 |
| T-112 | RF-012, RF-013, RF-014, RN-029, RN-032, CA-018, CA-020 |
| T-113 | CA-018, CA-019, CA-020, RN-049 |
| T-114 | (Design Gate W2 — visual evidence) |
| T-115 | (documentation sync W2) |
| T-120 | RF-015, RF-016, RN-034, RN-035, RN-038, CA-021, CA-023 |
| T-121 | RF-016, RF-017, RN-033, RN-036, RN-037, CA-022, CA-032 |
| T-122 | RF-015, RF-017, RN-037, CA-033 |
| T-123 | CA-021, CA-022, CA-023, CA-032, CA-033, RN-038 |
| T-124 | (Design Gate W3 — visual evidence) |
| T-125 | (documentation sync W3) |
| T-130 | RF-019, RN-040, RN-042 |
| T-131 | RF-019, RN-042 |
| T-132 | RF-018, RF-019, RN-039, RN-040, RN-041, RN-043, RN-052, CA-024, CA-025 |
| T-133 | CA-024, CA-025, RN-039, RN-041 |
| T-134 | (Design Gate W4 — visual evidence) |
| T-135 | (documentation sync W4) |
| T-140 | RF-020, RF-021, RN-044, RN-045, RN-046, RN-048, RN-050, RN-051 |
| T-141 | RF-021, RN-047, CA-035 |
| T-142 | RF-020, RF-021, RN-046, RN-050, CA-026, CA-027, CA-035 |
| T-143 | CA-026, CA-027, CA-028, CA-034, CA-035, RN-044, RN-047, RN-048 |
| T-144 | (Design Gate W5 — visual evidence) |
| T-145 | (documentation sync W5 + final traceability closure) |

### 6.2 Resumo de cobertura (Coverage summary)

- **Total de itens:** 64 (`RF-010`..`RF-022` = 13 · `RN-023`..`RN-052` = 30 · `CA-015`..`CA-035` = 21). `RSK-06`..`RSK-21` are risks (§7), not coverage rows.
- **Mapeados para pelo menos uma tarefa:** 64/64 (100 %) — **CA-015..CA-035: 21/21**.
- **Cobertos (artefato real + evidência real):** 0 — execution has not started; no command of this plan has been run.
- **Pendentes:** 64 — every row carries `⏳ PENDENTE [cobertura] — dono: implementer` / `— dono: tester-quality`.
- **Veredito do Gate de Cobertura:** `FAIL` **by design** at plan-authoring time; re-run at every wave closure (`gates.md`) and `PASS` only when real output lands in the ledger `## Evidence`.

**Gate de Cobertura — adapted recipe (filters REQ-0001 cross-references):**

```bash
cat docs/requirement/contract/contract-000{2,3,4,5,6}*.md \
  | grep -oE '\b(RF|RN|CA)-[0-9]+\b' | sort -u \
  | awk -F'-' '$1=="RF" && $2>=10 || $1=="RN" && $2>=23 || $1=="CA" && $2>=15' \
  | sort -u > temp/spec-ids-002.txt
grep -E '^\| *(RF|RN|CA)-[0-9]+' planning/002-workspace-collection-expansion.md \
  | grep -v 'PENDENTE' \
  | awk -F'|' '{gsub(/ /,"",$2); print $2}' | sort -u > temp/covered-ids-002.txt
comm -23 temp/spec-ids-002.txt temp/covered-ids-002.txt
```

Empty output = `PASS`; non-empty output is a blocking `FAIL` and the gap becomes a `T-###` task. At authoring time this canonical gate is `FAIL` by design, because every row still carries `PENDENTE`.

**Mapping-presence check (authoring time, reproducible):** the same `comm -23`, but extracting the matrix IDs **without** the `PENDENTE` filter, proves that every defined ID has a matrix row:

```bash
grep -E '^\| *(RF|RN|CA)-[0-9]+' planning/002-workspace-collection-expansion.md \
  | awk -F'|' '{gsub(/ /,"",$2); print $2}' | sort -u > temp/matrix-ids-002.txt
comm -23 temp/spec-ids-002.txt temp/matrix-ids-002.txt
```

Empty output = `PASS` (64/64 mapped). This does **not** flip the coverage gate — evidence is still required.

**Gate de Rastreabilidade (AGENTS.md §6.3, `gates.md`):**

```bash
grep -oE '`[A-Za-z0-9_./-]+\.(ts|tsx|js|mjs|rs|svelte)`' \
  planning/002-workspace-collection-expansion.md | tr -d '`' | sort -u > temp/tracked-src-002.txt
: > temp/untagged-002.txt
while read -r f; do
  if [ -f "$f" ] && ! grep -qE 'req-[0-9]{4}' "$f"; then
    echo "$f" >> temp/untagged-002.txt
  fi
done < temp/tracked-src-002.txt
cat temp/untagged-002.txt
```

Empty output = `PASS`. REQ-0005's strict-JSON i18n files are exempt by the contract row, not by silently skipping the gate.

**DoD with evidence (AD-7):** real `command → output` + exit status or `file:line` in `planning/002-workspace-collection-expansion.progress.md` → `## Evidence`.

**Adversarial `AD-8`:** fresh context, `ARTIFACT + CONTRACT only`, Doubt-Driven lens, issues only; each divergence returns to execution as a new `T-###` fix task with a fresh budget.

**Design Gate:** `skills/create-implementation-plan/gates.md` + `skills/designer-ux/SKILL.md`; mandatory in W1–W5 (all have visual surfaces, especially the W4 workbench and W5 example views).

**Security gate:** `security-reviewer` + `security-audit` skill (OWASP Web + LLM) at every wave; `PASS` or `N/A` with evidence before the wave closes (AD-205 ownership unchanged).

### 6.3 IDs sem cobertura (`FAIL` — expected before execution)

Every ID in §6 is currently uncovered: artifacts are planned and no command has been executed. The table groups them by source; each group carries the canonical pendência.

| ID group | Motivo | `⏳ PENDENTE [origem] — dono` |
| -- | ------ | ---------------------------- |
| **RF-010..RF-022** (13) | planned artifact; no execution evidence | `⏳ PENDENTE [cobertura] — dono: implementer` |
| **RN-023..RN-052** (30) | planned artifact; no execution evidence | `⏳ PENDENTE [cobertura] — dono: implementer` |
| **CA-015..CA-035** (21) | planned test artifact; command not yet run | `⏳ PENDENTE [cobertura] — dono: tester-quality` |
| P-201..P-210 (10) | non-blocking details left implementation-defined by the contracts; not acceptance criteria | `⏳ PENDENTE [specification / verification naming / decision D3] — dono: writer / architecture / implementer / tester-quality / designer` |

Not listed here: `RSK-06`..`RSK-21` (tracked as risks in §7) and REQ-0001 baseline IDs (covered by plan 001).

---

## 7. Riscos e mitigações (Risks and mitigations)

| ID | RSK | Wave | Risk | Impact | Mitigation | Residual / owner |
| -- | --- | ---- | ---- | ------ | ---------- | ---------------- |
| R-101 | RSK-06 | W1 | First-run wizard state is lost mid-flow | User repeats setup | Idempotent re-entry and resumable state (`T-101`) with `setup_reentry` coverage | Low · `implementer` |
| R-102 | RSK-07 | W1 | Active workspace is not restored after reopen | User lands in the wrong workspace | Persist active workspace, restore on open (`T-102`, `CA-016`) | Low · `implementer` |
| R-103 | RSK-18 | W1 | Credentials embedded in `remote_url` leak into the shared repository | Security incident | Reject before writing (`PD-206`, `T-102`); credential helpers/SSH keys; final security gate | Resolved by design, verified each wave · `security-reviewer` |
| R-104 | RSK-08 | W2 | Endpoint selection is lost on reopen | User loses work context | `selected_endpoint_id` save-on-selection (`PD-202`, `T-111`) | Low · `implementer` |
| R-105 | RSK-09 | W2 | Large collections make the navigator unusable | Slow UI | Deterministic ordering and indexed lookups (`T-110`); no new dependency | Low · `implementer` |
| R-106 | RSK-10 | W2 | Invalid endpoint input corrupts the collection | Data loss | Structured rejection before write (`T-110`, `CA-020`) | Low · `implementer` |
| R-107 | RSK-11 | W3 | `{{VAR}}` resolution is ambiguous with nested or literal placeholders | Wrong request sent | Unresolved placeholders stay literal and are reported (`T-120`, `RN-035`) | Medium · `implementer` |
| R-108 | RSK-12 | W3 | Two editors overwrite the same collection | Silent data loss | Stable identifiers and one file per collection (`T-121`) | Accepted by requirement · `writer` |
| R-109 | RSK-19 | W3 | A machine-local sensitive override is committed | Credential leak | Override written only to the ignored local file (`T-121`, `CA-032`); AD-8 negative check | Medium · `security-reviewer` |
| R-110 | RSK-13 | W4 | The three workbench regions overlap or clip at some viewport | Unusable layout | Fresh-context Design Gate with per-viewport Playwright proof (`T-134`) | Low · `designer` |
| R-111 | RSK-14 | W4 | A new description field is silently introduced | Schema drift | Read-only projection of the existing field (`PD-204`, `T-130`) | Closed by design · `implementer` |
| R-112 | RSK-21 | W4 | Panel width does not persist or grows unbounded | Broken UI state | `u32` width with serde default, persisted on change (`T-130`, `T-131`); concrete default P-209 | Low · `implementer` |
| R-113 | RSK-15 | W5 | A saved example captures a secret | Credential leak | Masking (`T-140`, `CA-028`) plus confirmation before persisting a secret response (`T-141`) | Medium · `security-reviewer` |
| R-114 | RSK-16 | W5 | Large responses blow up the stored example | Disk/memory exhaustion | Bounded maximum body size for `RN-051` (`T-140`); concrete value P-206 | Low · `implementer` |
| R-115 | RSK-17 | W5 | Snapshot display breaks the simultaneous workbench | Regression of W4 | E2E `workbench-simultaneous.spec.ts` re-run in W5 and Design Gate `T-144` | Low · `designer` / `tester-quality` |
| R-116 | RSK-20 | W5 | Example persistence shape changes incompatibly | Old files stop loading | serde defaults, no schema bump (`PD-201`); shape detail P-205 | Low · `implementer` |
| R-117 | — | all | `main` is protected; direct pushes are blocked | Delivery cannot land | Topic branch + PR, conversation resolution (`AGENTS.md`) | Closed by design · `orchestrator` |
| R-118 | — | all | Scope expansion from open pendências (P-201..P-210) | Unplanned work | Pendências stay non-blocking and outside acceptance; any real change becomes a new task with a plan update | Open, non-blocking · `orchestrator` |

---

## 8. Changes (Added / Modified / Removed)

### 8.1 Planned additions

| Path | Wave | Task |
| --- | --- | --- |
| `crates/rest-debug-core/tests/{setup_reentry,collection_variables_resolution,collection_variables_persistence,collection_variables_sensitive,saved_examples,saved_examples_masking}.rs` | W1–W5 | T-104, T-123, T-143 |
| `src-tauri/src/{commands,lib,state}.rs` (new handlers only) | W1–W5 | T-102, T-111, T-121, T-131, T-141 |
| `src/lib/components/{WorkbenchHeader,CollectionNavigator,CollectionVariablesPanel,DocumentationPanel,*Example*}.svelte` | W1–W5 | T-103, T-112, T-122, T-132, T-142 |
| `tests/e2e/{setup-persistence,navigator,collection-variables,workbench-simultaneous,workbench-doc-panel,saved-examples}.spec.ts` | W1–W5 | T-104, T-113, T-123, T-133, T-143 |
| `temp/revisao-visual-<AAAAMMDD>-w{1,2,3,4,5}-*/` (Design Gate evidence) | W1–W5 | T-105, T-114, T-124, T-134, T-144 |
| `planning/002-workspace-collection-expansion.md`, `planning/002-workspace-collection-expansion.coverage-matrix.md` | — | this plan (authored by `planner`) |

### 8.2 Planned modifications

| Path | Wave | Task |
| --- | --- | --- |
| `crates/rest-debug-core/src/{wizard,workspace,git,storage,config,collection,interpolate,http,environment}.rs` | W1–W5 | T-101, T-102, T-110, T-111, T-120, T-121, T-130, T-140 |
| `src-tauri/src/{commands,state,lib}.rs` | W1–W5 | T-102, T-111, T-121, T-131, T-141 |
| `src/App.svelte`, `src/lib/components/{Wizard,WorkspaceSwitcher,GitPanel,RequestEditor,ResponseViewer}.svelte` | W1, W2, W4, W5 | T-103, T-112, T-132, T-142 |
| `src/lib/api/*`, `src/lib/stores/app.svelte.ts`, `src/lib/i18n/{en,pt,es,it}.json`, `src/lib/theme/tokens.css` | W1–W5 | T-103, T-112, T-122, T-132, T-142 |
| `tests/e2e/{wizard,workspace,git}.spec.ts`, `crates/rest-debug-core/tests/{wizard_first_run,workspace_session,git_operations,collection_persistence}.rs` | W1–W2 | T-104, T-113 |
| `docs/architecture-tech-stack.md`, `docs/requirement/did/did-req-0001.md`, `README.md` | W1–W5 | T-106, T-115, T-125, T-135, T-145 |

### 8.3 Planned removals

None. No C++/Qt prototype file is restored or introduced (repository `AGENTS.md`). No baseline ID, plan 001 artifact or contract is deleted or rewritten by this plan.

---

## 9. Open Questions

| ID | Question | Status | Resolution / owner |
| -- | -------- | ------ | ------------------ |
| OQ-301 | Does `RF-011` need a new persisted field or is it derived from existing state? | Open — non-blocking | P-201 · `⏳ PENDENTE [specification] — dono: writer / architecture` |
| OQ-302 | What are the exact new test file/command names for REQ-0003 and REQ-0004? | Open — non-blocking | P-202/P-204 · `⏳ PENDENTE [verification naming] — dono: implementer / tester-quality`; candidate names in W2/W3 are verified against the tree before use |
| OQ-303 | What is the persisted shape of collection variables and the local sensitive override? | Open — non-blocking | P-203 · `⏳ PENDENTE [persisted shape] — dono: writer / spec` |
| OQ-304 | What concrete default width should `documentation_panel.width` use? | Open — non-blocking | P-209 · `⏳ PENDENTE [specification] — dono: writer / spec`; DID marks it implementation-defined |
| OQ-305 | What is the maximum response body size for `RN-051`? | Open — non-blocking | P-206 · `⏳ PENDENTE [specification] — dono: writer / spec` |
| OQ-306 | Where and how is the saved-example snapshot displayed, and what is the secret-confirmation copy? | Open — non-blocking | P-207/P-208 · `⏳ PENDENTE [specification] — dono: designer / writer`; resolved in W5 through the Design Gate and catalogs |
| OQ-307 | When is REQ-0001 `RF-004`/`RN-007` (environment variables) revised? | Open — deferred | P-210 · future wave, explicitly out of scope |

---

## 10. Clarification Log

| ID | Question / decision | Answer | Impact |
| -- | ------------------- | ------ | ------ |
| CL-301 | Which language is this plan written in? | English, with the canonical 12-section layout preserved; repository rule `AGENTS.md:11`. | Section headings keep the Portuguese/English bilingual form of plan 001; body is English. |
| CL-302 | Are REQ-0001 IDs counted in this plan's coverage matrix? | No. Contracts cite them only as cross-references/preconditions; only IDs defined by REQ-0002..REQ-0006 are rows (§1.1). | 64 rows, not 109; the gate filters numerically before `comm -23`. |
| CL-303 | Are RSK IDs coverage rows? | No. They are risks in §7 with plan-local IDs R-101..R-118. | Risk tracking stays separate from coverage. |
| CL-304 | Is a new plan file or an edit to plan 001 required? | A new plan 002. Plan 001 is complete for REQ-0001 and is not touched. | Task IDs start at T-101; risk IDs at RSK-06. |
| CL-305 | Is the schema version bumped for the new TOML fields? | No. All new fields use `#[serde(default)]` on the REQ-0001 baseline (`PD-201`). | No migration task; old files keep loading. |
| CL-306 | Is the endpoint selection saved in a batch? | No. It is saved after every selection (`PD-202`). | Observable in `CA-018`; no extra debounce task. |
| CL-307 | Does the documentation panel add a new description field? | No. It reads the existing field on workspace/collection/request (`PD-204`). | No schema change beyond `documentation_panel` state. |
| CL-308 | Why are all matrix rows `pendente`? | `coberto` requires real artifact **and** real evidence; no task has executed. The marker prevents a false `PASS`. | Coverage gate is `FAIL` until execution evidence lands. |
| CL-309 | Is the ledger created here? | No. `planning/002-workspace-collection-expansion.progress.md` belongs to `orchestrator` (AD-205) and is created after plan approval. | `planner` writes only the two approved planning files. |
| CL-310 | Are the open pendências blocking? | No. Each is an implementation-defined detail with a named owner and a non-blocking rationale (§1.4); none changes an acceptance criterion, and D3 is explicitly deferred. | Work proceeds; pendências are presented again at closure. |

---

## 11. Métricas (per wave)

| Wave | Planned tasks | Done | New tasks | Rework | Divergences |
| -- | ------------- | ---- | --------- | ------ | ----------- |
| W1 — REQ-0002 wizard/Git persistence | 6 | 0 | — | — | — |
| W2 — REQ-0003 navigator/selection | 6 | 0 | — | — | — |
| W3 — REQ-0004 variables | 6 | 0 | — | — | — |
| W4 — REQ-0005 workbench/doc panel | 6 | 0 | — | — | — |
| W5 — REQ-0006 saved examples | 6 | 0 | — | — | — |
| **Total** | **30** | **0** | — | — | — |

**Planned effort:** 153 hours · ≈ 1.11 M tokens (sum of the per-task estimates).

**Coverage:** 64/64 mapped (100 %), 0/64 with evidence at authoring time.

---

## 12. Registro de execução (Execution log)

> Filled by `planner` as tasks complete, using evidence returned by executors and recorded in `planning/002-workspace-collection-expansion.progress.md` → `## Evidence`. A task is `DONE` only with a real `command → output` + exit status or `file:line`.

| Task | Wave | Status | Evidence (ledger reference) | Deviation |
| ---- | ---- | ------ | --------------------------- | --------- |
| T-101 | W1 | PENDING | — | — |
| T-102 | W1 | PENDING | — | — |
| T-103 | W1 | PENDING | — | — |
| T-104 | W1 | PENDING | — | — |
| T-105 | W1 | PENDING | — | — |
| T-106 | W1 | PENDING | — | — |
| T-110 | W2 | PENDING | — | — |
| T-111 | W2 | PENDING | — | — |
| T-112 | W2 | PENDING | — | — |
| T-113 | W2 | PENDING | — | — |
| T-114 | W2 | PENDING | — | — |
| T-115 | W2 | PENDING | — | — |
| T-120 | W3 | PENDING | — | — |
| T-121 | W3 | PENDING | — | — |
| T-122 | W3 | PENDING | — | — |
| T-123 | W3 | PENDING | — | — |
| T-124 | W3 | PENDING | — | — |
| T-125 | W3 | PENDING | — | — |
| T-130 | W4 | PENDING | — | — |
| T-131 | W4 | PENDING | — | — |
| T-132 | W4 | PENDING | — | — |
| T-133 | W4 | PENDING | — | — |
| T-134 | W4 | PENDING | — | — |
| T-135 | W4 | PENDING | — | — |
| T-140 | W5 | PENDING | — | — |
| T-141 | W5 | PENDING | — | — |
| T-142 | W5 | PENDING | — | — |
| T-143 | W5 | PENDING | — | — |
| T-144 | W5 | PENDING | — | — |
| T-145 | W5 | PENDING | — | — |

**Preconditions satisfied before execution:** all five contracts `readiness_gate: "PASS"` (verified in §12 evidence); plan 001 baseline complete; tree paths verified read-only (§1.2); the eight deterministic commands exist and are green.

**Authoring-time verification (real output):** see the AD-6 envelope returned to `orchestrator` — `grep -rn 'readiness_gate'` over the five contracts, the adapted coverage-gate `comm -23`, `validate-docs.cjs`, and `git status --short`. The ledger remains owned by `orchestrator`.
