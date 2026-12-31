# Design: scenario-coverage

## Overview

The change adds `givn coverage`, a standalone CLI command that measures code
coverage for selected Gherkin scenarios through the project's existing
`coverage.measure_command` and `coverage.merge_command`. Selection happens
inside Givn, not in the runner: the command resolves scenario matches from
feature paths, a boolean tag expression, and title substrings, materializes a
temporary filtered feature corpus, and runs the configured measurement script
against that corpus.

Three boundaries define the work:

1. **Selection boundary (`ScenarioCoverage::select`)**: resolves project-relative
   feature files or directories (default `verify.features_path`), parses the tag
   expression, applies case-insensitive title substring matching, inherits
   feature tags onto scenarios, excludes `@givn.removed` merge records, and
   detects the coverage level from the `@e2e` tag. Same-kind selectors combine
   with OR; different kinds combine with AND; at least one selector is required.
2. **Measurement boundary (`ScenarioCoverage::measure`)**: writes the matched
   feature blocks into a temporary corpus that preserves the feature header,
   tags, description, `Background:`, matched `Scenario`/`Scenario Outline`
   blocks, `Examples`, docstrings, and data tables, then invokes
   `coverage.measure_command` with `GIVN_FEATURES`, `GIVN_COVERAGE_LEVELS`, and
   temporary Cobertura report paths. A single-level run parses one report and
   skips `coverage.merge_command`; `both` parses both and runs the merge
   command. The project's archive coverage files and `README.md` are never
   written.
3. **Report boundary (`ScenarioCoverage::report` and
   `CoberturaReport::touched_files`)**: extends the Cobertura parser with
   per-file line numbers and hit counts, omits files with zero covered lines,
   sorts by covered lines descending with a filename tie-break, compresses
   covered line numbers into `L<a>-<b>` / `L<n>` ranges, and renders the text or
   `--json` report.

`givn coverage` does not change the `givn/commands.yaml` schema. It adds
`GIVN_COVERAGE_LEVELS` to the existing coverage environment contract and
updates this repository's `measure-coverage.sh` to honor it.

## Decisions

The proposal records no open questions (`D<n>`). No decision is carried; every
implementation choice is answered here. The change does not rebuild:
`guidance.default_rebuild` is false and no `Ise rebuild decision`, rebuild axis,
or `Rebuild execution` is recorded. New paths under `src/**`, `tests/**`, and
`e2e/` stay inside the existing `source:` and `e2e:` boundaries;
`givn/ise.yaml` is unchanged.

- **Decides D1:** Selection is resolved in Givn, not delegated to runner filter
  flags. Path selectors resolve `.feature` files or directories relative to the
  project root (default `verify.features_path`); `--tags` parses a boolean
  expression with `and`, `or`, `not`, parentheses, and `@tag`, evaluated over
  feature tags plus scenario tags; `--title` matches the scenario name by
  case-insensitive substring. Same-kind selectors combine with OR, different
  kinds with AND, and at least one selector is required. `@givn.removed` merge
  records are excluded. The detected level is `non-e2e` (all non-e2e), `e2e`
  (all `@e2e`), or `both` (mixed); `@e2e` on the feature applies to every
  scenario. Realized in `src/coverage/selection.rs`,
  `src/coverage/tag_expr.rs`, and `src/cli/coverage.rs`.
- **Decides D2:** The filtered corpus is materialized by source-block splice,
  not by re-rendering the parsed AST: everything before the first scenario block
  (feature tags, `Feature:` line, description, `Background:`, comments) is kept
  verbatim, matched scenario blocks are copied verbatim in source order
  (including tags, steps, docstrings, data tables, and `Examples` blocks), and
  unmatched scenario blocks are omitted. The relative directory layout is
  preserved under a `tempfile::TempDir`; a feature with no matched scenario is
  omitted. Realized in `src/coverage/corpus.rs` and the shared block-boundary
  helper in `src/gherkin/merge.rs`.
- **Decides D3:** Measurement reuses the configured shell commands with no
  schema change. `coverage.measure_command` receives `GIVN_FEATURES` pointing
  at the temporary corpus, `GIVN_COVERAGE_LEVELS` (`non-e2e`, `e2e`, `both`),
  and temporary `GIVN_COVERAGE_NON_E2E_PATH`, `GIVN_COVERAGE_E2E_PATH`, and
  `GIVN_COVERAGE_OUTPUT_PATH`. A single level parses only that level's report
  and skips `coverage.merge_command`; `both` parses both reports and runs the
  merge command, parses the merged output, and reports from it. Validation
  reuses `cobertura::parse` and `cobertura::validate`. `--dry-run` resolves and
  prints the selected scenarios and level without validating coverage
  configuration or invoking a command. Archive coverage files and `README.md`
  are never written. Realized in `src/coverage/measure.rs`,
  `src/cli/coverage.rs`, and `measure-coverage.sh`.
- **Decides D4:** `src/cobertura.rs` retains `@number` and `@hits` per line,
  aggregates hits per `(filename, line number)` (summing duplicate classes and
  duplicate line numbers, matching `merge-coverages.sh`), omits files with zero
  covered lines, sorts by covered lines descending then filename ascending, and
  formats consecutive covered lines as `L<a>-<b>` (`L<a>` for a single line)
  joined with `", "`. Text output prints the selected scenarios block and the
  touched-files block; JSON carries `level`, `scenarios`, and `files` with
  `path`, `covered`, `valid`, `covered_lines` (`"<covered>/<valid>"`), and
  `line_ranges`; `files` is omitted on `--dry-run`. Realized in
  `src/cobertura.rs` and `src/coverage/report.rs`.
- **Decides D5:** `knowledge-coverage` is a future extension point, not this
  change. It resolves `@AC-*` tags from the knowledge vault and passes them as
  an additional tag selector into the same `ScenarioCoverage` selection and
  measurement pipeline; no new command, report path, or measurement adapter is
  planned. Realized by keeping the selector input (`paths`, `tags`, `titles`)
  separate from the command-line adapter in `ScenarioCoverage`; no knowledge
  code is added now.

## Visual Design Contract

- Interface: cli

The change adds one CLI command with text and JSON output; its `@e2e` scenario
captures a terminal transcript. No browser or terminal-rendered screen is
introduced or changed. A `cli` contract requires no `Screens:` entries and no
canonical Screen references.

### Persona disposition

The proposal records no confirmed Personas for this CLI capability's interface
contract (`Interface: cli`). No `PERSONAS:` review marker is required; the
stakeholder lenses below are review lenses only.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Selects scenarios by path, tag expression, or title and reads the text or JSON report for the touched files; uses `--dry-run` to preview selection. | D1, D2, D4; selection, report, dry-run, and text/JSON scenarios. |
| `agent--technical-role` | Runs `givn coverage --dry-run` before measuring, parses `--json`, and relies on actionable refusal messages. | D1, D4; refusal, JSON, and dry-run scenarios. |
| `givn-maintainer--owner` | Maintains the selector semantics, corpus materialization, Cobertura extension, and the `GIVN_COVERAGE_LEVELS` script contract. | D2, D3, D4, D5; component table, parser unit tests, and repository script scenarios. |

## Use-Case Traceability

Owning use case: `givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`
(new capability `measure-scenario-coverage`) and the extended
`measure-coverage-per-project` fragment at
`givn/specs/fragments/measure-coverage-per-project.feature`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Goal: measure coverage of selected scenarios through the configured coverage commands | D1, D2, D3, D4 | `measure-scenario-coverage` delta scenarios, including the `@e2e` scenario. |
| Main flow 1: select by path, tag expression, or title and resolve the level | D1 | Feature file path, directory path, tag expression outline, feature-level tag, title outline, same-kind OR, different-kind AND, configured features path. |
| Rule: same-kind OR, different-kind AND, tag grammar (`and`, `or`, `not`, parentheses), feature tag inheritance, case-insensitive title substring, at least one selector, default features path | D1 | The same selection scenarios plus the no-selector, invalid-expression, and no-match refusal scenarios. |
| Main flow 2: materialize a temporary filtered feature corpus preserving tags, header, `Background:`, and `Scenario Outline`/`Examples` | D2 | The filtered feature corpus preservation scenario. |
| Main flow 3: run the measure command with the filtered corpus and detected level, parse the level-appropriate report(s), merge only for `both` | D3 | Measure level outline, merge invocation outline, and the archive files/README untouched scenario. |
| Main flow 4: text and JSON reports list selected scenarios and touched files with covered/valid counts and compact line ranges; dry-run prints without invoking the command | D4 | Text report, sorting, zero-hit omission, JSON, and dry-run scenarios plus the `@e2e` scenario. |
| Extension 1: no selector, invalid tag expression, or no matching scenario refuses with a diagnostic | D1 | Three refusal scenarios (missing selector, invalid tag expression, no match). |
| Extension 3: unconfigured coverage, failing command, or missing/invalid report exits non-zero naming the cause | D3 | Unconfigured commands, failing measure command, and missing/invalid report outline. |
| Minimal guarantee: a refused or failed measurement exits non-zero with an actionable message and leaves archive coverage files and `README.md` untouched | D3 | The archive untouched scenario and all refusal scenarios; temporary paths are owned by `TempDir`. |
| Success guarantee: selected scenarios, detected level, and every touched file with covered/valid counts and covered line ranges | D4 | The `@e2e` scenario, text report scenario, and JSON scenario. |
| `measure-coverage-per-project` rule: the repository coverage script honors `GIVN_COVERAGE_LEVELS` (`non-e2e`, `e2e`, `both`, default `both`) | D3 | Fragment delta outline (non-e2e and e2e) and the default-both scenario. |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no toolchain or edition change. |
| CLI parser (`clap`) | 4.6 per `Cargo.lock` | Existing dependency; add one `Commands::Coverage` variant with derive attributes. |
| Gherkin parser (`gherkin`) | 0.16 per `Cargo.lock` | Existing parser; features parse through `gherkin::parse::parse_supported_source`, which refuses `Rule:` and non-English dialects. |
| Cobertura XML (`quick-xml`) | 0.42 per `Cargo.lock` | Existing deserializer in `src/cobertura.rs`; add `@number` to the line type. |
| JSON output (`serde_json`) | 1 per `Cargo.lock` | Existing dependency; `serde_json::to_string_pretty` for `--json`. |
| Temporary directories (`tempfile`) | 3 per `Cargo.lock` | Existing `[dependencies]` entry; `TempDir` owns the temporary corpus and report paths and removes them on drop. |
| Test runner and Gherkin harness | cucumber-rs 0.23 per `Cargo.lock` | Existing `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no new dependency. |

Test runner commands remain `./run-tests.sh --non-e2e` (non-`@e2e` scenarios
from `givn/specs/**` plus the change delta selected by `GIVN_FEATURES`) and
`./run-tests.sh --e2e` (the standalone `e2e` package, selecting `@e2e`
scenarios). Single-scenario run commands:

```text
GIVN_FEATURES=givn/changes/scenario-coverage/specs \
  cargo test --locked --test features_runner -- --exact \
  'measure-scenario-coverage/measure-scenario-coverage.feature::A feature file path selects only the scenarios in that file'
```

```text
GIVN_FEATURES=<absolute path to givn/changes/scenario-coverage/specs> \
  GIVN_CUCUMBER_TAGS='@e2e and @measure-scenario-coverage' \
  ./run-tests.sh --e2e
```

The e2e runner selects by tag expression through `GIVN_CUCUMBER_TAGS`; the
delta's single `@e2e` scenario is the only `@e2e` scenario under the
`@measure-scenario-coverage` feature tag in that corpus.

## Architecture Impact

```mermaid
flowchart LR
  CLI["src/main.rs Commands::Coverage"] --> ADAPTER["src/cli/coverage.rs"]
  ADAPTER --> SC["ScenarioCoverage"]
  SC --> TAG["coverage::tag_expr"]
  SC --> SEL["coverage::selection"]
  SC --> CORPUS["coverage::corpus"]
  SC --> MEASURE["coverage::measure"]
  SC --> REPORT["coverage::report"]
  SEL --> PARSE["gherkin::parse"]
  CORPUS --> PARSE
  MEASURE --> SUB["subprocess::sh_streamed"]
  SUB --> CMD["coverage.measure_command / coverage.merge_command"]
  MEASURE --> COB["cobertura::CoberturaReport"]
  REPORT --> COB
  COB --> XML["Temporary Cobertura XML"]
```

Affected modules and assets:

| Location | Change |
|---|---|
| `src/main.rs` | Add `Commands::Coverage { paths, tags, title, json, dry_run }` and dispatch to `cli::coverage::run`. |
| `src/cli/mod.rs` | Register `pub mod coverage;`. |
| `src/cli/coverage.rs` | New CLI adapter: validates selector presence, loads the effective manifest, calls `ScenarioCoverage`, prints text or JSON, maps failures to exit 1. |
| `src/coverage/mod.rs` | New `ScenarioCoverage` Component interface and orchestration (`select`, `measure`, `report`, `run`). |
| `src/coverage/tag_expr.rs` | Tag expression lexer, parser, and evaluator. |
| `src/coverage/selection.rs` | Path resolution, feature parsing, selector combination, level detection, selected-scenario model. |
| `src/coverage/corpus.rs` | Temporary filtered feature corpus materialization by source-block splice. |
| `src/coverage/report.rs` | Text and JSON report models and rendering. |
| `src/coverage/measure.rs` | Temporary report paths, measure/merge invocation, report validation and merge-skip rules. |
| `src/cobertura.rs` | Retain `@number` and `@hits`; expose `file_line_hits` and `touched_files()` with dedupe, zero-hit omission, sorting, and compact `line_ranges`. |
| `src/subprocess.rs` | Reuse `sh_streamed`; add a stdout-to-stderr option so `givn coverage` output on stdout stays clean for `--json` while command output remains visible. |
| `src/gherkin/merge.rs` | Expose the existing scenario-block boundary helper (`scenario_start`) to `coverage::corpus` so header and block extraction has one implementation. |
| `measure-coverage.sh` | Honor `GIVN_COVERAGE_LEVELS` (`non-e2e`, `e2e`, `both`, default `both`). |
| `assets/addons/coverage/instructions.md`, `assets/commands.yaml.tmpl`, `docs/reference.md` | Document the coverage environment contract and `givn coverage`. |
| `docs/arc42/`, `docs/glossary.md`, `docs/internals-glossary.md`, `docs/domain-model.md` | Architecture and vocabulary updates recorded in `arc42.md`. |
| `tests/steps/scenario_coverage_steps.rs`, `e2e/tests/steps/scenario_coverage_e2e_steps.rs`, `tests/steps/coverage_script_workflow_steps.rs`, `tests/steps/extract_coverage_gate_steps.rs`, `tests/steps/mod.rs`, `e2e/tests/steps/mod.rs` | Step definitions and registration. |

### Component interfaces and Components

The change has external boundaries (CLI, project filesystem, configured shell
commands, Cobertura XML), so responsibilities are separated into Components.
Each Component interface is consumer-shaped and named by its consumer use case.

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ScenarioCoverage` | measure-scenario-coverage | `givn coverage` CLI adapter (`src/cli/coverage.rs`) | `src/coverage/` (`mod.rs` orchestrates `selection`, `tag_expr`, `corpus`, `measure`, `report`) | A second coverage report format or remote measurement source; an added selector source (for example resolved `@AC-*` tags from `knowledge-coverage`) still calls the same interface |
| `CoverageLevelEnvironment` | measure-coverage-per-project | Project `measure-coverage.sh` scripts (this repository's script and consumer projects' scripts) | `measure-coverage.sh` plus the documented contract in `assets/addons/coverage/instructions.md` and `docs/reference.md` | A per-level command key in `givn/commands.yaml` or a second environment contract variable |
| `CoberturaReport` | measure-scenario-coverage and archive-change (coverage gate) | `src/coverage/measure.rs`, `src/coverage/report.rs`, `src/cli/coverage_gate.rs` | `src/cobertura.rs` | A second coverage report format or branch-level line annotations |

`src/cli/coverage.rs` is the CLI adapter and holds no selection or measurement
rules beyond argument validation and output selection. `tag_expr` and the
corpus helpers are internal to `src/coverage/` and need no Component interface.
`gherkin::parse` and `subprocess::sh_streamed` are existing shared building
blocks, not new Components.

## Data Model Changes

### CLI surface

| Flag or argument | Type | Behavior |
|---|---|---|
| `[PATH...]` | zero or more paths | `.feature` files or directories resolved relative to the project root; an absolute path must be inside the project root. When omitted, the search root is `verify.features_path` from the effective manifest. |
| `--tags <EXPR>` | optional string | Boolean tag expression over inherited tags (feature plus scenario). Precedence: `not` > `and` > `or`, parentheses, `@tag`. |
| `--title <TEXT>` | repeatable string | Case-insensitive substring match against the scenario name; any title matches (OR). |
| `--json` | flag | Print the JSON report on stdout. Measure/merge child stdout is redirected to stderr so stdout stays valid JSON. |
| `--dry-run` | flag | Resolve and print the selected scenarios and level without validating coverage command configuration or invoking any command. |

At least one of `PATH...`, `--tags`, or `--title` is required. `--dry-run` and
`--json` compose: the JSON carries `scenarios` and `level` and omits `files`.

### Selection semantics

```text
candidates = union of resolved feature files for PATH...
             or all .feature files under verify.features_path when PATH... is empty
for each feature file (sorted by project-relative path):
  parse with gherkin::parse::parse_supported_source
  skip @givn.removed scenarios (is_removed_placeholder)
  for each remaining scenario in source order:
    inherited_tags = feature.tags + scenario.tags
    tag_match   = --tags is absent or tag_expr.eval(inherited_tags)
    title_match = --title is empty or any title is a case-insensitive substring of scenario.name
    selected    = tag_match and title_match
```

Same-kind selectors combine with OR (multiple paths union their files; multiple
titles OR; one tag expression may itself contain `or`). Different kinds combine
with AND. The tag parser accepts lowercase keywords `and`, `or`, `not`,
parentheses, and `@tag` tokens; tags are stored without the leading `@` to match
the `gherkin` crate representation. Parse failures report
`invalid tag expression "<expr>": <reason>`.

Level detection:

| Matched scenarios | `GIVN_COVERAGE_LEVELS` |
|---|---|
| all non-e2e | `non-e2e` |
| all `@e2e` (feature-level or scenario-level) | `e2e` |
| both | `both` |

Selected scenario display: `<project-relative feature path> :: <scenario title>`,
ordered by feature path ascending then scenario source order.

### Temporary filtered feature corpus

```text
<temp root>/corpus/<relative feature path>      # GIVN_FEATURES
<temp root>/reports/non-e2e-cobertura.xml       # GIVN_COVERAGE_NON_E2E_PATH
<temp root>/reports/e2e-cobertura.xml           # GIVN_COVERAGE_E2E_PATH
<temp root>/reports/cobertura-coverage.xml      # GIVN_COVERAGE_OUTPUT_PATH
```

Materialization rules:

- A feature file with at least one matched scenario produces one output file at
  the same relative path inside `corpus/`; directories are created as needed.
  Features with no matched scenario are omitted.
- The file is assembled from the original source text by block splice:
  everything before the first scenario block (feature tags, `Feature:` line,
  description, `Background:` and its steps, docstrings, tables, comments) is
  kept verbatim; then each matched scenario block is copied verbatim in source
  order; unmatched scenario blocks are omitted.
- A scenario block starts at the first contiguous run of tag, comment, and blank
  lines immediately before the `Scenario:`/`Scenario Outline:` line and ends at
  the next scenario block start or end of file. It includes steps, docstrings,
  data tables, and `Examples` blocks (example tags, names, descriptions, and
  tables).
- Blocks are separated by one blank line and the file ends with a newline; bytes
  inside a block are unchanged.
- `TempDir` owns the tree and drops it after the report is printed, so no
  temporary file remains in the project.

### Coverage command environment

`coverage.measure_command` runs with `current_dir` = project root and these
environment entries:

| Variable | Value |
|---|---|
| `GIVN_FEATURES` | Absolute path to `<temp root>/corpus` |
| `GIVN_COVERAGE_LEVELS` | `non-e2e`, `e2e`, or `both` |
| `GIVN_COVERAGE_NON_E2E_PATH` | Absolute path to `<temp root>/reports/non-e2e-cobertura.xml` |
| `GIVN_COVERAGE_E2E_PATH` | Absolute path to `<temp root>/reports/e2e-cobertura.xml` |
| `GIVN_COVERAGE_OUTPUT_PATH` | Absolute path to `<temp root>/reports/cobertura-coverage.xml` |

`coverage.merge_command` runs with the same environment when the level is
`both`. Command execution goes through `subprocess::sh_streamed` in the project
root with labels `coverage measurement` and `coverage merge`. The child's
stdout is forwarded to stderr for `givn coverage` so the report on stdout is
never mixed with tool output.

Level behavior:

| Level | Measure command | Reports parsed and validated | Merge command | Report source for touched files |
|---|---|---|---|---|
| `non-e2e` | once | non-e2e only | skipped | non-e2e report |
| `e2e` | once | e2e only | skipped | e2e report |
| `both` | once | non-e2e and e2e | run once | merged output report |

Validation reuses `cobertura::parse` and `cobertura::validate` (nonzero valid
lines and consistent rates). A missing, unreadable, malformed, or empty report
fails with `invalid coverage output: <label> Cobertura report ...`; a non-zero
command exit fails with
`coverage measure command failed (exit code <n>): <command>` or
`coverage merge command failed (exit code <n>): <command>`. Coverage is
configured when `coverage.measure_command` and `coverage.merge_command` are not
the `givn missing-coverage` sentinel; a sentinel fails with
`coverage is not configured: set coverage.measure_command and coverage.merge_command in givn/commands.yaml`.

### Cobertura report extension

`src/cobertura.rs`:

```rust
pub struct CoberturaReport {
    // existing aggregates and file_lines (unchanged)
    pub file_line_hits: BTreeMap<String, BTreeMap<u64, u64>>, // filename -> line -> summed hits
}

pub struct TouchedFile {
    pub path: String,
    pub covered: u64,
    pub valid: u64,
    pub line_ranges: String, // e.g. "L45-62, L118-130"
}
```

- `CoberturaLine` gains `number: u64` (`@number`) and keeps `hits: u64`
  (`@hits`).
- `file_line_hits` aggregates every
  `<class filename="..."><lines><line number="..." hits="..."/>` entry;
  duplicate class entries for the same filename and duplicate line numbers sum
  hits for the same line number (matching `merge-coverages.sh` class-level
  totals).
- `touched_files()` derives `covered` = count of line numbers with summed hits
  > 0 and `valid` = count of distinct line numbers; files with `covered == 0`
  are omitted; sorting is `covered` descending then `path` ascending.
- Compact ranges: sorted covered line numbers are grouped into consecutive runs;
  a run `[a, b]` renders `L<a>-<b>` when `a != b` and `L<a>` when `a == b`;
  runs join with `", "`.
- The existing `file_lines` distribution and `assert_distinct` behavior stay
  unchanged for the archive gate.

### Output formats

Text:

```text
Selected scenarios (2, level: non-e2e):
  features/checkout.feature :: apply a discount code
  features/checkout.feature :: reject an expired discount code

Touched files (covered/valid lines):
  src/checkout/pricing.rs  31/37  L45-62, L118-130
  src/checkout/order.rs  5/12  L31-35
```

`--dry-run` prints only the `Selected scenarios (...)` block. A report whose
covered lines are the ranges 45-62 and 118-130 has 31 covered lines (18 + 13),
so the fixture uses `31 of 37 valid lines` (6 uncovered valid lines outside the
ranges); the earlier 18/24 value was inconsistent with the two ranges and is
corrected in the spec during design review.

JSON (`--json`):

```json
{
  "level": "non-e2e",
  "scenarios": [
    {"feature": "features/checkout.feature", "title": "apply a discount code", "level": "non-e2e"}
  ],
  "files": [
    {
      "path": "src/checkout/pricing.rs",
      "covered": 31,
      "valid": 37,
      "covered_lines": "31/37",
      "line_ranges": "L45-62, L118-130"
    }
  ]
}
```

`files` is omitted for `--dry-run`. Scenario entries carry their own `level`
(`non-e2e` or `e2e`).

### Refusal message obligations

| Condition | Required stderr content |
|---|---|
| No selector (`PATH...`, `--tags`, `--title` all absent) | `missing selector` and the accepted selectors |
| Invalid tag expression | `invalid tag expression "<expr>"` and the parser reason |
| No scenario matches | `no scenarios matched` and the provided selectors (paths, `--tags` expression, `--title` values) |
| Unconfigured coverage | `coverage`, the `coverage.measure_command` and `coverage.merge_command` keys, and `givn missing-coverage` |
| Measure or merge command failure | `coverage measure command failed` or `coverage merge command failed`, exit code, and the configured command |
| Missing or invalid report | `invalid coverage output`, the report label (`non-e2e`, `e2e`, `merged`), and the path or parse/validation reason |
| Missing path or non-feature path | the offending path and the accepted `.feature` file or directory shape |
| Path outside the project root | the offending path and the project-root boundary |

Exit code is 1 for a refused measurement; `clap` usage errors (unknown option)
exit 2.

## Command Ownership and Surface Behavior

| Command | Owned check or behavior |
|---|---|
| `givn coverage [PATH...] [--tags <EXPR>] [--title <TEXT>...] [--json] [--dry-run]` | Resolves selectors, materializes the filtered corpus, runs the configured coverage commands against temporary paths, validates the level-appropriate Cobertura report(s), and prints the text or JSON report. |
| `givn coverage --dry-run` | Prints selected scenarios and detected level; validates selector presence, tag expression, path existence, and non-empty match; does not validate coverage configuration or invoke measure/merge. |
| `givn archive` coverage gate | Unchanged: runs `coverage.measure_command` and `coverage.merge_command` with configured project report paths, requires distinct non-e2e and e2e reports, validates, and updates the README. It does not pass `GIVN_COVERAGE_LEVELS`; the project script defaults to `both`. |
| `givn lint` | Unchanged. The `givn/commands.yaml` schema is unchanged. |
| `measure-coverage.sh` | Reads `GIVN_COVERAGE_LEVELS` (`non-e2e`, `e2e`, `both`, default `both`), rejects unknown values with exit 2, runs only the requested level group(s), and writes only the producible report path. |

## Instruction, Template, and Documentation Edits

| Artifact | Change |
|---|---|
| `measure-coverage.sh` | Resolve `levels=${GIVN_COVERAGE_LEVELS:-both}` and validate `non-e2e\|e2e\|both`; `non-e2e` runs the regular instrumented group and writes `GIVN_COVERAGE_NON_E2E_PATH`; `e2e` builds the instrumented binary and ready fixture, runs the e2e group, and writes `GIVN_COVERAGE_E2E_PATH`; `both` keeps the current two-group flow. |
| `assets/addons/coverage/instructions.md` | Document `GIVN_COVERAGE_LEVELS` (values, default `both`), temporary `GIVN_FEATURES` and report paths for `givn coverage`, and the single-level merge skip. |
| `assets/commands.yaml.tmpl` | Mention `GIVN_COVERAGE_LEVELS` beside the existing coverage environment comment. |
| `docs/reference.md` | Add `givn coverage` to the CLI table; document selection rules, temporary corpus and report rules, the `GIVN_COVERAGE_LEVELS` environment row, output formats, and exit/refusal obligations. |
| `docs/glossary.md` | Add the `Scenario coverage` domain term. |
| `docs/internals-glossary.md` | Add `Coverage level`, `Filtered feature corpus`, and `Touched file`; update the `Coverage gate` entry with the `GIVN_COVERAGE_LEVELS` contract note. |
| `docs/domain-model.md` | Add the `measure-scenario-coverage` use case link to the Permanent specification corpus aggregate; relationship boundaries unchanged. |
| `docs/arc42/` | Update chapters 01, 02, 03, 04, 05, 06, 08, 10, 11, and 12 as recorded in `arc42.md`; chapters 07 and 09 stay unchanged with reasons. |

## Step Definitions

One permanent step file per capability; no delta step copy is created. The
`measure-coverage-per-project` fragment extends its existing regular step file;
the new capability gets new regular and e2e step files.

| Capability | Step definition file | E2E step file | Permanent merge target |
|---|---|---|---|
| `measure-scenario-coverage` | `tests/steps/scenario_coverage_steps.rs` | `e2e/tests/steps/scenario_coverage_e2e_steps.rs` | same files |
| `measure-coverage-per-project` | `tests/steps/coverage_script_workflow_steps.rs` | `e2e/tests/steps/coverage_script_workflow_e2e_steps.rs` | same files |

Additional wiring:

- register `pub mod scenario_coverage_steps;` in `tests/steps/mod.rs` and
  `pub mod scenario_coverage_e2e_steps;` in `e2e/tests/steps/mod.rs`;
- extend the existing `the coverage command exits successfully but produces (.+)`
  binding in `tests/steps/extract_coverage_gate_steps.rs` with the three new
  report shapes (`no non-e2e Cobertura report`, `a malformed non-e2e Cobertura report`,
  `an empty non-e2e Cobertura report`) by writing the scenario-coverage fault
  marker; never declare a second binding for the same phrase;
- shared scenario-coverage fixture builders live in
  `tests/steps/scenario_coverage_steps.rs`; the e2e package cannot link the
  product crate, so `e2e/tests/steps/scenario_coverage_e2e_steps.rs` carries the
  minimal mirror needed by the one `@e2e` scenario (corpus writer, level-aware
  measure/merge scripts, report template writer);
- generic CLI steps already bound in both runners (`the user runs \`...\``,
  `the command exits 0`, `the command exits non-zero`, `stdout contains "..."`,
  `stdout does not contain "..."`, `stderr contains "..."`, and the e2e
  `the terminal transcript is captured for this scenario`) are reused, not
  copied.

### Fixture builders (regular runner)

- `a Givn project with script-based coverage commands` and its variants
  (`that record every invocation`, `that record the feature corpus they receive`,
  `that record the coverage environment`) share one fixture builder. The measure
  script always appends the received environment to `coverage-invocations.log`
  and copies `$GIVN_FEATURES` to `recorded-corpus/` before the process exits.
  `givn/commands.yaml` configures `coverage.measure_command: "./measure-coverage.sh"`
  and `coverage.merge_command: "./merge-coverages.sh"`. The measure script reads
  `GIVN_COVERAGE_LEVELS`, refuses an unknown value, copies the level-appropriate
  Cobertura template (`coverage-fixture/non-e2e.xml` or
  `coverage-fixture/e2e.xml`) to the matching temporary path, and exits non-zero
  for a fault marker. The merge script copies the non-e2e template to
  `$GIVN_COVERAGE_OUTPUT_PATH` and records its invocation. Default templates are
  valid aggregate-only reports (`lines-covered="1" lines-valid="2"`); the report
  Given steps replace them with line-level XML.
- `a scenario coverage corpus` writes `features/checkout.feature` (feature tag
  `@shop`; `Background:`; scenarios `apply a discount code` `@fast`,
  `reject an expired discount code` `@slow`, and the outline
  `set the quantity to <count>` with `Examples`; a docstring and a data table),
  `features/cart.feature` (`add an item` `@fast`, `remove an item`), and
  `features/payment.feature` (`pay by card` `@e2e`), and sets
  `verify.features_path: "features"` in `givn/commands.yaml`.
  `a scenario coverage corpus at the configured features path` writes the same
  corpus under a different configured `verify.features_path` (for example
  `specs`).
- The regex `the coverage report covers <N> of <M> valid lines of "<path>" at lines "<range>" [and "<range>"]`
  accumulates per-file entries in `coverage-fixture/`, expands each covered
  range into line entries with `hits="1"`, adds `M - N` valid entries with
  `hits="0"` at non-colliding line numbers, and regenerates the report
  templates with consistent root and per-file totals. The step fails when the
  sum of range lengths differs from `N`.
- Refusal and fault fixtures: `a Givn project with unconfigured coverage commands`
  leaves the `givn missing-coverage` sentinel; `a Givn project whose coverage measure command fails`
  makes the measure script exit 7; the shared
  `the coverage command exits successfully but produces ...` values set the
  fault marker to `missing`, `malformed`, or `empty`.
- `the project has archive coverage files and a README coverage summary` writes
  `coverage/non-e2e-cobertura.xml`, `coverage/e2e-cobertura.xml`,
  `coverage/cobertura-coverage.xml`, and a README with the managed coverage
  blocks, and records their bytes for the unchanged assertion.
- `the repository coverage script` copies `measure-coverage.sh` into a fixture
  directory with stub `cargo`, `python3`, and `./run-tests.sh` executables that
  log their invocations. The stub `cargo` handles `llvm-cov clean`,
  `llvm-cov run --no-report --bin givn`, `test --no-run --test ready_fixture --message-format json`
  (printing an executable path and creating it), the level group invocation, and
  `llvm-cov report --cobertura --output-path <path>` (writing a minimal valid
  Cobertura file). The `script runs` steps set or unset `GIVN_COVERAGE_LEVELS`
  and run the copied script; the `script measures` assertions read the
  invocation log.

### Fixture builders (e2e runner)

`e2e/tests/steps/scenario_coverage_e2e_steps.rs` defines `a scenario coverage corpus`
and the regex `the coverage report covers ...` with the same template generation
without linking the product crate, and rewrites the fixture's
`measure-coverage.sh` / `merge-coverages.sh` written by the reused
`a Givn project with script-based coverage commands` step so the measure script
honors `GIVN_COVERAGE_LEVELS`, copies the level template to the temporary path,
and the merge script writes a valid merged report. The scenario's `When` uses
the generic e2e `the user runs \`...\`` step; `Then` uses the existing generic
`the command exits 0` and `stdout contains "..."` steps and the existing
`the terminal transcript is captured for this scenario` step (bound in
`e2e/tests/steps/workflow_enforcement_e2e_steps.rs`).

## Step Phrase Bindings

New phrases (cucumber-rs bindings; outline values come from the feature):

| Phrase | Kind | Location | Behavior |
|---|---|---|---|
| `a Givn project with script-based coverage commands` | Given | `scenario_coverage_steps.rs` (e2e binding exists in `coverage_script_workflow_e2e_steps.rs`) | Build the configured-coverage fixture with the recording measure and merge scripts. |
| `a Givn project with script-based coverage commands that record every invocation` / `that record the feature corpus they receive` / `that record the coverage environment` | Given | `scenario_coverage_steps.rs` | Same fixture builder; each phrase documents the assertion it enables. |
| `a scenario coverage corpus` / `a scenario coverage corpus at the configured features path` | Given | `scenario_coverage_steps.rs`, `scenario_coverage_e2e_steps.rs` | Write the corpus fixtures and `verify.features_path`. |
| `the coverage report covers <N> of <M> valid lines of "<path>" at lines "<range>" [and "<range>"]` | Given | `scenario_coverage_steps.rs`, `scenario_coverage_e2e_steps.rs` | Accumulate the file line plan and regenerate valid Cobertura templates; fail when range lengths do not sum to N. |
| `the project has archive coverage files and a README coverage summary` | Given | `scenario_coverage_steps.rs` | Write archive report paths and README coverage blocks; record bytes. |
| `a Givn project with unconfigured coverage commands` | Given | `scenario_coverage_steps.rs` | Leave coverage commands at the `givn missing-coverage` sentinel. |
| `a Givn project whose coverage measure command fails` | Given | `scenario_coverage_steps.rs` | Measure script exits non-zero. |
| `the coverage command exits successfully but produces <report>` | Given | `extract_coverage_gate_steps.rs` (extended) | Existing binding; new values set the scenario-coverage fault marker. |
| `the repository coverage script` | Given | `coverage_script_workflow_steps.rs` | Copy `measure-coverage.sh` and install stub `cargo`, `python3`, and `./run-tests.sh`. |
| `the script runs with \`GIVN_COVERAGE_LEVELS\` set to "<level>"` / `the script runs without \`GIVN_COVERAGE_LEVELS\`` | When | `coverage_script_workflow_steps.rs` | Run the copied script with or without the environment value; record output. |
| `the selected scenarios include "<entry>"` / `do not include "<entry>"` / `exclude "<entry>"` / `the scenario "<title>" is not selected` / `the selected scenario titles include "<text>"` / `exclude "<text>"` | Then | `scenario_coverage_steps.rs` | Parse the `Selected scenarios` block of stdout; match a full entry or title substring. |
| `the selected scenarios resolve under the configured features path` | Then | `scenario_coverage_steps.rs` | Every selected entry's feature path starts with the fixture's `verify.features_path`. |
| `the coverage measure command was not invoked` / `the coverage merge command <outcome>` | Then | `scenario_coverage_steps.rs` | Read `coverage-invocations.log` and assert presence or absence. |
| `the measure command received \`GIVN_FEATURES\` pointing at a temporary feature corpus` | Then | `scenario_coverage_steps.rs` | Assert the logged path is outside the project root, was a directory, and `recorded-corpus/` holds the filtered files. |
| `the measure command received \`GIVN_COVERAGE_LEVELS\` set to "<level>"` | Then | `scenario_coverage_steps.rs` | Assert the logged environment value. |
| `the temporary feature corpus keeps the feature header and \`@shop\` tag of "<path>"` / `keeps the background of "<path>"` / `keeps the scenario outline "<title>" with its examples` / `omits the scenario "<title>"` | Then | `scenario_coverage_steps.rs` | Read `recorded-corpus/<path>` and assert the header and tag, the `Background:` block, the outline with its `Examples` rows, and absence of the omitted title. |
| `stdout is valid JSON` | Then | `scenario_coverage_steps.rs` | Parse stdout with `serde_json`. |
| `the JSON report carries the selected scenarios and the detected coverage level "<level>"` | Then | `scenario_coverage_steps.rs` | Check `level` and non-empty `scenarios` with matching feature and title. |
| `the JSON report carries the touched file "<path>" with covered lines "<c>/<v>" and the covered line ranges "<ranges>"` | Then | `scenario_coverage_steps.rs` | Find the `files` entry by path and compare `covered_lines` and `line_ranges`. |
| `stdout lists "<a>" before "<b>"` | Then | `scenario_coverage_steps.rs` | Compare byte positions in stdout. |
| `the archive coverage files and README.md are byte-for-byte unchanged` | Then | `scenario_coverage_steps.rs` | Compare current bytes with the recorded bytes. |
| `stderr names the missing selector` / `the invalid tag expression` / `the selectors that matched no scenario` / `the unconfigured coverage commands` / `the failed coverage command` / `the invalid coverage output` | Then | `scenario_coverage_steps.rs` | Assert the corresponding refusal-message obligation substring and non-zero exit. |
| `the script measures only the <level> test level` / `the script measures the non-e2e and e2e test levels` | Then | `coverage_script_workflow_steps.rs` | Assert the stub `cargo` and `./run-tests.sh` invocation log contains only the expected group(s). |

## Strict Mode

`tests/features_runner.rs` uses `.fail_on_skipped()` in both the normal and
nextest paths; `e2e/tests/e2e_runner.rs` uses `.fail_on_skipped()` and exits
non-zero when `failed > 0`, `skipped > 0`, or no scenario ran. Undefined or
pending steps fail. During RED, a new step body is the not-implemented stub
`unimplemented!("TODO")` (never `{}`, `pass`, or a bare return). The setup task
proves strictness for both runners once and removes the probe.

## Local Runnability & Digital Twins

The product is a CLI with no server, database, queue, or third-party service.
Local run command:

```sh
cargo run -- coverage --dry-run --tags "@fast"
```

Verification commands are `./run-tests.sh --non-e2e` and
`./run-tests.sh --e2e`. No isolated network, container, or digital twin is
required. Scenario fixtures use temporary project roots and project-owned shell
scripts as local test doubles for the configured coverage commands; the e2e
package reaches the product only through `GIVN_BIN`.

## E2E Smoke Test Infrastructure

- **Interface type:** CLI; the `@e2e` scenario spawns the compiled `givn` binary
  in a temporary project root through the standalone `e2e` package.
- **E2E runner command:** `./run-tests.sh --e2e` (`verify.e2e_command`),
  selecting `@e2e` scenarios; `./run-tests.sh --non-e2e` (`verify.command`)
  excludes `@e2e`. Both receive `GIVN_FEATURES`.
- **E2E step definition location:** `e2e/tests/steps/scenario_coverage_e2e_steps.rs`
  for the new capability; the existing `measure-coverage-per-project` e2e step
  file is unchanged.
- **Local test infrastructure:** temporary project directories, fixture
  `givn/commands.yaml`, the scenario-coverage corpus under `features/`,
  level-aware shell measure and merge scripts writing temporary report paths,
  and a recorded corpus copy. No browser, server, or port is needed.
- **E2E framework choice and justification:** cucumber-rs in the standalone
  `e2e` package because the real interface is the CLI binary and the package
  proves no product crate is linked; the existing `e2e/tests/harness` spawns the
  binary with `GIVN_BIN` and a temp working directory.
- **E2E strict-mode proof:** `.fail_on_skipped()` plus the non-zero exit on zero
  scenarios in `e2e/tests/e2e_runner.rs`; an undefined step fails the scenario.
  The setup task re-proves strictness after runner setup.

### Interaction Coverage Matrix

| Inventory entry | `@e2e` scenario | Real interface | Driving mechanism |
|---|---|---|---|
| `measure-scenario-coverage` / measure coverage for selected scenarios | A developer measures coverage for selected scenarios and sees the touched files (added) | CLI | `e2e/tests/e2e_runner.rs` invokes the built `givn` binary through `GIVN_BIN` with `coverage features/checkout.feature` in the temp project; asserts exit 0, report lines, and the terminal transcript. |
| `measure-coverage-per-project` / inspect initialized test and coverage scripts | An initialized project documents reusable test and coverage scripts (existing, unchanged) | CLI | Existing `@e2e` scenario runs `givn init --agents opencode` and reads `givn/commands.yaml` and `README.md`. |
| `measure-coverage-per-project` / publish line and branch badges when archiving | Archiving publishes line and branch badges from the merged report (existing, unchanged) | CLI | Existing `@e2e` scenario runs `givn archive` and reads the merged report and README. |

No browser, HTTP API, library SDK, or message bus boundary exists for this
capability.

## External Boundary Cases

| Boundary | Wrong identity or input | Malformed shape | Timeout / partial | Replay |
|---|---|---|---|---|
| Feature paths | path outside the project root, missing path, non-`.feature` file | unreadable file, parse error, `Rule:` or non-English dialect refused by `parse_supported_source` | feature deleted between selection and corpus write | repeated run resolves the same sorted file set; no state persists |
| `--tags` expression | empty expression, unmatched parenthesis, dangling operator, unknown token | `invalid tag expression` names the expression and reason | not applicable | the same expression yields the same matches |
| Selector combination | selector kinds OR and AND precedence, feature-level tag inheritance | empty title string is a substring; empty tag list refused | zero matches exits non-zero naming the selectors | selections are deterministic and sorted by path then source order |
| Filtered feature corpus | unmatched feature omitted | feature with no matched scenario, outline examples with tags, docstrings, and tables | interrupted process drops the `TempDir`; no project file written | materialization is recomputed from the original sources each run |
| Coverage command config | `givn missing-coverage` sentinel | missing local script causes a non-zero command failure named with the command | command exits 0 without writing the expected report | repeated run overwrites only temporary paths |
| Coverage command execution | measure command exits non-zero, merge command exits non-zero | malformed shell command | partial output file left in the temp dir is parsed and fails validation | the same run is idempotent; archive files and README stay unchanged |
| Cobertura report | wrong report label (non-e2e vs e2e), missing file | malformed XML, missing `@number`, zero `lines-valid`, rate mismatch | empty file (zero bytes) | repeated parse fails the same way; a valid report gives stable touched files |
| Touched-file rendering | duplicate class entries and duplicate line numbers sum hits | zero-hit file omitted; single-line range `L<n>`; multi-range `L<a>-<b>, L<c>-<d>` | not applicable | filename ascending tie-break is stable |
| `measure-coverage.sh` | unknown `GIVN_COVERAGE_LEVELS` value | empty value falls back to `both` (`${VAR:-both}`) | single-level run skips the other group | repeated run rewrites only the requested report |

Sensitivity checks cover identity (selector kind, feature and scenario tag
inheritance, `@e2e` on either), alternative coverage (path vs tag vs title,
dry-run vs run, single vs both level), boundaries (zero or one scenario, zero-hit
file, single-line range, two ranges, empty report), and precedence (`not` >
`and` > `or`, parentheses, different-kind AND).

## External Contracts and Test Doubles

### Coverage command environment contract

- **Authoritative source:** `docs/reference.md` (Testrunner protocol and
  coverage environment table) and `assets/addons/coverage/instructions.md`; the
  configured values come from `givn/commands.yaml` (`coverage.measure_command`,
  `coverage.merge_command`, `coverage.non_e2e_path`, `coverage.e2e_path`,
  `coverage.output_path`).
- **Operations and fields used:** `sh -c <command>` in the project root with
  `GIVN_FEATURES`, `GIVN_COVERAGE_LEVELS`, `GIVN_COVERAGE_NON_E2E_PATH`,
  `GIVN_COVERAGE_E2E_PATH`, and `GIVN_COVERAGE_OUTPUT_PATH`. The measure command
  writes Cobertura XML at the level-appropriate temporary path; the merge
  command writes the merged report at the temporary output path when the level
  is `both`. Exit status 0 is success; non-zero is a named command failure; a
  missing or unparsable expected report is a named invalid-output failure.
- **Mapping to domain values:** `GIVN_COVERAGE_LEVELS` maps to `CoverageLevel`
  (`non-e2e`, `e2e`, `both`); temporary paths map to the report parsers; exit
  status maps to the refusal path that leaves archive coverage files and
  `README.md` untouched.
- **Test double shape and validation:** the regular and e2e fixture measure
  scripts accept only the three documented level values, reject others, write
  only the report path for the received level from the fixture templates, and
  log the received environment; the merge script writes only
  `GIVN_COVERAGE_OUTPUT_PATH`. Rejection is proven by the missing/invalid
  Cobertura report scenarios and by the `measure-coverage.sh` unknown-level
  behavior.

### Cobertura XML contract

- **Authoritative source:** the Cobertura XML schema as produced by coverage
  tooling (`coverage.py` and `cargo-llvm-cov`) and the existing
  `src/cobertura.rs` deserializer; the report is the project coverage command
  output.
- **Operations and fields used:** `<coverage line-rate branch-rate lines-covered lines-valid branches-covered branches-valid>`,
  `<packages><package><classes><class filename="..."><lines><line number="..." hits="..."/>`;
  `@number` and `@hits` map to `TouchedFile` line numbers and hits; `@filename`
  maps to project-relative paths; missing or malformed attributes map to refusal
  cases.
- **Test double shape and validation:** fixture report templates are generated
  with well-formed Cobertura elements and consistent aggregate counters
  (`line-rate = lines-covered / lines-valid`, branches `0/0`); invalid-report
  scenarios overwrite the template with a missing file, malformed XML, or an
  empty file. Parser edge cases (duplicate class entries, duplicate line
  numbers, missing `@number`, zero lines, rate mismatch) are covered by classic
  unit tests in `src/cobertura.rs`; the CLI scenarios cover the end-to-end
  invalid-output refusals.

## Coverage process boundaries

The repository's coverage gate is enabled (`addons.coverage: true`). Processes
the tests start:

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| Non-e2e runner (`features_runner`) | `measure-coverage.sh` (`GIVN_COVERAGE_LEVELS=non-e2e` or `both`) through `cargo llvm-cov nextest` or `cargo llvm-cov` | The `features_runner` test binary built by `cargo llvm-cov --no-report` | Collision-safe `target/llvm-cov-target` profile set, cleaned per group with `cargo llvm-cov clean --profraw-only` | `cargo llvm-cov report --cobertura --output-path "$GIVN_COVERAGE_NON_E2E_PATH"` | `src/coverage/` lines covered by the `measure-scenario-coverage` regular scenarios |
| Product `givn` binary launched by the e2e package | `./run-tests.sh --e2e` inside `measure-coverage.sh` (`GIVN_COVERAGE_LEVELS=e2e` or `both`) with `GIVN_BIN="$INSTRUMENTED_BIN"` | `$PROFILE_DIR/debug/givn` built by `cargo llvm-cov run --no-report --bin givn` | `LLVM_PROFILE_FILE="$PROFILE_DIR/givn-%p-%m.profraw"` exported through the harness `env_clear()` allowance | `cargo llvm-cov report --cobertura --output-path "$GIVN_COVERAGE_E2E_PATH"` | `@e2e` scenario "A developer measures coverage for selected scenarios and sees the touched files" executes `src/coverage/` lines in the instrumented binary |

- measured: production source under `src/`, including `src/cli/coverage.rs`,
  `src/coverage/**`, and `src/cobertura.rs`, plus the CLI entry point in
  `src/main.rs`.
- excluded: tests (`tests/**`, `e2e/**`), fixture shell scripts and generated
  Cobertura templates in scenario temp roots, embedded documentation and
  assets, and dead or never-executed guards outside the exercised paths.
- changed after result: forbidden; move the file or fix the measurement instead.

## Test Strategy and Classic Unit-Test Boundary

The non-e2e feature suite owns observable behavior: selection, refusal messages,
temporary corpus content, level environment, merge invocation, text and JSON
output, archive-file preservation, and the repository script's level selection.
The single `@e2e` scenario owns the real compiled-binary interaction and
terminal transcript.

Classic unit tests are planned only in `src/cobertura.rs` (and internal
`tag_expr` parser precedence and error cases if the feature corpus does not
enumerate every malformed token) because the CLI acceptance scenarios use
well-formed single-class reports and a small valid/invalid expression set. The
classic tests cover parser shapes that the feature corpus does not enumerate:
duplicate class entries for one filename summing hits, duplicate line numbers,
missing `@number`, rate mismatch, compact single-line and multi-range formatting,
zero-hit omission, and filename tie-break order. They do not duplicate a
scenario's observable behavior; they pin parser-level invariants behind the same
production functions.

## Risks and Limits

- **The filtered corpus depends on the runner honoring `GIVN_FEATURES`.** A
  runner that ignores the path measures the full project (existing risk R-101);
  the command still reports only the selected scenarios and the detected level.
- **Project coverage scripts may ignore `GIVN_COVERAGE_LEVELS` or the temporary
  path variables.** `givn coverage` always passes temporary paths and never
  writes archive coverage files or `README.md`; a script that ignores the level
  may run both groups (wasted work, correct report paths), and a script that
  ignores the path variables can write outside the temporary paths (R-186). The
  reference and coverage instruction document the environment contract.
- **Source-block splicing preserves formatting only when the feature parses.**
  Parse errors fail before any command runs; unusual comment placement between
  scenarios stays attached to the scenario block it precedes.
- **Temporary paths are absolute.** Commands run in the project root and must
  write to the provided absolute paths; the archive contract keeps its relative
  project paths and no schema changes.
- **JSON schema is additive and versionless.** `level`,
  `scenarios[*].{feature,title,level}`, and
  `files[*].{path,covered,valid,covered_lines,line_ranges}` are the stable
  fields; `files` is omitted on `--dry-run`.
- **Archive coverage gate is unchanged.** Its configured project paths,
  distinctness check, and README publication stay as they are;
  `measure-coverage.sh` defaults `GIVN_COVERAGE_LEVELS` to `both`.

## Open Technical Questions

None. The proposal has no open questions; the spec correction (31 of 37 valid
lines for the two ranges) is applied during design review, and every remaining
choice follows from the existing configuration, Gherkin parser, Cobertura
parser, and coverage script architecture.
