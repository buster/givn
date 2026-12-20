<!-- givn:base-sha256:493ae4851871f48ff09a781fe8cb73148b7262de01c038d3ee14e8f1ed523950 -->
# Use case: inspect-change-state

## Level

!

## Actors

- Developer

## Goal

Understand the current change and artifact state without reading workflow files by hand.

## Trigger

The developer requests the current change state.

## Preconditions

- A Givn project exists.

## Main flow

1. The developer requests the state; the system discovers active changes and archive locations.
2. The system reads artifact completion and task progress separately from receipt freshness, using cheap revision and relevant-input information.
3. The system reports changed-scenario verification as its own block or structured JSON object with the receipt condition, the commands that require it, and any tested and current revisions, and distinguishes it from pending archive candidates and proven archives.
4. The system reports the next required workflow action without executing tests or establishing a readiness gate.

## Extensions

- 1: the requested identity is invalid → the request is rejected before any file is read; protects the minimal guarantee.

## Rules

- Skipped artifacts remain visible in status output.
- Uppercase and lowercase completed task markers are equivalent.
- Artifact completion alone never establishes or claims archive readiness.
- Changed-scenario verification reports `not created yet` before the `tasks` artifact is reached; once required, a missing receipt reports `missing`, an unreadable receipt reports `cannot be read`, a receipt that cannot be evaluated reports `cannot be checked`, a green receipt matching current relevant inputs reports `valid for the current inputs`, a reusable receipt across documentation-only revisions reports `valid, only documentation changed since the test` with its tested and current revisions, changed tested executable inputs report `stale` with the stale reasons, and an explicit no-behavior-change declaration reports `not required`.
- Changed-scenario verification is required by `givn check review` and `givn archive`, which consume the change receipt; an explicit no-behavior-change declaration has no required-by command.
- An archive directory with missing or stale archive proof is a pending candidate, not a proven archive. Proven status requires matching archive evidence.
- Text, JSON, list, and detail modes preserve these distinctions using cheap information only; status runs no verification or readiness command and mutates neither artifacts nor receipts.
- Status reports the effective `visual-approval` policy in text and JSON output: a project-wide view reads the current project policy (an absent key or missing configuration reports `optional`), and a named active or archived change reads the policy frozen in its change lock.

## Examples

- A path traversal change identity is rejected before filesystem access.
- A project sets `visual-approval: required`, starts a change, and later edits the project policy to `optional`; status reports `optional` for the project and `required` for that change.
- A change at `arc42-docs-done` reports changed-scenario verification as `pending (first required in tasks)`, while a completed change without a receipt reports `missing` with the rerun command.

## Minimal guarantee

Status inspection does not mutate change artifacts or receipts and never executes verification.

## Success guarantee

The developer can distinguish artifact progress, changed-scenario verification freshness and the commands that require it, pending publication, and proven archive state and identify the next action without mistaking completion for readiness.

## Personas

- developer--primary-user

## Capabilities

- validate-change-ids
- show-skipped-artifacts
- read-task-progress
- report-change-status

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| validate-change-ids | reject unsafe status identity | Consumer invokes givn status with a path traversal change id and gets a clear error |
| show-skipped-artifacts | inspect skipped status | Consumer runs givn status on a change with skipped artifacts and sees them correctly |
| read-task-progress | inspect uppercase task status | Consumer runs givn status on a change with uppercase checkboxes |
| report-change-status | inspect detailed change state (text/JSON and receipt freshness are variants) | Detail mode — active change with all required done (text) |

## Includes

- fragment: support

## Extends

- none

## Out of scope

Mutating change artifacts or completing workflow tasks on the developer's behalf.

## Diagram

```mermaid
flowchart LR
  Developer((Developer)) --> Status[[Request status]]
  Status --> Next[[Show next action]]
```
