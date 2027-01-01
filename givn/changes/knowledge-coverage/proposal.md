# Proposal: knowledge-coverage

## Release note

Measure code coverage for knowledge records by resolving their linked acceptance criteria to tagged Gherkin scenarios.

## Use-Case Context

- Use-case ID: measure-scenario-coverage
- Kokomo story and acceptance criterion IDs: none
- Confirmed Personas: none (CLI capability without a persona-specific interface contract)

## Review Context

- Review kind: self-review
- Reason: Extends the existing scenario coverage selector and reporting contract with knowledge record resolution. No new workflow gates, archive proof semantics, or dependency changes.

## Problem / Opportunity

`givn coverage` selects Gherkin scenarios by path, tag expression, or title. Gherkin scenarios already carry `@AC-*` acceptance-criterion tags, and knowledge records link acceptance criteria to stories, epics, milestones, rules, commands, policies, read models, context interfaces, aggregates, processes, changes, bounded contexts, and subdomains.

The knowledge vault and the coverage command do not meet. A developer who wants the code coverage of one story, rule, command, or bounded context must find its acceptance criteria in `knowledge/`, collect their `@AC-*` tags, and pass them separately to the tag selector. The trace from a knowledge record to its scenarios and touched code is manual and can drift from the vault.

## Proposed Solution

Extend `givn coverage` with a repeatable `--knowledge <ID>` selector that resolves knowledge records to acceptance criteria and selects the scenarios tagged with the resolved `@AC-*` IDs.

- **Addon gate**: `--knowledge` requires the knowledge addon. When the knowledge addon is disabled, the command exits non-zero with a diagnostic containing `knowledge addon is disabled`, names how to enable the addon, and does not invoke the coverage measurement command.
- **Graph resolution**: each requested record ID resolves inside `knowledge/` to all linked `AcceptanceCriterion` (`AC-*`) records. Resolution follows the canonical record relations:

  | Record | Linked acceptance criteria |
  |---|---|
  | `AC-*` | the record itself |
  | `ST-*` | criteria whose `story` links the story |
  | `EP-*` | criteria whose story has an `epic` link to the epic |
  | `MS-*` | criteria whose story has a `milestone` link to the milestone |
  | `RULE-*` | criteria whose `verifies` links the rule |
  | `CMD-*`, `POL-*`, `RM-*`, `IF-*` | criteria whose `uses` links the record |
  | `AGG-*` | criteria that verify a rule whose `constrains` links the aggregate |
  | `PROC-*` | criteria whose story lists the process in `processes`, plus criteria that use a command or policy whose `process` links the process |
  | `BC-*` | criteria whose story has an epic whose `context` links the context; criteria verifying a rule whose `context` links the context or that constrains an aggregate whose `context` links the context; criteria whose story lists a process whose `context` links the context; criteria using a command or policy whose process has that context; criteria using a read model whose source events belong to a process with that context; criteria using a context interface whose relationship links the context as upstream or downstream |
  | `SD-*` | criteria resolved for every bounded context whose `subdomain` links the subdomain |
  | `CHG-*` | criteria whose story is referenced by the change's `implements` |

  Record types outside this table resolve to no acceptance criteria. Every requested record must exist in the knowledge vault and resolve to at least one acceptance criterion.
- **Selection**: the resolved acceptance criteria contribute their `@AC-*` tags as a knowledge selector. A scenario matches when one of its inherited tags equals a resolved acceptance criterion ID. Multiple `--knowledge` values combine with OR. `--knowledge` combined with path, `--tags`, or `--title` combines with AND, following the existing rule that selectors of the same kind combine with OR and selectors of different kinds combine with AND. `--knowledge` is a valid selector on its own and searches the configured features path when no path is given.
- **Refusals**: the command exits non-zero with an actionable diagnostic and does not invoke the coverage measurement command when the knowledge addon is disabled, when a requested record does not exist in `knowledge/`, when a requested record resolves to no acceptance criteria, or when none of the resolved `@AC-*` tags match a scenario in the selected feature corpus. Each diagnostic names the responsible record ID or acceptance criterion ID.
- **Text output**: a `Knowledge trace: <record IDs> -> <acceptance criteria>` line appears before the `Selected scenarios (...)` block and the touched files block, in measurement runs and in `--dry-run`. Record IDs appear in the order first requested with duplicates once; acceptance criteria appear sorted ascending and comma-separated. Runs without `--knowledge` keep the current output unchanged.
- **JSON output**: `--json` adds a `"knowledge"` object with `"records"` (the queried record IDs) and `"acceptance_criteria"` (the resolved `AC-*` IDs) alongside `"level"`, `"scenarios"`, and `"files"`. The `"knowledge"` object is omitted when `--knowledge` is not used, so existing JSON output keeps its current fields and shape.

## Capability Routing

`givn spec route --change knowledge-coverage` reports no signal (the top candidates tie). The knowledge selector belongs to the existing scenario coverage capability.

| Proposed capability | Decision | Rationale |
|---|---|---|
| measure-scenario-coverage | `EXTEND measure-scenario-coverage` | The knowledge selector extends the existing scenario selection, measurement, and reporting capability in the same use case. It adds another selector kind to the same consumer action and no separate user goal. |

## Out of Scope

- **New knowledge records**: adding or changing records, links, schema, or templates in `knowledge/`.
- **Non-resolving record types**: resolving events, terms, goals, personas, decisions, questions, evidence, feedback, or context relationships directly to acceptance criteria.
- **Coverage configuration**: changing the `givn/commands.yaml` schema, coverage command keys, or the measurement environment contract.
- **Archive and README artifacts**: updating README coverage badges or archive coverage files during `givn coverage`.
- **Thresholds and annotations**: coverage thresholds, branch annotations, or inline source snippets.

## Open Questions

None.
