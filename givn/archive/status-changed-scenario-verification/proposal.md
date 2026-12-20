# Proposal: status-changed-scenario-verification

## Release note

`givn status` reports changed-scenario verification as a labeled block naming its state, scope, revisions, and gates instead of a bare `Verification:` line.

## Use-Case Context

- Use-case ID: `inspect-change-state`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`, reads status to understand the current change state and the next required action.

## Review Context

- Review kind: self-review
- Reason: The change extends one status text and JSON output block within the existing status adapter and its documentation; no architectural boundary or independent reviewer context is involved.

## Problem / Opportunity

`givn status` prints one line `Verification: <value>` for every active change. The bare word does not say what was verified, which workflow phase owns the evidence, or which gates consume it. Before the `tasks` artifact is reached, the line always says `not checked`, even though no verification is expected yet. A green receipt from an earlier revision prints `documentation-only reuse` without the tested and current revisions, and a stale receipt prints only `stale` without its reasons. Malformed receipts and missing receipts collapse to the same `not checked` value, and the JSON payload repeats the same undifferentiated string.

A developer cannot tell from `givn status --change <id>` whether the line concerns changed-scenario tests, the merged archive suite, visual approval, or something else, nor whether the status applies to the current phase or blocks `review` and `archive` later.

## Proposed Solution

Status replaces the `Verification:` line with a `Changed-scenario verification:` block in text output:

```text
Changed-scenario verification:
  State:  current (127 scenarios at 40fdc0d8)
  Gates:  review, archive
```

The state names the receipt condition: `pending (first required in tasks)` before the `tasks` artifact is reached, `missing` when a required receipt is absent, `unreadable` when the receipt cannot be parsed, `unavailable` when the receipt cannot be evaluated, `current`, `documentation-only reuse` with tested and current revisions, `stale` with its reasons and the rerun command, or `not applicable (Behavior change: none)`. The gates line names `review, archive` for applicable changes and `none` for no-behavior-change changes.

JSON output carries a structured `changed_scenario_verification` object with `state`, `gates`, `detail`, optional `scenarios` and revisions, and `stale_reasons`, replacing the ambiguous `verification` string. Status remains read-only: it runs no verification, mutates no artifact or receipt, and keeps its current exit behavior.

## Capability Routing

`givn spec route --change status-changed-scenario-verification` reported no signal (top candidates tied at 17.00). The decision is recorded directly without a recommendation column.

| Proposed capability | Decision | Rationale |
|---|---|---|
| `report-change-status` | `EXTEND report-change-status` | The behavior changes the status report the developer reads under the `inspect-change-state` use case. |

## Out of Scope

- Changing receipt creation, freshness rules, verification execution, or the `review` and `archive` gates.
- Renaming the receipt file `verification/tasks-verification.json` or changing its schema.
- Changing the `Stage:` labels or archive proof output.
- Adding a new command, flag, or output format.

## Open Questions

None.
