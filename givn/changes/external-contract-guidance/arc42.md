# arc42 Documentation Update: external-contract-guidance

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes; the change adds authoring guidance for external contracts. | |
| 2 | 02 architecture-constraints | No | No architecture constraint, stack rule, or configuration version changes; the guidance text references the chapter when a consuming project has a durable external contract, but Givn's own constraints do not change. | |
| 3 | 03 context-and-scope | No | The same `givn instructions` and `givn eject` surfaces serve the same ids; no new external system or user surface is added. | |
| 4 | 04 solution-strategy | No | The embedded-asset and facet-cascade strategy is unchanged; the change edits existing instruction and template text. | |
| 5 | 05 building-block-view | No | No module, Component interface, adapter, or responsibility changes. | |
| 6 | 06 runtime-view | No | The instruction resolution, rendering, extension, and ejection flows are unchanged; only asset text changes. | |
| 7 | 07 deployment-view | No | No deployment, packaging, binary, or footprint change. | |
| 8 | 08 crosscutting-concepts | No | The guidance ownership, cascade, and content mechanism are unchanged; §8.3a names the normative owners and does not list individual rules. | |
| 9 | 09 architecture-decisions | No | No architectural commitment qualifies for an ADR; the decision stays in the existing instruction and template asset ownership documented in `design.md`. | |
| 10 | 10 quality-requirements | No | No quality scenario or threshold changes. | |
| 11 | 11 risks-and-technical-debt | No | No ADR and no actionable unresolved downside requires a chapter 11 entry; the rules remain non-gating guidance. | |
| 12 | 12 glossary | No | Chapter 12 is a pointer to `docs/glossary.md` and carries no definitions; no term change is required. | |

## Notes

The existing-decision search over the chapter-09 register and
`docs/arc42/adr/` found no record that owns specific authoring-rule text.
ADR-048 owns the machine-readable instruction contract, ADR-077 owns stack
instruction composition, and ADR-010 owns the manifest overlay and facet
cascade; none of them changes.

```text
Architectural commitment: none — the rules are embedded text inside the existing instruction and template assets and add no module, contract, dependency, or runtime boundary.
Real alternatives: place the rules in the built-in instruction assets and template, keep them as project extensions, or add a configurable addon; only the built-in assets make the rules the default without a project action.
Durable consequence: none — reversal edits instruction and template text and its content assertions with no migration, data change, or external contract change.
Existing-decision search: chapter 09 register and docs/arc42/adr/ checked; ADR-010, ADR-048, and ADR-077 keep their scope and need no amendment.
ADR action: CANONICAL_ARTIFACT
ADR target: assets/instructions/*.md, assets/templates/design.md, and givn/changes/external-contract-guidance/design.md
```

No durable arc42 chapter is edited.

---

## Status

STATUS: DONE
