# arc42 Documentation Update: thoroughness-before-reduction

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes; the secondary goals (agent ergonomics, non-redundant documentation) stay as recorded. | |
| 2 | 02 architecture-constraints | No | No new technical, legal, or organizational constraint; the legacy configuration keys and the file formats are unchanged. | |
| 3 | 03 context-and-scope | No | The same external surface (`AGENTS.md` fenced blocks, served instructions, generated skills) is written; only its content and first-insertion position change. | |
| 4 | 04 solution-strategy | No | The embedded-asset plus renderer strategy and the skills-only invocation surface are unchanged. | |
| 5 | 05 building-block-view | Yes | The `cli::agents_block` and `cli::project_hint` responsibility now includes first-insertion placement and in-place refresh. | Updated the module row to name the placement rule. |
| 6 | 06 runtime-view | Yes | `givn init` and `givn skills sync` write the project block at a new position on first insertion. | 6.1 states the leading-heading position and the in-place refresh. |
| 7 | 07 deployment-view | No | No packaging, install, or runtime footprint change. | |
| 8 | 08 crosscutting-concepts | Yes | The managed-block section and the retired-skill reconciliation both change. | 8.7 names the first-insertion position; 8.28 adds `givn-dev-principles`, the per-name manual transition, and the retired-id refusal. |
| 9 | 09 architecture-decisions | No | No architectural commitment or durable boundary changes; the qualification below routes both candidates to canonical artifacts. | |
| 10 | 10 quality-requirements | No | No new quality scenario or attribute; the serving and reconciliation requirements are covered by existing scenarios. | |
| 11 | 11 risks-and-technical-debt | No | No new ADR, so no actionable unresolved ADR downside to track; the guidance is advisory and already covered by the existing self-reported evidence rows. | |
| 12 | 12 glossary | No | No new domain term; `Skill`, `Instruction`, and `Managed block` keep their meanings. | |

## ADR qualification

Candidate 1: first-insertion placement of the `givn-project` block.

- Architectural commitment: no. It fixes a write position in a user-owned text file; it changes no component boundary, dependency direction, or deployment boundary.
- Real alternatives: yes. Proposal D1 records top-under-heading versus bottom-append.
- Durable consequence: no. Givn never moves an existing block, so a reversal affects only projects initialized after the change; no migration or broad interface change is required.

Route: `CANONICAL_ARTIFACT` to `givn/specs/initialize-project/initialize-a-project.feature`.

Candidate 2: retirement of the `dev-principles` instruction and the `givn-dev-principles` skill.

- Architectural commitment: no. ADR-013 already fixes the skills-only invocation surface; removing one skill from the generated set changes no target, format, or boundary.
- Real alternatives: yes. Proposal D2 records folding into `steps` versus keeping the standalone pair.
- Durable consequence: no. Reversal re-adds one asset, one skill template, and two list entries; no persisted state or external contract changes.

Route: `CANONICAL_ARTIFACT` to `givn/specs/obtain-effective-guidance/serve-extended-rules.feature`.

Existing-decision search: ADR-013 (agent integration) owns the skills-only surface and stays true without amendment; ADR-010 (manifest overlay) is untouched. No candidate routes to `NEW_ADR`, `AMEND_ADR`, or `SUPERSEDE_ADR`.

## Notes

- The change edits `docs/arc42/05-building-block-view.md`, `docs/arc42/06-runtime-view.md`, and `docs/arc42/08-crosscutting-concepts.md` only.
- No Mermaid diagram changes: the design carries the flow diagram and the durable chapters keep their existing diagrams.
- `docs/reference.md`, `assets/`, and `src/` edits are implementation work recorded in `design.md`.

## Status

STATUS: DONE
