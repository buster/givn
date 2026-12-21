# arc42 Documentation Update: embed-test-quality-rules

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes; the change sharpens existing authoring guidance only. | |
| 2 | 02 architecture-constraints | No | No architecture constraint, stack rule, or configuration version changes. | |
| 3 | 03 context-and-scope | No | The same `givn instructions` surface serves the same ids; no new external system or user surface is added. | |
| 4 | 04 solution-strategy | No | The embedded-asset and facet-cascade strategy is unchanged; the change edits existing instruction text. | |
| 5 | 05 building-block-view | No | No module, Component interface, adapter, or responsibility changes. | |
| 6 | 06 runtime-view | No | The instruction resolution, rendering, extension, and serving flows are unchanged; only asset text changes. | |
| 7 | 07 deployment-view | No | No deployment, packaging, binary, or footprint change. | |
| 8 | 08 crosscutting-concepts | No | The guidance ownership, cascade, and content mechanism are unchanged; §8.3a only names the normative owners and does not list the individual rules. | |
| 9 | 09 architecture-decisions | No | No architectural commitment qualifies for an ADR; the decision stays in the existing instruction-asset ownership documented in `design.md`. | |
| 10 | 10 quality-requirements | No | No quality scenario or threshold changes. | |
| 11 | 11 risks-and-technical-debt | No | No ADR and no actionable unresolved downside requires a chapter 11 entry; the rules remain non-gating guidance. | |
| 12 | 12 glossary | No | Chapter 12 is a pointer to `docs/glossary.md` and carries no definitions; the glossary gains two term definitions and the chapter file stays unchanged. | |

## Notes

The existing-decision search over the chapter-09 register and
`docs/arc42/adr/` found no record that owns specific authoring-rule text.
ADR-048 owns the machine-readable instruction contract, ADR-077 owns stack
instruction composition, and ADR-010 owns the manifest overlay and facet
cascade; none of them changes.

```text
Architectural commitment: none — the rules are embedded text inside the existing instruction assets and add no module, contract, dependency, or runtime boundary.
Real alternatives: place the rules in the built-in instruction assets, keep them as project extensions, or add a configurable addon; only the built-in assets make the rules the default without a project action.
Durable consequence: none — reversal edits instruction text and its content assertions with no migration, data change, or external contract change.
Existing-decision search: chapter 09 register and docs/arc42/adr/ checked; ADR-010, ADR-048, and ADR-077 keep their scope and need no amendment.
ADR action: CANONICAL_ARTIFACT
ADR target: assets/instructions/*.md and givn/changes/embed-test-quality-rules/design.md
```

No durable arc42 chapter is edited. `docs/glossary.md` and `CHANGELOG.md` are
updated in place as project documentation, not architecture chapters.

---

## Status

STATUS: DONE
