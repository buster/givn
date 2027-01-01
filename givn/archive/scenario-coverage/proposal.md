# Proposal: scenario-coverage

## Release note

Measure code coverage for selected Gherkin scenarios across any configured test runner.

## Use-Case Context

- Use-case ID: measure-scenario-coverage
- Kokomo story and acceptance criterion IDs: none
- Confirmed Personas: none (CLI capability without persona-specific interface contract)

## Review Context

- Review kind: self-review
- Reason: Adds a standalone CLI command and extends the existing coverage measurement environment contract (`GIVN_COVERAGE_LEVELS`) without altering the `givn/commands.yaml` schema or archive proof semantics.

## Problem / Opportunity

Today, coverage measurement in Givn runs only as an archive-time gate over the entire specification corpus (`givn/specs`) and reports only aggregate line and branch percentages.

Users cannot select one or more Gherkin scenarios across feature files (by path, tag expression, or title) to inspect which source files and line ranges those scenarios execute.

Because Givn projects use different BDD frameworks (Java/Spring with Cucumber-JVM, TypeScript with Cucumber.js, Python with pytest-bdd or behave, Rust with cucumber-rs), relying on runner-specific CLI filter flags breaks across ecosystems (for example, pytest-bdd slugifies scenario titles and cucumber-rs disallows combining `--name` and `--tags`).

## Proposed Solution

New CLI command `givn coverage [PATH...] [--tags <EXPR>] [--title <TEXT>...] [--json] [--dry-run]`:

- **Selection**: Accepts zero or more `.feature` files or directories (defaulting to the configured `verify.features_path` when omitted), an optional boolean tag expression (`--tags`, supporting `and`, `or`, `not`, parentheses, and feature-level plus scenario-level tag inheritance), and zero or more `--title` values (case-insensitive substring match against scenario titles). Same filter kind combines with OR; different filter kinds combine with AND. At least one selector (path, `--tags`, or `--title`) is required so running `givn coverage` without arguments does not silently run the whole corpus; zero matched scenarios exits non-zero with a diagnostic message.
- **Runner-independent execution**: Materializes a temporary filtered feature corpus containing only the matched scenarios (preserving each feature's tags, `Feature:` header, `Background:`, and `Scenario Outline` / `Examples` blocks) and invokes the project's existing `coverage.measure_command` with `GIVN_FEATURES` pointing to the temporary corpus and `GIVN_COVERAGE_LEVELS` set to `non-e2e`, `e2e`, or `both` based on the matched scenarios' `@e2e` tags.
- **Level-aware report collection**: When `GIVN_COVERAGE_LEVELS` is `non-e2e` or `e2e`, only that level's Cobertura report is parsed and `coverage.merge_command` is skipped. When `both`, both reports are parsed and merged via `coverage.merge_command`. Temporary coverage report paths are used so the project's archive coverage files and `README.md` are never overwritten.
- **Output**:
  - Default text output shows the selected scenarios (feature path, scenario title, and detected test level) followed by touched files (omitting files with zero covered lines) sorted by covered lines descending, with covered/valid line counts and compact line ranges (for example, `L45-62, L118-130`). Example:

    ```text
    Selected scenarios (2, level: non-e2e):
      features/checkout.feature :: apply a discount code
      features/checkout.feature :: reject an expired discount code

    Touched files (covered/valid lines):
      src/checkout/pricing.rs  18/24  L45-62, L118-130
      src/checkout/order.rs  5/12  L31-35
    ```

  - `--json` prints a structured JSON object with the selected scenarios, detected coverage level, and per-file covered/valid counts plus covered line ranges.
  - `--dry-run` resolves and prints the selected scenarios and detected coverage level without invoking `coverage.measure_command`.
- **Error handling**: Fails with an actionable message when coverage is not configured (`givn missing-coverage` sentinel), when no selector is provided, when the tag expression is invalid, when no scenarios match, or when the coverage command fails or produces invalid or missing Cobertura XML.
- **Self-dogfood script update**: Update this repository's `measure-coverage.sh` to honour `GIVN_COVERAGE_LEVELS` (`non-e2e`, `e2e`, `both`, defaulting to `both`) so single-level scenario coverage works in Givn itself.

## Capability Routing

| Proposed capability | Decision | Rationale |
|---|---|---|
| measure-scenario-coverage | `NEW in measure-scenario-coverage` | Route reports no signal; the command adds a new user-facing capability without an existing owner. |
| measure-coverage-per-project | `EXTEND measure-coverage-per-project` | Extends the existing coverage measurement environment contract with `GIVN_COVERAGE_LEVELS` for single-level scenario runs. |

## Out of Scope

- **Knowledge-base graph queries**: resolving `ST-*`, `EP-*`, `RULE-*`, or `CMD-*` records via `vaultdb` to `@AC-*` tags is planned as a follow-up change `knowledge-coverage` gated on `addons.knowledge`.
- **Schema changes**: changing the `givn/commands.yaml` schema or adding separate per-level coverage command keys.
- **README and archive artifacts**: updating `README.md` coverage badges or archive coverage artifacts during `givn coverage`.
- **Runner adapters and snippets**: framework-specific runner filter adapters or inline source-code snippet rendering.
- **Line annotations and thresholds**: branch-level line annotations or coverage percentage thresholds.

## Open Questions

None.
