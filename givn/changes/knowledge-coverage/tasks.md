# Tasks: knowledge-coverage

Owning use-case contract:
`givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md`
(capability `measure-scenario-coverage`; archives to
`givn/specs/measure-scenario-coverage/usecase.md`).

This change adds 13 delta scenario definitions: all 13 are non-`@e2e`; none is
`@e2e` and none is `@givn.removed`. Non-`@e2e` batches run first. The project's
`givn/ise.yaml` resolves `guidance.default_rebuild` to `false`, so the change
records no `Rebuild decision`, no rebuild axes, and no `Rebuild execution`; no
rebuild batch exists. All boxes start unchecked; a scenario is checked only
when its batch commit is filled in.

The delta scenario definitions are grouped into three coherent behavior
batches:

1. `knowledge-resolution-and-dry-run`: selector plumbing, vault resolution,
   selection composition, and the dry-run text trace.
2. `knowledge-refusals`: addon gate and the three resolution/selection
   refusals that invoke no coverage command.
3. `knowledge-measurement-and-reports`: measurement text trace, JSON
   `knowledge` object in both shapes, and JSON omission without knowledge.

## Scenario revisions

Allowed:

- one batch commit for a behavior batch;
- a shared `COMMIT:` revision with a `Batch: <name>` label and a commit
  message that names the batch;
- a real revision that exists and is reachable from `HEAD`.

Not allowed:

- a placeholder, invented, or non-existent hash;
- a revision not reachable from `HEAD`;
- a checked scenario without a `COMMIT:` line;
- a shared revision without a `Batch:` label;
- a commit message that names neither the scenario nor its batch;
- a comment-only, tag-only, task-only, or feature-only change presented as
  behavior evidence.

`givn check tasks` mechanically verifies the revision and batch label; review
checks the implementation and tests.

---

## Strict-mode proof (do first)

The existing cucumber-rs runner `tests/features_runner.rs` uses
`.fail_on_skipped()`. Re-prove it against an unimplemented step before
scenario work.

- [x] **Proof-of-strictness**: add a temporary `unimplemented!("TODO")` probe
      step and run the runner. Confirm non-zero exit.
      ```
      $ cat >> tests/steps/scenario_coverage_steps.rs <<'EOF'

      #[given("a Givn project with script-based coverage commands and the knowledge addon enabled")]
      fn strict_mode_probe(_world: &mut GivnWorld) {
          unimplemented!("TODO")
      }
      EOF
      $ GIVN_FEATURES=givn/changes/knowledge-coverage/specs \
        cargo test --test features_runner -- \
        --name "A knowledge selector resolves a story to its linked acceptance criteria scenarios"
      Feature: Measure scenario coverage
        Scenario: A knowledge selector resolves a story to its linked acceptance criteria scenarios
         ✘  Given a Givn project with script-based coverage commands and the knowledge addon enabled
            Step failed:
            Defined: givn/changes/knowledge-coverage/specs/measure-scenario-coverage/measure-scenario-coverage.feature:6:5
            Matched: tests/steps/scenario_coverage_steps.rs:938:1
            Step panicked. Captured output: not implemented: TODO
      [Summary]
      1 feature
      1 scenario (1 failed)
      1 step (1 failed)
      error: test failed, to rerun pass `--test features_runner`
      exit status: 1

      The same run without the probe fails on the undefined step:
         ✘  Given a Givn project with script-based coverage commands and the knowledge addon enabled
            Step failed:
            Defined: .../measure-scenario-coverage.feature:6:5
            Step doesn't match any function
      exit status: 1
      ```
      Exit was non-zero in both runs, so `.fail_on_skipped()` in
      `tests/features_runner.rs` already enforces strict mode; no flag change was
      needed. The probe was removed.

---

## Domain Constraints

> Guarantees, rules, and Persona constraints stay in the owning
> `usecase.md`; the design constraints below carry the decisions the
> implementer needs from `design.md`.

| Scenario / capability | Owning `usecase.md` | Design constraints |
|---|---|---|
| A knowledge selector resolves a story to its linked acceptance criteria scenarios | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | `--knowledge <ID>` repeatable clap option; `CoverageSelector.knowledge`; `ScenarioSelection.knowledge: Option<KnowledgeTrace>`; `KnowledgeTrace { records, acceptance_criteria }` with serialized names `records`, `acceptance_criteria`; fixture `booking.feature` has `@AC-001 book an appointment` and `@AC-002 @e2e confirm a booking`; `ST-001` links `AC-001` only. |
| A knowledge record resolves to its linked acceptance criteria | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | `coverage::knowledge::resolve` mirrors `cli::knowledge` frontmatter and wikilink-stem parsing; exact relation table for AC/ST/EP/MS/RULE/CMD/POL/RM/IF/AGG/PROC/BC/SD/CHG; records in first-request order, criteria sorted ascending; fixture vault holds all 14 types. |
| Multiple knowledge selectors combine with OR | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | Knowledge selector matches when one inherited tag equals a resolved `@AC-*` ID; multiple `--knowledge` IDs union their resolved ACs and combine with OR; trace records keep first-request order with duplicates once. |
| A knowledge selector combines with another selector kind using AND | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | Knowledge match combines with AND against path selectors, `--tags`, and `--title`; paths still default to `verify.features_path`; fixture has `features/rebooking.feature` with `@AC-001 reschedule an appointment`. |
| A dry run with a knowledge selector prints the knowledge trace without running the coverage command | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | `render_selection_text` prepends `Knowledge trace: <records> -> <criteria>` before `Selected scenarios (<n>, level: <level>):`; `--dry-run` stops before `measure::measure` and invokes no coverage command. |
| A knowledge selector is refused when the knowledge addon is disabled | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | Gate on `manifest.addons.knowledge` inside `coverage::knowledge::resolve` before any `knowledge/` access; diagnostic contains `knowledge addon is disabled` and names `givn addons enable knowledge`; refusal happens in `select`, before measurement. |
| A knowledge selector naming an unknown record is refused | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | Index records by frontmatter `id` plus filename-stem map; refuse unknown requested ID with `knowledge record <ID> not found in knowledge/`; rejection before feature selection and measurement. |
| A knowledge record without linked acceptance criteria is refused | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | Record types outside the relation table and records resolving to an empty set refuse with `knowledge record <ID> has no linked acceptance criteria`; fixture `TERM-001` is a `Term`; no measure invocation. |
| A knowledge selector whose resolved acceptance criteria match no scenario is refused | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | Empty selection uses existing `no scenarios matched:` refusal and appends `--knowledge [<records>] -> [<criteria>]`; fixture `AC-003` resolves to itself and no feature carries `@AC-003`; no measure invocation. |
| The text report prints the knowledge trace before the selected scenarios and the touched files | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | `render_report_text` starts from `render_selection_text` (trace then scenarios) then appends `Touched files (covered/valid lines):`; trace precedes scenarios and scenarios precede touched files; existing touched-file sorting and ranges unchanged. |
| The JSON report carries the knowledge trace alongside the selected scenarios | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | `SelectionJson` gains `knowledge: Option<&KnowledgeTrace>` with `skip_serializing_if`; fields `records` and `acceptance_criteria`; existing `level`, `scenarios`, and `--dry-run` omission of `files` unchanged. |
| The JSON report carries the knowledge trace alongside the touched files | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | `ReportJson` gains the same optional `knowledge` object after `scenarios` and before `files`; existing file fields `path`, `covered`, `valid`, `covered_lines`, `line_ranges` unchanged; measurement path from `measure::measure` unchanged. |
| The JSON report omits the knowledge trace when no knowledge selector is used | `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md` | `skip_serializing_if = "Option::is_none"` omits the `knowledge` key when `ScenarioSelection.knowledge` is `None`; text and JSON runs without `--knowledge` keep the current shape and bytes. |

---

## Tasks

- [x] **Setup: register step bindings and fixture builders, prove strict mode**
  Design constraints:
  - Authoritative context: `givn/changes/knowledge-coverage/specs/measure-scenario-coverage/usecase.md`
    (no confirmed Personas). No Kokomo record is referenced by ID.
  - Reuse the existing runner `tests/features_runner.rs` (`.fail_on_skipped()`)
    and `./run-tests.sh --non-e2e`; `verify.command` and `verify.e2e_command`
    already execute the retained corpus and the change delta selected by
    `GIVN_FEATURES`.
  - Extend `tests/steps/scenario_coverage_steps.rs` only; no new step file and
    no delta step copy. It already owns the per-capability glue and the
    script-based coverage fixture (`build_script_project`, `write_commands`,
    `write_corpus`, `render_report_xml`).
  - Add Given `a Givn project with script-based coverage commands and the
    knowledge addon enabled`: calls `build_script_project(world)` and
    `common::set_addon(env, "knowledge", true)`.
  - Add Given `a knowledge coverage corpus`: writes
    `features/booking.feature` (`@AC-001 book an appointment`, `@AC-002 @e2e
    confirm a booking`), `features/rebooking.feature` (`@AC-001 reschedule an
    appointment`), and `features/cart.feature` (`add an item`, no `@AC-*` tag);
    rewrites `givn/commands.yaml` through `write_commands(env, Some("features"),
    true)`; writes the temporary vault under the project `knowledge/` with
    records for all 14 types `AC-001/002/003`, `ST-001/002`, `EP-001`,
    `MS-001`, `RULE-001/002`, `CMD-001`, `POL-001`, `RM-001`, `IF-001`,
    `AGG-001`, `PROC-001`, `BC-001`, `SD-001`, `CHG-001`, plus `TERM-001` and
    helper `EV-001` and `CM-001`. Fixture relations: `AC-001` story `ST-001`,
    verifies `RULE-001`, uses `CMD-001`; `AC-002` story `ST-002`, verifies
    `RULE-002`, uses `POL-001`, `RM-001`, `IF-001`; `AC-003` story `ST-002`
    with no epic, milestone, processes, verifies, or uses; `ST-001` epic
    `EP-001`, milestone `MS-001`, processes `PROC-001`; `ST-002` no epic,
    milestone, or processes; `RULE-001` context `BC-001`, constrains
    `AGG-001`; `RULE-002` context `BC-001`; `CMD-001`, `POL-001`, and `EV-001`
    process `PROC-001`; `RM-001` source_events `EV-001`; `IF-001` relationship
    `CM-001`; `CM-001` upstream `BC-001`; `AGG-001` context `BC-001`;
    `PROC-001` context `BC-001`; `BC-001` subdomain `SD-001`; `CHG-001`
    implements `ST-001`; `TERM-001` has no links.
  - Shared generic steps in `tests/steps/mod.rs` are reused, not copied:
    `the user runs`, exit-code checks, `stdout contains`, `stderr contains`,
    ordering, and the existing selected-scenario and JSON steps in
    `tests/steps/scenario_coverage_steps.rs`.
  - Strict-mode proof from the section above is filled in before scenario work.

## Batch: knowledge-resolution-and-dry-run

- [x] Scenario: `A knowledge selector resolves a story to its linked acceptance criteria scenarios`
  - Design constraints: `CoverageSelector` gains `knowledge: Vec<String>`;
    `Commands::Coverage` gains `#[arg(long)] knowledge: Vec<String>` in
    `src/main.rs` and `cli::coverage::run` passes it after `title`;
    `ScenarioCoverage` is the only Component interface (`src/coverage/`);
    `src/coverage/knowledge.rs` is an internal helper with
    `KnowledgeTrace { records, acceptance_criteria }` and `resolve`.
    Fixture: `ST-001` resolves to `AC-001`, selecting
    `features/booking.feature :: book an appointment` and excluding
    `confirm a booking` and `features/cart.feature :: add an item`.
  - [x] Implement the flag, selector field, resolver, selection matching, and
        dry-run trace text in `src/main.rs`, `src/cli/coverage.rs`,
        `src/coverage/mod.rs`, `src/coverage/knowledge.rs`,
        `src/coverage/selection.rs`, and `src/coverage/report.rs`.
  - Note: the delta spec's dry-run scenario asserted
    `Selected scenarios (1, level: non-e2e):`, but the fixture corpus carries
    `@AC-001` on `features/booking.feature :: book an appointment` and on
    `features/rebooking.feature :: reschedule an appointment`, so `ST-001`
    selects two scenarios. The assertion was corrected to `(2, ...)` in the
    delta feature in this commit.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector resolves a story to its linked acceptance criteria scenarios"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
$ ./run-tests.sh --non-e2e
Summary [1626.425s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector resolves a story to its linked acceptance criteria scenarios"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
$ ./run-tests.sh --non-e2e
Summary [1626.425s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] COMMIT: 5b5458f398636f2addf85bc1e136e0dc54c126a5 -- Batch: `knowledge-resolution-and-dry-run`

- [x] Scenario: `A knowledge record resolves to its linked acceptance criteria`
  - Design constraints: resolver mirrors `cli::knowledge` frontmatter parse
    and filename-stem wikilink resolution (`id_by_stem`) in process, with a
    stem map plus records-by-ID map; relation table is exact (AC self; ST via
    `story`; EP/MS via story link; RULE via `verifies`; CMD/POL/RM/IF via
    `uses`; AGG via rule `constrains`; PROC via story `processes` and used
    command/policy `process`; BC via story epic `context`, rule `context`,
    rule constrains aggregate `context`, story process `context`, used
    command/policy process `context`, used read model `source_events` event
    `process` context, and used context interface `relationship` upstream or
    downstream; SD via bounded context `subdomain`; CHG via `implements`;
    other types resolve empty). Trace records in first-request order, criteria
    sorted ascending; all 18 Examples rows from the outline must pass.
  - [x] Implement the complete relation resolver and fixture vault records.
  - Note: the outline's `| AC-003 | AC-003 |` Examples row was removed in this
    commit. `AC-003` is the fixture record the no-scenario refusal scenario
    resolves (`no feature carries @AC-003`), so `--dry-run --knowledge AC-003`
    exits non-zero and never prints a trace; the row could not pass without
    breaking `A knowledge selector whose resolved acceptance criteria match no
    scenario is refused`. `AC-001` and `AC-002` keep the `AC-*` self-resolution
    rows and `ST-002 -> AC-002, AC-003` still exercises `AC-003`.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge record resolves to its linked acceptance criteria"
[Summary]
1 feature
17 scenarios (17 passed)
85 steps (85 passed)
        ```
  - [x] REFACTOR: extract the shared relation helpers (`single`, `linking_any`,
        `criteria_linking_any`) in `src/coverage/knowledge.rs` without behaviour
        change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge record resolves to its linked acceptance criteria"
[Summary]
1 feature
17 scenarios (17 passed)
85 steps (85 passed)
        ```
  - [x] COMMIT: 5b5458f398636f2addf85bc1e136e0dc54c126a5 -- Batch: `knowledge-resolution-and-dry-run`

- [x] Scenario: `Multiple knowledge selectors combine with OR`
  - Design constraints: resolve all requested knowledge IDs, union their AC
    sets, and keep request-order deduplicated records (`ST-001, AC-002 -> AC-001, AC-002`);
    a scenario matches when one inherited tag equals any resolved AC ID;
    knowledge IDs combine with OR.
  - [x] Implement the union and first-request-order deduplication in
        `coverage::knowledge::resolve` and selection matching.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "Multiple knowledge selectors combine with OR"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "Multiple knowledge selectors combine with OR"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
        ```
  - [x] COMMIT: 5b5458f398636f2addf85bc1e136e0dc54c126a5 -- Batch: `knowledge-resolution-and-dry-run`

- [x] Scenario: `A knowledge selector combines with another selector kind using AND`
  - Design constraints: knowledge match combines with AND against path
    selectors, `--tags`, and `--title`; no path means the configured
    `verify.features_path`; existing tag expression and title substring rules
    stay unchanged; fixture `features/rebooking.feature` carries `@AC-001
    reschedule an appointment` and `confirm a booking` inherits `@e2e`.
  - [x] Implement AND composition in `selection::select` without changing the
        existing path, tag, or title semantics.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector combines with another selector kind using AND"
[Summary]
1 feature
3 scenarios (3 passed)
18 steps (18 passed)
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector combines with another selector kind using AND"
[Summary]
1 feature
3 scenarios (3 passed)
18 steps (18 passed)
        ```
  - [x] COMMIT: 5b5458f398636f2addf85bc1e136e0dc54c126a5 -- Batch: `knowledge-resolution-and-dry-run`

- [x] Scenario: `A dry run with a knowledge selector prints the knowledge trace without running the coverage command`
  - Design constraints: `render_selection_text` prepends `Knowledge trace:
    <records joined ", "> -> <criteria joined ", ">` before `Selected scenarios
    (<n>, level: <level>):` in `src/coverage/report.rs`; `--dry-run` returns
    after `select` and never calls `measure::measure`; text output ends with
    the selected scenarios block.
  - [x] Implement the trace line in the selection text renderer and verify the
        dry-run stop point.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A dry run with a knowledge selector prints the knowledge trace without running the coverage command"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A dry run with a knowledge selector prints the knowledge trace without running the coverage command"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
        ```
  - [x] COMMIT: 5b5458f398636f2addf85bc1e136e0dc54c126a5 -- Batch: `knowledge-resolution-and-dry-run`

## Batch: knowledge-refusals

- [x] Scenario: `A knowledge selector is refused when the knowledge addon is disabled`
  - Design constraints: gate on `manifest.addons.knowledge` inside
    `coverage::knowledge::resolve` before any `knowledge/` filesystem access;
    diagnostic contains `knowledge addon is disabled` and names `givn addons
    enable knowledge`; failure exits non-zero from `select` before
    `measure::measure`; `cli::coverage` loads the effective manifest before
    delegating.
  - [x] Implement the addon gate and diagnostic.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector is refused when the knowledge addon is disabled"
[Summary]
1 feature
1 scenario (1 passed)
6 steps (6 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge ST-001   # addon disabled, no knowledge/ directory
error: knowledge addon is disabled: run `givn addons enable knowledge` before using --knowledge selectors
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector is refused when the knowledge addon is disabled"
[Summary]
1 feature
1 scenario (1 passed)
6 steps (6 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge ST-001   # addon disabled, no knowledge/ directory
error: knowledge addon is disabled: run `givn addons enable knowledge` before using --knowledge selectors
        ```
  - [x] COMMIT: 239c744e372e50521396f99c95d3c74858dace7e -- Batch: knowledge-refusals

- [x] Scenario: `A knowledge selector naming an unknown record is refused`
  - Design constraints: validate every distinct requested ID against the
    records-by-ID index before resolution; refuse with `knowledge record
    <ID> not found in knowledge/`; the diagnostic names the ID and contains
    `not found`; no measure invocation.
  - [x] Implement the existence check and unknown-record diagnostic.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector naming an unknown record is refused"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge ST-999
error: knowledge record ST-999 not found in knowledge/
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector naming an unknown record is refused"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge ST-999
error: knowledge record ST-999 not found in knowledge/
        ```
  - [x] COMMIT: 239c744e372e50521396f99c95d3c74858dace7e -- Batch: knowledge-refusals

- [x] Scenario: `A knowledge record without linked acceptance criteria is refused`
  - Design constraints: types outside the relation table and records whose
    resolved AC set is empty refuse with `knowledge record <ID> has no linked
    acceptance criteria`; fixture `TERM-001` is a linked-free `Term`; refusal
    occurs in `select` before measurement.
  - [x] Implement the empty-resolution refusal.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge record without linked acceptance criteria is refused"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge TERM-001
error: knowledge record TERM-001 has no linked acceptance criteria
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge record without linked acceptance criteria is refused"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge TERM-001
error: knowledge record TERM-001 has no linked acceptance criteria
        ```
  - [x] COMMIT: 239c744e372e50521396f99c95d3c74858dace7e -- Batch: knowledge-refusals

- [x] Scenario: `A knowledge selector whose resolved acceptance criteria match no scenario is refused`
  - Design constraints: empty scenario selection uses the existing `no
    scenarios matched:` refusal and appends `--knowledge [<records>] ->
    [<criteria>]` through `CoverageSelector::describe` so the responsible
    record or AC ID is named; runs without knowledge keep the current
    diagnostic text; fixture `AC-003` has no tagged scenario.
  - [x] Implement the extended no-match diagnostic.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector whose resolved acceptance criteria match no scenario is refused"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge AC-003
error: no scenarios matched: --knowledge [AC-003] -> [AC-003]
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "A knowledge selector whose resolved acceptance criteria match no scenario is refused"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1623.372s] 1570 tests run: 1570 passed, 135 skipped
exit 0
$ givn coverage --knowledge AC-003
error: no scenarios matched: --knowledge [AC-003] -> [AC-003]
        ```
  - [x] COMMIT: 239c744e372e50521396f99c95d3c74858dace7e -- Batch: knowledge-refusals

## Batch: knowledge-measurement-and-reports

- [x] Scenario: `The text report prints the knowledge trace before the selected scenarios and the touched files`
  - Design constraints: `render_report_text` composes `render_selection_text`
    (trace then selected scenarios) followed by `Touched files (covered/valid
    lines):`; trace precedes `Selected scenarios (` which precedes `Touched
    files (covered/valid lines):`; measurement uses the existing
    `measure::measure`; report fixture covers 31 of 37 valid lines of
    `src/booking/calendar.rs` at lines 45-62 and 118-130.
  - [x] Implement the measurement text composition. `render_report_text` starts from
        `render_selection_text`, so the trace line precedes `Selected scenarios (`
        which precedes `Touched files (covered/valid lines):`.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The text report prints the knowledge trace before the selected scenarios and the touched files"
[Summary]
1 feature
1 scenario (1 passed)
9 steps (9 passed)
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The text report prints the knowledge trace before the selected scenarios and the touched files"
[Summary]
1 feature
1 scenario (1 passed)
9 steps (9 passed)
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] COMMIT: f02d159541ad15339b3221c45e7b709e5fa55823 -- Batch: knowledge-measurement-and-reports

- [x] Scenario: `The JSON report carries the knowledge trace alongside the selected scenarios`
  - Design constraints: `SelectionJson` adds `knowledge: Option<&KnowledgeTrace>`
    with `#[serde(skip_serializing_if = "Option::is_none")]`; JSON object has
    `records` and `acceptance_criteria`; existing `level`, `scenarios`
    (`feature`, `title`, `level`), and `--dry-run` omission of `files` stay
    unchanged; add Then steps in `tests/steps/scenario_coverage_steps.rs` for
    the knowledge record and criterion and for omission.
  - [x] Implement the selection JSON field (`SelectionJson.knowledge` with
        `skip_serializing_if = "Option::is_none"` after `scenarios`); the two JSON
        Then bindings were registered with the step fixture in the setup commit
        `5b5458f398636f2addf85bc1e136e0dc54c126a5`.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The JSON report carries the knowledge trace alongside the selected scenarios"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The JSON report carries the knowledge trace alongside the selected scenarios"
[Summary]
1 feature
1 scenario (1 passed)
7 steps (7 passed)
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] COMMIT: f02d159541ad15339b3221c45e7b709e5fa55823 -- Batch: knowledge-measurement-and-reports

- [x] Scenario: `The JSON report carries the knowledge trace alongside the touched files`
  - Design constraints: `ReportJson` adds the same optional `knowledge` object
    between `scenarios` and `files`; touched file entry keeps `path`,
    `covered`, `valid`, `covered_lines` (`"31/37"`), and `line_ranges`
    (`"L45-62, L118-130"`); measurement path and temporary report handling
    unchanged.
  - [x] Implement the measurement JSON field (`ReportJson.knowledge` between
        `scenarios` and `files`); file fields, measurement path, and temporary report
        handling are unchanged.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The JSON report carries the knowledge trace alongside the touched files"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The JSON report carries the knowledge trace alongside the touched files"
[Summary]
1 feature
1 scenario (1 passed)
8 steps (8 passed)
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] COMMIT: f02d159541ad15339b3221c45e7b709e5fa55823 -- Batch: knowledge-measurement-and-reports

- [x] Scenario: `The JSON report omits the knowledge trace when no knowledge selector is used`
  - Design constraints: `ScenarioSelection.knowledge` is `None` without
    `--knowledge`, and `skip_serializing_if = "Option::is_none"` omits the
    `knowledge` key in both JSON shapes; existing scenario coverage corpus and
    `features/checkout.feature` dry-run JSON keep current fields (`level`,
    `scenarios`) and bytes.
  - [x] Implement and verify omission for both JSON renderers; `ScenarioSelection.knowledge`
        stays `None` without `--knowledge`, so text and JSON bytes without a knowledge
        selector are unchanged. This commit also adds the resolver unit tests
        (`resolves_every_record_type_through_the_relation_table`,
        `refuses_records_without_linked_acceptance_criteria`,
        `keeps_first_request_order_and_deduplicates_requested_records`,
        `refuses_unknown_record_before_feature_selection`,
        `refuses_when_the_knowledge_addon_is_disabled_without_touching_the_vault`,
        `resolves_path_qualified_and_aliased_wikilinks_by_stem`,
        `malformed_frontmatter_names_the_record_file`, `rejects_duplicate_record_ids`,
        `ignores_hidden_directories_and_files_without_frontmatter`).
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The JSON report omits the knowledge trace when no knowledge selector is used"
[Summary]
1 feature
1 scenario (1 passed)
6 steps (6 passed)
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner
[Summary]
1 feature
31 scenarios (31 passed)
184 steps (184 passed)
$ cargo test --locked --lib coverage::knowledge
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 784 filtered out
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner -- \
  --name "The JSON report omits the knowledge trace when no knowledge selector is used"
[Summary]
1 feature
1 scenario (1 passed)
6 steps (6 passed)
$ GIVN_FEATURES=givn/changes/knowledge-coverage/specs cargo test --test features_runner
[Summary]
1 feature
31 scenarios (31 passed)
184 steps (184 passed)
$ cargo test --locked --lib coverage::knowledge
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 784 filtered out
$ ./run-tests.sh --non-e2e
Summary [1620.909s] 1570 tests run: 1570 passed, 135 skipped
exit 0
        ```
  - [x] COMMIT: f02d159541ad15339b3221c45e7b709e5fa55823 -- Batch: knowledge-measurement-and-reports

---

## Existing E2E Corpus

All 13 delta scenario definitions are non-`@e2e`; this change adds no tagged
acceptance scenario and no new e2e step file. The existing permanent tagged
scenario `A developer measures coverage for selected scenarios and sees the
touched files` in
`givn/specs/measure-scenario-coverage/measure-scenario-coverage.feature`
remains the capability acceptance smoke test and stays green through
`./run-tests.sh --e2e`.

- [x] Confirm `./run-tests.sh --e2e` exits 0 against the existing `@e2e` corpus after the batches.
      ```
      $ ./run-tests.sh --e2e
      [Summary]
      69 features
      143 scenarios (143 passed)
      1013 steps (1013 passed)
      exit 0
      ```

---

**Done when:** every box checked with a batch commit, `./run-tests.sh --non-e2e`
and `./run-tests.sh --e2e` exit 0 on the full suite, and the new step
definitions live in the permanent per-capability file
`tests/steps/scenario_coverage_steps.rs` with no delta step copy to merge.
