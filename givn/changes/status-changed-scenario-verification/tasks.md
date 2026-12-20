# Tasks: status-changed-scenario-verification

Owning use case: `givn/specs/inspect-change-state/usecase.md`. The delta use-case
document lives at
`givn/changes/status-changed-scenario-verification/specs/inspect-change-state/usecase.md`
and archives to `givn/specs/inspect-change-state/usecase.md`.

This change modifies two existing delta scenarios and adds seven non-`@e2e`
delta scenarios in one behavior batch. The modified `@e2e` scenario keeps its
title and interaction inventory entry. The project's `givn/ise.yaml` resolves
`guidance.default_rebuild` to `false`, so this change records no `Rebuild
decision`, no rebuild axes, and no `givn ise clean`/`givn ise check --since`
evidence.

## Setup

- [x] **Task: prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode is `.fail_on_skipped()` in
    `tests/features_runner.rs`. An undefined or pending step fails the run.
  - `verify.command` and `verify.e2e_command` remain `./run-tests.sh --non-e2e`
    and `./run-tests.sh --e2e`.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/status-changed-scenario-verification/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "inspect-change-state/report-change-status.feature::Status reports changed-scenario verification block details for a current receipt"`.
  - Strict-mode proof (temporary probe outside the repository, removed
    afterwards):
    ```
    GIVN_FEATURES="$tmp/probe.feature" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
    Feature: Strict probe
      Scenario: Undefined step probe
       ✘  Given a phrase no step definition binds
          Step failed:
          Step doesn't match any function
    [Summary] 1 feature, 1 scenario (1 failed), 1 step (1 failed)
    exit status: 101
    ```
    The probe was removed and the delta baseline re-run at exit 0.

## Batch: status-changed-scenario-verification-output

Owning use case: `givn/specs/inspect-change-state/usecase.md`.
Scenario file: `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

**Design constraints shared by the batch**

- `src/state.rs` replaces the `String` verification projection with a typed state
  that reports pending before `tasks`, missing, unreadable, unavailable, current,
  documentation-only reuse with tested and current revisions, stale with reasons,
  and not applicable for no-behavior changes.
- `src/cli/status.rs` prints the `Changed-scenario verification:` block with
  `State:`, `Gates:`, optional `Detail:`, `Reasons:`, and `Run:` lines, and JSON
  carries `changed_scenario_verification` instead of the bare `verification`
  string.
- Status remains read-only: no verification runs and no artifact or receipt is
  mutated. Existing stage labels, archive output, and exit behavior stay
  unchanged.
- `docs/reference.md`, `docs/workflow.md`, `docs/arc42/06-runtime-view.md`, and
  `docs/glossary.md` document the block, states, phases, and JSON object.

- [x] **Scenario: Detail mode — active change with all required done (text)**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - The modified `@e2e` scenario asserts `changed-scenario verification state
    "missing"`, the block heading, and `Gates:  review, archive` while keeping
    the completion and no-readiness assertions.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario Outline: Status reports receipt freshness separately from artifact completion**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - Text and JSON rows report changed-scenario verification states `current`,
    `stale`, and `missing` separately from artifact completion.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario: Status reports changed-scenario verification as pending before tasks**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - A change before the `tasks` artifact reports `pending (first required in
    tasks)` with `Gates:  review, archive`.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario: Status reports changed-scenario verification block details for a current receipt**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - A current receipt reports `current (2 scenarios at ...)` with its revision
    and `Gates:  review, archive`.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario: Status reports documentation-only reuse with both revisions**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - A receipt reusable across a documentation-only commit reports
    `documentation-only reuse` with tested revision, current HEAD, and scenario
    count.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario: Status reports stale changed-scenario verification with reasons and rerun command**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - A stale receipt reports `stale`, a `Reasons:` section naming the stale
    reason, and the `givn check tasks --change done` rerun command.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario: Status reports an unreadable changed-scenario verification receipt**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - A malformed receipt reports `unreadable` with a `Detail:` line instead of
    collapsing into missing.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario: Status reports changed-scenario verification as not applicable for a no-behavior change**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - A no-behavior-change proposal with skipped specs reports `not applicable
    (Behavior change: none)` and `Gates:  none`.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output

- [x] **Scenario: Status reports changed-scenario verification as JSON details**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - JSON output carries `changed_scenario_verification` with `state`, `scenarios`,
    and `gates`, replacing the bare `verification` string.
  - Scenario file:
    `givn/changes/status-changed-scenario-verification/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 6e2ebc38fc43c2118cc42cb9c22675f207c13f30 -- Batch: status-changed-scenario-verification-output
