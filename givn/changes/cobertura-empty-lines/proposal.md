# Proposal: cobertura-empty-lines

## Release note

Givn coverage accepts Cobertura reports whose classes contain no executable lines and still reports the other touched files.

## Use-Case Context

- Use-case ID: measure-scenario-coverage (shared Cobertura parsing also serves extract-coverage-gate)
- Ideation topic: none
- Seed path: none
- Confirmed Personas: none — developer CLI coverage reporting, no rendered interface

## Review Context

- Review kind: self-review
- Reason: Bounded parser tolerance fix in the existing Cobertura reader with one new delta scenario and classic parser tests.

## Problem / Opportunity

A valid Cobertura report may contain a class with an empty `<lines>` element for a source file that has no executable statements, such as an empty Python package initializer. `givn coverage` and the archive coverage gate reject the whole report with `missing field 'line'` and report invalid coverage output, even when every other class carries valid line data. The developer cannot measure coverage for a project that has such a file.

Givn also silently accepts a Cobertura report that lacks the `<packages>` wrapper because the package list defaults to empty; such a report has no per-file line data and `givn coverage` prints no touched files. That malformed shape is not part of this change's acceptance criteria and is recorded as a separate hardening opportunity.

## Proposed Solution

A Cobertura report whose classes include one or more classes with an empty `<lines>` element is accepted. The empty classes contribute no touched files, no covered lines, and no valid lines. The remaining classes still produce their touched files with covered and valid line counts and compact line ranges, and the measurement exits successfully.

Empty container elements in the Cobertura structure are tolerated consistently: an empty `<lines>`, an empty package list, and an empty class list each read as an empty collection instead of failing the report.

## Capability Routing

| Proposed capability | Decision | Rationale |
|---|---|---|
| measure-scenario-coverage | `EXTEND measure-scenario-coverage` | The existing capability owns Cobertura report parsing and touched-file reporting for `givn coverage`. |

## Out of Scope

- Rejecting aggregate-only Cobertura reports that have counters but no per-file classes. That validation hardening is a separate change because existing archive fixtures use aggregate-only reports.
- Changing Cobertura line-number or branch semantics, coverage merge behavior, or the coverage command contract.
- Changing the archive coverage gate's aggregate validation or README output.

## Open Questions

None.
