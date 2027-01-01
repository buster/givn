<!-- givn:base-sha256:11f3c3114fe3985fafef95a00ed883cc752a0c564cb3c2cc520c2415a05dff43 -->
<!-- givn:base-sha256:9b95a353bc9dc1f77d578ff1f6533a7a30cd90eb6117f31a080ae6c88d93dc04 -->
# Use case: measure-scenario-coverage

## Level

!

## Actors

- Developer

## Goal

Measure the code coverage of selected Gherkin scenarios through the project's configured coverage commands.

## Trigger

The developer selects scenarios by path, tag expression, title, or knowledge record and requests their coverage.

## Preconditions

- An initialized Givn project with configured coverage commands exists.
- The specification corpus is readable.
- For knowledge selection, the `kokomo` addon is enabled and the knowledge vault is readable.

## Main flow

1. The developer selects scenarios by path, tag expression, title, or knowledge record; for a knowledge record the system resolves the record through the knowledge vault to its linked acceptance criteria and their `@AC-*` tags; the system resolves the matching scenarios and the coverage level they require.
2. The system materializes a temporary feature corpus holding only the matched scenarios.
3. The system runs the project's coverage measurement command against the filtered corpus and reads the level-appropriate Cobertura report(s).
4. The system reports the knowledge trace when knowledge selection is used, then the selected scenarios and the touched files with covered/valid line counts and covered line ranges.

## Extensions

- 1: no selector is provided → the command refuses the invocation with an actionable diagnostic; protects the minimal guarantee.
- 1: the tag expression is invalid → the command refuses it naming the expression; protects the minimal guarantee.
- 1: no scenario matches the selectors → the command exits non-zero with a diagnostic; protects the minimal guarantee.
- 1: knowledge selection is requested while the `kokomo` addon is disabled → the command refuses it naming the disabled kokomo addon; protects the minimal guarantee.
- 1: a requested knowledge record does not exist in the knowledge vault → the command refuses it naming the record; protects the minimal guarantee.
- 1: a requested knowledge record resolves to no acceptance criteria → the command refuses it naming the record; protects the minimal guarantee.
- 1: the resolved `@AC-*` tags match no scenario in the selected feature corpus → the command refuses it naming the resolved acceptance criteria; protects the minimal guarantee.
- 3: coverage is not configured → the command refuses and names the missing coverage commands; protects the minimal guarantee.
- 3: the coverage command fails → the command exits non-zero naming the failed command; protects the minimal guarantee.
- 3: a Cobertura report is missing or invalid → the command exits non-zero naming the invalid coverage output; protects the minimal guarantee.

## Rules

- Selectors of the same kind combine with OR; selectors of different kinds combine with AND.
- A boolean tag expression supports `and`, `or`, `not`, and parentheses; a feature tag applies to every scenario of the feature.
- A title selector matches scenario titles by case-insensitive substring; repeated titles select any match.
- A knowledge selector matches scenarios carrying a resolved `@AC-*` tag; repeated knowledge identifiers combine with OR.
- A knowledge record resolves to acceptance criteria through the canonical knowledge relations: an acceptance criterion to itself; a story through `story`; an epic and a milestone through the story link; a rule through `verifies`; a command, policy, read model, and context interface through `uses`; an aggregate through rules that constrain it; a process through story `processes` and command or policy `process`; a change through `implements`; a subdomain through its bounded contexts; a bounded context through linked epics, rules, aggregates, processes, read models, and context interfaces. Record types outside this table resolve to no acceptance criteria.
- Every requested knowledge record must exist in the knowledge vault and resolve to at least one acceptance criterion.
- At least one selector is required; omitted paths search the configured features path.
- The detected coverage level is `non-e2e` when only non-e2e scenarios match, `e2e` when only `@e2e` scenarios match, and `both` when both match.
- The filtered temporary feature corpus preserves each matched feature's tags, header, Background, and Scenario Outline examples, and contains no unmatched scenario.
- The coverage measurement command receives the filtered corpus through `GIVN_FEATURES` and the detected level through `GIVN_COVERAGE_LEVELS`.
- A single-level measurement parses only that level's Cobertura report and skips `coverage.merge_command`; a both-level measurement parses both reports and merges them through `coverage.merge_command`.
- The measurement uses temporary report paths; the project's archive coverage files and README.md are never overwritten.
- Text output lists the knowledge trace when knowledge selection is used, then the selected scenarios and the touched files with covered/valid line counts and compact line ranges; the knowledge trace names the queried record IDs in request order and the resolved `AC-*` IDs sorted ascending; files with no covered lines are omitted and files are sorted by covered lines descending.
- JSON output carries the selected scenarios, the detected level, and per-file covered/valid counts plus covered line ranges; when knowledge selection is used it also carries a `knowledge` object with `records` and `acceptance_criteria`, and otherwise omits that object.
- `--dry-run` resolves and prints the knowledge trace when requested and the selected scenarios and the detected level without invoking the coverage command.

## Examples

- A developer measures `features/checkout.feature` and sees two scenarios and the files they touch.
- A developer selects `--tags "@fast and not @slow"` and sees only the fast scenarios.
- A developer selects `--knowledge ST-001` and sees the resolved acceptance criteria, their scenarios, and the touched files.

## Minimal guarantee

A refused or failed measurement leaves the project's archive coverage files and README.md untouched and exits non-zero with an actionable message.

## Success guarantee

The developer receives the requested knowledge trace when knowledge selection is used, the selected scenarios, the detected coverage level, and every touched file with covered/valid line counts and covered line ranges.

## Personas

- none

## Capabilities

- measure-scenario-coverage

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| measure-scenario-coverage | measure coverage for selected scenarios | A developer measures coverage for selected scenarios and sees the touched files |

## Includes

- none

## Extends

- none

## Out of scope

- Changing the `givn/commands.yaml` schema or adding per-level coverage command keys.
- Updating README coverage badges or archive coverage artifacts during scenario coverage.
- Runner-specific filter adapters or inline source-code snippets.
- Branch-level line annotations or coverage thresholds.

## Diagram

```mermaid
flowchart LR
  Dev((Developer)) --> Select[[Select scenarios]]
  Select --> Filter[[Materialize filtered feature corpus]]
  Filter --> Measure[[Run coverage measurement command]]
  Measure --> Report[[Report selected scenarios and touched files]]
```
