# Tasks: enforce-config-version-gate

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

All scenarios are non-`@e2e` except the explicit older-configuration refusal scenario.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - `verify.command` is `./run-tests.sh --non-e2e`; `verify.e2e_command` is `./run-tests.sh --e2e`. Both run the retained corpus and this change's delta through `tests/features_runner.rs` and the standalone `e2e` package.
  - Strict mode is `.fail_on_skipped()` in `tests/features_runner.rs` and the e2e runner.
  - Single-scenario command: `GIVN_FEATURES="$PWD/givn/changes/enforce-config-version-gate/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "upgrade-a-project/apply-a-managed-upgrade.feature::A project command refuses an older configuration and directs to upgrade"`.
  - New step modules start with `panic!("not implemented: <phrase>")` stubs under `@wip`; no empty or no-op bodies.

  **Strict-mode proof.** Temporary probe outside the repository:

  ```sh
  probe=$(mktemp -d)
  printf 'Feature: Strict probe\n\n  Scenario: Undefined step probe\n    Given a phrase no step definition binds\n    Then the command exits 0\n' > "$probe/probe.feature"
  GIVN_FEATURES="$probe" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
  ```

  Output included `Step doesn't match any function`, `1 scenario (1 failed)`, `1 step (1 failed)`, and `error: test failed`, exit status 101. The probe directory and file were removed; the baseline is unchanged and the real scenarios remain `@wip`.

## Batch: version-gate-core

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

**Design constraints shared by the batch**

- Add `src/config/version.rs` and declare it in `src/config/mod.rs`. It owns `GateScope`, `active_config_version`, `parse_release_version`, and `enforce`.
- `active_config_version` reads only the active uncommented `givn_config_version` line and strips quotes and trailing comments. `parse_release_version` parses the three numeric components and ignores a `-prerelease` suffix. Move the existing `active_config_version` from `src/cli/upgrade.rs` and `parse_release_version` from `src/visual/migration.rs`; both call sites use the shared module.
- `enforce(project_root, installed_version, scope)` returns success when `givn/config.yaml` is absent. An existing unreadable file returns the filesystem error with the path as context.
- `GateScope::Global` skips the gate. `GateScope::Upgrade` allows an equal, older, or unreadable marker and refuses a newer configuration. `GateScope::Project` allows only an equal version; an older or unreadable marker refuses with `givn upgrade` guidance; a newer configuration refuses with matching/newer binary guidance.
- Exact refusal messages: older `givn/config.yaml records Givn <recorded>, but this binary is <installed>. Run \`givn upgrade\` before other commands. No files were changed.`; unreadable `givn/config.yaml has no readable Givn version marker (<detail>), but this binary is <installed>. Run \`givn upgrade\` before other commands. No files were changed.` (detail omitted when absent); newer `givn/config.yaml records Givn <recorded>, but this binary is <installed>: the configuration is newer than this binary. Install Givn <recorded> or newer; do not run \`givn upgrade\` with an older binary. No files were changed.`
- `src/main.rs` maps `Completions` and hidden `Attribution` helpers to `Global`, `Upgrade` to `Upgrade`, and every other subcommand to `Project`. The gate runs after argument parsing and before `history::install` and `dispatch`; an error prints `error: ...` and exits 1 with no recorder installed.
- KISS precedence applies: one module, one external dependency, no Component interface or adapter.
- Update old-marker fixtures that model post-upgrade state: legacy visual-migration fixtures record the installed version while keeping `visual-migration.yaml` source version `1.0.0`; config-shape fixtures for `skills sync` and `addons` use the installed version. Upgrade scenarios keep their old markers.
- Add the user-visible changelog entry under `CHANGELOG.md` `## [Unreleased]` `### Features`, update `docs/reference.md` and `README.md`, and keep the arc42/glossary/domain-model edits from the design.
- Add the non-e2e step module `tests/steps/config_version_gate_steps.rs` (register in `tests/steps/mod.rs`). It binds the checkpointed configuration Givens, the stderr version/marker assertions, the configuration-marker assertion, the project-file/revision/development-record snapshot assertion, and the non-empty-stdout assertion. Snapshot state is stored in the world's changed-boundary slot; the snapshot walks the fixture tree outside `.git` and records the Git revision count.
- Remove `@wip` from the non-e2e scenarios after their step bodies and assertions are real; leave the `@e2e` scenario `@wip` for the e2e batch.

- [x] **Scenario: A matching configuration version allows a project command**
  - [x] COMMIT: `ac8e6b9cefc130691eae6839f3a495c0323c6d3b` -- Batch: version-gate-core

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - Fixture uses `common::make_init_root()`, whose config already records the installed version; `givn new demo` runs with `clean-trunk` disabled and no version refusal.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

- [x] **Scenario: A mutating project command refuses an older configuration before creating a change**
  - [x] COMMIT: `ac8e6b9cefc130691eae6839f3a495c0323c6d3b` -- Batch: version-gate-core

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - Fixture records `1.0.0`, commits, runs `givn new demo`, exits non-zero, reports both versions and `givn upgrade`, and leaves `givn/changes` empty.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

- [x] **Scenario: Initialization refuses an existing older configuration**
  - [x] COMMIT: `ac8e6b9cefc130691eae6839f3a495c0323c6d3b` -- Batch: version-gate-core

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - Fixture records `1.0.0`, commits, runs `givn init --agents opencode`, exits non-zero, reports both versions and `givn upgrade`, and leaves files, revisions, and the development record unchanged.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

- [x] **Scenario Outline: A newer configuration refuses every project command**
  - [x] COMMIT: `ac8e6b9cefc130691eae6839f3a495c0323c6d3b` -- Batch: version-gate-core

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - Fixture records `99.0.0` and commits. Both `givn status` and `givn upgrade` exit non-zero, name both versions and the newer-configuration message, and leave files, revisions, and the development record unchanged.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

- [x] **Scenario Outline: A configuration without a readable version marker requires upgrade**
  - [x] COMMIT: `ac8e6b9cefc130691eae6839f3a495c0323c6d3b` -- Batch: version-gate-core

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - Outline rows remove the marker (`absent`) or write `incompatible`; `givn status` exits non-zero, stderr names the unreadable marker and `givn upgrade`, and the snapshot is unchanged.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

- [x] **Scenario: The upgrade command remains available for an older configuration**
  - [x] COMMIT: `ac8e6b9cefc130691eae6839f3a495c0323c6d3b` -- Batch: version-gate-core

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - Fixture records `1.0.0` and commits; `givn upgrade` proceeds through the existing managed upgrade flow and writes the installed version into `givn/config.yaml`; a following `givn status` exits 0.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

- [x] **Scenario Outline: Global commands remain available with an older configuration**
  - [x] COMMIT: `ac8e6b9cefc130691eae6839f3a495c0323c6d3b` -- Batch: version-gate-core

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - Fixture records `1.0.0` and commits; `--help`, `--version`, and `completions bash` each exit 0 with non-empty stdout. Clap handles help/version before the gate; `completions` uses `Global` scope.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

## Batch: version-gate-e2e

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

**Design constraints shared by the batch**

- Add `e2e/tests/steps/config_version_gate_e2e_steps.rs` and register it in `e2e/tests/steps/mod.rs`.
- The e2e module binds the checkpointed older-configuration Given (snapshot files outside `.git`, Git revision count, and development record), the stderr version assertion using `binary::product_version()`, and the no-change assertion. It reuses the e2e `the user runs`, `the command exits non-zero`, and terminal-transcript steps.
- The `@e2e` scenario drives the built `GIVN_BIN` binary in a committed Git fixture whose config records `1.0.0`; it asserts the CLI refusal, the unchanged tree/revision/record, and captures `transcript.txt`.
- Remove `@wip` from the `@e2e` scenario in the same batch.

- [ ] **Scenario: A project command refuses an older configuration and directs to upgrade**
  - [x] COMMIT: `c3921ebdb8b7a2a4949659980c765874b92c55c8` -- Batch: version-gate-e2e

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  **Design constraints**
  - `e2e/tests/e2e_runner.rs` drives the built binary with `givn status`; stderr names `1.0.0`, the installed product version, and `givn upgrade`; no file, revision, or development-record entry changes; transcript evidence is captured.
  - Scenario file: `givn/changes/enforce-config-version-gate/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.
