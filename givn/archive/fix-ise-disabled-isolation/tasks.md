# Tasks: fix-ise-disabled-isolation

Owning use cases: `givn/specs/obtain-effective-guidance/usecase.md`,
`givn/specs/verify-change/usecase.md`,
`givn/specs/archive-change/usecase.md`,
`givn/specs/create-change/usecase.md`, and
`givn/specs/rebuild-in-working-tree/usecase.md`.

All delta scenarios are non-`@e2e`. The delta adds no `@e2e` scenario and moves
no tag. The touched inventory entries keep their permanent `@e2e` scenarios:
`An agent receives the extended instruction through the Givn CLI` and
`Consumer archives a change whose declared retained paths survive the move`.

The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to false, so
the change records no `Rebuild decision`, runs no `givn ise clean` or `givn ise
check --since`, and claims no rebuild evidence. The operator authorized direct
working-tree implementation, commits, push, archive, and CI fixes; each batch
records its real revision below. The earlier text that recorded a component
rebuild and withheld commits is superseded by the operator's authorization and
the configured `default_rebuild: false`.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode is `.fail_on_skipped()` in
    `tests/features_runner.rs`. An undefined or pending step fails the run.
  - `verify.command` and `verify.e2e_command` stay `./run-tests.sh --non-e2e`
    and `./run-tests.sh --e2e`.
  - No step body may be `{}`, a bare `pass`, or a bare `return`;
    unimplemented work uses `unimplemented!("TODO")` only during RED.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/fix-ise-disabled-isolation/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --name "<title>"`.
  - Strict-mode proof: the temporary undefined-step probe exited 1 with
    `Step doesn't match any function`; the probe directory was removed.

## Batch: addon-lock-and-instruction-surface

Owning use cases: `givn/specs/create-change/usecase.md` and
`givn/specs/obtain-effective-guidance/usecase.md`.

- [x] **Scenario: A change created in an ise-off project records no ise lock key**
  - [x] COMMIT: 24e612c1e70ec26bf82c57e62efc3974d1cab301 -- Batch: addon-lock-and-instruction-surface

  **Design constraints**
  - `write_for_change` removes the `ise` entry when `manifest.addons.ise` is
    false; every other effective addon stays recorded (D2).
  - The missing key reads as `false` through `ise_effective_for_change` (D1).

- [x] **Scenario: A change created while ise is on records the ise lock key**
  - [x] COMMIT: 24e612c1e70ec26bf82c57e62efc3974d1cab301 -- Batch: addon-lock-and-instruction-surface

  **Design constraints**
  - A project with `ise` enabled still records `ise: true` (D2).

- [x] **Scenario: A change created before a later enable stays opted out and reports no drift**
  - [x] COMMIT: 24e612c1e70ec26bf82c57e62efc3974d1cab301 -- Batch: addon-lock-and-instruction-surface

  **Design constraints**
  - A missing `ise` key stays off after the project enables the addon (D1).
  - The drift comparison omits `ise` while the project is off (D5).
  - `check design` prints no success line for the inactive gate (D7).

- [x] **Scenario: An ise instruction request with the addon off is refused by name**
  - [x] COMMIT: 24e612c1e70ec26bf82c57e62efc3974d1cab301 -- Batch: addon-lock-and-instruction-surface

  **Design constraints**
  - The addon-bound id falls through to the unknown-artifact error in
    `src/cli/instructions.rs` (D4).
  - The known-id list omits `ise`; no enable tip is printed (D4).

- [x] **Scenario: The command help omits Ise while the project disables the addon**
  - [x] COMMIT: 24e612c1e70ec26bf82c57e62efc3974d1cab301 -- Batch: addon-lock-and-instruction-surface

  **Design constraints**
  - The clap tree comes from `command_tree()` in `src/main.rs`; with the addon
    off the `ise` subcommand is removed from the rebuilt root, so help,
    parsing, and completions carry neither `ise` nor a hidden placeholder
    (D3).
  - `givn help ise` and `givn ise --help` fail as unrecognized subcommands;
    `givn addons` is untouched (D3).

- [x] **Scenario: The Ise command remains available while the project enables the addon**
  - [x] COMMIT: 24e612c1e70ec26bf82c57e62efc3974d1cab301 -- Batch: addon-lock-and-instruction-surface

  **Design constraints**
  - The dynamic tree leaves the on-project command and description intact
    (D3).

## Batch: explicit-ise-command-off

Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

- [x] **Scenario: Check refuses while the ise addon is off**
  - [x] COMMIT: c406f3fa4b3939751982bd07f21169a44d773649 -- Batch: explicit-ise-command-off

  **Design constraints**
  - The off project removes the `ise` command from the parsed tree (D3); the
    explicit `givn ise check` invocation exits 2 as an unrecognized
    subcommand.
  - No Ise configuration is read and no working-tree file changes.

- [x] **Scenario: Clean refuses while the ise addon is off**
  - [x] COMMIT: c406f3fa4b3939751982bd07f21169a44d773649 -- Batch: explicit-ise-command-off

  **Design constraints**
  - The off project removes the `ise` command from the parsed tree (D3); the
    explicit `givn ise clean` invocation exits 2 as an unrecognized
    subcommand.
  - The working tree keeps the replaceable source; no Ise configuration is
    read.

## Batch: guidance-isolation

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

- [x] **Scenario Outline: An ise-off project serves no Ise-specific rule through the <instruction> instruction**
  - [x] COMMIT: 558ea7ce86dc27920130d7c67df54620ad3b4cd5 -- Batch: guidance-isolation

  **Design constraints**
  - `assets/instructions/design.md`: the test-runner sentence no longer names a
    replaceable `source:` root (D6).
  - `assets/instructions/design-review.md`: the replaced-`source:` sentence is
    inside `{{#if addons.ise}}` (D6).
  - `assets/instructions/review.md`: the adopted-rebuild sentence is inside
    `{{#if addons.ise}}` (D6).
  - The on-project text keeps the Ise wording.

## Batch: check-and-archive-dominance

Owning use cases: `givn/specs/verify-change/usecase.md` and
`givn/specs/archive-change/usecase.md`.

- [x] **Scenario Outline: A project-wide off leaves the old locked Ise functions inactive**
  - [x] COMMIT: 11da243db157edfd304997832b54fa33a215d81c -- Batch: check-and-archive-dominance

  **Design constraints**
  - `ise_effective_for_change` returns false before reading the lock when the
    project disables the addon (D1). Preflight, adoption, archive, and the
    instruction resolver consume it.
  - `check design` prints `✓ ise rebuild decision passed` only when the gate
    is active (D7).
  - `givn instructions implement` stays unknown (D4).

- [x] **Scenario: A change in an ise-off project prints no Ise success on check design**
  - [x] COMMIT: 11da243db157edfd304997832b54fa33a215d81c -- Batch: check-and-archive-dominance

  **Design constraints**
  - The same predicate and conditional success line (D1, D7).

- [x] **Scenario: Review reports no Ise drift when the project disables the addon**
  - [x] COMMIT: 11da243db157edfd304997832b54fa33a215d81c -- Batch: check-and-archive-dominance

  **Design constraints**
  - `lock::check` drops the recorded `ise` key before comparing while the
    project is off (D5).

- [x] **Scenario: Review keeps another addon's drift while Ise is off**
  - [x] COMMIT: 11da243db157edfd304997832b54fa33a215d81c -- Batch: check-and-archive-dominance

  **Design constraints**
  - Only `ise` is dropped from the comparison; `coverage` still reports
    `enabled -> disabled` (D5).

- [x] **Scenario: A change lock that records ise true does not revive the retained-path guard in an off project**
  - [x] COMMIT: 11da243db157edfd304997832b54fa33a215d81c -- Batch: check-and-archive-dominance

  **Design constraints**
  - The archive guard returns before reading `givn/ise.yaml` when the project
    is off (D1); the lock's `ise: true` cannot revive it.
  - No file or archive candidate is deleted.

- [x] **Scenario: Archive reports no Ise drift when the project disables the addon**
  - [x] COMMIT: 11da243db157edfd304997832b54fa33a215d81c -- Batch: check-and-archive-dominance

  **Design constraints**
  - The archive path runs the same `lock::check` filter (D5); the Ise gate
    reports no `Rebuild decision` when the project is off (D1, D7).

## Closeout

- [x] **Task: merge step definitions and verify both test levels**

  **Design constraints**
  - Every delta phrase is bound in its permanent per-capability file; no delta
    step copy exists (design.md `Step Definitions`).
  - Run `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`; both must exit 0.
  - The operator authorized commits, push, and archive.

## Verification evidence

- Strict-mode probe: `GIVN_FEATURES="$PWD/.tmp-strict-probe" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --tags "@strict-probe"` exited 1 with `Step doesn't match any function`; the probe directory was removed afterward. `tests/features_runner.rs` keeps `.fail_on_skipped()`.
- Delta suite:
  `GIVN_FEATURES="$PWD/givn/changes/fix-ise-disabled-isolation/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --tags "not @e2e and not @givn.removed"`
  — 6 features, 18 scenarios, 116 steps passed. The command-help scenario
  additionally asserts that the off completion output contains neither `ise`
  nor `__disabled`, and that `givn __disabled clean` exits non-zero as an
  unrecognized subcommand.
- Library unit tests: `cargo test --locked --lib` — 696 passed.
- E2E suite: `./run-tests.sh --e2e` — 56 features, 125 scenarios, 826 steps passed.
- Pre-archive full regular suite: nextest stops at the first of the three known
  legacy scenarios, `Check refuses while the ise addon is off` (the command now
  exits 2 as an unrecognized subcommand, the permanent scenario expects 1). The
  other two are `Clean refuses while the ise addon is off` and `The new gate
  follows the additional opt-in while old locked functions keep their
  baseline`. The delta marks them `@givn.modified`/`@givn.removed`; the archive
  merge replaces them with the delta scenarios and the post-archive suite is
  recorded after archive.
