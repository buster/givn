# Proposal: status-visual-approval

## Release note

`givn status` reports the effective `visual-approval` policy in text and JSON output for the project and for each named change.

## Use-Case Context

- Use-case ID: `inspect-change-state`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`; the change extends the status text and JSON the developer reads to understand the active workflow state.

## Review Context

- Review kind: self-review
- Reason: This is a small, single-capability extension of status reporting with no architectural boundary change; no independent reviewer context is available, so design review runs in the same context.

## Problem / Opportunity

`givn status` reports the active SCM backend, effective user interfaces, change stage, artifacts, verification state, and next action. It does not report the effective `visual-approval` policy.

A developer who sets `visual-approval: required` or `optional` in `givn/config.yaml` cannot confirm the effective value from `givn status`. The gap matters most for an active change: Givn freezes the policy in the change lock when the change starts, so a later project configuration edit does not change that change's policy. Without a status line, the developer must read `givn/config.yaml` and `givn/changes/<id>/config-lock.yaml` by hand to know which policy applies.

## Proposed Solution

`givn status` reports the effective `visual-approval` policy as a `Visual approval: required|optional` line in text output and as a top-level `"visual_approval": "required"|"optional"` field in JSON output.

For a project-wide view, the reported value is the current project policy; an absent key or missing configuration reports `optional`. For a named active or archived change, the reported value is the policy frozen for that change, not a later project edit. The report covers every existing status view: the no-change view, the active-change list, the single-change detail view, and the archived-change view.

Status remains read-only: reporting the policy runs no verification, mutates no configuration, lock, artifact, or receipt, and leaves the existing status output and exit behavior unchanged.

## Capability Routing

`givn spec route --change status-visual-approval` reported no signal (top candidates tied at 17.00). The decision is recorded directly without a recommendation column.

| Proposed capability | Decision | Rationale |
|---|---|---|
| `report-change-status` | `EXTEND report-change-status` | The behavior extends the status report the developer reads to understand the current project and change state under the `inspect-change-state` use case. |

## Out of Scope

- Changing `visual-approval` parsing, accepted values, default resolution, or change-lock freezing.
- Changing approval requests, receipts, digests, or review and archive gates.
- Adding other configuration keys to status output or changing the existing `User interfaces:` and SCM lines.
- Adding a new command, flag, or output format beyond the new status line and JSON field.

## Open Questions

None.
