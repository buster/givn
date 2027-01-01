# arc42 Documentation Update: rename-knowledge-addon-to-kokomo

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, capability, or stakeholder changes; the `--knowledge` selector in the goal statement keeps its name. | |
| 2 | 02 architecture-constraints | Yes | TC-60 to TC-63 name the `knowledge` addon, `givn knowledge check`, `assets/addons/knowledge/`, and `src/cli/knowledge.rs`. | TC-60, TC-61, TC-62, and TC-63 now name the `kokomo` addon, `givn kokomo check`, `src/kokomo/`, and `assets/addons/kokomo/`; the constraints themselves are unchanged. |
| 3 | 03 context-and-scope | Yes | The CLI row names `givn knowledge status`, `givn addons enable knowledge`, the knowledge addon state, and `givn knowledge check`. | The CLI row and the knowledge-mode paragraphs name `givn kokomo check\|status`, `givn addons enable kokomo`, and the `kokomo` addon, and record that the command is absent from the command tree while the addon is disabled. |
| 4 | 04 solution-strategy | No | The strategy sentence names only knowledge records resolved to linked acceptance criteria; the `--knowledge` flag keeps its name. | |
| 5 | 05 building-block-view | Yes | The building-block table lists `cli::knowledge_flow` and `cli::knowledge`. | The row is now the `kokomo` module (`src/kokomo/mod.rs` façade over `check.rs`, `flow.rs`, and `vault.rs`) with the same responsibility and its consumers. |
| 6 | 06 runtime-view | Yes | Sequence 6.26 and the coverage sequence name `givn knowledge check`, `givn knowledge status`, `cli::knowledge_flow`, and the `knowledge addon is disabled` refusal. | The sequences name `givn kokomo check\|status`, `crate::kokomo::*`, the hidden-command rule, and the `kokomo addon is disabled` refusal; the derivation and order stay unchanged. |
| 7 | 07 deployment-view | No | No project path changes: `knowledge/`, `kokomo/`, and every selected-target skill path keep their names, and the footprint table names no addon id. | |
| 8 | 08 crosscutting-concepts | Yes | §8.32 names the `knowledge` addon, `assets/addons/knowledge/`, `cli::knowledge_flow`, `givn knowledge check`, `givn knowledge status`, and `knowledge addon is disabled`. | §8.32 now names the `kokomo` addon, `assets/addons/kokomo/`, `src/kokomo/flow.rs`, the `givn kokomo check\|status` commands, the hidden command surface, and the retired `givn-knowledge` skill. |
| 9 | 09 architecture-decisions | Yes | ADR-083 records the discovery-state contract behind `addons.knowledge` and `cli::knowledge_flow`; ADR-084 records the `--knowledge` addon gate message. | Both ADR files and their chapter-09 register rows are amended: the config key is `addons.kokomo`, the module is `src/kokomo/`, the command is `givn kokomo check\|status`, and the coverage refusal names the `kokomo` addon. |
| 10 | 10 quality-requirements | Yes | QC-23's stimulus names the knowledge addon state, and QC-24 names the knowledge record selector. | QC-23 and QC-24 name the `kokomo` addon and the `kokomo addon is disabled` refusal; the `--knowledge` selector and its guarantees are unchanged. |
| 11 | 11 risks-and-technical-debt | Yes | R-187 names `givn knowledge check` as the vault validation gate. | R-187 names `givn kokomo check`; R-190 records that a project whose `givn/config.yaml` still carries `addons.knowledge` is refused until the key is renamed, and that a project-authored `givn-knowledge` skill copy is preserved with a manual-transition line. |
| 12 | 12 glossary | No | No new domain term; the chapter only points at the linked glossaries. | |

## Notes

```text
Architectural commitment: one named boundary (`src/kokomo/`) owns the shared vault contract, the vault check, the discovery-state derivation, and the vault scaffold, while the addon id `kokomo` names the configuration key, the CLI command, the instruction, and the addon skill.
Real alternatives: keep the `knowledge` addon id and only rename the CLI command; rename the addon id and leave the vault code inside `src/cli/` (status quo placement); rename the addon id and group the addon's behavior behind one `src/kokomo/` facade (chosen).
Durable consequence: reversal requires coordinated changes across the registry, the manifest key, the retired-key refusal, the command tree gate, the instruction id, the addon skill, 42 template conditionals, the coverage addon gate, and every project's `givn/config.yaml`; the retired `addons.knowledge` key is refused rather than converted.
Existing-decision search: active register checked; ADR-083 owns the shared knowledge vault contract and ADR-084 owns the vaultdb-core coverage resolution, and both name `addons.knowledge` and `cli::knowledge*`; ADR-080 owns the addon materialization declaration; no ADR records the addon id itself.
ADR action: AMEND_ADR
ADR target: docs/arc42/adr/ADR-083-knowledge-vault-contract.md
ADR target: docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md
```

The actionable downside of the amendment is recorded as R-190 in chapter 11.
Diagrams in the updated chapters remain Mermaid; no ASCII art was added.

---

## Status

STATUS: DONE
