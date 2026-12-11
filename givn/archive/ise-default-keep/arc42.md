# arc42 Documentation Update: ise-default-keep

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | No | No legal, technical, or organizational constraint changes. | |
| 3 | 03 context-and-scope | No | The external interface is unchanged; only the content of a generated project file changes. | |
| 4 | 04 solution-strategy | No | The same CLI commands and filesystem boundary are used. | |
| 5 | 05 building-block-view | Yes | A new module owns seed selection and template rendering. | The module table now names `ise::scaffold` with the Ise configuration seed responsibility. |
| 6 | 06 runtime-view | No | No new flow or sequence; the existing enable and upgrade flows call a different renderer. | |
| 7 | 07 deployment-view | No | No deployment, packaging, or runtime topology change. | |
| 8 | 08 crosscutting-concepts | Yes | The configuration-authority and frozen-Specification sections describe the missing-file scaffold. | The missing-file scaffold is now seeded; `ise.yaml` remains a read-only strict configuration apart from the scaffold and guidance backfill. |
| 9 | 09 architecture-decisions | No | No qualifying ADR. The seed is a reversible scaffold default, not a lasting component, contract, or migration boundary. | |
| 10 | 10 quality-requirements | No | No new quality scenario or measurable quality goal. | |
| 11 | 11 risks-and-technical-debt | No | No actionable unresolved downside; the seed is editable and the clean gate is explicitly unchanged. | |
| 12 | 12 glossary | Yes | The change introduces the Ise configuration seed term. | The glossary defines the seed and its anti-terms; chapter 12 links to it. |

## Notes

```text
Architectural commitment: none
Real alternatives: broad keep trees versus an explicit durable-path list; both are reversible by editing the generated file
Durable consequence: none; no migration, interface, or stored-data change
Existing-decision search: docs/arc42/adr (ADR-081 worktree-first Ise rebuild is related to the Ise workflow but not to scaffold content); no existing record owns the seed
ADR action: NONE
ADR target: none
```

---

## Status

STATUS: DONE
