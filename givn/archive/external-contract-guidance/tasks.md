# Tasks: external-contract-guidance

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`; the
`instruction-integrity` capability lives in the included support fragment
`givn/specs/fragments/fragment.md`.

This change adds five non-`@e2e` delta scenarios in
`givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`.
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
    `GIVN_FEATURES="$PWD/givn/changes/external-contract-guidance/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "fragments/instruction-integrity.feature::Design guidance requires authoritative external contracts and schema-enforcing test doubles"`.
  - Strict-mode proof (temporary probe outside the repository, removed
    afterwards):
    ```
    $ GIVN_FEATURES="$tmp" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --tags 'not @e2e and not @givn.removed'
    Feature: Strict probe
      Scenario: Undefined step probe
       ✘  Given a phrase no step definition binds
          Step failed:
          Defined: tmp/tmp.VVBvNc5QaL/probe.feature:3:5
          Step doesn't match any function
    [Summary] 1 feature, 1 scenario (1 failed), 1 step (1 failed)
    exit status: 1
    ```
    The probe was removed and the delta baseline re-run was not needed before
    implementation because the change adds no production code.

## Batch: external-contract-guidance

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`; capability
`instruction-integrity` in `givn/specs/fragments/fragment.md`.
Scenario file: `givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`.

**Design constraints shared by the batch**

- Four instruction assets carry the exact text from `design.md`: `design.md`,
  `design-review.md`, `challenge.md`, and `review.md` under
  `assets/instructions/`.
- `assets/templates/design.md` gains the five-column external contracts table.
- `tests/steps/instruction_integrity_steps.rs` adds the CLI-backed
  external-contract guidance loader and per-rule assertions; all new step
  bodies are real assertions, never empty or no-op.
- The batch commit includes the five asset edits, the test-file update, and the
  delta feature with `@wip` removed; the first delta run fails on missing
  guidance markers (assertion RED) before the asset edits.
- The rules stay technology-agnostic and provider-specific details never enter
  the instructions or specs.

- [x] **Scenario: Design guidance requires authoritative external contracts and schema-enforcing test doubles**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/design.md`: insert `## External contracts and test
    doubles (mandatory)` between `## External boundary cases (mandatory)` and
    `## Local runnability & digital twins (mandatory)`, outside conditional
    blocks.
  - Step assertions check the contract source, response mapping, double
    validation, malformed-request coverage, false-green boundary, union and
    interface fragment rule, and arc42 reference through the served CLI.
  - Scenario file:
    `givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `c0765b6eb8187593b84d3848277896d17fdc493a` -- Batch: external-contract-guidance

- [x] **Scenario: Design-review guidance requires a schema-faithful test double**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/design-review.md`: add the `External contracts and
    test doubles` required branch between `Missing scenarios` and `Testability`.
  - Step assertions check the contract source, field mapping, schema-faithful
    rejection of provider-invalid requests, permissive-double finding, and
    no-issue-found rule through the served CLI.
  - Scenario file:
    `givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `c0765b6eb8187593b84d3848277896d17fdc493a` -- Batch: external-contract-guidance

- [x] **Scenario: Challenge guidance treats a permissive external-service double as a bug class**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/challenge.md`: extend the `Test quality` bullets and
    add the permissive-double bug-class bullet under `Robustness`.
  - Step assertions check provider-contract-derived fixtures, rejection of
    schema-invalid selections, payloads, and enum values, union/interface
    fragment expectations, and the permissive external-service double bug class
    through the served CLI.
  - Scenario file:
    `givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `c0765b6eb8187593b84d3848277896d17fdc493a` -- Batch: external-contract-guidance

- [x] **Scenario: Review guidance requires external contract conformance**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/instructions/review.md`: insert `## External contract conformance
    (mandatory)` before `## Coverage`, outside conditional blocks, and add the
    sign-off bullet.
  - Step assertions check the mandatory section, adapter and double schema
    enforcement, permissive-double evidence rule, no-issue-found rule, and
    sign-off bullet through the served CLI.
  - Scenario file:
    `givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `c0765b6eb8187593b84d3848277896d17fdc493a` -- Batch: external-contract-guidance

- [x] **Scenario: The design template carries the external contracts table**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - `assets/templates/design.md`: add `## External contracts and test doubles
    (mandatory)` with the columns `External boundary`, `Contract source`,
    `Operations and fields`, `Domain mapping`, and `Test-double enforcement`.
  - Step assertions check the ejected template through
    `givn eject design:template`.
  - Scenario file:
    `givn/changes/external-contract-guidance/specs/fragments/instruction-integrity.feature`.
  - [x] COMMIT: `c0765b6eb8187593b84d3848277896d17fdc493a` -- Batch: external-contract-guidance

  Batch commit: `COMMIT: c0765b6eb8187593b84d3848277896d17fdc493a -- Batch: external-contract-guidance`
