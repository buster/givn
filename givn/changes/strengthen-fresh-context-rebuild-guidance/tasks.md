# Tasks: strengthen-fresh-context-rebuild-guidance

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`, and the `givn/specs/fragments/fragment.md` capability included by `create-change`.

All scenarios in this change are non-`@e2e`. No `@e2e` scenario is added or removed.

## Setup

- [x] **Batch: runner-and-strict-mode** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode `fail_on_skipped` in `tests/features_runner.rs`.
  - Single-scenario command: `GIVN_FEATURES=givn/changes/strengthen-fresh-context-rebuild-guidance/specs cargo nextest run --locked --test features_runner -- '<usecase>/<capability>.feature::<title>'`.
  - `verify.command` and `verify.e2e_command` unchanged.

  Work: re-prove strict mode with one undefined step outside the repository and restore the baseline.

  **Strict-mode proof.** `GIVN_FEATURES=/tmp/opencode/strict-mode-probe/strict-mode-probe.feature cargo nextest run --locked --test features_runner -- 'strict-mode-probe.feature::The undefined step fails the run'` exited 100: 1 scenario failed, 1 step failed with `Step doesn't match any function`. The probe feature lives outside the repository; no baseline file changed.

- [x] COMMIT: `6ccfd38b` -- Batch: runner-and-strict-mode

## Batch: rebuild-sequence-step

Owning use case: `givn/specs/create-change/usecase.md`.

**Design constraints (shared by the batch)**
- `assets/instructions/ise.md`, `## The working-tree rebuild`: insert `3. **Start the fresh context.**` before the rebuild step with the handover list (change id, Specification paths, test commands, reference to `givn instructions ise`), the exclusions (deleted code, previous-implementation design notes, producing conversation), and the `Rebuild execution: same context` fallback with the reason. Renumber the old steps 3 to 6 as 4 to 7 with unchanged text.
- Guidance assets name `fresh context`, never `subagent`.
- `FRESH_SUBAGENT_GUIDANCE` in `src/cli/instructions.rs` carries the same handover, exclusions, and fallback; its doc comment becomes `/// The fresh-context rebuild instruction.`
- The mirror constant in `tests/steps/serve_extended_rules_steps.rs` is updated to the same rendered text.

- [x] **Scenario: The served ise sequence starts the rebuild in a fresh context** (`givn/specs/create-change/usecase.md`)

  **Design constraints**
  - Assert the fresh-context step before the rebuild step, the three received inputs, the three exclusions, and the `same context` fallback.
  - Step file `tests/steps/prose_consolidation_steps.rs`.
  - [x] COMMIT: `6ccfd38b` -- Batch: rebuild-sequence-step

- [x] **Scenario: The served ise guidance names no subagent for the rebuild** (`givn/specs/create-change/usecase.md`)

  **Design constraints**
  - Assert the served `ise` text contains no `subagent` and names the fresh context as the place the rebuild runs.
  - Step file `tests/steps/prose_consolidation_steps.rs`.
  - [x] COMMIT: `6ccfd38b` -- Batch: rebuild-sequence-step

- [x] **Scenario: The configured guidance names the fresh-context handover and the same-context fallback** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Fixture sets `fresh_subagent: true`; request `givn instructions ise`; assert the received inputs, the exclusions, and the `same context` fallback in the served paragraph.
  - Step file `tests/steps/serve_extended_rules_steps.rs`.
  - [x] COMMIT: `6ccfd38b` -- Batch: rebuild-sequence-step

  Batch commit: `COMMIT: 6ccfd38b -- Batch: rebuild-sequence-step`

## Batch: rebuild-execution-record

Owning use case: `givn/specs/create-change/usecase.md`.

**Design constraints (shared by the batch)**
- `assets/instructions/design.md`, `### Ise rebuild decision in the Decisions ledger`: a rebuilding change whose served guidance requires a fresh context records one `Rebuild execution` value of `fresh context` or `same context` with the reason, beside the three axis lines; it is not a rebuild axis and no gate reads it.
- `assets/instructions/design-review.md`: a rebuilding change without the value while the guidance requires it is a finding.
- `assets/instructions/review.md`, `## Ise rebuild decision and Rebuild finding`: a `fresh context` claim without a fresh-context start task is a finding.
- `assets/instructions/tasks.md`: a `{{#if addons.ise}}` section states that a `Rebuild execution: fresh context` design starts the rebuild batch with the fresh context and the handover rule from `givn instructions ise`.
- `givn/specs/fragments/fragment.md`: the obligation list gains the execution obligation; the six existing names keep their wording.

- [x] **Scenario: The design guidance records the rebuild execution mode when a fresh context is required** (`givn/specs/create-change/usecase.md`)

  **Design constraints**
  - Assert the conditional `Rebuild execution` requirement, both allowed values, the reason requirement for `same context`, and the not-an-axis statement.
  - Step file `tests/steps/change_strategy_steps.rs`, reusing `request_change_guidance(env, "design")`.
  - [x] COMMIT: `e493b292` -- Batch: rebuild-execution-record

- [x] **Scenario: The design-review guidance keeps a missing rebuild execution value a finding** (`givn/specs/create-change/usecase.md`)

  **Design constraints**
  - Request `design-review`; assert the finding rule for a missing value while the guidance requires a fresh context.
  - Step file `tests/steps/change_strategy_steps.rs`.
  - [x] COMMIT: `e493b292` -- Batch: rebuild-execution-record

- [x] **Scenario: The review guidance keeps a fresh-context claim without a start task a finding** (`givn/specs/create-change/usecase.md`)

  **Design constraints**
  - Request `review`; assert the finding rule for a `fresh context` claim without a start task.
  - Step file `tests/steps/change_strategy_steps.rs`.
  - [x] COMMIT: `e493b292` -- Batch: rebuild-execution-record

- [x] **Scenario: The ise instruction carries the rebuild execution obligation** (`givn/specs/fragments/fragment.md`)

  **Design constraints**
  - Assert the served `ise` names the fresh-context step and the `same context` fallback while still naming Specification completeness and the two-layer test boundary.
  - Step file `tests/steps/instruction_integrity_steps.rs`.
  - [x] COMMIT: `e493b292` -- Batch: rebuild-execution-record

  Batch commit: `COMMIT: e493b292 -- Batch: rebuild-execution-record`

## Batch: documentation

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`.

**Design constraints**
- `docs/ise.md`: a `Rebuild execution` section with both values, the handover list, the exclusions, the fallback, and the statement that no gate reads it.
- `docs/reference.md`: the design-guidance reference names the conditional value and the two findings.
- `docs/glossary.md` already carries `Rebuild execution` from the arc42 artifact; only user docs remain.

- [x] **Task: document the rebuild execution mode**

  Update `docs/ise.md` and `docs/reference.md`.

  Batch commit: `COMMIT: 09bd9625 -- Batch: documentation`
