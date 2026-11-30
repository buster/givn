# Proposal: refresh-coverage-report

Behavior change: none

## Release note

Coverage reports are measured from a clean build and cannot publish deleted source files.

## Use-Case Context

- Use-case ID: none
- Ideation topic: none
- Seed path: none
- Confirmed Personas: none. Repository tooling has no end-user Persona.

## Review Context

- Review kind: self-review
- Reason: repository-local measurement cleanup with no product behavior, interface, or stored-data change.

## Problem / Opportunity

The coverage report published by the previous archive lists source files that no longer exist:

- `src/config/specification.rs`
- `src/cli/lint/specification.rs`
- `src/ise/ship.rs`

Each is reported at 0% and adds 311 uncovered lines to the denominator. The report is therefore not a measurement of the current tree, even though it was generated during the current archive.

`measure-coverage.sh` runs `cargo llvm-cov clean --profraw-only` before measuring. That removes profile data but keeps instrumented object files from earlier source trees. `cargo llvm-cov report` reads those stale mappings, so deleted and renamed files remain in the report.

## Proposed Solution

Measure from a clean coverage build:

- Run a full `cargo llvm-cov clean` before the instrumented product build, so no object file from an earlier source tree remains.
- After each Cobertura report, fail when the report names a `src/` file that does not exist. The check names every missing path.
- Publish the regenerated report through the archive coverage gate.

The test selection, metric, and percentage calculation do not change. The guard rejects a contaminated report; it does not lower or raise the threshold.

## Capability Routing

No product capability delta. This change edits the repository's coverage measurement script and adds a path-integrity guard. It adds no product behavior, scenario, or use-case contract.

## Out of Scope

- Including inline unit tests in the coverage metric.
- Adding scenarios for the largest uncovered modules.
- Enforcing a coverage percentage floor.
- Automatically refreshing coverage outside an archive.
- Updating the stale-block CI guard.

## Open Questions

None.
