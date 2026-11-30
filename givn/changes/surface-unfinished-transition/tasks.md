# Tasks: surface-unfinished-transition

Owning use case: `givn/specs/upgrade-a-project/usecase.md` (capability
`apply-a-managed-upgrade`). The use-case guarantees and rules stay there; the
design constraints below are the implementer's copy of `design.md`.

## Setup task

- [x] **Runner and strict-mode proof.** No new runner or step file is needed:
      `tests/features_runner.rs` and the E2E runner already call
      `.fail_on_skipped()`. The capability bindings live in
      `tests/steps/run_upgrade_steps.rs` and
      `e2e/tests/steps/run_upgrade_steps.rs`. Stub convention: Rust
      `todo!()`/`unimplemented!()`, never an empty body.
      Proof against the delta with every scenario still `@wip` and no new
      bindings:
      ```text
      Command:
      GIVN_FEATURES=givn/changes/surface-unfinished-transition/specs ./run-tests.sh --non-e2e

      Output:
      Summary [0.929s] 5 tests run: 0 passed, 5 failed, 1 skipped
      Step doesn't match any function
      error: test run failed
      ```
      End state: the delta remains red on unbound steps until each batch binds
      them; the retained corpus keeps its own passing baseline.

## Batch: transition-reporting

- [x] Scenario: `An upgrade names the remaining built-in-core keys and the runner contract`
  - Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  - Design constraints: add `pub fn declared_builtin_keys(yaml: &str) ->
    Result<Vec<String>>` in `src/config/manifest.rs`; parse the YAML mapping,
    read only the `addons:` mapping, and filter `Addons::BUILT_IN` so the
    loader list stays authoritative. Presence is the signal; `challenge:
    false` is reported too. Add `report_manual_transition(project_root)` in
    `src/cli/upgrade.rs`, called after the existing success or already-current
    output on the normal completion path. Print keys in `Addons::BUILT_IN`
    order as `addons.<key>: built-in core; remove the key from
    givn/config.yaml.`, then one runner line naming `verify.command`,
    `verify.e2e_command`, `GIVN_RESULT_SCOPE`, `givn instructions testrunner`,
    and `docs/migrations/README.md`. Exit code stays 0. Bind the steps in
    `tests/steps/run_upgrade_steps.rs`; build a temporary Git project with a
    committed checkpoint and built-in keys. Update `docs/reference.md`'s
    `givn upgrade` row and `docs/migrations/README.md` step 5.
  - [x] COMMIT: 703232e -- Batch: transition-reporting

- [x] Scenario Outline: `An upgrade without built-in-core keys adds no transition report`
  - Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  - Design constraints: same helper and report path. With no built-in key the
    whole `Manual 1.0 transition remains:` section is absent; the version
    marker is never consulted. Examples `0.9.20` and `0.7.0` must produce the
    same absence. Bind the steps in `tests/steps/run_upgrade_steps.rs`.
  - [x] COMMIT: 703232e -- Batch: transition-reporting

- [x] Scenario: `A repeated upgrade still reports the remaining transition work`
  - Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  - Design constraints: the section prints on both completion paths, including
    the `Managed Givn files are already up to date` path. Fixture: run
    `givn upgrade` once, then again without editing the tree; the second run
    reports already-current and repeats the built-in-key lines. Bind the steps
    in `tests/steps/run_upgrade_steps.rs`.
  - [x] COMMIT: 703232e -- Batch: transition-reporting

- [x] Scenario: `Instructions stay silent when no built-in-core key remains`
  - Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  - Design constraints: add a text-only `transition_hint: Option<String>` to
    the no-active, single-change, and multiple-change text reports in
    `src/cli/instructions.rs`; build it from `declared_builtin_keys` reading
    `givn/config.yaml`, and leave the README advisory on its current two
    paths. No keys means no line. Bind the steps in
    `tests/steps/run_upgrade_steps.rs`.
  - [x] COMMIT: 703232e -- Batch: transition-reporting

- [x] Scenario: `The machine-readable instructions path carries no transition advisory`
  - Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  - Design constraints: the JSON report shape is unchanged; the advisory is
    printed only on the text path. Bind the steps in
    `tests/steps/run_upgrade_steps.rs`.
  - [x] COMMIT: 703232e -- Batch: transition-reporting

## Batch: instructions-e2e

- [x] Scenario Outline: `Instructions surface an unfinished 1.0 transition`
  - Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  - Design constraints: add the E2E bindings in
    `e2e/tests/steps/run_upgrade_steps.rs`, driving the compiled binary handed
    to the package through `GIVN_BIN` in a temporary project root. Assert the
    advisory line and the runner/testrunner reference on stdout. The outline
    examples cover `0` and `2` active changes so both report branches run. Use
    the existing terminal-transcript helper; evidence path
    `givn/changes/surface-unfinished-transition/evidence/visual/instructions-surface-an-unfinished-1-0-transition/transcript.txt`.
  - [x] COMMIT: ef98d54 -- Batch: instructions-e2e
