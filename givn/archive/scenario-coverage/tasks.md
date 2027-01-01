# Tasks: scenario-coverage

Owning use cases: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`
(new capability `measure-scenario-coverage`; archives to
`givn/specs/measure-scenario-coverage/usecase.md`) and the support fragment
contract `givn/specs/fragments/fragment.md` for capability
`measure-coverage-per-project` (delta scenario file
`givn/changes/scenario-coverage/specs/fragments/measure-coverage-per-project.feature`).

This change adds 30 delta scenarios: 29 non-`@e2e` and 1 `@e2e`
(`A developer measures coverage for selected scenarios and sees the touched
files`). All scenarios are `@givn.added`; none is `@givn.removed`. Non-`@e2e`
batches run first, then the E2E setup task and the `@e2e` batch. The project's
`givn/ise.yaml` resolves `guidance.default_rebuild` to `false`, so the change
records no `Rebuild decision`, no rebuild axes, and no `Rebuild execution`; no
rebuild batch exists. All boxes start unchecked; a scenario is checked only
when its batch commit is filled in.

## Setup

- [x] **Task: set up the runner, step-definition skeletons, fixture builders, and prove strict mode**

  **Design constraints**

  - Authoritative context: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`
    (confirmed Personas: none) and the capability contract
    `givn/specs/fragments/fragment.md` for `measure-coverage-per-project`;
    guarantees and rules stay in those documents and are not copied into
    tasks. No Kokomo record is referenced by ID.
  - Runners are the existing cucumber-rs binaries: `tests/features_runner.rs`
    (non-e2e, `.fail_on_skipped()`) and the standalone `e2e` package
    `e2e/tests/e2e_runner.rs` (`.fail_on_skipped()`; exits non-zero when
    `failed > 0`, `skipped > 0`, or no scenario ran); no new dependency. Both
    execute `.feature` files under `givn/specs/` and the change's `specs/`
    selected by `GIVN_FEATURES`.
  - `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is
    `./run-tests.sh --e2e` in `givn/commands.yaml`; both receive the same
    `GIVN_FEATURES`. `verify.command` excludes `@e2e`; `verify.e2e_command`
    selects `@e2e` only.
  - Create the permanent per-capability step files and register them: new
    `tests/steps/scenario_coverage_steps.rs` (register
    `pub mod scenario_coverage_steps;` in `tests/steps/mod.rs`) and new
    `e2e/tests/steps/scenario_coverage_e2e_steps.rs` (register
    `pub mod scenario_coverage_e2e_steps;` in `e2e/tests/steps/mod.rs`). No
    delta step copy; the delta step files merge to the same permanent files.
    Extend the existing `tests/steps/coverage_script_workflow_steps.rs` for the
    `measure-coverage-per-project` fragment phrases and extend the existing
    `the coverage command exits successfully but produces (.+)` binding in
    `tests/steps/extract_coverage_gate_steps.rs` with the three scenario-coverage
    report shapes (`no non-e2e Cobertura report`, `a malformed non-e2e Cobertura
    report`, `an empty non-e2e Cobertura report`) by writing the
    scenario-coverage fault marker; never declare a second binding for the same
    phrase.
  - Shared CLI steps already bound in the shared step module
    (`tests/steps/mod.rs`) are reused, not copied: `the user runs \`...\``,
    `the command exits 0`, `the command exits non-zero`,
    `stdout contains "..."`, `stdout does not contain "..."`,
    `stderr contains "..."`. The e2e runner reuses
    `the terminal transcript is captured for this scenario` (bound in
    `e2e/tests/steps/workflow_enforcement_e2e_steps.rs`).
  - Shared fixture builders (regular runner) live in
    `tests/steps/scenario_coverage_steps.rs`: one
    `a Givn project with script-based coverage commands` builder shared by its
    variants (`that record every invocation`, `that record the feature corpus
    they receive`, `that record the coverage environment`). The measure script
    always appends the received environment to `coverage-invocations.log` and
    copies `$GIVN_FEATURES` to `recorded-corpus/` before exiting;
    `givn/commands.yaml` sets `coverage.measure_command: "./measure-coverage.sh"`
    and `coverage.merge_command: "./merge-coverages.sh"`. The measure script
    reads `GIVN_COVERAGE_LEVELS`, refuses an unknown value, copies the
    level-appropriate Cobertura template (`coverage-fixture/non-e2e.xml` or
    `coverage-fixture/e2e.xml`) to the matching temporary path, and exits
    non-zero for a fault marker. The merge script copies the non-e2e template to
    `$GIVN_COVERAGE_OUTPUT_PATH` and records its invocation. Default templates
    are valid aggregate-only reports (`lines-covered="1" lines-valid="2"`).
  - Corpus fixture `a scenario coverage corpus`: writes `features/checkout.feature`
    (feature tag `@shop`; `Background:`; scenarios `apply a discount code`
    `@fast`, `reject an expired discount code` `@slow`, and the outline
    `set the quantity to <count>` with `Examples`; a docstring and a data
    table), `features/cart.feature` (`add an item` `@fast`,
    `remove an item`), `features/payment.feature` (`pay by card` `@e2e`), and
    sets `verify.features_path: "features"` in `givn/commands.yaml`.
    `a scenario coverage corpus at the configured features path` writes the same
    corpus under a different configured `verify.features_path` (for example
    `specs`). The fixture must make `features/checkout.feature` selection yield
    exactly the asserted `Selected scenarios (2, level: non-e2e):` header
    (`apply a discount code` and `reject an expired discount code`).
  - Report-fixture regex
    `the coverage report covers <N> of <M> valid lines of "<path>" at lines "<range>" [and "<range>"]`
    accumulates per-file entries in `coverage-fixture/`, expands each covered
    range into line entries with `hits="1"`, adds `M - N` valid entries with
    `hits="0"` at non-colliding line numbers, regenerates the report templates
    with consistent root and per-file totals, and fails when the sum of range
    lengths differs from `N`.
  - Refusal and fault fixtures: `a Givn project with unconfigured coverage commands`
    leaves the `givn missing-coverage` sentinel;
    `a Givn project whose coverage measure command fails` makes the measure
    script exit 7; `the project has archive coverage files and a README coverage summary`
    writes `coverage/non-e2e-cobertura.xml`, `coverage/e2e-cobertura.xml`,
    `coverage/cobertura-coverage.xml`, and a README with the managed coverage
    blocks, and records their bytes for the unchanged assertion.
  - Not-implemented stub for every new step is `unimplemented!("TODO")`;
    empty or no-op step bodies (`{}`, bare `pass`, bare `return`) are banned at
    every phase.
  - Single-scenario command:
    ```text
    GIVN_FEATURES=givn/changes/scenario-coverage/specs \
      cargo test --locked --test features_runner -- --exact \
      'measure-scenario-coverage/measure-scenario-coverage.feature::A feature file path selects only the scenarios in that file'
    ```
  - **Proof-of-strictness**: write one step using the `unimplemented!("TODO")`
    stub (or leave it undefined), run it, confirm non-zero exit, paste the
    command and non-zero output below, then remove or fix the probe and re-run
    to a passing baseline at exit 0. If it exits 0, enable the strict mechanism
    design.md names before proceeding.
    ```
    GIVN_FEATURES="$tmp/probe.feature" cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
    Feature: Strict probe
      Scenario: Undefined step probe
       ✘  Given a phrase no step definition binds
          Step failed:
          Step doesn't match any function
    [Summary]
    1 feature
    1 scenario (1 failed)
    1 step (1 failed)
    exit status: 101
    ```
    The probe was removed and the baseline was re-run at exit 0.

---

## Batch: selection-and-dry-run

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.
Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Design constraints (shared by the batch)**

- CLI: `src/main.rs` adds `Commands::Coverage { paths, tags, title, json, dry_run }`
  dispatching to `src/cli/coverage.rs::run`; `src/cli/mod.rs` registers
  `pub mod coverage;`. `src/cli/coverage.rs` is the thin CLI adapter: validates
  selector presence, loads the effective manifest, calls `ScenarioCoverage`,
  prints text or JSON, and maps failures to exit 1; it holds no selection or
  measurement rules beyond argument validation and output selection.
- Component interface: `ScenarioCoverage` (`src/coverage/mod.rs`: `select`,
  `measure`, `report`, `run`), consumer `givn coverage` CLI adapter. Selector
  input (`paths`, `tags`, `titles`) stays separate from the CLI adapter; a
  future `knowledge-coverage` change passes resolved `@AC-*` tags into the same
  selector input (no knowledge code, new command, report path, or measurement
  adapter now).
- Selection (`src/coverage/selection.rs`): candidates are the union of resolved
  feature files for `PATH...`, or all `.feature` files under
  `verify.features_path` from the effective manifest when `PATH...` is empty.
  Path selectors resolve `.feature` files or directories relative to the project
  root; an absolute path must be inside the project root. A missing or
  non-`.feature` path refuses naming the offending path and the accepted
  `.feature` file or directory shape; a path outside the project root refuses
  naming the offending path and the project-root boundary. Feature files are
  processed sorted by project-relative path; scenarios in source order; skip
  `@givn.removed` scenarios (`is_removed_placeholder`); parse through
  `gherkin::parse::parse_supported_source` (refuses `Rule:` and non-English
  dialects).
- Matching: `inherited_tags = feature.tags + scenario.tags`;
  `tag_match = --tags absent or tag_expr.eval(inherited_tags)`;
  `title_match = --title empty or any title is a case-insensitive substring of
  scenario.name`; `selected = tag_match and title_match`. Same-kind selectors
  combine with OR (multiple paths union their files; multiple titles OR; one tag
  expression may itself contain `or`); different kinds combine with AND; at
  least one of `PATH...`, `--tags`, or `--title` is required.
- Tag expression (`src/coverage/tag_expr.rs`): lowercase keywords `and`, `or`,
  `not`, parentheses, and `@tag` tokens; precedence `not` > `and` > `or`; tags
  are stored without the leading `@` to match the `gherkin` crate; a feature tag
  applies to every scenario in the feature (`@e2e` on the feature counts as
  `@e2e` for every scenario). Parse failures report
  `invalid tag expression "<expr>": <reason>`.
- Level detection: all matched scenarios non-e2e -> `non-e2e`; all `@e2e`
  (feature-level or scenario-level) -> `e2e`; both -> `both`.
- Selected scenario display: `<project-relative feature path> :: <scenario title>`,
  ordered by feature path ascending then scenario source order. Text block:
  `Selected scenarios (<count>, level: <level>):` followed by two-space-indented
  entries. JSON carries `level` and `scenarios` (`{feature, title, level}`);
  `files` is omitted on `--dry-run`.
- `--dry-run` resolves and prints the selected scenarios and detected level
  without validating coverage command configuration or invoking
  `coverage.measure_command` or `coverage.merge_command`; it still validates
  selector presence, tag expression, path existence, and non-empty match.
- Documentation in this batch: `docs/reference.md` and `docs/glossary.md` are
  already updated in the working tree for `givn coverage` (CLI row, selection
  rules, `Scenario coverage` term); keep them aligned with the implemented
  behavior.

- [x] **Scenario: A feature file path selects only the scenarios in that file**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --dry-run features/checkout.feature` exits 0; the selected scenarios include `features/checkout.feature :: apply a discount code` and do not include `features/cart.feature :: add an item`. A `.feature` path selector resolves that file relative to the project root; entries are `<project-relative feature path> :: <scenario title>`. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: A directory path selects the scenarios under it**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --dry-run features` resolves every `.feature` file under the directory; the selected scenarios include `features/cart.feature :: add an item` and `features/payment.feature :: pay by card`; files are sorted by project-relative path. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: A tag expression selects the scenarios that match its boolean expression**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Scenario Outline over `@fast and @shop`, `@fast or @slow`, `not @shop`, `(@fast or @slow) and not @shop`; `tag_expr` implements lowercase `and`/`or`/`not`, parentheses, `@tag` tokens, precedence `not` > `and` > `or`, evaluated over feature plus scenario inherited tags; tags are stored without the leading `@`. `givn coverage --dry-run --tags "<expression>"` exits 0; the selected entries include the outline's `selected` entry and the `excluded` scenario is not selected. Component `ScenarioCoverage::select`, `coverage::tag_expr`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: A feature-level tag applies to every scenario in the feature**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Feature tags are inherited onto every scenario (`inherited_tags = feature.tags + scenario.tags`); with `features/checkout.feature` tagged `@shop`, `givn coverage --dry-run --tags "@shop"` selects `features/checkout.feature :: apply a discount code` and `features/checkout.feature :: reject an expired discount code` and excludes `features/cart.feature :: add an item`. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: A title selector matches scenario titles case-insensitively by substring**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `--title` matches the scenario name by case-insensitive substring; Scenario Outline examples `discount`, `DISCOUNT`, and `item`; the selected scenario titles include the example's `selected` entry and exclude its `excluded` entry; an empty title is a substring match and repeated titles combine with OR. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: Selectors of the same kind combine with OR**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Scenario Outline over `features/checkout.feature features/payment.feature` and `--title "apply" --title "remove"`; multiple path selectors union their feature files; repeated `--title` values OR; the selected scenarios include the example's entry (`features/payment.feature :: pay by card` and `features/cart.feature :: remove an item`). Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: Selectors of different kinds combine with AND**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Scenario Outline over `features/checkout.feature --tags "@slow"` and `--tags "@fast" --title "item"`; path, tag expression, and title selectors of different kinds combine with AND; the selected scenarios include the example's `selected` entry and exclude its `excluded` entry. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: A selector without paths searches the configured features path**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: With no `PATH...`, the search root is `verify.features_path` from the effective manifest; the fixture `a scenario coverage corpus at the configured features path` writes the corpus under that configured path (for example `specs`). `givn coverage --dry-run --tags "@fast"` exits 0; selected entries include `apply a discount code` and `add an item`, and every selected entry resolves under the configured features path. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

- [x] **Scenario: A dry run prints the selected scenarios and detected level without running the coverage command**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --dry-run features/checkout.feature` exits 0; stdout contains `Selected scenarios (2, level: non-e2e):`; `coverage-invocations.log` shows the coverage measure command was not invoked. `--dry-run` resolves and prints the selected scenarios and detected level without validating coverage configuration or invoking any command. The fixture `a Givn project with script-based coverage commands that record every invocation` logs every measure/merge invocation to `coverage-invocations.log`. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a6d4a7d0b4ede02c0c66c6c530d6b65ad7c9315c -- Batch: selection-and-dry-run

---

## Batch: selection-refusals

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.
Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Design constraints (shared by the batch)**

- Refused invocations exit 1 (clap usage errors such as an unknown option exit 2) with the required stderr content from design.md's refusal message obligations.
- No scenario matches: `no scenarios matched` plus the provided selectors (paths, `--tags` expression, `--title` values).
- A refused invocation never invokes `coverage.measure_command` or `coverage.merge_command`; `--dry-run` performs the same selector, path, and non-empty-match validation.
- Components: `ScenarioCoverage::select`, `coverage::tag_expr`; the CLI adapter maps the error to exit 1 and writes stderr.

- [x] **Scenario: A coverage run without a selector is refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage` with no `PATH...`, no `--tags`, and no `--title` exits non-zero; stderr contains `missing selector` and the accepted selectors; `coverage-invocations.log` shows the coverage measure command was not invoked. At least one of `PATH...`, `--tags`, `--title` is required. Component `ScenarioCoverage::select` / CLI adapter. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 599728248edeb3984051893aa2e47604fccb580e -- Batch: selection-refusals

- [x] **Scenario: An invalid tag expression is refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --tags "@fast and" features` exits non-zero; stderr contains `invalid tag expression "@fast and"` and the parser reason. Tag parser failures report the required `invalid tag expression "<expr>": <reason>` shape; dangling operators, empty expressions, unmatched parentheses, and unknown tokens are parse errors. Component `coverage::tag_expr`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 599728248edeb3984051893aa2e47604fccb580e -- Batch: selection-refusals

- [x] **Scenario: A selector that matches no scenario is refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --title "no such scenario" features` exits non-zero; stderr contains `no scenarios matched` and names the provided selectors. Zero matches exits non-zero naming the selectors. Component `ScenarioCoverage::select`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 599728248edeb3984051893aa2e47604fccb580e -- Batch: selection-refusals

---

## Batch: filtered-corpus-and-measurement

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.
Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Design constraints (shared by the batch)**

- Temporary layout under one `tempfile::TempDir` (dropped after the report is printed; no temporary file remains in the project):
  `corpus/<relative feature path>` (`GIVN_FEATURES`),
  `reports/non-e2e-cobertura.xml` (`GIVN_COVERAGE_NON_E2E_PATH`),
  `reports/e2e-cobertura.xml` (`GIVN_COVERAGE_E2E_PATH`),
  `reports/cobertura-coverage.xml` (`GIVN_COVERAGE_OUTPUT_PATH`). All paths passed to commands are absolute.
- Filtered corpus (`src/coverage/corpus.rs`): materialized by source-block splice, not by re-rendering the parsed AST. Everything before the first scenario block (feature tags, `Feature:` line, description, `Background:` and its steps, docstrings, tables, comments) is kept verbatim; each matched `Scenario`/`Scenario Outline` block is copied verbatim in source order (tags, steps, docstrings, data tables, `Examples` blocks with example tags, names, descriptions, and tables); unmatched scenario blocks are omitted; blocks are separated by one blank line and the file ends with a newline; bytes inside a block are unchanged. A feature with no matched scenario is omitted; directories are created as needed; the relative directory layout is preserved under `corpus/`. A scenario block starts at the first contiguous run of tag, comment, and blank lines immediately before the `Scenario:`/`Scenario Outline:` line and ends at the next scenario block start or end of file. Expose the existing `scenario_start` block-boundary helper from `src/gherkin/merge.rs` to `coverage::corpus` so header and block extraction has one implementation.
- Measurement (`src/coverage/measure.rs`): runs `coverage.measure_command` via `subprocess::sh_streamed` with `current_dir` = project root and labels `coverage measurement` and `coverage merge`. Environment: `GIVN_FEATURES` (absolute corpus root), `GIVN_COVERAGE_LEVELS` (`non-e2e`, `e2e`, `both`), `GIVN_COVERAGE_NON_E2E_PATH`, `GIVN_COVERAGE_E2E_PATH`, `GIVN_COVERAGE_OUTPUT_PATH` (absolute temporary paths). `src/subprocess.rs` adds a stdout-to-stderr option so the child's stdout is forwarded to stderr and `givn coverage --json` stdout stays clean.
- Level behavior: `non-e2e` runs the measure command once, parses and validates the non-e2e report only, skips `coverage.merge_command`, reports from the non-e2e report; `e2e` runs the measure command once, parses and validates the e2e report only, skips the merge command, reports from the e2e report; `both` runs the measure command once, parses and validates both reports, runs the merge command once with the same environment, parses the merged output report, and reports from it.
- Validation reuses `cobertura::parse` and `cobertura::validate` (nonzero valid lines, consistent rates). A missing, unreadable, malformed, or empty report fails with `invalid coverage output: <label> Cobertura report ...` where `<label>` is `non-e2e`, `e2e`, or `merged`. A non-zero command exit fails with `coverage measure command failed (exit code <n>): <command>` or `coverage merge command failed (exit code <n>): <command>`.
- Coverage is configured when `coverage.measure_command` and `coverage.merge_command` are not the `givn missing-coverage` sentinel; a sentinel fails with `coverage is not configured: set coverage.measure_command and coverage.merge_command in givn/commands.yaml`.
- The measurement uses temporary report paths; the project's archive coverage files (`coverage/non-e2e-cobertura.xml`, `coverage/e2e-cobertura.xml`, `coverage/cobertura-coverage.xml`) and `README.md` are never written, including on failure. The archive coverage gate is unchanged.
- Component interface: `ScenarioCoverage::measure` (orchestrated by `ScenarioCoverage::run`); `CoberturaReport` (`src/cobertura.rs`) as the report parser.
- Documentation in this batch: `assets/addons/coverage/instructions.md` documents `GIVN_COVERAGE_LEVELS` (values, default `both`), temporary `GIVN_FEATURES` and report paths for `givn coverage`, and the single-level merge skip; `assets/commands.yaml.tmpl` mentions `GIVN_COVERAGE_LEVELS` beside the existing coverage environment comment. `docs/reference.md` and `docs/internals-glossary.md` already carry the environment contract in the working tree; keep them aligned.

- [x] **Scenario: The filtered feature corpus preserves the feature header, tags, background, and examples**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --title "discount" --title "quantity"` exits 0; `GIVN_FEATURES` received by the measure command points at a temporary feature corpus (logged path outside the project root, was a directory, and `recorded-corpus/` holds the filtered files); the temporary corpus keeps the feature header and `@shop` tag of `features/checkout.feature`, keeps its `Background:`, keeps the scenario outline `set the quantity to <count>` with its `Examples` rows, and omits the scenario `add an item`. Materialization is the source-block splice rules above; the fixture `a Givn project with script-based coverage commands that record the feature corpus they receive` copies `$GIVN_FEATURES` to `recorded-corpus/`. Component `ScenarioCoverage::measure`; `coverage::corpus`; `gherkin::merge::scenario_start`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: aa037f042c3f983d56ab918008b8065c2c8dd648 -- Batch: filtered-corpus-and-measurement

- [x] **Scenario: The measure command receives the detected coverage level**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Scenario Outline: `features/checkout.feature` -> `non-e2e`; `features/payment.feature` -> `e2e`; `features` -> `both`. The measure command receives `GIVN_COVERAGE_LEVELS` set to the detected level from the level detection table (all non-e2e / all `@e2e` feature- or scenario-level / both); the fixture `a Givn project with script-based coverage commands that record the coverage environment` logs the received environment and writes the level-appropriate template to the matching temporary path. Component `ScenarioCoverage::measure`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: aa037f042c3f983d56ab918008b8065c2c8dd648 -- Batch: filtered-corpus-and-measurement

- [x] **Scenario: The coverage merge command runs only for a both-level measurement**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Scenario Outline: `features/checkout.feature` (`non-e2e`) and `features/payment.feature` (`e2e`) -> the merge command was not invoked; `features` (`both`) -> the merge command was invoked. A single-level measurement parses only that level's Cobertura report and skips `coverage.merge_command`; a `both` measurement parses both reports, runs `coverage.merge_command` once with the same environment, and reports from the merged output report. Component `ScenarioCoverage::measure`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: aa037f042c3f983d56ab918008b8065c2c8dd648 -- Batch: filtered-corpus-and-measurement

- [x] **Scenario: The measurement leaves the archive coverage files and README.md untouched**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: The fixture `the project has archive coverage files and a README coverage summary` writes `coverage/non-e2e-cobertura.xml`, `coverage/e2e-cobertura.xml`, `coverage/cobertura-coverage.xml`, and a README with the managed coverage blocks and records their bytes; `givn coverage features/checkout.feature` exits 0 and the archive coverage files and `README.md` are byte-for-byte unchanged. The measurement uses temporary report paths only; `TempDir` owns the temporary corpus and reports and removes them on drop. Component `ScenarioCoverage::measure`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: aa037f042c3f983d56ab918008b8065c2c8dd648 -- Batch: filtered-corpus-and-measurement

---

## Batch: measurement-refusals

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.
Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Design constraints (shared by the batch)**

- Refused or failed measurements exit non-zero (exit code 1) with the required stderr content from design.md's refusal message obligations and leave the archive coverage files and `README.md` untouched.
- Unconfigured coverage: `coverage.measure_command` and `coverage.merge_command` at the `givn missing-coverage` sentinel fails with `coverage is not configured: set coverage.measure_command and coverage.merge_command in givn/commands.yaml`; stderr names `coverage`, the `coverage.measure_command` and `coverage.merge_command` keys, and `givn missing-coverage`.
- Command failure: a non-zero measure exit fails with `coverage measure command failed (exit code <n>): <command>`; a non-zero merge exit fails with `coverage merge command failed (exit code <n>): <command>`.
- Invalid report: `invalid coverage output` names the report label (`non-e2e`, `e2e`, `merged`) and the path or parse/validation reason; validation reuses `cobertura::parse` and `cobertura::validate` (nonzero valid lines, consistent rates).
- Fault fixture: `the coverage command exits successfully but produces <report>` is the existing binding in `tests/steps/extract_coverage_gate_steps.rs`, extended with `no non-e2e Cobertura report` (fault marker `missing`), `a malformed non-e2e Cobertura report` (`malformed`), and `an empty non-e2e Cobertura report` (`empty`); the measure script exits non-zero for a fault marker and the fixture measure script paints the fixture fault. Never declare a second binding for the phrase.
- Component `ScenarioCoverage::measure`; CLI adapter maps failures to exit 1.

- [x] **Scenario: Unconfigured coverage commands are refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: The fixture `a Givn project with unconfigured coverage commands` leaves the `givn missing-coverage` sentinel; `givn coverage features/checkout.feature` exits non-zero and stderr names the unconfigured coverage commands (`coverage is not configured: set coverage.measure_command and coverage.merge_command in givn/commands.yaml`). `--dry-run` does not validate coverage configuration. Component `ScenarioCoverage::measure`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 0d7975af02464908f6b2cd68e2852d932b6ea64a -- Batch: measurement-refusals

- [x] **Scenario: A failing coverage command fails the measurement**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: The fixture `a Givn project whose coverage measure command fails` makes the measure script exit 7; `givn coverage features/checkout.feature` exits non-zero and stderr names the failed coverage command: `coverage measure command failed (exit code 7): ./measure-coverage.sh`. Stderr contains `coverage measure command failed`, the exit code, and the configured command. Component `ScenarioCoverage::measure`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 0d7975af02464908f6b2cd68e2852d932b6ea64a -- Batch: measurement-refusals

- [x] **Scenario: A missing or invalid Cobertura report fails the measurement**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Scenario Outline over `no non-e2e Cobertura report`, `a malformed non-e2e Cobertura report`, and `an empty non-e2e Cobertura report`; the coverage command exits 0 but produces the named fault; `givn coverage features/checkout.feature` exits non-zero and stderr contains `invalid coverage output` with the report label (`non-e2e`, `e2e`, or `merged`) and the path or parse/validation reason. Fault markers `missing`, `malformed`, `empty` are written by the extended shared binding in `tests/steps/extract_coverage_gate_steps.rs`. Component `ScenarioCoverage::measure`; `CoberturaReport`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 0d7975af02464908f6b2cd68e2852d932b6ea64a -- Batch: measurement-refusals

---

## Batch: cobertura-touched-files-and-reports

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.
Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Design constraints (shared by the batch)**

- `src/cobertura.rs`: `CoberturaLine` gains `number: u64` (`@number`) and keeps `hits: u64` (`@hits`). `CoberturaReport` keeps the existing aggregates and `file_lines` and adds `pub file_line_hits: BTreeMap<String, BTreeMap<u64, u64>>` (filename -> line -> summed hits). `pub struct TouchedFile { pub path: String, pub covered: u64, pub valid: u64, pub line_ranges: String }`.
- `file_line_hits` aggregates every `<class filename="..."><lines><line number="..." hits="..."/>` entry; duplicate class entries for the same filename and duplicate line numbers sum hits for the same line number (matching `merge-coverages.sh` class-level totals).
- `touched_files()`: `covered` = count of line numbers with summed hits > 0; `valid` = count of distinct line numbers; omit files with `covered == 0`; sort by `covered` descending then `path` ascending.
- Compact ranges: sorted covered line numbers are grouped into consecutive runs; a run `[a, b]` renders `L<a>-<b>` when `a != b` and `L<a>` when `a == b`; runs join with `", "` (for example `L45-62, L118-130`).
- The existing `file_lines` distribution and `assert_distinct` behavior for the archive gate stay unchanged.
- `src/coverage/report.rs` renders text and JSON (`serde_json::to_string_pretty`). Text output prints the selected scenarios block (`Selected scenarios (<count>, level: <level>):` with two-space-indented `<feature> :: <title>` entries) and the touched-files block: `Touched files (covered/valid lines):` then `  <path>  <covered>/<valid>  <line_ranges>` (for example `src/checkout/pricing.rs  31/37  L45-62, L118-130`). JSON carries `level`, `scenarios` (`{feature, title, level}`), and `files` (`{path, covered, valid, covered_lines: "<covered>/<valid>", line_ranges}`); `files` is omitted on `--dry-run`.
- Component interfaces: `ScenarioCoverage::report` and `CoberturaReport::touched_files`.
- Classic unit tests in `src/cobertura.rs` pin parser-level invariants not enumerated by the feature corpus: duplicate class entries for one filename summing hits, duplicate line numbers, missing `@number`, rate mismatch, compact single-line and multi-range formatting, zero-hit omission, and filename tie-break order; classic `tag_expr` parser precedence and malformed-token unit tests may accompany them when the feature corpus does not enumerate every token shape. They reuse the same production functions and do not duplicate a scenario's observable behavior.
- Documentation in this batch: `docs/reference.md` output formats, exit/refusal obligations (already updated in the working tree; keep aligned), `docs/internals-glossary.md` `Touched file`, `docs/domain-model.md` `measure-scenario-coverage` use-case link, and the updated `docs/arc42/` chapters 01, 02, 03, 04, 05, 06, 08, 10, 11, 12 recorded in `arc42.md` (already changed in the working tree).

- [x] **Scenario: The text report lists each touched file with covered and valid line counts and compact line ranges**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Fixture covers `31 of 37 valid lines` of `src/checkout/pricing.rs` at lines `45-62` and `118-130` (18 + 13 covered lines; 6 uncovered valid lines outside the ranges); `givn coverage features/checkout.feature` exits 0 and stdout contains `src/checkout/pricing.rs`, `31/37`, and `L45-62, L118-130`. Text format prints the covered/valid counts and compact line ranges as specified above. Component `ScenarioCoverage::report`; `CoberturaReport::touched_files`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 2122cf203f7d0b3b5b6631a240bd7dea9ea5b419 -- Batch: cobertura-touched-files-and-reports

- [x] **Scenario: Touched files are sorted by covered lines descending**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Fixture covers `18 of 24 valid lines` of `src/checkout/pricing.rs` at `45-62` and `5 of 12 valid lines` of `src/checkout/order.rs` at `31-35`; `givn coverage features/checkout.feature` exits 0 and stdout lists `src/checkout/pricing.rs` before `src/checkout/order.rs`. Sort order is `covered` descending then `path` ascending. Component `CoberturaReport::touched_files`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 2122cf203f7d0b3b5b6631a240bd7dea9ea5b419 -- Batch: cobertura-touched-files-and-reports

- [x] **Scenario: A file with no covered lines is omitted from the text report**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Fixture covers `0 of 10 valid lines` of `src/checkout/legacy.rs`; `givn coverage features/checkout.feature` exits 0 and stdout does not contain `src/checkout/legacy.rs`. Files with `covered == 0` are omitted from the touched files. Component `CoberturaReport::touched_files`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 2122cf203f7d0b3b5b6631a240bd7dea9ea5b419 -- Batch: cobertura-touched-files-and-reports

- [x] **Scenario: The JSON report carries the selected scenarios, the level, and per-file coverage**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: Fixture covers `31 of 37 valid lines` of `src/checkout/pricing.rs` at `45-62` and `118-130`; `givn coverage --json features/checkout.feature` exits 0; stdout is valid JSON; the JSON carries the selected scenarios and detected coverage level `non-e2e`; and the touched file `src/checkout/pricing.rs` with `covered_lines` `"31/37"` and `line_ranges` `"L45-62, L118-130"`. JSON fields are `level`, `scenarios[*].{feature,title,level}`, `files[*].{path,covered,valid,covered_lines,line_ranges}`; measure/merge child stdout is forwarded to stderr so stdout stays valid JSON. Component `ScenarioCoverage::report`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 2122cf203f7d0b3b5b6631a240bd7dea9ea5b419 -- Batch: cobertura-touched-files-and-reports

---

## Batch: coverage-script-levels

Owning use case: `givn/specs/fragments/fragment.md` (capability `measure-coverage-per-project`); delta scenario file `givn/changes/scenario-coverage/specs/fragments/measure-coverage-per-project.feature`.

**Design constraints (shared by the batch)**

- `measure-coverage.sh` resolves `levels=${GIVN_COVERAGE_LEVELS:-both}` and validates `non-e2e|e2e|both`; an unknown value is rejected with exit 2; an empty/absent value falls back to `both`. `non-e2e` runs the regular instrumented group and writes `GIVN_COVERAGE_NON_E2E_PATH`; `e2e` builds the instrumented binary and ready fixture, runs the e2e group, and writes `GIVN_COVERAGE_E2E_PATH`; `both` keeps the current two-group flow. A single-level run skips the other group and writes only the producible report path.
- Existing non-e2e flow stays: `cargo llvm-cov nextest --no-report --no-tests=warn --locked --test features_runner` (or `cargo llvm-cov --no-report ... -- --tags "not @e2e and not @givn.removed"` for `GIVN_TEST_RUNNER=cargo`), `cargo llvm-cov clean --profraw-only` per group, `cargo llvm-cov report --cobertura --output-path "$GIVN_COVERAGE_NON_E2E_PATH"`, `check_report_paths`. Existing e2e flow stays: `cargo llvm-cov run --no-report --locked --bin givn -- --version`, ready-fixture resolution via `cargo test --locked --no-run --test ready_fixture --message-format json`, `GIVN_BIN="$INSTRUMENTED_BIN" GIVN_READY_FIXTURE="$READY_FIXTURE" LLVM_PROFILE_FILE="$PROFILE_DIR/givn-%p-%m.profraw" ./run-tests.sh --e2e`, `cargo llvm-cov report --cobertura --output-path "$GIVN_COVERAGE_E2E_PATH"`.
- Fixture builder `the repository coverage script` (in `tests/steps/coverage_script_workflow_steps.rs`): copies `measure-coverage.sh` into a fixture directory with stub `cargo`, `python3`, and `./run-tests.sh` executables that log their invocations. The stub `cargo` handles `llvm-cov clean`, `llvm-cov run --no-report --bin givn`, `test --no-run --test ready_fixture --message-format json` (printing an executable path and creating it), the level group invocation, and `llvm-cov report --cobertura --output-path <path>` (writing a minimal valid Cobertura file). The `script runs` steps set or unset `GIVN_COVERAGE_LEVELS` and run the copied script; the `script measures` assertions read the invocation log.
- Component interface: `CoverageLevelEnvironment` (implemented by `measure-coverage.sh` plus the documented contract in `assets/addons/coverage/instructions.md` and `docs/reference.md`).
- The archive coverage gate does not pass `GIVN_COVERAGE_LEVELS`; the script's `both` default keeps the archive gate unchanged. `docs/reference.md` (environment row), `docs/internals-glossary.md` (`Coverage level`, `Coverage gate` update), `docs/arc42/08-crosscutting-concepts.md` and `docs/arc42/06-runtime-view.md` already record this contract in the working tree; keep them aligned.

- [x] **Scenario: The repository coverage script measures only the requested coverage level**

  Owning use case: `givn/specs/fragments/fragment.md` (capability `measure-coverage-per-project`; delta scenario file `givn/changes/scenario-coverage/specs/fragments/measure-coverage-per-project.feature`).

  Design constraints: Scenario Outline over `non-e2e` and `e2e`. With `GIVN_COVERAGE_LEVELS` set to the outlined level, the copied `measure-coverage.sh` measures only that test level: `non-e2e` runs the regular `features_runner` group and writes `$GIVN_COVERAGE_NON_E2E_PATH`; `e2e` builds the instrumented binary and ready fixture, runs `./run-tests.sh --e2e`, and writes `$GIVN_COVERAGE_E2E_PATH`; the other group is skipped. Assertions read the stub invocation log in `tests/steps/coverage_script_workflow_steps.rs`. Component `CoverageLevelEnvironment`. Scenario file: `givn/changes/scenario-coverage/specs/fragments/measure-coverage-per-project.feature`.

  - [x] COMMIT: 56bfcc4857b1485cb9f995cd8cd4e84cd0e7fbde -- Batch: coverage-script-levels

- [x] **Scenario: The repository coverage script measures both coverage levels by default**

  Owning use case: `givn/specs/fragments/fragment.md` (capability `measure-coverage-per-project`; delta scenario file `givn/changes/scenario-coverage/specs/fragments/measure-coverage-per-project.feature`).

  Design constraints: With `GIVN_COVERAGE_LEVELS` unset (or empty), `measure-coverage.sh` resolves `levels=${GIVN_COVERAGE_LEVELS:-both}` and measures both the non-e2e and e2e test levels, keeping the current two-group flow and writing both reports; the archive gate is unchanged because it does not pass the variable. Component `CoverageLevelEnvironment`. Scenario file: `givn/changes/scenario-coverage/specs/fragments/measure-coverage-per-project.feature`.

  - [x] COMMIT: 56bfcc4857b1485cb9f995cd8cd4e84cd0e7fbde -- Batch: coverage-script-levels

---

## E2E Smoke Tests

- [x] **Task: set up E2E step infrastructure, bring up the local environment, and prove E2E strict mode**

  **Design constraints**

  - Local run environment from design.md's Local Runnability section: the product is a CLI with no server, database, queue, or third-party service; local run command `cargo run -- coverage --dry-run --tags "@fast"`. No isolated network, container, or digital twin is required; fixture projects use temporary project roots and project-owned shell scripts as local test doubles for the configured coverage commands. Confirm clean startup and paste the local-run command plus confirmation.
  - E2E framework is the standalone `e2e` package (cucumber-rs, no product crate linked); the compiled `givn` binary is spawned in a temporary project root through `GIVN_BIN`. Create `e2e/tests/steps/scenario_coverage_e2e_steps.rs` and register `pub mod scenario_coverage_e2e_steps;` in `e2e/tests/steps/mod.rs`. The existing `measure-coverage-per-project` e2e step file `e2e/tests/steps/coverage_script_workflow_e2e_steps.rs` is unchanged.
  - `verify.e2e_command` is `./run-tests.sh --e2e` and `verify.command` is `./run-tests.sh --non-e2e`; both receive the same `GIVN_FEATURES`; `./run-tests.sh --non-e2e` excludes `@e2e`; `./run-tests.sh --e2e` selects `@e2e` only. Strict mode is `.fail_on_skipped()` plus the non-zero exit on zero scenarios in `e2e/tests/e2e_runner.rs`; the not-implemented stub is `unimplemented!("TODO")`; undefined/pending steps fail.
  - E2E fixture mirror (the e2e package cannot link the product crate): `e2e/tests/steps/scenario_coverage_e2e_steps.rs` defines `a scenario coverage corpus` and the regex `the coverage report covers ...` with the same template generation, and rewrites the fixture's `measure-coverage.sh` / `merge-coverages.sh` written by the reused `a Givn project with script-based coverage commands` step (bound in `e2e/tests/steps/coverage_script_workflow_e2e_steps.rs`) so the measure script honors `GIVN_COVERAGE_LEVELS`, copies the level template to the temporary path, and the merge script writes a valid merged report.
  - E2E scenario steps reuse the generic e2e `the user runs \`...\`` step, the existing `the command exits 0` and `stdout contains "..."` steps, and `the terminal transcript is captured for this scenario` (bound in `e2e/tests/steps/workflow_enforcement_e2e_steps.rs`).
  - E2E single-scenario command:
    ```text
    GIVN_FEATURES=<absolute path to givn/changes/scenario-coverage/specs> \
      GIVN_CUCUMBER_TAGS='@e2e and @measure-scenario-coverage' \
      ./run-tests.sh --e2e
    ```
  - **E2E strict-mode proof**: run one undefined `@e2e` step through `./run-tests.sh --e2e`, confirm non-zero exit, paste the command and output below, remove the probe, and confirm the baseline passes at exit 0. Confirm the e2e runner can drive the local environment with a trivial smoke request (the compiled binary via an existing `@e2e` baseline scenario) before writing scenario steps.
    ```
    $ GIVN_FEATURES=/tmp/givn-e2e-strict-probe GIVN_CUCUMBER_TAGS='@e2e' ./run-tests.sh --e2e
    Feature: Strict probe
      Scenario: Undefined e2e step probe
       ✘  Given a phrase no e2e step definition binds
          Step failed:
          Defined: tmp/givn-e2e-strict-probe/probe.feature:5:5
          Step doesn't match any function
    [Summary]
    1 feature
    1 scenario (1 failed)
    1 step (1 failed)
    error: test failed, to rerun pass `--test e2e_runner`
    exit status: 1
    ```
    The probe was removed; the baseline `@e2e and @measure-coverage-per-project` scenario passed at exit 0 (`GIVN_CUCUMBER_TAGS='@e2e and @measure-coverage-per-project' ./run-tests.sh --e2e`).
    Local run confirmation: `cargo run -- coverage --dry-run --tags "@fast"` starts cleanly and reports the expected `error: no scenarios matched: --tags "@fast"` (no `@fast` tag in this repository's `givn/specs`); `cargo run -- coverage --dry-run --title "A developer measures coverage" givn/changes/scenario-coverage/specs` exits 0 and prints `Selected scenarios (1, level: e2e):` with the delta scenario.

## Batch: e2e-scenario-coverage

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.
Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Design constraints (shared by the batch)**

- The single `@e2e` scenario is the interaction-inventory entry `measure-scenario-coverage` / measure coverage for selected scenarios; the real interface is the CLI binary, spawned through `GIVN_BIN` in a temporary project root, driving `givn coverage features/checkout.feature` and asserting its real stdout and exit status (never an internal stub or repository-only state). `GIVN_CUCUMBER_TAGS='@e2e and @measure-scenario-coverage'` selects it from the delta corpus.
- Fixture state: `a scenario coverage corpus` and `the coverage report covers 31 of 37 valid lines of "src/checkout/pricing.rs" at lines "45-62" and "118-130"` write the checkout/cart/payment corpus and the valid level-aware Cobertura templates; the rewritten measure script copies the `non-e2e` template to `$GIVN_COVERAGE_NON_E2E_PATH`; the merge script writes a valid merged report to `$GIVN_COVERAGE_OUTPUT_PATH`.
- Assertions: exit 0; stdout contains `Selected scenarios (2, level: non-e2e):`, `features/checkout.feature :: apply a discount code`, and `src/checkout/pricing.rs`; the terminal transcript is captured for this scenario.

- [x] **@e2e Scenario: A developer measures coverage for selected scenarios and sees the touched files**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: The compiled `givn` binary runs `givn coverage features/checkout.feature` in the temporary project root through `GIVN_BIN`; the command exits 0; stdout contains `Selected scenarios (2, level: non-e2e):`, `features/checkout.feature :: apply a discount code`, and `src/checkout/pricing.rs`; the terminal transcript is captured for this scenario. The fixture report covers `31 of 37 valid lines` of `src/checkout/pricing.rs` at `45-62` and `118-130`; the single-level run parses the non-e2e template only and skips the merge command. Step fixture and assertions live in `e2e/tests/steps/scenario_coverage_e2e_steps.rs` plus the generic e2e steps; the scenario asserts the real CLI interface. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: 0143c7d2d76fdb5c45d832706dcb259c655fc58d -- Batch: e2e-scenario-coverage

---

## Batch: coverage-refusal-and-json-variants

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.
Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

**Design constraints (shared by the batch)**

- Review remediation batch: the delta now drives every path-selection and tag-expression refusal
  message, the no-match refusal for a tag selector, and the `--dry-run --json` composition that
  design.md's CLI surface records (`--dry-run` and `--json` compose; the JSON carries `scenarios`
  and `level` and omits `files`).
- `An invalid tag expression is refused` becomes a Scenario Outline over the malformed
  expressions `@fast and`, `@fast @slow`, `@fast)`, `@`, `@fast $x`, `(@fast`, `and @fast`, and
  the empty expression; each example asserts exit non-zero and `invalid tag expression
  "<expression>": <reason>` on stderr.
- New step bindings in `tests/steps/scenario_coverage_steps.rs`:
  `stderr names the invalid tag expression "<expression>"` (parameterized over the outline
  expressions), `stderr names the unmatched selector "<selector>"`, and
  `the JSON report omits the touched files`. Reused shared steps: `the user runs \`...\``,
  `the command exits non-zero`, `stderr contains "..."`, `stdout is valid JSON`.
- Components: `ScenarioCoverage::select`, `coverage::tag_expr`, `coverage::selection`,
  `coverage::report`, CLI adapter exit 1 with stderr.

- [x] **Scenario: An invalid tag expression is refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: the outline covers the dangling operator, a trailing tag, an unmatched `)`, an empty tag, an unknown token, an unmatched `(`, an operator in operand position, and the empty expression; every example exits non-zero and stderr carries `invalid tag expression "<expression>": <reason>`. Component `coverage::tag_expr`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a7dd91627b3ab8c3685c81382d7b026e3c4fdea2 -- Batch: coverage-refusal-and-json-variants

- [x] **Scenario: A path selector that names no feature file is refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage features/missing.feature` exits non-zero; stderr contains `does not exist`; the coverage measure command was not invoked. Component `coverage::selection`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a7dd91627b3ab8c3685c81382d7b026e3c4fdea2 -- Batch: coverage-refusal-and-json-variants

- [x] **Scenario: A path selector that is not a feature file or directory is refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage givn/commands.yaml` exits non-zero; stderr contains `is not a .feature file or directory`; the coverage measure command was not invoked. Component `coverage::selection`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a7dd91627b3ab8c3685c81382d7b026e3c4fdea2 -- Batch: coverage-refusal-and-json-variants

- [x] **Scenario: A tag selector that matches no scenario is refused**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --tags "@nomatch" features` exits non-zero; stderr contains `no scenarios matched` and names the provided `--tags "@nomatch"` selector. Component `ScenarioCoverage::select` / `coverage::selection`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a7dd91627b3ab8c3685c81382d7b026e3c4fdea2 -- Batch: coverage-refusal-and-json-variants

- [x] **Scenario: A dry run with JSON output carries the selected scenarios and level**

  Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`.

  Design constraints: `givn coverage --dry-run --json features/checkout.feature` exits 0; stdout is valid JSON carrying the selected scenarios and the detected level `non-e2e`; the JSON omits the touched files; the coverage measure command was not invoked. Component `ScenarioCoverage::report` / `coverage::report`. Scenario file: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.

  - [x] COMMIT: a7dd91627b3ab8c3685c81382d7b026e3c4fdea2 -- Batch: coverage-refusal-and-json-variants

---

**Done when:** all 30 scenario boxes are checked with their batch commit, the setup task and E2E setup task proofs are pasted, `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` both exit 0 on the full suite, and every step phrase bound by the delta step files is bound in the permanent test tree.
