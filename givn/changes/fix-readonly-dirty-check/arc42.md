# arc42 Documentation Update: fix-readonly-dirty-check

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | No | No legal, technical, or organizational constraint changes; the read-only witness is an implementation detail of the existing SCM boundary. | |
| 3 | 03 context-and-scope | No | The external command surface is unchanged. | |
| 4 | 04 solution-strategy | No | The same backend selection, command flow, and file boundary are used. | |
| 5 | 05 building-block-view | No | The `scm::Backend`, `git`, and `fossil` building blocks and their responsibilities are unchanged; only the Git helper's lock behavior changes. | |
| 6 | 06 runtime-view | No | No new flow or sequence; the existing clean-state witness runs with optional locks disabled. | |
| 7 | 07 deployment-view | No | No deployment, packaging, or runtime topology change. | |
| 8 | 08 crosscutting-concepts | Yes | Section 8.18 describes the SCM backend's clean-state witness. | The Git witness is read-only: status runs with `GIT_OPTIONAL_LOCKS=0` and revision comparison uses a temporary index copy, so the real index is not refreshed or rewritten; staging locks remain. |
| 9 | 09 architecture-decisions | No | No qualifying ADR. Disabling optional locks is a reversible implementation choice inside an existing component, not a lasting boundary or contract. | |
| 10 | 10 quality-requirements | No | No new quality scenario or measurable goal; the existing sandbox-readiness behavior is repaired. | |
| 11 | 11 risks-and-technical-debt | No | No new actionable unresolved downside; the change removes the index-write side effect rather than adding debt. | |
| 12 | 12 glossary | No | No new domain term; the existing clean-state witness and version-control backend terms cover the change. | |

## Notes

```text
Architectural commitment: none
Real alternatives: disable optional locks in the shared Git helper versus a temporary index or per-command flags; all are reversible inside the SCM backend
Durable consequence: none; no migration, interface, stored-data, or topology change
Existing-decision search: docs/arc42/adr (ADR-071 backend selection and ADR-072 witness-bounded publication); neither decides optional index locks
ADR action: NONE
ADR target: none
```

---

## Status

STATUS: DONE
