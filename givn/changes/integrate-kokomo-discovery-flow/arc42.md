# arc42 Documentation Update: integrate-kokomo-discovery-flow

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01-introduction-and-goals | No | No new top-level goal, stakeholder, or quality goal is introduced; the capability extends an existing CLI workflow. | |
| 2 | 02-architecture-constraints | Yes | The vault becomes the sole discovery-state source, planning fields enter the vault contract, and four knowledge-mode gates become durable constraints. | Amended TC-60 and added TC-61 for the discovery state, planning fields, hard gates, and the `kokomo/state` ban. |
| 3 | 03-context-and-scope | Yes | The change adds the `givn knowledge status` CLI surface and knowledge-mode discovery output, and the knowledge-base mode requires a bounded-contexts view in chapter 03. | Extended the CLI interface row and scope list; added the `Bounded contexts` section with the BC table, context map, and record links. |
| 4 | 04-solution-strategy | No | The single-binary, embedded-asset, addon-gated strategy is unchanged; the derivation stays inside the existing Rust crate. | |
| 5 | 05-building-block-view | Yes | A new `cli::knowledge_flow` module owns discovery-state derivation and `cli::knowledge` gains the planning gates. | Added the module row and diagram node; updated the `cli::knowledge` and `cli::new` rows. |
| 6 | 06-runtime-view | Yes | New knowledge-mode runtime flow across `givn knowledge status`, `givn instructions`, `givn status`, and the `givn new` vault gate. | Added section 6.26 with the discovery flow and noted the gate and discovery outputs in 6.2, 6.3, and 6.5. |
| 7 | 07-deployment-view | No | The binary, footprint, distribution, and upgrade mechanics are unchanged. | |
| 8 | 08-crosscutting-concepts | Yes | Section 8.32 extends the shared knowledge vault contract with planning fields, hard gates, discovery derivation, and the removed `kokomo/state`. | Added planning-field, hard-gate, and discovery-derivation content to 8.32. |
| 9 | 09-architecture-decisions | Yes | The discovery-flow refinement changes the scope of the shared knowledge vault contract recorded in ADR-083. | Recorded an `AMEND_ADR` amendment of ADR-083 in the chapter-09 register and the ADR file. |
| 10 | 10-quality-requirements | No | No new quality goal or quality scenario is introduced; the existing knowledge check and runner gates remain the evidence. | |
| 11 | 11-risks-and-technical-debt | No | No actionable unresolved downside remains; the vault-only state tradeoff is recorded with ADR-083 and mitigated by draft records and open Feedback. | |
| 12 | 12-glossary | No | No new domain term enters the shared vocabulary; planning field names are vault schema fields documented in the conventions and instructions, and chapter 12 remains a pointer to `knowledge/terms/TERM-*.md`. | |

## ADR qualification

```text
Architectural commitment: the knowledge vault becomes the sole discovery-state source; the CLI derives discovery progress behind addons.knowledge; planning fields and four knowledge-mode gates belong to the vault contract, and kokomo/state is removed
Real alternatives: keep kokomo/state handoff files, duplicate the derivation in skill-side scripts, or keep validation advisory
Durable consequence: removing kokomo/state and adding the gates changes every knowledge-mode project's vault and skill workflow; reversing it requires another schema, skill, and vault migration
Existing-decision search: active and archived ADR registers checked; ADR-083 governs the shared knowledge vault contract and is refined by this change
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-083-knowledge-vault-contract.md
```

## Notes

The repository's checked-in `knowledge/` vault remains a minimal demo fixture;
the updated schema and gates apply to it as to every other knowledge-mode
project. The empty `kokomo/state` directory in this checkout is removed during
implementation so the new state-directory ban passes.

## Status

STATUS: DONE
