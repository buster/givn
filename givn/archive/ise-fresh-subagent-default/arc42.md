# arc42 Documentation Update: ise-fresh-subagent-default

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality goal changes; the existing advisory-guidance goal is unchanged. | |
| 2 | 02 architecture-constraints | No | The schema, default value, loader strictness, and TC-54 constraint are unchanged; only the field's advisory meaning and served text change. | |
| 3 | 03 context-and-scope | No | The same `givn instructions` ids and the same `givn/ise.yaml` authority are read; no external system or user surface is added. | |
| 4 | 04 solution-strategy | No | The instruction-asset and guided-file strategy is unchanged; the change edits existing text and one renderer. | |
| 5 | 05 building-block-view | No | `ConfiguredGuidanceRenderer`, `RebuildGuidance`, and the guidance vocabulary policy keep their responsibilities and call surfaces. | |
| 6 | 06 runtime-view | Yes | The served `design`, `ise`, and `steps` guidance now states the configured default, the explicit human override, and the handover for both boolean values. | Updated 6.3 to name the default and override rule served with the configured guidance. |
| 7 | 07 deployment-view | No | No deployment, packaging, or runtime footprint change. | |
| 8 | 08 crosscutting-concepts | Yes | The working-tree rebuild section must state that the rebuild context comes from the default or an explicit human request, and that the configuration is never edited for a one-off request. | Updated 8.29 with the default, override, and no-edit rule. |
| 9 | 09 architecture-decisions | Yes | ADR-010 owns the `givn/ise.yaml` guidance schema and previously recorded `fresh_subagent` as a request to run in a fresh subagent. | Amended ADR-010 with the default/override/no-edit semantics. |
| 10 | 10 quality-requirements | No | No new quality scenario or attribute; the existing advisory-guidance requirements cover the changed sentences. | |
| 11 | 11 risks-and-technical-debt | Yes | R-176 still records that `Rebuild execution` is self-reported; the new risk is that an agent records a one-off request by editing the project default. | Extended the R-174 to R-176 row with the explicit-request rule and the design-review finding for a configuration edit. |
| 12 | 12 glossary | Yes | `Ise guidance` and `Rebuild execution` gain the default and override meaning. | Updated the `Ise guidance` entry and clarified `Rebuild execution` in `docs/glossary.md`. |

## ADR qualification

ADR action: AMEND
ADR target: `docs/arc42/adr/ADR-010-manifest-overlay.md`

- **Architectural commitment: yes, existing commitment.** ADR-010 already owns the `givn/ise.yaml` guidance schema. The change alters the meaning of the existing `fresh_subagent` field, not the schema, but the ADR's recorded semantics must stay true.
- **Real alternatives: yes.** The proposal records naming the rebuild subagent versus using only fresh-context vocabulary, and recording `Rebuild execution` for every rebuild versus only for a fresh context. Both choices shape the served contract.
- **Durable consequence: yes, text-level.** Changing the field's meaning changes what every served design, ise, and steps instruction says and what every rebuilding change records. Reversal would require another guidance and ADR amendment.
- **Existing-decision search: ADR-010.** ADR-010 records `fresh_subagent` and the guidance schema; no other ADR owns the rebuild context or the guidance renderer.

Route `AMEND`: extend ADR-010's existing `configure-ise-rebuild-guidance` amendment with the new default, override, and no-edit semantics. No new ADR is created, and no ADR is superseded.

## Notes

- `fresh_subagent` remains a boolean with the same default and strict-loader refusals; no schema or gate changes.
- `Rebuild execution` remains design prose inside the existing `Ise rebuild decision` entry, not a parsed field.
- The guidance vocabulary scan now distinguishes the review context from the rebuild context; no other guidance asset may name a subagent.
- No Mermaid diagram changes in the durable chapters; the design carries the flow diagram.

## Status

STATUS: DONE
