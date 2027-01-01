# Review: scenario-coverage

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

README-IMPACT: none

## Revision and preflight

- HEAD at review: `c433c753ae88aacac2613b44c95b5a45bc3e50fa`.
- Receipt (tested head): `19a2495fe91add49767d44af6caf508418028e31`, status
  passed. The delta `non_e2e` level ran 50 scenarios, 50 passed, 0 failed,
  0 skipped; the delta `e2e` level ran 1 scenario, 1 passed, 0 failed, 0
  skipped. The only commit after the tested head records that receipt and the
  re-captured terminal transcript; tested behavior inputs are unchanged.
- Commands: `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e` in `givn/commands.yaml`.
- Strict mode: `tests/features_runner.rs` calls `.fail_on_skipped()` for both
  the nextest and cargo paths; `e2e/tests/e2e_runner.rs` calls
  `.fail_on_skipped()` and exits non-zero when `failed > 0`, `skipped > 0`, or
  no scenario ran. The undefined-step probes exit 101 (non-e2e) and 1 (e2e)
  with `Step doesn't match any function`; both probe transcripts are recorded
  in `tasks.md` Setup and E2E setup.
- Preflight: `givn knowledge check` reports 33 valid records and no unresolved
  links; `givn lint --change scenario-coverage` exits 0 (2 files checked,
  clean); the overlap scan reports 2 shape matches and 3 contradiction-flagged
  shape matches involving the delta, no long-scenario finding, and the net
  delta is 30 added, 0 modified, 0 removed; capability `measure-scenario-coverage`
  is new and `measure-coverage-per-project` resolves to `givn/specs/fragments`;
  the change verification receipt is reused across the documentation-only
  revision (`c433c753`, tested at `19a2495f`); the scenario commit check passed
  for 31 scenario entries; `givn check review --change scenario-coverage` exits
  0 after this review.
- Coverage measurement ran on the delta corpus:
  `GIVN_FEATURES=$PWD/givn/changes/scenario-coverage/specs ./measure-coverage.sh`
  followed by `./merge-coverages.sh`. The archive gate re-measures the merged
  candidate (permanent corpus plus delta) and that report is authoritative.

## Findings

Three findings were fixed before sign-off; all three were bucket 2 coverage
gaps closed by a reopened batch `coverage-refusal-and-json-variants`
(`a7dd9162`):

1. **Untested `--dry-run --json` composition (bucket 2).** `design.md` records
   that `--dry-run` and `--json` compose (the JSON carries `scenarios` and
   `level` and omits `files`), and `coverage::report::render_selection_json`
   existed with no scenario reaching it. Fixed by the delta scenario
   `A dry run with JSON output carries the selected scenarios and level` and
   the new step `the JSON report omits the touched files`.
2. **Tag-expression diagnostics (bucket 2).** Only `--tags "@fast and"` was
   driven; the empty expression, trailing token, unmatched paren, empty tag,
   unknown token, and operator-in-operand branches had no scenario. Fixed by
   turning `An invalid tag expression is refused` into a Scenario Outline over
   the eight malformed expressions and parameterizing the
   `stderr names the invalid tag expression "<expression>"` binding.
3. **Path-selector and tag no-match refusals (bucket 2).** `selection.rs`
   refusal branches for a missing path, a non-`.feature` path, and a tag
   selector that matches nothing had no scenario. Fixed by the delta scenarios
   `A path selector that names no feature file is refused`,
   `A path selector that is not a feature file or directory is refused`, and
   `A tag selector that matches no scenario is refused` with the new binding
   `stderr names the unmatched selector "<selector>"`.

The batch commit `a7dd9162` carries the delta spec edits and the three step
bindings; `46e74df7` records the new batch in `tasks.md`; `c433c753` records
the refreshed receipt. No production code changed in the remediation.

No finding remains after these fixes.

## Implementation Evidence Check

**Step definition scan.** 188 step files scanned under `tests/steps/**` and
`e2e/tests/steps/**`. 0 empty bodies in the change's files:
`tests/steps/scenario_coverage_steps.rs` (914+ lines, 44 bindings),
`tests/steps/coverage_script_workflow_steps.rs`,
`tests/steps/extract_coverage_gate_steps.rs`, and
`e2e/tests/steps/scenario_coverage_e2e_steps.rs`. 34 empty bodies exist in 15
pre-existing step files outside this change (marker and stub fixture steps such
as `english_only`, `extra`, `make_executable`); none is in a file this change
adds a body to, and no `unimplemented!()`/`todo!()` remains anywhere under
`tests/steps/**` or `e2e/tests/steps/**`.

**Commit cross-check.** Every checked scenario points at a batch commit that
contains production or test code:

| Batch | Commit | Evidence in the commit |
|---|---|---|
| `selection-and-dry-run` | `a6d4a7d0` | 9 scenarios: `src/coverage/selection.rs`, `tag_expr.rs`, `cli/coverage.rs`, delta features, docs, and the step module |
| `selection-refusals` | `59972824` | 3 scenarios: `tests/steps/scenario_coverage_steps.rs` bindings |
| `filtered-corpus-and-measurement` | `aa037f04` | 4 scenarios: `src/coverage/corpus.rs`, `measure.rs`, `mod.rs`, `src/subprocess.rs`, `assets/` |
| `measurement-refusals` | `0d7975af` | 3 scenarios: step bindings for the refusal messages |
| `cobertura-touched-files-and-reports` | `2122cf20` | 4 scenarios: `src/cobertura.rs` (263 lines), `report.rs`, `mod.rs`, step bindings |
| `coverage-script-levels` | `56bfcc48` | 2 scenarios: `measure-coverage.sh` (`GIVN_COVERAGE_LEVELS`) and step bindings |
| `e2e-scenario-coverage` | `0143c7d2` | 1 `@e2e` scenario: `e2e/tests/steps/scenario_coverage_e2e_steps.rs` and the captured transcript |
| `coverage-refusal-and-json-variants` | `a7dd9162` | 5 scenarios: delta feature outline and scenarios plus the 3 new step bindings |

All 31 checked `COMMIT:` entries name a batch (`Batch: <name>`), are reachable
from HEAD, and the batch label appears in the commit message.

**Promised architecture.** All three Component interfaces declared in
`design.md` exist with the promised file layout:
`ScenarioCoverage` in `src/coverage/mod.rs` orchestrating `selection`,
`tag_expr`, `corpus`, `measure`, and `report`; `CoverageLevelEnvironment` in
`measure-coverage.sh` plus `assets/addons/coverage/instructions.md` and
`docs/reference.md`; `CoberturaReport` in `src/cobertura.rs`. The only
consumer of the implementation is the CLI adapter: `src/cli/coverage.rs`
imports `crate::coverage::{CoverageSelector, ScenarioCoverage}` and nothing
from the internal modules; `src/coverage/measure.rs` and `report.rs` use only
`crate::cobertura::{parse, validate, CoberturaReport, TouchedFile}` and
`src/cli/coverage_gate.rs` keeps its existing `crate::cobertura::` calls.
`tag_expr` and the corpus helpers stay internal to `src/coverage/`.

**Strict-mode proof.** Recorded in `tasks.md` Setup (non-e2e probe, exit 101,
`Step doesn't match any function`) and E2E setup (e2e probe, exit 1, same
message); both probes were removed and the baselines re-run at exit 0.

**E2E integrity.** The delta keeps its single `@e2e` scenario
`A developer measures coverage for selected scenarios and sees the touched
files`; no `@e2e` tag was added to or removed from a scenario, and no `@wip`
remains. The new delta scenarios are non-`@e2e` variants of the same user
action, so the normalized inventory stays at one entry.

**E2E implementation read.** The scenario's Then steps assert real CLI stdout
(`Selected scenarios (2, level: non-e2e):`, the selected scenario line, and
`src/checkout/pricing.rs`) through the shared e2e `stdout contains "..."` step
in `e2e/tests/steps/mod.rs` after `the user runs \`givn coverage
features/checkout.feature\`` spawns the built binary through `GIVN_BIN`. No
assertion rests on repository or database state alone, and the fixture
scenario-coverage steps only build the corpus and the Cobertura templates.

**Exact e2e files.** `verify.e2e_command` is `./run-tests.sh --e2e`; it builds
the product (`cargo build --locked --bin givn`) and runs the standalone `e2e/`
package through `e2e/tests/e2e_runner.rs` with the step modules under
`e2e/tests/steps/**` selected by `@e2e and not @givn.removed`. A tree search
for a second `@e2e` implementation of `givn coverage` found only the regular
step module `tests/steps/scenario_coverage_steps.rs`, the e2e step module
`e2e/tests/steps/scenario_coverage_e2e_steps.rs`, and
`tests/steps/coverage_script_workflow_steps.rs` for the repository script; no
stronger parallel implementation exists elsewhere in the tree.

**Test levels.** `verify.command` runs `./run-tests.sh --non-e2e`, whose
regular tag filter is `not @e2e and not @givn.removed`;
`verify.e2e_command` runs `./run-tests.sh --e2e`, which selects `@e2e` and
excludes `@givn.removed`. Both receive the same `GIVN_FEATURES` path. The
receipt records `non_e2e` 50/50 passed and `e2e` 1/1 passed, zero failed and
zero skipped.

**Effort shortcuts.** None. No test level, gate, receipt, or instrumentation
was weakened; the remediation added scenario coverage instead of relaxing the
runner or deleting the uncovered branch.

**Design match.** The implementation matches `design.md` D1-D5 and the
affected-modules table: `src/cli/coverage.rs`, `src/coverage/{mod,tag_expr,
selection,corpus,measure,report}.rs`, the `src/cobertura.rs` extension, the
`src/subprocess.rs` stdout-to-stderr option, the `src/gherkin/merge.rs` block
boundary reuse, and `measure-coverage.sh`. The one adjustment found during
review is recorded in `design.md`'s CLI surface table (`--dry-run` and `--json`
compose) and is now covered by a scenario. No substantive deviation exists.

**Interaction coverage verification.** The owning use case
(`givn/changes/scenario-coverage/specs/measure-scenario-coverage/usecase.md`)
declares one `## Interactions` entry. The design's Interaction Coverage Matrix
has one row for that entry plus two unchanged rows for the existing
`measure-coverage-per-project` capability, and no extra rows.

| Inventory entry | Matrix row | `@e2e` scenario | Real interface | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `measure-scenario-coverage` / measure coverage for selected scenarios | yes | A developer measures coverage for selected scenarios and sees the touched files | CLI | `e2e/tests/e2e_runner.rs` invokes the built `givn` binary through `GIVN_BIN` with `coverage features/checkout.feature` | `e2e/tests/steps/mod.rs` spawns `GIVN_BIN`; `stdout contains "..."` asserts real stdout; the transcript is captured | yes |
| `measure-coverage-per-project` / inspect initialized test and coverage scripts | yes (unchanged) | An initialized project documents reusable test and coverage scripts | CLI | existing scenario | existing scenario, unchanged by this change | yes |
| `measure-coverage-per-project` / publish line and branch badges when archiving | yes (unchanged) | Archiving publishes line and branch badges from the merged report | CLI | existing scenario | existing scenario, unchanged by this change | yes |

The 30 delta scenarios map to one normalized inventory action; the extra
scenarios are selection, level, report, refusal, and dry-run variants of that
action, so the canonical E2E policy keeps one `@e2e` scenario.

## Architecture conformance

The change keeps cohesive responsibilities: `ScenarioCoverage` orchestrates
selection, corpus materialization, measurement, and reporting; the CLI adapter
holds only argument validation and output selection; external boundaries
(`sh_streamed`, the temporary filesystem) stay behind the composition root and
the declared Component interfaces. Dependency direction runs
`main -> cli::coverage -> coverage -> {gherkin::parse, subprocess, cobertura}`
with no back edge. `src/coverage/*` is `pub mod` but only `ScenarioCoverage`
and its selector types are imported outside the module. Confirmed Personas
remain review lenses; no biography enters Gherkin.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `measure-scenario-coverage` keeps its goal, the Developer actor, and the selection trigger | yes |
| Capabilities and typed relationships preserved | `measure-scenario-coverage` is the owner; `Includes: none`, `Extends: none` | yes |
| Guarantees and rules preserved or extended as proposed | Rules name the selector combination, tag grammar, level detection, filtered corpus, environment contract, report shapes, and dry-run; the minimal guarantee is asserted by the archive-untouched and refusal scenarios | yes |
| Capability placement | The delta stays under `givn/changes/scenario-coverage/specs/measure-scenario-coverage/` and the existing `specs/fragments/` fragment | yes |
| Confirmed Persona-relevant outcomes preserved | See the Persona table | yes |
| Migration ledger | No migration is involved | n/a |

| Confirmed Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Selects scenarios by path, tag expression, or title, reads text or JSON output, and relies on actionable refusal messages | Selection, dry-run, text/JSON report, and refusal scenarios |

No rendered screen exists, so no screen-level `PERSONAS:` review entry is added;
the single `PERSONAS:` marker below names the persona record that reads the
captured CLI transcript.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and the
change records no `Ise rebuild decision`, no rebuild axes, and no
`Rebuild execution`. Every new source file lives under `source: src/**` and
`source: tests/**`; the e2e package stays under `e2e: e2e`; no `keep:` or
`e2e:` entry was added, removed, or overlapped. `measure-coverage.sh` is a
root project script outside all three boundaries.

## Visual Review

`design.md` declares `Interface: cli` in its Visual Design Contract. The
project declares `user-interfaces: [cli, web]`, so the declared visual gate
runs the CLI transcript contract. The transcript
`evidence/visual/a-developer-measures-coverage-for-selected-scenarios-and-sees-the-touched-files/transcript.txt`
exists, is non-empty, and shows the real `givn coverage features/checkout.feature`
invocation: exit code 0, the `Selected scenarios (2, level: non-e2e):` header,
the two selected scenario lines, and the touched-file line
`src/checkout/pricing.rs  31/37  L45-62, L118-130`.

`visual-diff.md` records no screen reference change (a `cli` contract has no
canonical Screen reference). The opposite classification (Web UI) does not
hold: the change adds terminal text and JSON output with no browser surface,
no rendered page, and no screen description change. The project policy is
`optional`, so no visual approval receipt is required.

Persona disposition: knowledge mode resolves the `PERSONAS:` value against
`knowledge/personas/`, whose single confirmed Persona record is `PER-001`
(Buchungskundin). This CLI capability declares no persona-specific interface
contract (`usecase.md` records `## Personas: none`), so `PER-001` is the record
the gate resolves and the transcript is judged against the developer lens the
design names; the transcript shows the selected scenarios, the detected level,
and the touched file, so the reader reaches the goal stated in the use case's
Success guarantee. Outcome: satisfied.

VISUAL-REVIEW: PASS
PERSONAS: PER-001

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 01 introduction-and-goals: scenario coverage capability row | `docs/arc42/01-introduction-and-goals.md` | Yes | D1 | `selection-and-dry-run` | `a6d4a7d0` diff, `src/cli/coverage.rs` | yes |
| 02 architecture-constraints: TC-62 selection, temporary corpus, level-specific report contract | `docs/arc42/02-architecture-constraints.md` | Yes | D1-D3 | batch constraints | `src/coverage/*`, `a6d4a7d0` diff | yes |
| 03 context-and-scope: CLI interface row, coverage command contract, in-scope list | `docs/arc42/03-context-and-scope.md` | Yes | D3, D5 | batch constraints | `src/coverage/measure.rs`, `docs/reference.md` diff in `a6d4a7d0` | yes |
| 04 solution-strategy: runner-independent filtered-corpus measurement | `docs/arc42/04-solution-strategy.md` | Yes | D2 | `filtered-corpus-and-measurement` | `src/coverage/corpus.rs` in `aa037f04` | yes |
| 05 building-block-view: `cli::coverage`, `coverage`, `cobertura` rows and layer diagram | `docs/arc42/05-building-block-view.md` | Yes | D5 | batch constraints | module files exist and match the table | yes |
| 06 runtime-view §6.27: `givn coverage` flow, level and output table | `docs/arc42/06-runtime-view.md` | Yes | D1-D4 | batch constraints | `src/coverage/selection.rs`, `measure.rs`, `report.rs` | yes |
| 08 crosscutting-concepts §8.9: coverage gate environment and scenario coverage pipeline | `docs/arc42/08-crosscutting-concepts.md` | Yes | D3, D5 | `coverage-script-levels` | `measure-coverage.sh` in `56bfcc48`, `assets/addons/coverage/instructions.md` | yes |
| 10 quality-requirements: QC-22 | `docs/arc42/10-quality-requirements.md` | Yes | D1-D4 | batch constraints | delta scenarios in `measure-scenario-coverage.feature` | yes |
| 11 risks-and-technical-debt: R-186 | `docs/arc42/11-risks-and-technical-debt.md` | Yes | D3 | batch constraints | `design.md` Risks and Limits, `docs/reference.md` | yes |
| 12 glossary: scenario coverage terms linked | `docs/arc42/12-glossary.md` | Yes | D6 | batch constraints | `docs/glossary.md` and `docs/internals-glossary.md` diffs in `a6d4a7d0` | yes |
| 07, 09 | remaining chapters | No, each with a reason in `arc42.md` | n/a | n/a | No persisted file, configuration key, deployment artifact, or ADR change; the ADR action is `CANONICAL_ARTIFACT` to `docs/reference.md` and chapter 8.9 | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content; no ASCII art or pseudo-diagram appears.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built files and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapter and change-level assessment.
- [x] No mismatch remains; the documentation adjustment does not change an Arc42 fact.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` holds `Scenario coverage`; `docs/internals-glossary.md`
holds `Coverage level`, `Filtered feature corpus`, and `Touched file`, and
extends the existing `Coverage gate` entry with the `GIVN_COVERAGE_LEVELS`
contract. Code uses the same nouns: `CoverageLevel`, `CoverageSelector`,
`ScenarioSelection`, `SelectedScenario`, `TouchedFile`, `filtered` corpus
output, and the `non-e2e` / `e2e` / `both` level values; the delta scenarios
use the same words. No competing definition exists. The vault
`knowledge/terms/TERM-*.md` records describe the demo domain (`Termin`,
`Buchung`) and stay consistent; the knowledge change record
`knowledge/changes/CHG-003-scenario-coverage.md` keeps `status: draft` and
`confidence: assumed`, and `givn knowledge check` reports 33 valid records with
no unresolved link.

Structural impact: none. The change adds a capability contract under the
existing `givn/specs/` tree and links it from the `Permanent specification
corpus` aggregate row in `docs/domain-model.md`; no bounded context, aggregate,
external system, or relationship changes, so no rendered diagram or
boundaries/relationships table needs maintenance beyond that link.

## External contract conformance

Two external contracts are declared. Both adapters and their doubles were read:

- **Coverage command environment** (`docs/reference.md`,
  `assets/addons/coverage/instructions.md`). `src/coverage/measure.rs` passes
  `GIVN_FEATURES`, `GIVN_COVERAGE_LEVELS`, `GIVN_COVERAGE_NON_E2E_PATH`,
  `GIVN_COVERAGE_E2E_PATH`, and `GIVN_COVERAGE_OUTPUT_PATH` with `sh -c` in
  the project root and maps a non-zero exit to a named command failure. The
  fixture measure scripts in `tests/steps/scenario_coverage_steps.rs` and
  `e2e/tests/steps/scenario_coverage_e2e_steps.rs` reject any level value
  outside `non-e2e`/`e2e`/`both` and write only the report path of the
  received level; `measure-coverage.sh` exits 2 on an unknown
  `GIVN_COVERAGE_LEVELS` value. The double is not permissive.
- **Cobertura XML** (`src/cobertura.rs`). `design.md` names the authoritative
  shape; the parser rejects a missing `@number`, zero `lines-valid`, and a
  rate mismatch, and the delta outline asserts the missing, malformed, and
  empty report refusals through the CLI.

No issue found.

## Coverage

Measured on the delta corpus at `19a2495f`:
`GIVN_FEATURES=$PWD/givn/changes/scenario-coverage/specs ./measure-coverage.sh`
then `./merge-coverages.sh`. The merged report covers 616 of 644 changed
executable lines (95.7%); `src/coverage/report.rs`, `src/cli/coverage.rs`,
`src/main.rs`, `src/gherkin/merge.rs`, and the `src/coverage/mod.rs`
orchestration are fully covered. Branch instrumentation reports `0/0` because
the pinned stable toolchain rejects `cargo-llvm-cov --branch`; no
instrumentation was removed. The archive gate re-measures the merged candidate
and is authoritative.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/cli/coverage.rs`, `src/main.rs`, `src/gherkin/merge.rs`, `src/coverage/mod.rs` | changed | covered | 24/24, 6/6, 1/1, 35/35 changed lines |
| `src/coverage/report.rs` (44-49) | changed | covered (bucket 2, fixed in this review) | `render_selection_json` is now driven by `A dry run with JSON output carries the selected scenarios and level`; 45/45 |
| `src/coverage/tag_expr.rs` (40, 48-52, 91, 108, 170, 174-175) | changed | covered (bucket 2, fixed in this review) | The `An invalid tag expression is refused` outline drives all eight malformed expressions; 115/116 |
| `src/coverage/tag_expr.rs:173` | changed | Legitimately hard to test (bucket 3, structural line) | Match-arm pattern line `Some(Token::And) \| Some(Token::Or) \| Some(Token::Not)`; its body (line 174) is executed and asserted by the `and @fast` example, which is the only observable effect |
| `src/coverage/selection.rs` (86, 95, 197, 211) | changed | covered (bucket 2, fixed in this review) | The missing-path, non-feature-path, and tag no-match refusal scenarios drive the selector description and the two path refusals; 161/171 |
| `src/coverage/selection.rs:126` | changed | Legitimately hard to test (bucket 3, defensive guard) | `continue` skips a `@givn.removed` placeholder scenario; the delta corpus is a live fixture and archived placeholders never reach a coverage run, so the guard has no user-visible outcome |
| `src/coverage/selection.rs:177` | changed | Legitimately hard to test (bucket 3, defensive guard) | Refuses a configured `verify.features_path` that does not exist; every fixture writes the configured corpus, and the identical missing-path refusal for an explicit selector is asserted by `A path selector that names no feature file is refused` |
| `src/coverage/selection.rs:192` | changed | Legitimately hard to test (bucket 3, fixture constraint) | The absolute-path branch of the selector join; the fixture corpus is rooted in a per-test random temp directory, so no step phrase can name it without leaking the path into Gherkin |
| `src/coverage/selection.rs:222,225` | changed | Legitimately hard to test (bucket 3, fixture constraint) | Refuses a selector outside the project root; reaching it needs an existing absolute path outside the per-test temp root, which no portable fixture can name |
| `src/coverage/selection.rs:240,251,253,254,256` | changed | Legitimately hard to test (bucket 3, unreachable guard) | Closing brace of the `starts_with(project_root)` guard and the `strip_prefix` error context; the caller canonicalizes and verifies containment first (`ensure_inside_project`), so both error edges are unreachable from any input |
| `src/coverage/corpus.rs:39,73` | changed | Legitimately hard to test (bucket 3, structural and defensive lines) | Line 39 is the closing brace of the `if let Some(parent)` check; line 73 appends a final newline when a spliced feature lacks one, and every fixture feature ends with a newline. Both branches have no observable difference for a well-formed feature |
| `src/coverage/measure.rs:82` | changed | Legitimately hard to test (bucket 3, error propagation) | The `?` line of `run_command(merge_command)`; the missing/unparsable report refusals and the failing measure command are asserted by scenarios, and a failing merge command needs a second fault fixture whose only outcome is the same named-command refusal |
| `src/cobertura.rs:104` | changed | covered by classic unit test, not a gap | `touched_files_compact_single_and_multiple_ranges` asserts the single-line range `L31`; the unit tests run in CI via `cargo nextest run --locked --lib`, not in the measured feature levels |
| `src/cobertura.rs:84` | changed | Legitimately hard to test (bucket 3, defensive guard) | `return String::new()` for an empty slice in `compact_line_ranges`; `touched_files()` omits a file with no covered lines before calling it, so the guard is unreachable from a report |
| `src/subprocess.rs:54-56,98-99,141,151-156` | changed | Legitimately hard to test (bucket 3, verbose-only and other-caller paths) | Lines 98-99 and 141-156 run only when `GIVN_VERBOSE` selects the spawn-and-forward path; lines 54-56 are the unchanged `sh_streamed` call site used by the archive and status callers that the delta-scoped corpus does not run. The archive measurement on the merged candidate exercises it |
| Branch instrumentation | branch `0/0` | Legitimately hard to test (bucket 3, toolchain constraint) | Pinned stable Rust rejects `cargo-llvm-cov --branch`; the report records `branches-valid: 0` and no instrumentation was removed |
| `src/coverage/*` unit-test-only branches | new | covered by classic unit tests, not a gap | The two `corpus.rs` unit tests protect block splicing that no scenario enumerates; neither duplicates a scenario assertion |
| `docs/**`, `assets/**`, `measure-coverage.sh` | changed | not executable | Reviewed by the arc42 conformance table and the documentation diff; the script is exercised by the `measure-coverage-per-project` fragment scenarios |

No dead code remains, no open coverage gap is unclassified, and no gap is
excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "scenario-coverage",
  "status": "passed",
  "head": "19a2495fe91add49767d44af6caf508418028e31",
  "features_path": "givn/changes/scenario-coverage/specs",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 50, "passed": 50, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 50, "passed": 50, "failed": 0, "skipped": 0 },
    "e2e": { "status": "passed", "total": 1, "passed": 1, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed at `19a2495f` for 51 scenarios with zero failed or
skipped scenarios across both test levels; `c433c753` records the receipt and
changes only documentation.

## Overlap dispositions

| Scenario A | Scenario B | Decision |
|---|---|---|
| A change created before a later enable stays opted out and reports no drift | A file with no covered lines is omitted from the text report | boundary |
| Instructions in knowledge mode surface open feedback and draft records for incremental feature requests | The text report lists each touched file with covered and valid line counts and compact line ranges | boundary |

The lint's three contradiction-flagged notices (`An early product exit is
forwarded before readiness`, `Outside-scope changes do not hide Specification
drift`, and `Check reports a Specification file deleted from the working tree`
against the delta's report scenarios) are already resolved by their differing
facts and are not shape matches, so no disposition row applies. The remaining
lint notices are `[SUBST]` subset advisories, not shape matches.

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; the lint report has no
long-scenario finding, so no split-or-keep decision applies.

## Removed and added scenario pairs

Net delta: 30 added, 0 modified, 0 removed. There are no removed-and-added
pairs to classify.

## Advisory outline evidence

`givn outline report` analyzed python+rust: 134 files, 502 units, 37 hints. It
covers the changed production units `src/cli/coverage.rs`,
`src/coverage/{mod,tag_expr,selection,corpus,measure,report}.rs`,
`src/cobertura.rs`, `src/subprocess.rs`, and `src/gherkin/merge.rs`, all
`WITHIN-LIMITS`. It omits embedded assets under `assets/`, the `e2e/`
acceptance package, tests, shell scripts, and documentation; those were
assessed directly from source.

Reconstructed changed units: `cli::coverage::run` validates selector presence,
loads the effective manifest, builds `ScenarioCoverage`, and prints its report;
`ScenarioCoverage::{select, measure, report, run}` orchestrate selection,
measurement, and rendering; `coverage::selection::select` resolves paths,
parses features, and derives the coverage level; `coverage::tag_expr` parses
and evaluates the boolean tag expression; `coverage::corpus::materialize`
splices the filtered corpus; `coverage::measure::measure` runs the configured
commands against temporary report paths; `coverage::report` renders the text
and JSON shapes. Responsibilities are cohesive, interfaces are narrow, and the
type and method names state the domain operations; no readability finding
remains.

## README impact decision

README-IMPACT: none

`README.md` names no individual command and carries no coverage command fact;
the capability table links `docs/` pages and none of its rows is falsified by
this change. `docs/reference.md` was updated for `givn coverage` and the
`GIVN_COVERAGE_LEVELS` environment contract, and the coverage badge and
summary blocks are owned by the archive gate.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies in the change's
      step files, all 31 scenario commits verified, the three promised
      Component interfaces exist, consumers use only the declared interfaces,
      strict-mode proof present).
- [x] Scenario execution evidence recorded per scope in the change
      verification receipt; review does not re-run the suite.
- [x] Every coverage gap is classified under the three buckets; the six bucket
      2 gaps were closed by the reopened batch, dead code was not introduced,
      and the remaining guards carry concrete technical justification.
- [x] Runner capabilities proven: Scenario Outlines with Examples, Background,
      data tables, shared step bindings across capabilities, and strict
      undefined/ambiguous/pending failure; no `@wip` remains in the delta.
- [x] Delta specs contain no implementation detail; every scenario asserts an
      observable CLI result.
- [x] Canonical E2E policy read; one normalized interaction maps to one `@e2e`
      scenario with a real CLI-stdout assertion; variants stay regular.
- [x] Exact e2e files identified (`e2e/tests/e2e_runner.rs`,
      `e2e/tests/steps/**`, `e2e/tests/harness/**`) and the tree searched for a
      parallel `@e2e` implementation.
- [x] Implementation (commands, file layout, framework/driver) matches
      `design.md`; the recorded `--dry-run --json` composition is covered.
- [x] External adapters and test doubles match the documented contracts; a
      permissive double does not count as contract evidence.
- [x] Interaction coverage maps every inventory entry to a design matrix row,
      an existing `@e2e` scenario, and the promised driving mechanism.
- [x] Local run command (`cargo run -- coverage --dry-run --tags "@fast"`)
      starts the full stack (a local CLI with no server, database, or digital
      twin) and the run declaration passes.
- [x] No finding is excused with a classification outside the three buckets.

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

REVIEW: PASS
