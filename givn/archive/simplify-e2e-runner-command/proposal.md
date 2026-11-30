# Proposal: simplify-e2e-runner-command

Behavior change: none

## Release note

The repository verifies E2E with `./run-tests.sh --e2e`, so contributors no longer pass a redundant package flag.

## Use-Case Context

- Use-case ID: none
- Ideation topic: none
- Seed path: none
- Confirmed Personas: none. Repository tooling has no end-user Persona.

## Review Context

- Review kind: self-review
- Reason: repository-local command cleanup with no product behavior, interface, or stored-data change.

## Problem / Opportunity

The documented E2E command is `./run-tests.sh --e2e --package e2e`. The script accepts only the package name `e2e`, and `run_e2e` hardcodes the same package. The `--package` value is validated and then never read.

The flag was introduced so the retired `ise` boundary checker could see a package name in `verify.e2e_command`. That checker was deleted in `fcbd4032`, and the product no longer inspects the command shape (TC-51, `docs/reference.md`). Contributors still have to type a flag that does nothing, and the docs still claim it satisfies a runner-target rule that no longer exists.

## Proposed Solution

The canonical E2E command is `./run-tests.sh --e2e`. It runs the same standalone `e2e` package with the same environment and the same test selection. The old `--package e2e` form is rejected with a usage error.

All live references move to the canonical command: the repository's `verify.e2e_command`, CI, release scripts, coverage measurement, agent self-dogfood instructions, architecture constraints, reference documentation, ADR confirmation, and the E2E package's own guidance messages.

The Cargo layout, the `e2e` package boundary, the two-tier contract, feature selection, result-file contract, and archive behavior do not change.

## Capability Routing

No product capability delta. This change edits the repository's own verification script and live documentation; it adds no product behavior, scenario, or use-case contract. `givn spec route` reports `EXTEND givn-workflow-enforcement` from template boilerplate, not from a behavior change. No routing decision is recorded.

## Out of Scope

- Moving the `e2e` package into the root Cargo workspace.
- Changing the two verification tiers or the `verify.command` contract.
- Changing feature selection, environment variables, or result-file handling.
- Renaming `--non-e2e` or adding other runner flags.
- Coverage measurement policy and its freshness guard, which follow in a separate change.

## Open Questions

None.
