# arc42 Documentation Update: strengthen-fresh-context-rebuild-guidance

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality goal changes; the change strengthens guidance for the existing fresh-context rebuild requirement. | |
| 2 | 02 architecture-constraints | No | No configuration schema change; `guidance.fresh_subagent` keeps its type, default, and strict-loader refusals (TC-54). | |
| 3 | 03 context-and-scope | No | No external system or user-facing surface change; the same `givn instructions` ids and text channel serve the new sentences. | |
| 4 | 04 solution-strategy | No | The instruction-asset and runtime-text strategy is unchanged; the change adds sentences to existing assets and one constant. | |
| 5 | 05 building-block-view | No | No component responsibility change; `ConfiguredGuidanceRenderer` and `RebuildGuidance` keep their responsibilities and call surfaces. | |
| 6 | 06 runtime-view | Yes | The served `design`, `ise`, and `steps` guidance gains the handover rule and the `same context` fallback. | Named the fresh-context handover, the withheld material, and the fallback in 6.3, including the `Rebuild execution` record in the design output. |
| 7 | 07 deployment-view | No | No deployment, packaging, or runtime footprint change; only served text changes. | |
| 8 | 08 crosscutting-concepts | Yes | The Ise guidance section must state that a configured requirement now becomes an operative change record, `Rebuild execution`. | Added the conditional record rule, the not-an-axis statement, and the no-gate boundary to 8.2. |
| 9 | 09 architecture-decisions | No | No new architecture decision; advisory guidance is extended, and no component, storage, or deployment boundary moves. The ADR qualification below records the `NO_ADR` route. | |
| 10 | 10 quality-requirements | No | No new quality scenario or quality attribute; the existing advisory-guidance requirements cover the added sentences. | |
| 11 | 11 risks-and-technical-debt | Yes | New risk: `Rebuild execution` is self-reported, so a claimed fresh context is unverifiable. | Added R-176 with the recorded value and the design-review and review findings as the mitigation. |
| 12 | 12 glossary | Yes | New domain term `Rebuild execution`. | Added the glossary entry with its contrast to `Ise rebuild decision` and its status as a recorded design value. |

## ADR qualification

ADR action: NO_ADR
ADR target: `create-change/ise-rebuild-decision` and the instruction assets

- **Architectural commitment: no.** The change edits instruction text and adds one recorded value inside an existing decision entry. No component, ownership, dependency, storage, or deployment boundary moves.
- **Real alternatives: yes, but reversible text.** The proposal records materially different options for where the execution value lives and what the fresh context receives; each option is text that a later change can reverse.
- **Durable consequence: no migration.** Archived changes without a `Rebuild execution` value stay valid, and no stored data, schema, or cross-command coordination changes.
- **Existing-decision search: no new record.** ADR-010 owns `givn/ise.yaml` and its `guidance:` schema. The guidance semantics live in the `create-change` use cases and the instruction assets. No existing ADR owns the execution value.

Route `NO_ADR`: the rationale is owned by `create-change/ise-rebuild-decision` and the instruction assets (`assets/instructions/design.md`, `assets/instructions/ise.md`, `assets/instructions/design-review.md`, `assets/instructions/review.md`, `assets/instructions/tasks.md`, and `src/cli/instructions.rs`). No ADR file is created and no existing ADR is amended.

## Notes

- The handover rule and the fallback are served by `FRESH_SUBAGENT_GUIDANCE` and the `ise` working-tree step; the record rule lives in the design guidance, design review, review, and tasks assets.
- `Rebuild execution` is design prose inside the existing `Ise rebuild decision` entry, not a parsed field, so no schema or gate changes.
- No Mermaid diagram changes; the affected guidance is text.

## Status

STATUS: DONE
