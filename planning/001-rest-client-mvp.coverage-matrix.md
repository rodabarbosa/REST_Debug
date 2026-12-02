# Coverage Matrix — Pointer — Plano 001

> **The coverage matrix is NOT stored in this file.** The canonical, single-source matrix lives in **section 6 of the plan**: [`planning/001-rest-client-mvp.md`](./001-rest-client-mvp.md) → *6. Matriz de rastreabilidade / cobertura*.
>
> The canonical format is `skills/create-implementation-plan/templates/coverage-matrix-template.md`. The format is intentionally **not duplicated here** — `skills/create-implementation-plan/SKILL.md` §*Coverage / Traceability Matrix* ("Do not duplicate the format elsewhere").

| Attribute | Value |
| --- | --- |
| Plan | `planning/001-rest-client-mvp.md` |
| Matrix section | §6 (matrix), §6.1 (task → requirement reverse index), §6.2 (coverage summary + gate recipes), §6.3 (IDs without coverage) |
| Requirement | `docs/requirement/req-0001-rest-client-mvp.md` |
| Executable contract | `docs/requirement/contract/contract-0001-rest-client-mvp.md` |
| Command contract | `docs/requirement/api/api-req-0001.md` |
| Total items | 45 (`RF-001`..`RF-009` = 9, `RN-001`..`RN-022` = 22, `CA-001`..`CA-014` = 14) |
| Mapped to ≥1 task | 45/45 (100 %) — **CA-001..CA-014: 14/14** |
| Covered with real evidence | 0 (execution not started) |
| Pending | 45 — every row carries `⏳ PENDENTE [cobertura] — dono: implementer` / `— dono: tester-quality` |
| Coverage Gate verdict | `FAIL` **by design** at plan-authoring time; re-run at every wave closure (`skills/create-implementation-plan/gates.md`) |

## Ownership (AD-205)

| Artifact | Owner |
| --- | --- |
| This plan and the matrix inside it | `planner` (created/edited here) |
| Evidence of execution (`planning/001-rest-client-mvp.progress.md` → `## Evidence`) | `orchestrator` (records the executor's evidence) |
| Audit of the matrix (coverage gate) | `tester-quality` — audits, never edits |

## Coverage Gate (canonical recipe)

```bash
grep -oE '\b(RF|RN|CA)-[0-9]+\b' docs/requirement/contract/contract-0001-rest-client-mvp.md | sort -u > temp/spec-ids.txt
grep -E '^\| *(RF|RN|CA)-[0-9]+' planning/001-rest-client-mvp.md \
  | grep -v 'PENDENTE' \
  | awk -F'|' '{gsub(/ /,"",$2); print $2}' | sort -u > temp/covered-ids.txt
comm -23 temp/spec-ids.txt temp/covered-ids.txt
```

Empty output = `PASS`. A non-empty output is a blocking `FAIL` and the gap becomes a task — never a note.
