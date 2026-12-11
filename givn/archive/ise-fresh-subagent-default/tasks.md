# Tasks: ise-fresh-subagent-default

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`, `givn/specs/verify-change/usecase.md`, and `givn/specs/fragments/fragment.md` (included by `create-change`).

All scenarios in this change are non-`@e2e`. No `@e2e` scenario is added or removed.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode `fail_on_skipped` in `tests/features_runner.rs`.
  - Single-scenario command: `GIVN_FEATURES=givn/changes/ise-fresh-subagent-default/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<title>'`.
  - `verify.command` and `verify.e2e_command` unchanged.

  **Strict-mode proof.** `GIVN_FEATURES=/tmp/ise-fresh-subagent-strict.MUgc7f cargo nextest run --locked --test features_runner -- 'strict-mode-probe.feature::The undefined step fails the run'` exited 100: 1 scenario failed, 1 step failed with `Step doesn't match any function`. The probe feature lived outside the repository and was removed; no baseline file changed.

## Batch: configured-guidance-rendering

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

**Design constraints (shared by the batch)**
- `src/cli/instructions.rs`: replace the `true`-only `FRESH_SUBAGENT_GUIDANCE` and bullet with `FRESH_SUBAGENT_FALSE_GUIDANCE`, `FRESH_SUBAGENT_TRUE_GUIDANCE`, and `FRESH_CONTEXT_HANDOVER`.
- `design` and `ise` always emit `- Fresh subagent default: `<true|false>``; the `Default rebuild` line and its sentence stay after that bullet, and the handover follows.
- `steps` always emits the bullet, the matching default sentence, and the handover, with no axes and no `Default rebuild` line.
- Update `tests/steps/serve_extended_rules_steps.rs` mirror constants and assertions; update the permanent `serve-extended-rules` true scenario with the default assertion.

- [x] **Scenario: The ise instruction reflects configured rebuild guidance and fresh subagent setting**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.
  - [x] COMMIT: `3b30822b96` -- Batch: configured-guidance-rendering

- [x] **Scenario: The ise instruction states the same-context default and the explicit request override when fresh_subagent is false**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.
  - [x] COMMIT: `3b30822b96` -- Batch: configured-guidance-rendering

- [x] **Scenario: The ise instruction states that a human request overrides a fresh-subagent default**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.
  - [x] COMMIT: `3b30822b96` -- Batch: configured-guidance-rendering

- [x] **Scenario: The steps instruction states the same-context default when fresh_subagent is false**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.
  - [x] COMMIT: `3b30822b96` -- Batch: configured-guidance-rendering

  Batch commit: `COMMIT: 3b30822b96 -- Batch: configured-guidance-rendering`

## Batch: ise-rebuild-context-and-vocabulary

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/fragments/fragment.md`, and `givn/specs/verify-change/usecase.md`.

**Design constraints (shared by the batch)**
- `assets/instructions/ise.md`: working-tree step 3 becomes `3. **Choose the rebuild context.**` with the default, explicit-request override, no-edit rule, handover, and requested-fresh-context fallback from design.md.
- `assets/ise.yaml.tmpl` and `src/config/ise.rs` `GUIDANCE_SCAFFOLD`: the `fresh_subagent` comment states the default, both directions of the human override, and the no-edit rule.
- `tests/steps/prose_consolidation_steps.rs`: replace the unconditional fresh-context step assertions with the context-choice, handover, and rebuild-subagent assertions.
- `tests/steps/instruction_integrity_steps.rs`: assert the default under `guidance.fresh_subagent`, the override without an edit, and the fallback.
- `tests/steps/workflow_enforcement_steps.rs`: classify review-subagent and rebuild-subagent matches separately; allow only `assets/instructions/review.md` for review and `assets/instructions/ise.md` for rebuild, and fail a third file.

- [x] **Scenario: The served ise sequence chooses the default rebuild context**

  Owning use case: `givn/specs/create-change/usecase.md`.
  - [x] COMMIT: `85f1604859` -- Batch: ise-rebuild-context-and-vocabulary

- [x] **Scenario: The served ise sequence hands only the Specification to a requested fresh subagent**

  Owning use case: `givn/specs/create-change/usecase.md`.
  - [x] COMMIT: `85f1604859` -- Batch: ise-rebuild-context-and-vocabulary

- [x] **Scenario: The served ise guidance names the rebuild subagent for an explicit request**

  Owning use case: `givn/specs/create-change/usecase.md`.
  - [x] COMMIT: `85f1604859` -- Batch: ise-rebuild-context-and-vocabulary

- [x] **Scenario: The ise instruction carries the rebuild execution obligation**

  Owning use case: `givn/specs/fragments/fragment.md`.
  - [x] COMMIT: `85f1604859` -- Batch: ise-rebuild-context-and-vocabulary

- [x] **Scenario: Guidance assets stop prescribing subagent orchestration**

  Owning use case: `givn/specs/verify-change/usecase.md`.
  - [x] COMMIT: `85f1604859` -- Batch: ise-rebuild-context-and-vocabulary

  Batch commit: `COMMIT: 85f1604859 -- Batch: ise-rebuild-context-and-vocabulary`

## Batch: rebuild-execution-record

Owning use case: `givn/specs/create-change/usecase.md`.

**Design constraints (shared by the batch)**
- `assets/instructions/design.md`: a rebuilding change records one `Rebuild execution` value following the configured rebuild-context default unless the human explicitly requests the other context; the request never edits `givn/ise.yaml`; it is not an axis and no gate reads it.
- `assets/instructions/design-review.md`: a rebuilding change without a `Rebuild execution` value is a finding; an edit to the configured fresh-context default for a one-off request is a finding.
- `assets/instructions/tasks.md` and `assets/instructions/review.md` keep their existing fresh-context start-task rule.
- `tests/steps/change_strategy_steps.rs`: update the design record assertions and add the override and design-review edit assertions.

- [x] **Scenario: The design guidance records the rebuild execution mode for every rebuild**

  Owning use case: `givn/specs/create-change/usecase.md`.
  - [x] COMMIT: `d325cc7ed6` -- Batch: rebuild-execution-record

- [x] **Scenario: The design guidance lets an explicit human request override the fresh-subagent default**

  Owning use case: `givn/specs/create-change/usecase.md`.
  - [x] COMMIT: `d325cc7ed6` -- Batch: rebuild-execution-record

- [x] **Scenario: The design-review guidance keeps a missing rebuild execution value a finding**

  Owning use case: `givn/specs/create-change/usecase.md`.
  - [x] COMMIT: `d325cc7ed6` -- Batch: rebuild-execution-record

  Batch commit: `COMMIT: d325cc7ed6 -- Batch: rebuild-execution-record`

## Batch: documentation

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`, and `givn/specs/verify-change/usecase.md`.

- [x] **Task: record the durable guidance documentation**

  Update `docs/ise.md`, `docs/reference.md`, `docs/glossary.md`, `docs/arc42/06-runtime-view.md`, `docs/arc42/08-crosscutting-concepts.md`, `docs/arc42/11-risks-and-technical-debt.md`, and the ADR-010 amendment to match design.md.

  Batch commit: `COMMIT: 020dca1ec0 -- Batch: documentation`
