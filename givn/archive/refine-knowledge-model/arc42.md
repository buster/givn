# arc42 Documentation Update: refine-knowledge-model

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No new goal, stakeholder, or quality attribute is introduced. | |
| 2 | 02 architecture-constraints | Yes | The knowledge vault ownership, canonical link direction, and check boundary become durable constraints. | Added TC-60 for the shared knowledge vault contract. |
| 3 | 03 context-and-scope | No | No new external system, user-facing surface, bounded context, or context-map entry is introduced; the knowledge check CLI keeps its command surface and removes an unused subcommand. | |
| 4 | 04 solution-strategy | No | The single-binary, embedded-asset, addon-based strategy is unchanged. | |
| 5 | 05 building-block-view | Yes | The `cli::knowledge` module now owns the refined vault validation contract and persona resolution changes touch existing modules. | Added the `cli::knowledge` module row and diagram node. |
| 6 | 06 runtime-view | No | Knowledge validation remains part of the existing `givn check` and `givn archive` gate flow; no new runtime sequence is introduced. | |
| 7 | 07 deployment-view | No | The binary, footprint, distribution, and upgrade mechanics are unchanged. | |
| 8 | 08 crosscutting-concepts | Yes | The shared vault contract governs ownership, canonical relation direction, persona resolution, and check boundaries across tools. | Added section 8.32 describing the shared knowledge vault contract. |
| 9 | 09 architecture-decisions | Yes | The ownership and link-direction boundary is an architecturally significant decision with migration consequences. | Recorded ADR-083 in the ADR register and index. |
| 10 | 10 quality-requirements | No | No new quality scenario or quality goal is introduced; the existing verification gate remains the evidence. | |
| 11 | 11 risks-and-technical-debt | No | No actionable unresolved downside remains after the migration is planned for this repository; the tradeoffs are recorded with ADR-083. | |
| 12 | 12 glossary | No | No new domain term is added to the shared vocabulary; chapter 12 remains a pointer to `knowledge/terms/TERM-*.md`. | |

## ADR qualification

```text
Architectural commitment: the durable ownership and link-direction contract of the shared Kokomo/Givn knowledge vault, including the shared Term/Persona boundary and the Givn-to-Kokomo dependency direction
Real alternatives: keep the generated use-case index and mixed directions; remove the index/sync with child-owned process links, shared Term/Persona ownership, and scoped acceptance-criterion coverage; remove only the index while keeping mixed directions and duplicated persona storage
Durable consequence: existing vaults must migrate record fields, owners, and links; reversing the contract requires another schema and record migration across projects and persona consumers
Existing-decision search: active ADR register checked; no ADR records the shared knowledge vault ownership or link-direction contract
ADR action: NEW_ADR
ADR target: docs/arc42/adr/ADR-083-knowledge-vault-contract.md
```

## Notes

The Givn repository's checked-in `knowledge/` vault is a minimal demo fixture; it is migrated with the same schema and conventions as other projects. The kokomotest vault migration is tracked outside this change after archive.

## Status

STATUS: DONE
