# Tasks: status-visual-approval

Owning use case: `givn/specs/inspect-change-state/usecase.md`. The delta use-case
document lives at
`givn/changes/status-visual-approval/specs/inspect-change-state/usecase.md` and
archives to `givn/specs/inspect-change-state/usecase.md`.

This change adds six non-`@e2e` delta scenarios in one behavior batch. The
permanent `@e2e` scenario `Detail mode — active change with all required done
(text)` remains the interaction evidence; no `@e2e` tag or scenario title moves.
The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`, so
this change records no `Rebuild decision`, no rebuild axes, and no
`givn ise clean`/`givn ise check --since` evidence.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode is `.fail_on_skipped()` in
    `tests/features_runner.rs`. An undefined or pending step fails the run.
  - `verify.command` and `verify.e2e_command` remain `./run-tests.sh --non-e2e`
    and `./run-tests.sh --e2e`.
  - No new step definition is added; the delta scenarios reuse bindings in
    `tests/steps/mod.rs`, `tests/steps/run_command_steps.rs`,
    `tests/steps/user_interface_declaration_steps.rs`, and
    `tests/steps/visual_approval_steps.rs`.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/status-visual-approval/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "inspect-change-state/report-change-status.feature::Status reports the effective visual approval policy"`.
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

## Batch: status-visual-approval-output

Owning use case: `givn/specs/inspect-change-state/usecase.md`.
Scenario file: `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.

**Design constraints shared by the batch**

- `src/cli/status.rs` imports the existing `VisualApprovalPolicy` reader and
  resolves the effective policy with `VisualApprovalPolicy::load(&project_root)`
  for project-wide views and `VisualApprovalPolicy::effective_for_change` for
  named active and archived changes; a lock without the field and a missing
  configuration file resolve `optional`.
- Text views print `Visual approval: required|optional` immediately after the
  existing `User interfaces:` line in the same shared reporter. JSON views add
  top-level `"visual_approval": "required"|"optional"` to the no-change, active
  list, single-active auto-detail, active detail, and archived payloads.
- Status remains read-only: no verification runs and no config, lock, artifact,
  or receipt is mutated. Existing status lines, ordering, exit codes, and
  legacy-path stderr reporting stay unchanged.
- `docs/reference.md`, `assets/config.yaml.tmpl`, and
  `docs/arc42/06-runtime-view.md` §6.5 document that status reports the effective
  policy and the frozen policy for a named change.
- No new `@e2e` scenario, step definition, dependency, or Component interface
  is introduced.

- [x] **Scenario Outline: Status reports the effective visual approval policy**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - Project-wide `givn status` and `givn status --json` report the current
    project `visual-approval` value as `Visual approval: required|optional` and
    top-level `"visual_approval": "required"|"optional"`.
  - The unchanged no-change status payload and exit status stay intact.
  - Scenario file:
    `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 27c152c0337c6294f67bc7f05e5609b954145f59 -- Batch: status-visual-approval-output

- [x] **Scenario: Status reports optional approval when the configuration file is absent**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - `VisualApprovalPolicy::load` returns `optional` when `givn/config.yaml` is
    absent; status prints `Visual approval: optional` without a new error path.
  - Status still exits 0 and keeps the existing legacy-interface advisory
    behavior unchanged.
  - Scenario file:
    `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 27c152c0337c6294f67bc7f05e5609b954145f59 -- Batch: status-visual-approval-output

- [x] **Scenario Outline: Status reports the frozen visual approval policy for an active change**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - A named active change resolves its policy through
    `VisualApprovalPolicy::effective_for_change(&change_dir)`, which reads
    `config-lock.yaml`; a later project config edit does not change the report.
  - Both text detail and `--json` detail carry the frozen value; the existing
    `User interfaces:` line remains beside the new text line.
  - Scenario file:
    `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 27c152c0337c6294f67bc7f05e5609b954145f59 -- Batch: status-visual-approval-output

- [x] **Scenario Outline: Status reports the effective visual approval policy in the active change list**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - With multiple active changes, `givn status` and `givn status --json` report
    the current project policy in the list payload; both views include the
    policy field/line.
  - The active change list output and existing status summary lines stay
    unchanged.
  - Scenario file:
    `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 27c152c0337c6294f67bc7f05e5609b954145f59 -- Batch: status-visual-approval-output

- [x] **Scenario Outline: Status reports the effective visual approval policy for a single active change**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - With exactly one active change and no `--change`, the existing auto-detail
    text path prints the policy line and the auto-detail JSON payload carries
    top-level `visual_approval`.
  - The single-active auto-detail behavior and existing output remain
    unchanged.
  - Scenario file:
    `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 27c152c0337c6294f67bc7f05e5609b954145f59 -- Batch: status-visual-approval-output

- [x] **Scenario Outline: Status reports the effective visual approval policy for an archived change**

  Owning use case: `givn/specs/inspect-change-state/usecase.md`.

  **Design constraints**
  - The archived change branch resolves the policy through
    `VisualApprovalPolicy::effective_for_change(&archived_dir)`; an archived
    change without a lock policy resolves `optional`.
  - The archived detail text output prints `Visual approval: optional`; the
    archived JSON branch carries `visual_approval` through the same helper.
  - Scenario file:
    `givn/changes/status-visual-approval/specs/inspect-change-state/report-change-status.feature`.

  - [x] COMMIT: 27c152c0337c6294f67bc7f05e5609b954145f59 -- Batch: status-visual-approval-output

---

**Done when:** every box is checked with the batch commit, both
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full suite,
and the merged step definitions cover every delta phrase.
