# arc42 Documentation Update: status-changed-scenario-verification

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | No | The receipt and gate constraints are unchanged; status only projects their state. | |
| 3 | 03 context-and-scope | No | No external system, command, or interface is added; an existing status output is relabeled. | |
| 4 | 04 solution-strategy | No | The spec-driven workflow and receipt strategy are unchanged. | |
| 5 | 05 building-block-view | No | No building block or Component interface is added or repartitioned. | |
| 6 | 06 runtime-view | Yes | §6.5 describes the `givn status` runtime surface and §6.7.1 the change receipt. | §6.5 documents the `Changed-scenario verification` block, states, and gates; §6.7.1 maps status labels to receipt freshness. |
| 7 | 07 deployment-view | No | No deployment, packaging, or binary change. | |
| 8 | 08 crosscutting-concepts | No | Receipt freshness and filesystem-derived state rules are unchanged; status only renders them. | |
| 9 | 09 architecture-decisions | No | No decision qualifies for an ADR: this is a local status projection with no durable contract or migration boundary. | |
| 10 | 10 quality-requirements | No | No quality scenario or threshold changes. | |
| 11 | 11 risks-and-technical-debt | No | No ADR and no actionable unresolved downside requires a chapter 11 entry. | |
| 12 | 12 glossary | No | No new arc42 glossary term; the project domain glossary `docs/glossary.md` names the status display term within the existing receipt entry. | |

## Notes

The existing-decision search over the chapter-09 register and
`docs/arc42/adr/` found no status-output record. Receipt ownership remains in
ADR-070; this change adds no new architectural decision.

```text
Architectural commitment: none — status output extends the existing CLI adapter in src/cli/status.rs and the state projection in src/state.rs.
Real alternatives: report the receipt as a named block and structured JSON object, or keep the ambiguous single Verification string.
Durable consequence: none — reversal changes one text block and one JSON field with no migration or external contract.
Existing-decision search: chapter 09 register and docs/arc42/adr/ have no status-output record; ADR-070 owns the receipt freshness rule itself.
ADR action: CANONICAL_ARTIFACT
ADR target: docs/reference.md `givn status` row and `Changed-scenario verification in status` section, with the rationale in design.md
```

`docs/arc42/06-runtime-view.md`, `docs/reference.md`, `docs/workflow.md`, and
`docs/glossary.md` are updated in place. The receipt schema and gate behavior
stay unchanged.

---

## Status

STATUS: DONE
