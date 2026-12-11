# Proposal: fix-ise-disabled-isolation

## Release note

> A project that disables Ise now behaves as if Ise were absent: its command,
> instructions, guidance, checks, and drift reports disappear, while
> `givn addons list` stays the one place that discovers the addon.

## Use-Case Context

- Use-case ID: none
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role,
  givn-maintainer--owner — the CLI surface and served guidance change for all
  three.

## Review Context

- Review kind: self-review
- Reason: localized behavior correction across one CLI surface and three
  gates; no independent review was requested.

## Problem / Opportunity

Disabling the `ise` addon project-wide is not a complete off switch. A change
whose add-on lock records `ise: true` still activates the old boundary check,
the archive guard, and the adopted-rebuild test-level rule after the project
disabled the addon. `givn check design` prints `✓ ise rebuild decision passed`
even when no Ise function ran. Review and archive report `ise: enabled ->
disabled` as add-on drift although the operator deliberately disabled the
addon.

The served guidance leaks the same state. Three passages in the design,
design-review, and review instructions describe replaceable `source:` roots and
adopted rebuilds without any add-on condition, so an off project receives Ise
rules. The command surface still advertises `givn ise` in top-level help,
`givn help ise`, and `givn ise --help`; `givn instructions ise` answers with
`enable it with givn addons enable ise`; and the unknown-instruction diagnostic
lists `ise` among the known ids. Every one of those paths is an enable tip or a
discovery channel in a workflow that should not mention Ise at all.

## Proposed Solution

- A project that disables `ise` exposes no Ise command: top-level help,
  `givn help`, `givn help ise`, and `givn ise --help` do not list it, and the
  `ise` word is an unrecognized subcommand. `givn addons list` still reports
  the addon, its state, and its materialization; explicit `givn addons
  enable ise` and `givn addons disable ise` continue to work.
- `givn instructions ise` answers as an unknown instruction id. The diagnostic
  names no enable tip and does not list `ise` among the known instruction ids.
- With `ise` off, the served design, design-review, and review instructions
  contain no replaceable-`source:` rule and no adopted-rebuild rule. The same
  instructions while the project keeps `ise` enabled retain the current Ise
  guidance.
- `givn check design` reports no Ise success when no Ise gate ran.
- With `ise` off, review, tasks, and archive read no Ise configuration and run
  no Ise boundary, retained-path, or adopted-rebuild check, even when the
  change's add-on lock records `ise: true`. Review and archive report no Ise
  drift; drift for every other addon is unchanged.
- A new change in an off project records no `ise` key in its add-on lock. If
  the project enables `ise` later, that change stays opted out and reports no
  drift. A change created while `ise` was on keeps its recorded `ise: true`
  lock, which still governs while the project stays on.
- Existing Ise configurations, change directories, and archive candidates are
  never deleted.

## Capability Routing

`givn spec route` reported no signal; each decision is recorded here with its
rationale.

| Proposed capability | Decision | Rationale |
|---|---|---|
| serve-extended-rules | `EXTEND obtain-effective-guidance/serve-extended-rules` | The command help, instruction ids, and served instruction text are this capability's observable surface. |
| givn-workflow-enforcement | `EXTEND verify-change/givn-workflow-enforcement` | The design success line, the boundary preflight, and the review drift diagnostic belong to the change-scoped checks. |
| require-durable-retained-paths | `EXTEND archive-change/require-durable-retained-paths` | The archive boundary guard and the archive drift diagnostic are this capability's archive behavior. |
| create-a-change | `EXTEND create-change/create-a-change` | The change-start add-on lock and its omission of an off opt-in addon belong to change creation. |
| check-frozen-specification | `EXTEND rebuild-in-working-tree/check-frozen-specification` | The explicit `givn ise check` refusal is now an unrecognized subcommand while the addon is off. |
| clean-replaceable-source | `EXTEND rebuild-in-working-tree/clean-replaceable-source` | The explicit `givn ise clean` refusal is now an unrecognized subcommand while the addon is off. |

## Out of Scope

- Removing `givn/ise.yaml`, old change directories, archive candidates, or any
  other working file.
- Changing the behavior of any addon other than `ise`.
- Rewriting static guides, reference documentation history, ADRs, or the
  `givn addons list` description.
- Removing the Ise implementation, its library entry points, or its diagnostic
  messages for an explicit library call.
- Benchmark or performance behavior.

## Open Questions

None.
