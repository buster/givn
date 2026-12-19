# arc42 Documentation Update: screen-reference-descriptions

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | Yes | TC-57 is the durable statement of the durable visual contract and Screen reference validation. | TC-57 now requires each embedded canonical reference to carry a short visible description on the same line as the image and records the refusal of a bare image line. |
| 3 | 03 context-and-scope | No | No external system, context, or command surface is added or removed. | |
| 4 | 04 solution-strategy | No | The visual-contract strategy and configuration authority are unchanged. | |
| 5 | 05 building-block-view | No | The existing `visual` screen-description module gains a validation rule; no building block or Component interface changes. | |
| 6 | 06 runtime-view | Yes | The `givn lint` row describes the project screen-description validation surface. | The lint row now names reference descriptions among the validated screen-description fields. |
| 7 | 07 deployment-view | No | No deployment, packaging, or binary change. | |
| 8 | 08 crosscutting-concepts | Yes | The durable visual contract description names the Screen description content. | A Screen description now embeds each canonical reference with a short visible description on the same line as the image; a bare image line is refused. |
| 9 | 09 architecture-decisions | No | No ADR qualifies: this is a local validation and guidance refinement of the existing Screen description contract with no migration or boundary change. | |
| 10 | 10 quality-requirements | No | Existing QC-17 already covers contract clarity for missing durable visual-contract items; no new quality scenario or threshold is added. | |
| 11 | 11 risks-and-technical-debt | No | No new ADR or actionable unresolved downside requires a chapter 11 entry. | |
| 12 | 12 glossary | Yes | The `Screen description` definition names the embedded content, which now includes the visible reference descriptions. | The glossary states that each canonical Screen reference carries a short visible description of the depicted screen state. |

## Notes

The existing-decision search over the chapter-09 register and
`docs/arc42/adr/` found no separate reference-description record. The durable
rule stays in the existing visual-contract constraints and explanations.

```text
Architectural commitment: none — the change tightens validation inside src/visual/screens.rs and the existing Screen description contract.
Real alternatives: require visible per-reference descriptions in every Screen description, or leave descriptions to the surrounding sections and author discretion.
Durable consequence: none — reversal is removing one validation rule and its guidance; existing consumer Screen descriptions must add text to bare reference lines.
Existing-decision search: chapter 09 register and docs/arc42/adr/ have no reference-description record; TC-57 and §8.17 own the durable visual-contract rules.
ADR action: CANONICAL_ARTIFACT
ADR target: docs/arc42/02-architecture-constraints.md TC-57, with the rationale in design.md
```

`docs/arc42/02-architecture-constraints.md`, `docs/arc42/06-runtime-view.md`,
`docs/arc42/08-crosscutting-concepts.md`, `docs/glossary.md`,
`docs/reference.md`, `assets/instructions/design.md`, and
`docs/design/screens/development-report.md` are updated in place.

---

## Status

STATUS: DONE
