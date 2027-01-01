# Design: knowledge-coverage

## Overview

The change adds a repeatable `--knowledge <ID>` selector to `givn coverage`.
The selector resolves project knowledge records under `knowledge/` to the
acceptance criterion (`AC-*`) IDs linked by the canonical vault relations,
matches the Gherkin scenarios whose inherited tags carry one of those `@AC-*`
IDs, and reports the resolved trace in the text and JSON output.

Three boundaries define the work:

1. **Knowledge resolution boundary (`coverage::knowledge::resolve`)**: gates on
   `manifest.addons.knowledge`, reads `knowledge/**/*.md` frontmatter in
   process, validates that every requested record exists, resolves each record
   to sorted unique `AC-*` IDs through the proposal's relation table, and
   refuses unknown records or records with no linked acceptance criteria. The
   module is an internal helper inside the `ScenarioCoverage` component; it
   mirrors the frontmatter and wikilink stem resolution rules of
   `src/cli/knowledge.rs` and never invokes `vaultdb` or a subprocess.
2. **Selection boundary (`coverage::selection::select`)**: carries the resolved
   `acceptance_criteria` IDs into the existing selector input as a knowledge
   selector. A scenario matches when one inherited tag equals a resolved
   acceptance criterion ID; knowledge IDs combine with OR among themselves and
   with AND against paths, `--tags`, and `--title`. `--knowledge` alone is a
   valid selector and searches the configured `verify.features_path`.
3. **Report boundary (`coverage::report`)**: prepends `Knowledge trace:
   <records> -> <acceptance criteria>` before the selected scenarios block in
   text output for `--dry-run` and measurement runs, and adds a `"knowledge"`
   object with `"records"` and `"acceptance_criteria"` to both JSON shapes,
   omitted when no knowledge selector is used.

The change adds no dependency, no `givn/commands.yaml` key, no change to the
measurement environment contract, and no persisted file.

## Visual Design Contract

- Interface: cli

The change adds one CLI flag and extends the existing text and JSON output of
`givn coverage`. No browser or terminal-rendered screen is introduced or
changed, so a `cli` contract requires no `Screens:` entries, no canonical
Screen references, and no `PERSONAS:` review marker.

### Persona disposition

The proposal records no confirmed Personas. The stakeholder lenses below are
review lenses only.

| Persona | Relevance | Evidence |
|---|---|---|
| Developer | Selects a story, rule, command, or bounded context with `--knowledge` and reads the trace and touched files. | D4, D5; resolution outline and report scenarios. |
| Agent | Runs `givn coverage --dry-run --json --knowledge <ID>` and relies on refusal diagnostics naming the record or AC ID. | D3, D4, D5; JSON, dry-run, and refusal scenarios. |
| Givn maintainer | Maintains the resolver mirroring `givn knowledge check` semantics and the fixture vault. | D2, D3, D6; component table, boundary cases, and unit tests. |

## Use-Case Traceability

> Owning use-case ID: measure-scenario-coverage
> Kokomo story and acceptance criterion IDs: none
> Confirmed Persona IDs: none

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Main flow 1: select scenarios by knowledge record and resolve linked acceptance criteria | D2, D3, D4: `coverage::knowledge::resolve` resolves the record through the relation table and `selection::select` matches inherited `@AC-*` tags | `measure-scenario-coverage.feature` resolution outline, OR and AND outlines; existing `@e2e` scenario `A developer measures coverage for selected scenarios and sees the touched files` |
| Main flow 4: report the knowledge trace before selected scenarios and touched files | D5: `Knowledge trace:` line in `render_selection_text` and `render_report_text`; `knowledge` JSON object in both shapes | dry-run trace, text report, JSON report scenarios |
| Rule: same-kind selectors combine with OR, different kinds with AND | D4: knowledge IDs OR among themselves; knowledge selector AND with paths, tags, title | `Multiple knowledge selectors combine with OR`, `A knowledge selector combines with another selector kind using AND` |
| Rule: a knowledge record resolves through the canonical relations | D3: exact relation table and deterministic sorted unique AC set | `A knowledge record resolves to its linked acceptance criteria` outline covering AC/ST/EP/MS/RULE/CMD/POL/RM/IF/AGG/PROC/BC/SD/CHG |
| Rule: every requested record must exist and resolve to at least one acceptance criterion | D3: existence check before resolution; empty-resolution refusal naming the record | unknown-record and no-linked-AC refusal scenarios |
| Extension: knowledge addon disabled | D1: addon gate before touching `knowledge/`, diagnostic names the enable command | `A knowledge selector is refused when the knowledge addon is disabled` |
| Extension: resolved `@AC-*` tags match no scenario | D4: existing no-match refusal extended to name requested records and resolved AC IDs | `A knowledge selector whose resolved acceptance criteria match no scenario is refused` |
| Minimal guarantee: refused measurement leaves archive coverage files and `README.md` untouched and invokes no command | D1, D3, D4: resolution and selection finish before `measure::measure` is called | all four refusal scenarios assert the measure command was not invoked |
| Success guarantee: trace, selected scenarios, level, and every touched file | D5: text and JSON carry the trace alongside the selected scenarios and touched files | text report and JSON measurement scenarios |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust | repository toolchain | `rust-toolchain.toml` |
| `clap` | locked in `Cargo.lock` | existing derive surface, adds one repeated option |
| `serde_yaml_ng` | locked in `Cargo.lock` | existing frontmatter parser used by `cli::knowledge` |
| `serde_json` | locked in `Cargo.lock` | existing report serializer |
| `cucumber` (cucumber-rs) | locked in `Cargo.lock` | existing runner with `.fail_on_skipped()` |

No new crate is added. The resolver uses `serde_yaml_ng` directly in process,
which matches `givn knowledge check` and has no external binary or vaultdb
runtime dependency.

## Decisions

The proposal records no open questions (`D<n>`). Every implementation decision
is recorded here. The change does not rebuild: `guidance.default_rebuild` is
false and no `Ise rebuild decision`, rebuild axis, or `Rebuild execution` is
recorded. New paths live inside the existing `source:` (`src/**`, `tests/**`)
and `keep:` (`docs/arc42/**`, `docs/reference.md`, glossaries) entries;
`givn/ise.yaml` is unchanged.

- **Decides D1:** The knowledge addon gate runs inside
  `coverage::knowledge::resolve` before any `knowledge/` filesystem access.
  When `manifest.addons.knowledge` is false, the command exits non-zero with a
  diagnostic containing `knowledge addon is disabled` and naming
  `givn addons enable knowledge`, and no coverage command is invoked. Realized
  in `src/coverage/knowledge.rs`, called from `src/coverage/selection.rs`.
- **Decides D2:** Knowledge resolution is a new internal module
  `src/coverage/knowledge.rs` inside the `ScenarioCoverage` component. It
  mirrors `src/cli/knowledge.rs` helpers (`parse_frontmatter`,
  `string_field`, wikilink extraction, and filename-stem resolution through an
  `id_by_stem` map) instead of importing the CLI module or shelling out. The
  parsing semantics stay identical to `givn knowledge check`: frontmatter is
  the leading `---` YAML block, wikilink targets strip aliases and fragments,
  path-qualified targets resolve by the last path segment stem, and relation
  lists accept a scalar or a sequence. Realized in `src/coverage/knowledge.rs`.
- **Decides D3:** `coverage::knowledge::resolve` reads every `.md` file under
  `knowledge/` (sorted paths, hidden directories skipped), indexes records by
  frontmatter `id` plus a filename-stem to `id` map, and rejects duplicate IDs
  naming the ID. Every distinct requested ID must exist, otherwise it refuses
  with `knowledge record <ID> not found in knowledge/`. Resolution follows the
  proposal table exactly:
  - `AC-*` resolves to itself;
  - `ST-*` resolves criteria whose `story` links the story;
  - `EP-*` and `MS-*` resolve criteria whose story links the epic or milestone;
  - `RULE-*` resolves criteria whose `verifies` links the rule;
  - `CMD-*`, `POL-*`, `RM-*`, `IF-*` resolve criteria whose `uses` links the
    record;
  - `AGG-*` resolves criteria verifying a rule whose `constrains` links the
    aggregate;
  - `PROC-*` resolves criteria whose story `processes` links the process plus
    criteria using a command or policy whose `process` links it;
  - `BC-*` resolves the union of criteria through story epic `context`, rule
    `context`, rule constrains aggregate `context`, story process `context`,
    used command or policy process `context`, used read model `source_events`
    whose event `process` has the context, and used context interface
    `relationship` whose `upstream` or `downstream` links the context;
  - `SD-*` resolves the union for every bounded context whose `subdomain` links
    the subdomain;
  - `CHG-*` resolves criteria whose story is referenced by the change's
    `implements`.
  Record types outside the table resolve to no criteria. Any requested record
  resolving to an empty set refuses with `knowledge record <ID> has no linked
  acceptance criteria`. The trace keeps requested records in first-request
  order, duplicates once, and the union of resolved acceptance criteria sorted
  ascending. Realized in `src/coverage/knowledge.rs`.
- **Decides D4:** `CoverageSelector` gains `knowledge: Vec<String>`.
  `validate` accepts `--knowledge` as a selector on its own, and the
  missing-selector message lists `--knowledge <ID>`. `select` resolves the
  knowledge trace before feature selection. A scenario matches when one
  inherited tag equals a resolved acceptance criterion ID. Knowledge IDs
  combine with OR, and the knowledge match combines with AND against path
  selectors, `--tags`, and `--title`. When no scenario matches, the existing
  `no scenarios matched:` diagnostic appends `--knowledge [<records>] ->
  [<criteria>]` so the responsible record or AC ID is named; runs without
  knowledge keep the current diagnostic text. Realized in
  `src/coverage/selection.rs`, `src/cli/coverage.rs`, and `src/main.rs`.
- **Decides D5:** `KnowledgeTrace { records, acceptance_criteria }` is carried
  on `ScenarioSelection.knowledge: Option<KnowledgeTrace>`. Text output
  prepends `Knowledge trace: <records joined ", "> -> <criteria joined ", ">`
  before `Selected scenarios (<n>, level: <level>):` in both `--dry-run` and
  measurement runs, so it precedes the touched-files block. JSON output adds
  `"knowledge": {"records": [...], "acceptance_criteria": [...]}` after
  `"scenarios"` in both shapes and omits the key entirely when no knowledge
  selector is used. Runs without `--knowledge` produce byte-identical text and
  JSON output to the current contract. Realized in `src/coverage/selection.rs`,
  `src/coverage/report.rs`, and `src/coverage/mod.rs`.
- **Decides D6:** Step definitions extend the existing per-capability file
  `tests/steps/scenario_coverage_steps.rs`: two Given builders (`a Givn project
  with script-based coverage commands and the knowledge addon enabled` reuses
  `build_script_project` and `common::set_addon(env, "knowledge", true)`;
  `a knowledge coverage corpus` writes the feature corpus and the temporary
  vault fixture) and two Then steps for the JSON knowledge object presence and
  omission. No new step file and no delta step copy are created. Realized in
  `tests/steps/scenario_coverage_steps.rs`.

## Step Definitions

| Capability | Step definition file |
|---|---|
| measure-scenario-coverage | `tests/steps/scenario_coverage_steps.rs` |

Test runner command (from `verify.command` in `givn/commands.yaml`): `./run-tests.sh --non-e2e`.
The runner is the existing cucumber-rs binary `tests/features_runner.rs` with
`.fail_on_skipped()`, executing `givn/specs/**` and the change's `specs/**`
selected by `GIVN_FEATURES`.

Single-scenario run command (exact invocation for ONE named scenario):

```
cargo test --test features_runner -- --name "<title>"
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `KnowledgeTrace` | `struct` (`Serialize`) | Requested record IDs in first-request order plus sorted unique resolved `AC-*` IDs |
| `KnowledgeRecord` | `struct` | Frontmatter, type, ID, and file path of one vault record |
| `resolve` | `fn` | Addon gate, vault read, requested-ID existence check, relation-table resolution, empty-resolution refusal |
| `parse_frontmatter` (mirror) | `fn` | Leading `---` YAML block parser identical to `cli::knowledge` |
| `linked_ids` (mirror) | `fn` | Wikilink extraction and filename-stem `id_by_stem` resolution identical to `cli::knowledge` |
| `CoverageSelector.knowledge` | `Vec<String>` | Repeatable CLI knowledge selector input |
| `ScenarioSelection.knowledge` | `Option<KnowledgeTrace>` | Trace carried from selection into text and JSON reports |

## Classic Unit Tests

| Production path | Why Cucumber cannot reasonably reach it | Test |
|---|---|---|
| Path-qualified and aliased wikilinks (`[[folder/AC-001|label]]`) resolve by last path segment stem exactly like `givn knowledge check` | The scenario vault fixture uses plain `[[ID]]` links and the delta scenarios assert the resolved trace, not link parsing variants | `resolves_path_qualified_and_aliased_wikilinks_by_stem` in `src/coverage/knowledge.rs` |
| Malformed or unclosed frontmatter returns an error naming the record file instead of silently skipping the record | The delta scenarios cover valid vault refusals; vault corruption is a read error path outside the specified behaviours | `malformed_frontmatter_names_the_record_file` in `src/coverage/knowledge.rs` |
| Two records sharing one `id` are refused naming both files | Vault corruption: the fixture vault and the repository vault hold unique IDs, so no scenario can reach the duplicate index entry | `rejects_duplicate_record_ids` in `src/coverage/knowledge.rs` |
| Hidden directories and markdown files without frontmatter or `id` are skipped | The fixture vault writes only resolvable records; a `.obsidian` directory and `CONVENTIONS.md` are vault furniture no scenario creates | `ignores_hidden_directories_and_files_without_frontmatter` in `src/coverage/knowledge.rs` |
| A record ID requested twice appears once in the trace | No delta scenario repeats one `--knowledge` value; the OR scenario requests two distinct IDs | `deduplicates_repeatedly_requested_records` in `src/coverage/knowledge.rs` |

## Strict Mode (mandatory)

- Mechanism: cucumber-rs `.fail_on_skipped()` on the `tests/features_runner.rs`
  builder, plus the shared step module in `tests/steps/mod.rs`. Undefined,
  ambiguous, or pending steps fail the runner.
- Not-implemented stub for new step bodies: `unimplemented!("TODO")` (for
  example in `tests/steps/scenario_coverage_steps.rs`). Empty bodies and bare
  `return` are prohibited.
- Proof-of-strictness is re-run in the setup task before scenario work.

## External contracts and test doubles (mandatory)

| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |
|---|---|---|---|---|
| Knowledge vault (`knowledge/**/*.md`) | `assets/addons/knowledge/vaultdb-schema.yaml`, `knowledge/CONVENTIONS.md`, and the relation rules in `src/cli/knowledge.rs` | Read frontmatter YAML: `id`, `type`, and relation fields `story`, `epic`, `milestone`, `verifies`, `uses`, `constrains`, `processes`, `process`, `context`, `subdomain`, `implements`, `source_events`, `relationship`, `upstream`, `downstream`; wikilink stems resolve by filename stem | Record IDs map to `AcceptanceCriterion` IDs through the canonical relation table; missing ID or empty resolution is a refusal naming the ID | The temporary vault fixture written by `a knowledge coverage corpus` holds records for all 14 queried types plus `TERM-001` and helper `EV-001`/`CM-001`; scenarios prove unknown ID, empty resolution, no matching scenario, and disabled addon; unit tests prove aliased/path-qualified links and malformed frontmatter |

Boundary cases: wrong identity (unknown `ST-999`), malformed shape (unclosed or
non-YAML frontmatter fails naming the file), empty relation (`TERM-001`),
missing dependency (knowledge addon disabled), and no matching consumer
scenario (`AC-003`). Timeout, partial response, and replay do not apply because
the boundary is a local read-only filesystem read. There is no network service
or protocol boundary.

## Local Runnability & Digital Twins (mandatory)

- **Local run command**: `./run-tests.sh --non-e2e` runs the component suite
  (`tests/features_runner.rs`) over the permanent corpus and the change delta;
  `./run-tests.sh --e2e` runs the existing standalone `@e2e` package.
- **Isolated network**: not applicable; the change reads local files and runs no
  service. Tests invoke the compiled `givn` binary in a `TempDir` project and
  never touch the network.
- **Digital twin per external dependency**: none. The coverage measure and merge
  commands are shell script fixtures written into the temporary project
  (`measure-coverage.sh`, `merge-coverages.sh`) and the knowledge vault is a
  temporary directory fixture; both are deterministic and local.
- **Anticipated interface obstacles**: none. The scenario project uses the
  existing `write_commands` helper to point `verify.features_path` at
  `features`, and the fixture writes the `knowledge/` records directly under the
  temporary project root so the real CLI reads them through the same path as a
  real vault.

## E2E Smoke Test Infrastructure

- **Interface type**: CLI. Tests invoke the compiled `givn` binary, assert exit
  status and stdout/stderr, and read touched files from the report.
- **E2E runner command**: `./run-tests.sh --e2e` (`verify.e2e_command`), which
  runs the standalone `e2e` package with its `@e2e` tag filter against
  `GIVN_FEATURES`.
- **E2E step definition location**: `e2e/tests/steps/scenario_coverage_e2e_steps.rs`
  (existing, separate from the regular runner and unchanged by this change).
- **Local test infrastructure**: the compiled `givn` binary reached through
  `GIVN_BIN` in a temporary project, no server, port, database, or browser
  driver.
- **E2E framework choice and justification**: cucumber-rs in the standalone
  `e2e` package already owns the black-box CLI acceptance package and is the
  declared `@e2e` runner.
- **E2E strict-mode proof**: the existing `e2e_runner.rs` uses
  `.fail_on_skipped()` and exits non-zero when `skipped > 0` or no scenario ran;
  it is proved by the existing setup and remains unchanged.
- **Interaction Coverage Matrix**:

  | Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
  |---|---|---|---|
  | measure-scenario-coverage / measure coverage for selected scenarios | `A developer measures coverage for selected scenarios and sees the touched files` | CLI | compiled `givn` binary invoked in a temporary project by `e2e/tests/steps/scenario_coverage_e2e_steps.rs` |

  This change adds no `@e2e` scenario; the existing permanent `@e2e` scenario
  above stays the capability smoke test and stays green. Primary assertions are
  on the real interface's stdout and exit status; repository state is secondary.

## Architecture Impact

Affected files:

- `src/main.rs`: add the repeatable `--knowledge <ID>` clap option to
  `Commands::Coverage` and pass it to `cli::coverage::run`.
- `src/cli/coverage.rs`: accept the knowledge selector and build
  `CoverageSelector`; validation and resolution stay in `coverage`.
- `src/coverage/knowledge.rs` (new): addon gate, vault read, relation-table
  resolution, `KnowledgeTrace`.
- `src/coverage/mod.rs`: expose `pub mod knowledge`; keep `ScenarioCoverage` as
  the component interface and re-export `KnowledgeTrace`.
- `src/coverage/selection.rs`: `CoverageSelector.knowledge`,
  `ScenarioSelection.knowledge`, selector validation, knowledge tag matching,
  and the extended no-match diagnostic.
- `src/coverage/report.rs`: `Knowledge trace:` text line and `knowledge` JSON
  object with omission when absent.
- `tests/steps/scenario_coverage_steps.rs`: two Given builders, the temporary
  vault fixture, and two JSON Then steps.
- `docs/reference.md`, `docs/arc42/01`, `02`, `03`, `04`, `05`, `06`, `08`,
  `10`, `11`, `12`, `docs/glossary.md`, `docs/internals-glossary.md`: document
  the selector, relation table, refusal diagnostics, and trace output.

```mermaid
flowchart LR
    CLI["cli::coverage"] --> SC["ScenarioCoverage"]
    SC --> SEL["selection::select"]
    SC --> MEASURE["measure::measure"]
    SC --> REPORT["report renderers"]
    SEL --> K["coverage::knowledge::resolve"]
    K --> VAULT["knowledge/**/*.md frontmatter"]
```

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ScenarioCoverage` | measure-scenario-coverage | `cli::coverage` | `coverage` (`src/coverage/`, including new internal helper `src/coverage/knowledge.rs`) | selection or knowledge resolution acquires a consumer beyond `cli::coverage` |

`ScenarioCoverage` keeps one named responsibility: resolve coverage selectors,
measure the selected scenarios, and render their report. Knowledge resolution
is an internal helper with no Component interface; the CLI adapter stays thin
and imports no knowledge implementation details.

## Data Model Changes

- `CoverageSelector` adds `knowledge: Vec<String>` (default empty).
- `KnowledgeTrace` carries `records: Vec<String>` and
  `acceptance_criteria: Vec<String>`, serialized with those exact field names.
- `ScenarioSelection` adds `knowledge: Option<KnowledgeTrace>`.
- Text output adds `Knowledge trace: <records> -> <acceptance criteria>`.
- JSON selection output adds `"knowledge": { "records": [...],
  "acceptance_criteria": [...] }` after `"scenarios"` when a knowledge selector
  is used; measurement output adds the same object after `"scenarios"` and
  before `"files"`. The key is omitted when `--knowledge` is not used.
- No persisted store, vault schema, or configuration key changes.

## Open Technical Questions

None.
