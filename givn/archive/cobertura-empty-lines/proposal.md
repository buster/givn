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

Givn also silently accepts a malformed Cobertura report that declares valid lines but contains no per-file line data, for example a report without the `<packages>` wrapper. `givn coverage` then prints no touched files and the archive coverage gate accepts the report without per-file evidence. The developer receives a successful measurement that does not identify any touched code.

## Proposed Solution

A Cobertura report whose classes include one or more classes with an empty `<lines>` element is accepted. The empty classes contribute no touched files, no covered lines, and no valid lines. The remaining classes still produce their touched files with covered and valid line counts and compact line ranges, and the measurement exits successfully.

Empty container elements in the Cobertura structure are tolerated consistently: an empty `<lines>`, an empty package list, and an empty class list each read as an empty collection instead of failing the report.

A Cobertura report that declares positive valid lines but contains no per-file line data is refused as invalid coverage output. The refusal names the missing per-file line data, and neither `givn coverage` nor the archive coverage gate accepts the malformed report.

## Capability Routing

| Proposed capability | Decision | Rationale |
|---|---|---|
| measure-scenario-coverage | `EXTEND measure-scenario-coverage` | The existing capability owns Cobertura report parsing and touched-file reporting for `givn coverage`. |

## Out of Scope

- Changing Cobertura line-number or branch semantics, coverage merge behavior, or the coverage command contract.
- Changing the archive coverage README output or coverage thresholds.
- Requiring per-file line counts to sum to the root counters; the hardening only requires non-empty per-file line data when valid lines are declared.

## Open Questions

None.
