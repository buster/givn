# Tasks: cobertura-empty-lines

Behavior batch. Non-@e2e first, then @e2e. One commit may serve the scenario
in the batch.

Legend: an unchecked box is pending · `[x]` done only when the batch commit is filled in.
Check boxes immediately after each batch; tasks.md must always reflect true state.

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

The existing component runner is already strict: `tests/features_runner.rs`
uses cucumber-rs `.fail_on_skipped()` and exits non-zero when failed or skipped
scenarios exist. Proof with an undefined step:

```
$ GIVN_FEATURES=/tmp/strict-probe cargo test --locked --test features_runner
Feature: Strict mode probe
  Scenario: Undefined step fails
   ✘  Given an undefined strict mode probe step
      Step failed:
      Defined: tmp/strict-probe/probe.feature:4:5
      Step doesn't match any function
[Summary]
1 feature
1 scenario (1 failed)
1 step (1 failed)
error: test failed, to rerun pass `--test features_runner`
exit status: 1
```

The new Given step is bound in the real fixture implementation; no empty step
body is used.

---

## Tasks

## Domain Constraints

| Scenario / capability | Owning `usecase.md` | Design constraints |
|---|---|---|
| A Cobertura report with a class without executable lines still lists the other touched files (`measure-scenario-coverage`) | `givn/specs/measure-scenario-coverage/usecase.md` | `src/cobertura.rs` deserializes empty `<lines>`, `<classes>`, and `<packages>` collections as empty; `CoberturaReport.file_lines` and `file_line_hits` omit the empty class; the CLI report lists only non-empty touched files with their existing line ranges. |

- [x] Set up step definitions and runner strict-mode baseline. The component
      runner is `./run-tests.sh --non-e2e` via `tests/features_runner.rs`
      (cucumber-rs `.fail_on_skipped()`); the delta step lives in
      `tests/steps/scenario_coverage_steps.rs`; the not-implemented stub is
      `unimplemented!()`.
      - [x] Add the new Given fixture binding in
            `tests/steps/scenario_coverage_steps.rs` and confirm the scenario
            fails in RED before production code.
            RED output: `Then the command exits 0` failed with
            `expected exit 0, got Some(1): stderr=error: invalid coverage output:
            non-e2e Cobertura report ... failed to parse Cobertura XML: ...`.

## Batch 1: cobertura-empty-lines (non-@e2e)

- [x] Scenario: `A Cobertura report with a class without executable lines still lists the other touched files`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - In `src/cobertura.rs` add `#[serde(default)]` plus `Default` derives for `CoberturaLines`, `CoberturaClasses`, and `CoberturaPackage` collection fields: `CoberturaLines.line`, `CoberturaClasses.class`, `CoberturaPackage.classes`, and `CoberturaClass.lines`.
    - Add classic parser unit tests in `src/cobertura.rs` for a report with one normal class and one empty `<lines>` class, verifying `file_lines` and `file_line_hits` exclude the empty class, and for empty `<classes>` and `<packages>` containers.
    - In `tests/steps/scenario_coverage_steps.rs` add `empty_report_classes` to `ScenarioCoverageState`, render each as `<class filename="..."><lines></lines></class>` in `render_report_xml`, and bind the Given step `the coverage report contains a class "<path>" without executable lines`.
    - Keep the new scenario `@givn.added @wip` until the batch passes, then remove `@wip`.
  - Files created/modified: `src/cobertura.rs`, `tests/steps/scenario_coverage_steps.rs`, `givn/changes/cobertura-empty-lines/specs/measure-scenario-coverage/measure-scenario-coverage.feature`.
  - [x] Implement the scenario and its tests in the order design.md describes. Run the relevant scenario. Must pass.
        ```
        $ GIVN_FEATURES=givn/changes/cobertura-empty-lines/specs \
          cargo test --locked --test features_runner -- \
          --name "A Cobertura report with a class without executable lines still lists the other touched files"
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        `cargo fmt --all`, `cargo clippy --locked --all-targets -- -D warnings`,
        and `cargo test --locked --lib cobertura` (21 passed) are clean.
  - [x] COMMIT: 84788ec09faf571e803a66397890b76ee2453b9b -- Batch: `cobertura-empty-lines`

---

## Batch 2: cobertura-validation-hardening (non-@e2e)

- [x] Scenario: `A Cobertura report without per-file line data is refused`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - In `src/cobertura.rs::validate`, when `lines_valid > 0` and `file_line_hits.is_empty()`, return an error naming the missing per-file line data (`per-file line data`); keep the zero-lines error for `lines_valid == 0`.
    - Add classic unit test `validate_rejects_aggregate_only_report_without_file_line_data`.
    - In `tests/steps/scenario_coverage_steps.rs` bind the Given step `the coverage report has counters but no per-file line data` writing aggregate-only fixture templates.
    - Update positive-counter Cobertura fixtures in `tests/steps/` and `e2e/tests/steps/` that used `<packages />` to include a per-file class and line; keep zero-line failure fixtures unchanged.
  - Files created/modified: `src/cobertura.rs`, `tests/steps/scenario_coverage_steps.rs`, `src/cli/coverage_gate.rs`, `tests/steps/` and `e2e/tests/steps/` Cobertura fixtures, delta spec.
  - [x] Implement the scenario and its tests in the order design.md describes. Run the relevant scenarios. Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: c7bc8c3ce4e81fc2ebdd523a67a7ad3476aefca9 -- Batch: `cobertura-validation-hardening`
