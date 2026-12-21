# Tasks: embed-test-quality-rules

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`; the
`instruction-integrity` capability lives in the included support fragment
`givn/specs/fragments/fragment.md`.

This change adds five non-`@e2e` delta scenarios in
`givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature`.
The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`, so
this change records no `Rebuild decision`, no rebuild axes, and no
`givn ise clean`/`givn ise check --since` evidence.

## Setup

- [x] **Task: prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode is `.fail_on_skipped()` in
    `tests/features_runner.rs`. An undefined or pending step fails the run.
  - `verify.command` and `verify.e2e_command` remain `./run-tests.sh --non-e2e`
    and `./run-tests.sh --e2e`.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/embed-test-quality-rules/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "fragments/instruction-integrity.feature::Specs guidance keeps scenarios domain-level and reuses step phrases"`.
  - Strict-mode proof (temporary probe outside the repository, removed
    afterwards):
    ```
    GIVN_FEATURES="$tmp" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
    Feature: Strict probe
      Scenario: Undefined step probe
       ✘  Given a phrase no step definition binds
          Step failed:
          Step doesn't match any function
    [Summary] 1 feature, 1 scenario (1 failed), 1 step (1 failed)
    exit status: 101
    ```
    The probe was removed and the delta baseline re-run was not needed before
    implementation because the change adds no production code.

## Batch: test-suite-guidance

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`; capability
`instruction-integrity` in `givn/specs/fragments/fragment.md`.
Scenario file: `givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature`.

**Design constraints shared by the batch**

- Seven assets carry the exact text from `design.md`: `specs.md`, `design.md`,
  `design-review.md`, `tasks.md`, `steps.md`, `steps-python.md`, and
  `review.md`.
- `tests/steps/instruction_integrity_steps.rs` adds the `shipped "<id>"
  guidance` loader, `test_suite_guidance` accessor, and per-rule assertions;
  all new step bodies are real assertions, never empty or no-op.
- `tests/steps/template_conditional_rendering_steps.rs`: narrow
  `served_review_instruction_omits_outline` to check the addon-specific
  `## Advisory outline evidence` heading instead of the bare word `outline`,
  because the review guidance now names Gherkin Scenario Outlines.
- The batch commit includes the seven asset edits, both test-file updates, and
  the delta feature with `@wip` removed; the first delta run fails on missing
  guidance markers (assertion RED) before the asset edits.
- The shared step module rule is additive to the existing one-file-per-
  capability rule; existing instruction-integrity and prose-consolidation
  assertions stay unchanged.

- [x] **Scenario: Specs guidance keeps scenarios domain-level and reuses step phrases**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/specs.md`: extend the observable-behaviour bullet with
    response-field paths, JSON schema keys or literals, raw CLI flag lists,
    stdout or exit-code mechanics, and private helper names.
  - `assets/instructions/specs.md`: add `Reuse before adding a step phrase` and
    the data-only no-second-scenario sentence after the existing Scenario
    Outline rule.
  - Step assertions check each new marker in the shipped `specs` asset.
  - Scenario file:
    `givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `a9fc279c731714a3ca2eaa9bfdf57028f27a8e6e` -- Batch: test-suite-guidance

- [x] **Scenario: Design guidance requires a capable runner and a minimal classic unit-test surface**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/design.md`: add `## Test suite shape and the classic
    unit-test boundary` after `## Executable-spec invariant` with runner
    capability, shared module, classic unit-test boundary, and no-duplication
    bullets from `design.md`.
  - Step assertions check Scenario Outline/Examples, Background, data tables,
    shared step definitions, strict failure, the shared step module, and the
    named production-path limit.
  - Scenario file:
    `givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `a9fc279c731714a3ca2eaa9bfdf57028f27a8e6e` -- Batch: test-suite-guidance

- [x] **Scenario: Design-review guidance rejects an under-capable test suite**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/design-review.md`: add the `Test-suite shape` required
    branch after `Testability` covering runner capability gaps, classic unit
    tests duplicating Cucumber-observable behavior, copied common bindings, and
    scenario-per-data-variant plans.
  - Step assertions check every rejection clause in the shipped `design-review`
    asset.
  - Scenario file:
    `givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `a9fc279c731714a3ca2eaa9bfdf57028f27a8e6e` -- Batch: test-suite-guidance

- [x] **Scenario: Tasks and step guidance require shared literal bindings and outline data variants**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/tasks.md`: add the shared step module setup bullet
    and `## Rule: test-suite shape` with literal bindings, Scenario Outline for
    data-only variants, and design-approved classic unit-test rules.
  - `assets/instructions/steps.md`: extend `## Step reuse` with literal
    bindings, the shared step module beside capability files, and thin step
    bodies.
  - `assets/instructions/steps-python.md`: add literal decorator phrases and
    shared-module loading bullets.
  - Step assertions check each new marker across the three shipped assets.
  - Scenario file:
    `givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `a9fc279c731714a3ca2eaa9bfdf57028f27a8e6e` -- Batch: test-suite-guidance

- [x] **Scenario: Review guidance requires proven runner capabilities and justified classic unit tests**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/review.md`: extend `## Coverage` with the distinct
    Cucumber-unreachable production-path rule and finding classification, and
    add the runner-capability/no-duplicate sign-off bullet.
  - Step assertions check the coverage finding, the production-path limit, the
    proven runner capabilities, and the no-duplicate/no-dead-bindings sign-off.
  - Scenario file:
    `givn/changes/embed-test-quality-rules/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `a9fc279c731714a3ca2eaa9bfdf57028f27a8e6e` -- Batch: test-suite-guidance

  Batch commit: `COMMIT: a9fc279c731714a3ca2eaa9bfdf57028f27a8e6e -- Batch: test-suite-guidance`

## Batch: documentation

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

- [x] **Task: record the durable glossary and changelog evidence**

  **Design constraints**
  - `docs/glossary.md`: add `Classic unit test` and `Shared step module`
    definitions and mention the shared module in `Step definition`.
  - `CHANGELOG.md`: add the measured feature bullet under `[Unreleased]` using
    the draft from the planning document, including the one-trial caveat.
  - No arc42 chapter needs an edit; `arc42.md` records all rows No.

  Batch commit: `COMMIT: 602f66029bbaca39c47d9aa2b5809d86d29d06a1 -- Batch: documentation`
