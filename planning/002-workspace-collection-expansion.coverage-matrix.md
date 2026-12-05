# Coverage Matrix — Pointer — Plano 002

> **The coverage matrix is NOT stored in this file.** The canonical, single-source matrix lives in **section 6 of the plan**: [`planning/002-workspace-collection-expansion.md`](./002-workspace-collection-expansion.md) → *6. Matriz de rastreabilidade / cobertura*.
>
> The canonical format is `skills/create-implementation-plan/templates/coverage-matrix-template.md`. The format is intentionally **not duplicated here** — `skills/create-implementation-plan/SKILL.md` §*Coverage / Traceability Matrix* ("Do not duplicate the format elsewhere").

| Attribute | Value |
| --- | --- |
| Plan | `planning/002-workspace-collection-expansion.md` |
| Matrix section | §6 (matrix), §6.1 (task → requirement reverse index), §6.2 (coverage summary + gate recipes), §6.3 (IDs without coverage) |
| Requirements | `docs/requirement/req-0002-workspace-collection-setup.md` … `docs/requirement/req-0006-saved-response-examples.md` |
| Executable contracts | `docs/requirement/contract/contract-0002-workspace-collection-setup.md` … `contract-0006-saved-response-examples.md` (all `readiness_gate: "PASS"`) |
| Total items | 64 (`RF-010`..`RF-022` = 13, `RN-023`..`RN-052` = 30, `CA-015`..`CA-035` = 21). `RSK-06`..`RSK-21` are tracked as risks in plan §7, not as coverage rows. |
| Mapped to ≥1 task | 64/64 (100 %) — **CA-015..CA-035: 21/21** |
| Covered with real evidence | 0 (execution not started) |
| Pending | 64 — every row carries `⏳ PENDENTE [cobertura] — dono: implementer` / `— dono: tester-quality` |
| Cross-reference filter | REQ-0001 baseline IDs (`RF-001`..`RF-009`, `RN-001`..`RN-022`, `CA-001`..`CA-014`) cited in the contracts are excluded from coverage; the gate below filters them numerically |
| Coverage Gate verdict | `FAIL` **by design** at plan-authoring time; re-run at every wave closure (`skills/create-implementation-plan/gates.md`) |

## Ownership (AD-205)

| Artifact | Owner |
| --- | --- |
| This plan and the matrix inside it | `planner` (created/edited here) |
| Evidence of execution (`planning/002-workspace-collection-expansion.progress.md` → `## Evidence`) | `orchestrator` (records the executor's evidence; ledger is created after plan approval) |
| Audit of the matrix (coverage gate) | `tester-quality` — audits, never edits |

## Coverage Gate (canonical recipe, adapted for the REQ-0001 cross-reference filter)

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

Empty output = `PASS`. A non-empty output is a blocking `FAIL` and the gap becomes a task — never a note.
