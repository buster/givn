# arc42 Documentation Update: add-default-rebuild-setting

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | The change adds one optional advisory setting; no goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | Yes | TC-54 names the `givn/ise.yaml` `guidance:` keys and the managed writes. | Added `default_rebuild` (default `false`), its two meanings, the non-boolean refusal, and the nested backfill write. |
| 3 | 03 context-and-scope | Yes | The `givn/ise.yaml` context row described the upgrade backfill as an append-only block write, which the nested insertion falsifies. | Named the nested `default_rebuild` insertion and the untouched cases in that row. |
| 4 | 04 solution-strategy | No | The solution stays one optional key behind the existing strict loader and one advisory line in the served guidance. | |
| 5 | 05 building-block-view | Yes | `config::ise` owns the key scan and the backfill text; `cli::migration` owns the managed allowlist. | `backfill_guidance` gains the nested insertion responsibility; the migration allowlist wording covers the inserted key. |
| 6 | 06 runtime-view | Yes | The upgrade backfill gains two branches and the served guidance states the rebuild trigger. | Append the whole block when absent, insert the line inside a block-style `guidance:` block, otherwise leave untouched; `design` and `ise` gain the `Default rebuild` line. |
| 7 | 07 deployment-view | No | The change ships in the existing binary; no new service, runtime dependency, or deployment unit. | |
| 8 | 08 crosscutting-concepts | Yes | 8.2 owns the Ise configuration authority and its migration exception. | Named `default_rebuild`, its default, its refusal, and the nested insertion while flow-style and unparsable documents stay untouched. |
| 9 | 09 architecture-decisions | Yes | ADR-010 owns the `givn/ise.yaml` configuration contract and its managed writes. | Extended the ADR-010 amendment row and history with the new key and the nested backfill consequence. |
| 10 | 10 quality-requirements | No | No new quality scenario, threshold, or quality attribute target. | |
| 11 | 11 risks-and-technical-debt | Yes | R-175 records the actionable limit of the textual backfill. | Extended it to the nested insertion limit: a block whose indented guidance keys cannot be located receives no new line. |
| 12 | 12 glossary | Yes | `Ise guidance` enumerates the guidance keys. | Added `default_rebuild` and kept the `Ise guidance` / `Ise rebuild decision` contrast. |

## Notes

No diagram changes. The change adds one advisory key and one nested text insertion; it adds no component, command, or deployment boundary.

## ADR qualification

```text
Architectural commitment: the `givn/ise.yaml` configuration contract and its managed write, which mutates a project-owned file inside the optional `guidance:` block.
Real alternatives: boolean `default_rebuild` versus the `trigger: explicit | always` and `rebuild: explicit | always` enums; nested insertion versus leaving an existing block untouched.
Durable consequence: a project-owned file is mutated inside a nested block, so reversal requires a migration that removes the key or returns the file to the loader defaults.
Existing-decision search: ADR-010 owns `givn/ise.yaml` as a configuration authority and the `guidance:` amendment; ADR-023 owns the managed upgrade and its allowlist. No new component, authority, storage, or deployment boundary qualifies a new record.
```

```text
ADR action: AMEND_ADR
ADR target: ADR-010
```

## Status

STATUS: DONE
