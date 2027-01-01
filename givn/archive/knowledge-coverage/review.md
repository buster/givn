# Review: knowledge-coverage

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

README-IMPACT: none

## Revision and preflight

- HEAD at review: `6111e7f8` (remediation batch `resolver-unit-test-removal`).
- Receipt (tested head): `3efbde06151ce14b100cd5092f8c2df74f2c4dc3`, status
  passed. The delta `non_e2e` level ran 31 scenarios, 31 passed, 0 failed, 0
  skipped; the delta declares no `@e2e` scenario, so that level is
  `not_applicable`. The only commit after the tested head records this receipt
  and changes only documentation; tested behavior inputs are unchanged.
- Commands: `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e` in `givn/commands.yaml`. The
  delta adds no `@e2e` scenario, so `givn check tasks` records the `non_e2e`
  level for the change scope and marks `e2e` `not_applicable`; the permanent
  `@e2e` scenario stays green through `./run-tests.sh --e2e`.
- Strict mode: `tests/features_runner.rs` calls `.fail_on_skipped()` for both
  the nextest and cargo paths; `e2e/tests/e2e_runner.rs` calls
  `.fail_on_skipped()` and exits non-zero when `failed > 0`, `skipped > 0`, or
  no scenario ran. The undefined-step and `unimplemented!("TODO")` probes both
  exit 1 with `Step doesn't match any function` / `not implemented: TODO`; the
  probe transcript is recorded in `tasks.md` Strict-mode proof. The probe was
  removed before the batches.
- Preflight: `givn knowledge check` reports 34 valid records and no unresolved
  links; `givn lint --change knowledge-coverage` exits 0 (1 file checked,
  clean); the overlap scan reports 39 shape matches involving the delta, none
  contradiction-flagged, and no long-scenario finding; the net delta is 13
  added, 0 modified, 0 removed; capability `measure-scenario-coverage` is
  already owned by `givn/specs/measure-scenario-coverage`; the scenario commit
  check passed for 13 scenario entries; `givn check review --change
  knowledge-coverage` exits 0 after this review.
- Coverage measurement ran on the delta corpus:
  `GIVN_COVERAGE_LEVELS=non-e2e GIVN_FEATURES=$PWD/givn/changes/knowledge-coverage/specs ./measure-coverage.sh`.
  The archive gate re-measures the merged candidate (permanent corpus plus
  delta) and that report is authoritative.

## Findings

One finding was fixed before sign-off; it was a bucket 2 coverage finding
closed by a reopened batch `resolver-unit-test-removal` (`6111e7f8`):

1. **Redundant classic unit tests (bucket 2).** The `knowledge-measurement-and-reports`
   batch added nine resolver unit tests in `src/coverage/knowledge.rs`. Four of
   them repeated assertions the delta scenarios already make through the CLI
   boundary, and `design-review.md` row 6 plus `design.md`'s Classic Unit Tests
   table bounded classic tests to two named paths:
   `resolves_every_record_type_through_the_relation_table` repeated all 17
   Examples rows of `A knowledge record resolves to its linked acceptance
   criteria`;
   `refuses_records_without_linked_acceptance_criteria` repeated the `TERM-001`
   refusal and reached no path the scenario misses;
   `refuses_unknown_record_before_feature_selection` repeated `A knowledge
   selector naming an unknown record is refused`;
   `refuses_when_the_knowledge_addon_is_disabled_without_touching_the_vault`
   repeated `A knowledge selector is refused when the knowledge addon is
   disabled`. Fixed by deleting those four and reducing
   `keeps_first_request_order_and_deduplicates_requested_records` to the one
   path no scenario reaches, renamed
   `deduplicates_repeatedly_requested_records`. The five remaining classic
   tests reach vault corruption, hidden directories and non-record markdown,
   path-qualified and aliased wikilink stems, and repeated record IDs;
   `design.md`'s Classic Unit Tests table now names all five with reasons. That
   table edit is a small technical adjustment inside the recorded design, not a
   design change: `design-review.md` row 6 already bounded classic tests to
   Cucumber-unreachable resolver paths. Line coverage is unchanged.

No production behaviour and no delta scenario changed in the remediation.

No finding remains after these fixes.

## Implementation Evidence Check

**Step definition scan.** 188 step files scanned under `tests/steps/**` and
`e2e/tests/steps/**`. 0 empty bodies anywhere. The change adds bodies only in
the existing file `tests/steps/scenario_coverage_steps.rs` (four new bindings:
`a Givn project with script-based coverage commands and the knowledge addon
enabled`, `a knowledge coverage corpus`, `the JSON report carries the knowledge
record "..." with acceptance criterion "..."`, `the JSON report omits the
knowledge trace`), plus the shared `set_addon` helper in `tests/common/mod.rs`.
That file's diff adds 2 more bindings and 48 lines to `tests/common/mod.rs`.
No `unimplemented!()` or `todo!()` remains in the change's files; the two
matches in the tree are pre-existing fixture string literals
(`tests/steps/outline_report_support.rs:581`,
`tests/steps/serve_extended_rules_steps.rs:2541-2542`).

**Commit cross-check.** Every checked scenario points at a batch commit that
contains production or test code:

| Batch | Commit | Evidence in the commit |
|---|---|---|
| `knowledge-resolution-and-dry-run` | `5b5458f3` | 5 scenarios: `src/coverage/knowledge.rs` (347 lines), `src/coverage/{mod,report,selection}.rs`, `src/cli/coverage.rs`, `src/main.rs`, `tests/common/mod.rs`, `tests/steps/scenario_coverage_steps.rs` (246 lines), delta feature |
| `knowledge-refusals` | `239c744e` | 4 scenarios: `src/coverage/knowledge.rs` (+34), `src/coverage/selection.rs` (+16) |
| `knowledge-measurement-and-reports` | `f02d1595` | 4 scenarios: `src/coverage/report.rs` (+7), `src/coverage/knowledge.rs` (+330, the resolver unit tests) |
| `resolver-unit-test-removal` | `6111e7f8` | review remediation: the redundant resolver unit tests and the `design.md` Classic Unit Tests table |

All 13 checked `COMMIT:` entries name a batch (`Batch: <name>` in the commit
body), are reachable from HEAD, and the batch label appears in the commit
message.

**Promised architecture.** `ScenarioCoverage` in `src/coverage/mod.rs` is the
one Component interface, implemented by `src/coverage/` (`selection`, `measure`,
`report`, plus the new internal helper `src/coverage/knowledge.rs`).
`src/cli/coverage.rs:10` imports only
`crate::coverage::{CoverageSelector, ScenarioCoverage}`.
`src/coverage/selection.rs:8` imports `crate::coverage::knowledge::{KnowledgeTrace,
resolve}` and `src/coverage/report.rs:6` imports `crate::coverage::knowledge::KnowledgeTrace`
inside the component; nothing outside `src/coverage/` names the resolver. The
new external boundary (the `knowledge/` directory) is read through `std::fs`,
not a subprocess, and no composition root changes.

**Strict-mode proof.** Recorded in `tasks.md` Strict-mode proof: the probe
step fails with `not implemented: TODO` and the same step fails with
`Step doesn't match any function` when the binding is absent; both runs exit
non-zero. The probe was removed and the baseline re-run at exit 0.

**E2E integrity.** The delta keeps no `@e2e` scenario and no `@e2e` tag was
added to or removed from any scenario; no `@wip` remains. The 13 delta
scenarios are regular variations of the existing capability action, so the
normalized inventory still holds one entry.

**Exact e2e files.** `verify.e2e_command` is `./run-tests.sh --e2e`; it runs
the standalone `e2e/` package through `e2e/tests/e2e_runner.rs` with the step
modules under `e2e/tests/steps/**` selected by `@e2e and not @givn.removed`, and
spawns the built binary through `GIVN_BIN` (`e2e/tests/steps/mod.rs`). A tree
search for a second `@e2e` implementation of `givn coverage` found only
`e2e/tests/steps/scenario_coverage_e2e_steps.rs` plus the regular step module
`tests/steps/scenario_coverage_steps.rs`; no stronger parallel implementation
exists elsewhere in the tree. The existing `@e2e` scenario
`A developer measures coverage for selected scenarios and sees the touched
files` (`givn/specs/measure-scenario-coverage/measure-scenario-coverage.feature:4`)
asserts real CLI stdout through the shared `stdout contains "..."` step; no
assertion rests on repository or database state alone.

**Test levels.** `verify.command` runs `./run-tests.sh --non-e2e`, whose regular
tag filter is `not @e2e and not @givn.removed`; `verify.e2e_command` runs
`./run-tests.sh --e2e`, which selects `@e2e` and excludes `@givn.removed`. Both
receive the same `GIVN_FEATURES` path. The receipt records `non_e2e` 31/31
passed with zero failed and zero skipped; the delta declares no `@e2e`
scenario, so that level is `not_applicable` for the change scope.

**Effort shortcuts.** None. No test level, gate, receipt, or instrumentation
was weakened; the remediation removed duplicate unit tests and kept every
scenario-driven assertion.

**Design match.** The implementation matches `design.md` D1-D6 and the
affected-modules table: `src/main.rs` (the repeatable `--knowledge` option),
`src/cli/coverage.rs`, `src/coverage/{knowledge,mod,selection,report}.rs`,
`tests/steps/scenario_coverage_steps.rs`, and the documentation set. The one
adjustment found during review is the Classic Unit Tests table, now naming all
five remaining tests. No substantive deviation exists.

**Interaction coverage verification.** The owning use case
(`givn/specs/measure-scenario-coverage/usecase.md`) declares one
`## Interactions` entry. The design's Interaction Coverage Matrix has one row
for that entry and no extras.

| Inventory entry | Matrix row | `@e2e` scenario | Real interface | Promised driving mechanism | Actual driving mechanism | Match |
|---|---|---|---|---|---|---|
| `measure-scenario-coverage` / measure coverage for selected scenarios | yes | A developer measures coverage for selected scenarios and sees the touched files | CLI | compiled `givn` binary invoked in a temporary project by `e2e/tests/steps/scenario_coverage_e2e_steps.rs` | `e2e/tests/steps/mod.rs` spawns `GIVN_BIN`; `stdout contains "..."` asserts the real stdout; the transcript is captured | yes |

The 13 delta scenarios are selection, report, and refusal variants of that one
normalized action, so the canonical E2E policy keeps one `@e2e` scenario and
adds none.

## Architecture conformance

The change keeps cohesive responsibilities: `ScenarioCoverage` orchestrates
selection, corpus materialization, measurement, and reporting;
`coverage::knowledge` is an internal helper that gates on the addon, reads the
vault, and resolves records through the proposal's relation table; the CLI
adapter holds only argument validation and output selection. Dependency
direction runs `main -> cli::coverage -> coverage -> {knowledge, gherkin::parse,
subprocess, cobertura}` with no back edge, and the module never shells out to
`vaultdb` or re-enters `cli::knowledge`. Confirmed Personas remain review
lenses; no biography enters Gherkin.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Goal, primary actor, and trigger preserved | `measure-scenario-coverage` keeps its goal, the Developer actor, and the trigger now naming the knowledge record as a selector | yes |
| Capabilities and typed relationships preserved | `measure-scenario-coverage` is the owner; `Includes: none`, `Extends: none` | yes |
| Guarantees and rules preserved or extended as proposed | Rules name the knowledge selector, the canonical relation table, the existence and non-empty resolution requirement, trace order, and JSON omission; the four refusal scenarios assert the minimal guarantee (no measure command invoked, no archive coverage file or README written) | yes |
| Capability placement | The delta extends the existing `givn/specs/measure-scenario-coverage/` capability; no new use case or fragment | yes |
| Confirmed Persona-relevant outcomes preserved | None confirmed (`usecase.md` records `## Personas: none`); see the Persona table | yes |
| Migration ledger | No migration is involved | n/a |

| Persona | Relevance | Evidence |
|---|---|---|
| `PER-001` (confirmed vault Persona) | The CLI transcript contract has no persona-specific interface; the gate resolves the one confirmed vault Persona record | `knowledge/personas/PER-001.md`; see Visual Review |
| Developer, Agent, Givn maintainer (review lenses, not confirmed Personas) | Select a story, rule, command, or bounded context; read the trace and touched files; maintain the resolver | Resolution outline, OR/AND outlines, text and JSON report scenarios, refusal scenarios |

No rendered screen exists. The `PERSONAS:` marker below names the confirmed
vault Persona the `cli` transcript contract resolves against.

## Ise rebuild decision

No rebuild: `givn/ise.yaml` resolves `guidance.default_rebuild: false`, and the
change records no `Ise rebuild decision`, no rebuild axes, and no
`Rebuild execution`. Every new source file lives under `source: src/**` and
`source: tests/**`; documentation edits live under the existing `keep:` entries
(`docs/reference.md`, `docs/glossary.md`, `docs/internals-glossary.md`,
`docs/arc42/**`); no `keep:` or `e2e:` entry was added, removed, or overlapped.

## Visual Review

`design.md` declares `Interface: cli` in its Visual Design Contract. The
project declares `user-interfaces: [cli, web]`, so the declared visual gate
runs the CLI transcript contract: `givn check review` requires the visual
verdict and the persona disposition, and requires a transcript under
`evidence/visual/<scenario-slug>/transcript.txt` for every `@e2e` scenario in
the delta. The delta declares no `@e2e` scenario, so no transcript is
required and none is missing; the existing permanent transcript for
`A developer measures coverage for selected scenarios and sees the touched files`
stays the capability's captured terminal read.
`givn/changes/knowledge-coverage/visual-diff.md` records no screen reference
change. The opposite classification (Web UI) does not hold: the change adds one
CLI flag and extends terminal text and JSON output with no browser surface, no
rendered page, and no screen description change.

Persona disposition: knowledge mode resolves the `PERSONAS:` value against
`knowledge/personas/`, whose single confirmed Persona record is `PER-001`. This
CLI capability declares no persona-specific interface contract (`usecase.md`
records `## Personas: none`), so `PER-001` is the record the gate resolves and
the CLI transcript is judged against the developer lens the design names: the
run prints the `Knowledge trace:` line, then the selected scenarios with their
level, then the touched files with covered/valid counts, which is the use case's
Success guarantee. Outcome: satisfied.

VISUAL-REVIEW: PASS
PERSONAS: PER-001

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 01 introduction-and-goals: Scenario coverage capability row names the knowledge selector | `docs/arc42/01-introduction-and-goals.md` | Yes | D1-D5 | `knowledge-resolution-and-dry-run` | `5b5458f3` diff, `src/coverage/selection.rs` | yes |
| 02 architecture-constraints: TC-62 selector rules, addon gate, resolution contract, refusals, output fields | `docs/arc42/02-architecture-constraints.md` | Yes | D1-D5 | batch constraints | `src/coverage/knowledge.rs`, `src/coverage/selection.rs` | yes |
| 03 context-and-scope: CLI interface row and scenario coverage scope bullet | `docs/arc42/03-context-and-scope.md` | Yes | D4, D5 | batch constraints | `src/main.rs` option, `docs/reference.md` diff in `5b5458f3` | yes |
| 04 solution-strategy: knowledge records resolved to `@AC-*` tags in Givn | `docs/arc42/04-solution-strategy.md` | Yes | D2, D3 | `knowledge-resolution-and-dry-run` | `src/coverage/knowledge.rs` in `5b5458f3` | yes |
| 05 building-block-view: `cli::coverage`, `coverage` rows naming `coverage::knowledge` | `docs/arc42/05-building-block-view.md` | Yes | D2 | batch constraints | module file exists and matches the table | yes |
| 06 runtime-view §6.27: knowledge resolution row, refusal branches, text/JSON report rows | `docs/arc42/06-runtime-view.md` | Yes | D1-D5 | batch constraints | `src/coverage/{knowledge,selection,report}.rs` | yes |
| 08 crosscutting-concepts §8.9: knowledge selector, gate, relation resolution, trace output | `docs/arc42/08-crosscutting-concepts.md` | Yes | D3, D5 | batch constraints | `src/coverage/knowledge.rs`, `src/coverage/report.rs` | yes |
| 10 quality-requirements: QC-23 | `docs/arc42/10-quality-requirements.md` | Yes | D1-D5 | batch constraints | delta scenarios in `measure-scenario-coverage.feature` | yes |
| 11 risks-and-technical-debt: R-187 (resolver mirrors `givn knowledge check` parsing) | `docs/arc42/11-risks-and-technical-debt.md` | Yes | D2 | batch constraints | `src/coverage/knowledge.rs` module doc and mirror helpers | yes |
| 12 glossary: knowledge selector and knowledge trace terms linked | `docs/arc42/12-glossary.md` | Yes | D6 | batch constraints | `docs/internals-glossary.md` and `docs/glossary.md` diffs in `5b5458f3` | yes |
| 07, 09 | remaining chapters | No, each with a reason in `arc42.md` | n/a | n/a | No persisted file, configuration key, deployment artifact, or ADR change; the ADR action is `CANONICAL_ARTIFACT` to `docs/reference.md` and chapters 6.27/8.9 | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content; no ASCII art or pseudo-diagram appears.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built files and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapter and change-level assessment.
- [x] No mismatch remains; the Classic Unit Tests adjustment does not change an Arc42 fact.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/internals-glossary.md` holds `Knowledge selector` and `Knowledge trace`,
and `docs/glossary.md` extends `Scenario coverage` with the knowledge-record
selector and the trace line. Code uses the same nouns: `KnowledgeTrace`,
`KnowledgeRecord`, `Vault`, `resolve`, `CoverageSelector.knowledge`,
`ScenarioSelection.knowledge`, and the `records` / `acceptance_criteria` JSON
fields; the delta scenarios use the same words. No competing definition exists.
The vault `knowledge/terms/TERM-*.md` records describe the demo domain (`Termin`,
`Buchung`) and stay consistent; the knowledge change record
`knowledge/changes/CHG-004-knowledge-coverage.md` keeps its draft status, and
`givn knowledge check` reports 34 valid records with no unresolved link.

Structural impact: none. The change adds a selector to an existing capability
contract under `givn/specs/measure-scenario-coverage/`; no bounded context,
aggregate, external system, or relationship changes, so no rendered diagram or
boundaries/relationships table needs maintenance.

## External contract conformance

One external boundary is declared: the knowledge vault (`knowledge/**/*.md`),
contracted by `assets/addons/knowledge/vaultdb-schema.yaml`,
`knowledge/CONVENTIONS.md`, and the relation rules in `src/cli/knowledge.rs`.
`src/coverage/knowledge.rs` reads the same frontmatter YAML the contract names
(`id`, `type`, and the relation fields `story`, `epic`, `milestone`, `verifies`,
`uses`, `constrains`, `processes`, `process`, `context`, `subdomain`,
`implements`, `source_events`, `relationship`, `upstream`, `downstream`) and
resolves wikilink targets by filename stem, stripping aliases and fragments.

The fixture is a real vault, not a permissive double: `tests/steps/scenario_coverage_steps.rs`
writes markdown records into a temporary project and the compiled binary parses
them through the same code path as the repository vault. It holds all 14 record
types plus `TERM-001` and the helper `EV-001`/`CM-001` records, and the delta
outline asserts the resolved acceptance criteria for 17 records; the refusals
assert wrong identity (`ST-999`), empty resolution (`TERM-001`), missing
dependency (knowledge addon disabled), and no matching consumer scenario
(`AC-003`). Boundary cases outside the fixture (malformed frontmatter,
duplicate IDs, hidden directories, aliased and path-qualified stems) are covered
by the five classic unit tests named in `design.md`. Timeout, partial response,
and replay do not apply because the boundary is a local read-only filesystem
read.

No issue found.

## Coverage

Measured on the delta corpus at `6111e7f8`:
`GIVN_COVERAGE_LEVELS=non-e2e GIVN_FEATURES=$PWD/givn/changes/knowledge-coverage/specs ./measure-coverage.sh`.
Of the changed executable lines the delta run covers 290 of 305 (95.1%):
`src/coverage/selection.rs` 33/33, `src/coverage/report.rs` 12/12,
`src/cli/coverage.rs` 2/2, `src/main.rs` 2/2, and `src/coverage/knowledge.rs`
241/256. Branch instrumentation reports `0/0` because the pinned stable
toolchain rejects `cargo-llvm-cov --branch`; no instrumentation was removed.
The archive gate re-measures the merged candidate and is authoritative.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/coverage/selection.rs` | changed | covered | 33/33 changed lines; the knowledge selector, the AND/OR composition, and both `describe` call sites are driven by the delta scenarios |
| `src/coverage/report.rs` | changed | covered | 12/12 changed lines; text and both JSON shapes are asserted, including the omission path |
| `src/cli/coverage.rs`, `src/main.rs` | changed | covered | the new option and its pass-through are exercised by every delta scenario |
| `src/coverage/mod.rs` | changed | not executable | the two added lines are `pub mod knowledge;` and `pub use knowledge::KnowledgeTrace;` |
| `src/coverage/knowledge.rs:54,56` | changed | Legitimately hard to test (bucket 3, defensive guard) | `Vault::read` refuses a missing `knowledge/` directory; the addon gate in `resolve` runs first, so the only fixture that could reach it needs the addon enabled with no vault, which no specified behaviour describes; the identical missing-directory refusal for a configured features path is asserted by `A path selector that names no feature file is refused` |
| `src/coverage/knowledge.rs:71,74,282,296` | changed | covered by classic unit test, not a gap | Skipping markdown without frontmatter or `id`, and skipping hidden directories, are reached by `ignores_hidden_directories_and_files_without_frontmatter`; the fixture vault writes only resolvable records, so no scenario creates `.obsidian/` or `CONVENTIONS.md` |
| `src/coverage/knowledge.rs:77,79,80` | changed | covered by classic unit test, not a gap | The duplicate-ID refusal is reached by `rejects_duplicate_record_ids`; both the fixture vault and the repository vault hold unique IDs, so no scenario can collide two records |
| `src/coverage/knowledge.rs:109` | changed | covered by classic unit test, not a gap | The filename-stem lookup is reached by `resolves_path_qualified_and_aliased_wikilinks_by_stem`; the delta fixture addresses every record by `id`, which the scenario rules fix |
| `src/coverage/knowledge.rs:163` | changed | covered by classic unit test, not a gap | Deduplication of a repeatedly requested record ID is reached by `deduplicates_repeatedly_requested_records`; no delta scenario repeats one `--knowledge` value (the OR scenario requests two distinct IDs) |
| `src/coverage/knowledge.rs:309` | changed | covered by classic unit test, not a gap | The unclosed-frontmatter refusal is reached by `malformed_frontmatter_names_the_record_file`; the fixture vault holds only well-formed records |
| `src/coverage/knowledge.rs:125` | changed | Legitimately hard to test (bucket 3, no observable effect) | `linking_any` returns an empty set when no target is given; iterating and filtering would return the same empty set, so the early return has no user-visible outcome, and every relation step in the outline runs with a non-empty target |
| `src/coverage/knowledge.rs:325` | changed | Legitimately hard to test (bucket 3, defensive guard) | `extract_wikilinks` breaks on an unclosed `[[`; the vault contract always writes balanced links, and a malformed link inside a record that still resolves is a vault-corruption path outside the specified behaviours |
| `src/coverage/knowledge.rs:363` | changed | Legitimately hard to test (bucket 3, defensive guard) | A relation field holding neither a string nor a sequence yields no targets; the vault schema types every relation field as a wikilink or a list of wikilinks, so the arm has no valid input |
| `src/coverage/knowledge.rs` unit tests | new | covered by classic unit tests, not a gap | The five remaining tests each reach a path no scenario reaches; the four that duplicated scenario assertions were removed in `6111e7f8` |
| Branch instrumentation | branch `0/0` | Legitimately hard to test (bucket 3, toolchain constraint) | Pinned stable Rust rejects `cargo-llvm-cov --branch`; the report records `branches-valid: 0` and no instrumentation was removed |
| `docs/**` | changed | not executable | Reviewed by the arc42 conformance table and the documentation diff |

No dead code remains, no open coverage gap is unclassified, and no gap is
excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "knowledge-coverage",
  "status": "passed",
  "head": "3efbde06151ce14b100cd5092f8c2df74f2c4dc3",
  "features_path": "givn/changes/knowledge-coverage/specs",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 31, "passed": 31, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 31, "passed": 31, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed at `3efbde06` for 31 scenarios with
zero failed or skipped scenarios; the `e2e` level is `not_applicable` because
the delta adds no `@e2e` scenario, and the permanent `@e2e` corpus runs under
`./run-tests.sh --e2e`. The commit after the tested head records this receipt
and changes only documentation.

## Overlap dispositions

| Scenario A | Scenario B | Decision |
|---|---|---|
| A change-implemented story passes when its acceptance criteria have tagged scenarios | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A declaration edit applies to the next change | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A default init reports the compact addon summary | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A draft story with partial acceptance criteria is not blocked | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A knowledge record without linked acceptance criteria is refused | A knowledge selector whose resolved acceptance criteria match no scenario is refused | variant: three separate refusal paths (unknown record, empty resolution, no matching scenario) each naming a different cause |
| A knowledge selector naming an unknown record is refused | A knowledge record without linked acceptance criteria is refused | variant: three separate refusal paths (unknown record, empty resolution, no matching scenario) each naming a different cause |
| A knowledge selector naming an unknown record is refused | A knowledge selector whose resolved acceptance criteria match no scenario is refused | variant: three separate refusal paths (unknown record, empty resolution, no matching scenario) each naming a different cause |
| A mid-change declaration edit does not change the frozen change declaration | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A missing permanent specifications directory is an empty corpus | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A non-default addon selection keeps the per-addon report | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A path selector that is not a feature file or directory is refused | A knowledge selector is refused when the knowledge addon is disabled | variant: two different refusals, one naming a path selector and one naming the disabled knowledge addon |
| A path selector that names no feature file is refused | A knowledge selector is refused when the knowledge addon is disabled | variant: two different refusals, one naming a path selector and one naming the disabled knowledge addon |
| A proposal matching an existing capability surface recommends EXTEND | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A proposal with no matching surface reports no signal | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A reviewed story keeps its backbone process when acceptance criteria use a read model | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A single interface value is accepted and reported | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A structural subset is reported as an overlap | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| A valid knowledge vault reports a clean check | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| An opaque revision identifier passes the integrity check | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Archived scenarios are excluded from the audit | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Change-scoped lint accepts a delta that keeps the projected inventory consistent | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Initialization for multiple targets names the general next step | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Initialization names the next step for the selected agent | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Integrity hook passes when tasks.md commit hashes are present | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Integrity hook skips arc42 check when slug cannot be resolved | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Lexical search reports an empty result for unknown terms | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Planning schema fields on Process, Story, and Decision pass validation | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Review accepts a current verification receipt | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Selectors of different kinds combine with AND | A knowledge selector combines with another selector kind using AND | variant: the delta outline adds the knowledge selector kind to the existing same-kind OR and different-kind AND rule |
| Status reports optional approval when the configuration file is absent | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Status reports the effective visual approval policy | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Status reports the effective visual approval policy for a single active change | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Status reports the effective visual approval policy for an archived change | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Status reports the effective visual approval policy in the active change list | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| Status reports the frozen visual approval policy for an active change | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| The Ise command remains available while the project enables the addon | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| The dedicated check passes on a clean project | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| The transition is idempotent after the removal is committed | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |
| The upgrade reports rules that survive in reachable history | A knowledge record resolves to its linked acceptance criteria | variant: the outline shares only the two-assertion shape (exit status plus one stdout containment) with an unrelated capability |

Contradiction-flagged shape matches involving the delta: none. The remaining
lint notices are `[SUBST]` subset advisories, not shape matches.

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; the lint report has no
long-scenario finding, so no split-or-keep decision applies.

## Removed and added scenario pairs

Net delta: 13 added, 0 modified, 0 removed. There are no removed-and-added
pairs to classify.

## Advisory outline evidence

`givn outline report` analyzed python+rust: 135 files, 506 units, 37 hints. It
covers the changed production units `src/coverage/knowledge.rs`,
`src/coverage/selection.rs`, `src/coverage/report.rs`, `src/cli/coverage.rs`,
and `src/main.rs`, all `WITHIN-LIMITS`. It omits tests, embedded assets, and
documentation; those were assessed directly from source.

Reconstructed changed units: `cli::coverage::run` takes the knowledge selector,
builds `CoverageSelector`, and prints the report; `coverage::selection::select`
resolves the trace, derives the knowledge tag set, and matches inherited tags;
`coverage::knowledge::resolve` gates on the addon, reads the vault, and resolves
each requested record through the canonical relations; `Vault` indexes records
by ID and filename stem and answers `linking_any` / `criteria_linking_any`
queries; `coverage::report` renders the trace line and the optional JSON object.
Responsibilities are cohesive, interfaces are narrow, and the type and method
names state the domain operations; no readability finding remains.

## README impact decision

README-IMPACT: none

`README.md` names no individual command and carries no coverage command fact;
its coverage badge and summary blocks are owned by the archive gate. The
capability table links `docs/` pages and none of its rows is falsified by this
change. `docs/reference.md` was updated for `--knowledge <ID>`, the relation
table, the refusal diagnostics, and the trace output.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies across 188
      step files, all 13 scenario commits verified, the promised Component
      interface exists and its consumer imports only that interface,
      strict-mode proof present).
- [x] Scenario execution evidence recorded per scope in the change
      verification receipt; review does not re-run the suite.
- [x] Every coverage gap is classified under the three buckets; the redundant
      classic unit tests were removed in `6111e7f8`, dead code was not
      introduced, and the remaining guards carry concrete technical
      justification.
- [x] Runner capabilities proven: Scenario Outlines with Examples, Background,
      data tables, shared step bindings across capabilities, and strict
      undefined/ambiguous/pending failure; no `@wip` remains in the delta.
- [x] Delta specs contain no implementation detail; every scenario asserts an
      observable CLI result.
- [x] Canonical E2E policy read; the one normalized interaction keeps its one
      `@e2e` scenario with a real CLI-stdout assertion; variants stay regular.
- [x] Exact e2e files identified (`e2e/tests/e2e_runner.rs`,
      `e2e/tests/steps/**`) and the tree searched for a parallel `@e2e`
      implementation.
- [x] Implementation (commands, file layout, framework/driver) matches
      `design.md`; the Classic Unit Tests table now names every remaining
      classic test.
- [x] External adapters and test doubles match the documented contracts; the
      vault fixture is real markdown read by the real parser, not a permissive
      double.
- [x] Interaction coverage maps every inventory entry to a design matrix row,
      an existing `@e2e` scenario, and the promised driving mechanism.
- [x] Local run command (`cargo run -- coverage --dry-run --knowledge ST-001`)
      starts the full stack (a local CLI with no server, database, or digital
      twin) and the run declaration passes: it resolves the repository story to
      `AC-001` and exits 1 with `no scenarios matched: --knowledge [ST-001] ->
      [AC-001]`, because no permanent scenario carries an `@AC-001` tag; the
      selection path itself is asserted by the delta scenarios.
- [x] No finding is excused with a classification outside the three buckets.

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

REVIEW: PASS
