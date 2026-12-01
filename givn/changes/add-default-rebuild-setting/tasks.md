# Tasks: add-default-rebuild-setting

Owning use cases: `givn/specs/configure-ise/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`, `givn/specs/create-change/usecase.md`, `givn/specs/upgrade-a-project/usecase.md`, `givn/specs/initialize-project/usecase.md`.

All scenarios in this change are non-`@e2e`. No `@e2e` scenario is added and every touched capability keeps its existing smoke scenario.

## Setup

- [x] **Batch: runner-and-strict-mode** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`, strict mode `fail_on_skipped` in `tests/features_runner.rs`.
  - Single-scenario command: `GIVN_FEATURES=givn/changes/add-default-rebuild-setting/specs cargo nextest run --locked --test features_runner -- '<usecase>/<capability>.feature::<title>'`.
  - `verify.command` stays `./run-tests.sh --non-e2e`; `verify.e2e_command` stays `./run-tests.sh --e2e`.

  Work: re-prove strict mode with one undefined step outside the repository and restore the passing baseline. Record command and non-zero exit here.

  Strict-mode proof, with `/tmp/opencode/givn-strict-proof/strict-mode.feature` outside the repository:

  ```text
  $ GIVN_FEATURES=/tmp/opencode/givn-strict-proof cargo nextest run --locked --test features_runner
  FAIL strict-mode.feature::An undefined step fails the run
  Step doesn't match any function
  1 scenario (1 failed), 1 step (1 failed)
  error: test run failed
  EXIT=100
  ```

  Baseline restored, no repository file changed by the probe:

  ```text
  $ ./run-tests.sh --non-e2e
  Summary [ 189.046s] 1078 tests run: 1078 passed, 116 skipped
  EXIT=0
  ```

- [x] COMMIT: `391064c` -- Batch: runner-and-strict-mode

## Batch: ise-guidance-key

Owning use cases: `givn/specs/configure-ise/usecase.md`, `givn/specs/initialize-project/usecase.md`.

**Design constraints (shared by the batch)**
- `src/config/ise.rs`: `IseGuidance` gains `default_rebuild: bool` with `Default` false and `pub fn default_rebuild(self) -> bool`; `IseGuidanceDocument` gains `#[serde(default)] default_rebuild: Option<serde_yaml_ng::Value>`; the resolver maps `None` to false, accepts `Value::Bool`, and refuses every other value as `InvalidGuidance` with `'guidance.default_rebuild' value '<value>' is not supported; supported values: true, false`.
- `assets/ise.yaml.tmpl` and `GUIDANCE_SCAFFOLD` gain the comment naming both directions and `  default_rebuild: false`; the template-suffix unit test keeps them equal.
- `src/cli/addons.rs::scaffold_ise_config` is unchanged.

- [x] **Scenario: An Ise configuration omitting default rebuild resolves to no rebuild by default** (`givn/specs/configure-ise/usecase.md`)

  **Design constraints**
  - Absent key resolves to `false`; `givn lint` exits 0 with no Ise-configuration error.
  - Step file `tests/steps/ise_config_steps.rs`; new Given phrase `an ise-enabled project selecting opencode whose Ise configuration omits the default rebuild setting`.

  - [x] COMMIT: `391064c` -- Batch: ise-guidance-key

- [x] **Scenario: An Ise configuration with default rebuild enabled is accepted** (`givn/specs/configure-ise/usecase.md`)

  **Design constraints**
  - `guidance: {default_rebuild: true}` parses and `givn lint` exits 0; the value differs from the default so a hard-coded default cannot satisfy it.
  - Step file `tests/steps/ise_config_steps.rs`.

  - [x] COMMIT: `391064c` -- Batch: ise-guidance-key

- [x] **Scenario: A non-boolean default rebuild setting is refused by name and left unchanged** (`givn/specs/configure-ise/usecase.md`)

  **Design constraints**
  - Mutation `sets guidance default_rebuild to "yes"`; stderr names `default_rebuild`; recorded bytes unchanged.
  - Step file `tests/steps/ise_config_steps.rs`, reusing the `whose Ise configuration <mutation> and whose bytes are recorded` phrase.

  - [x] COMMIT: `391064c` -- Batch: ise-guidance-key

- [x] **Scenario: Enabling ise writes the setting and scaffolds the Ise configuration** (`givn/specs/initialize-project/usecase.md`)

  **Design constraints**
  - The scaffold carries `default_rebuild: false`; assert the key and the value in addition to the four existing keys.
  - Step file `tests/steps/enable_optional_addons_ise_steps.rs`; add the assertion to the existing `the Ise configuration names keep, e2e, source, and default guidance` step.

  - [x] COMMIT: `391064c` -- Batch: ise-guidance-key

  Batch commit: `COMMIT: 391064c -- Batch: ise-guidance-key`

## Batch: served-rebuild-trigger

Owning use cases: `givn/specs/obtain-effective-guidance/usecase.md`, `givn/specs/create-change/usecase.md`.

**Design constraints (shared by the batch)**
- `configured_guidance_section` in `src/cli/instructions.rs` adds `- Default rebuild: \`<value>\`` after the outcome bullet for `design` and `ise` only.
- With `false` it appends `A new change rebuilds only when it explicitly records a rebuild decision.`; with `true` it appends `A new change is expected to rebuild by default.`
- `steps` gains nothing; the fresh-subagent lines keep their condition and position; text and `--json` carry the same content.

- [x] **Scenario: The ise instruction tells a change without an explicit trigger not to rebuild by default** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Fixture sets `default_rebuild: false`; assert the explicit-decision sentence and the absence of the rebuild-by-default sentence.
  - Step file `tests/steps/serve_extended_rules_steps.rs`.

  - [x] COMMIT: `49fd305` -- Batch: served-rebuild-trigger

- [x] **Scenario: The ise instruction states that new changes rebuild by default when default rebuild is true** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Fixture sets `default_rebuild: true`; assert the rebuild-by-default sentence.
  - Step file `tests/steps/serve_extended_rules_steps.rs`.

  - [x] COMMIT: `49fd305` -- Batch: served-rebuild-trigger

- [x] **Scenario: The design guidance states that a new change rebuilds only when it explicitly triggers one** (`givn/specs/create-change/usecase.md`)

  **Design constraints**
  - `givn instructions design --change <id>` carries the explicit-decision sentence with the default value.
  - Step file `tests/steps/change_strategy_steps.rs`, reusing `request_change_guidance(env, "design")`.

  - [x] COMMIT: `49fd305` -- Batch: served-rebuild-trigger

  Batch commit: `COMMIT: 49fd305 -- Batch: served-rebuild-trigger`

## Batch: upgrade-nested-backfill

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

**Design constraints (shared by the batch)**
- `backfill_guidance(existing: &str) -> Option<String>` has three outcomes: absent `guidance:` appends the whole scaffold; a block-style `guidance:` that parses, omits `default_rebuild`, and exposes an indented `scope:`, `access:`, `outcome:`, or `fresh_subagent:` line receives the comment and `  default_rebuild: false` immediately after the last such line; every other shape returns `None`.
- Insertion preserves every other byte, including comments and blank lines. A second call returns `None`.
- `src/cli/migration.rs` keeps its reporting split: `Some` writes, pushes `givn/ise.yaml (updated with default guidance)`, prints the updated line, and sets `ise_config_written`; `None` prints `project-owned; not staged`.
- Rewrite the existing `backfill_guidance` unit tests that assert `None` when `guidance:` is present: that case now returns `Some` with the inserted line, and a second call returns `None`.

- [x] **Scenario: An upgrade backfills the default rebuild setting into an existing guidance block** (`givn/specs/upgrade-a-project/usecase.md`)

  **Design constraints**
  - Fixture: project-edited `givn/ise.yaml` with `keep`, `e2e`, `source`, and a block `guidance:` naming `scope`, `access`, `outcome`, `fresh_subagent`, without `default_rebuild`.
  - Assert staged path, preserved declared guidance values, the added `default_rebuild: false`, and the updated report.
  - Step file `tests/steps/run_upgrade_steps.rs`.

  - [x] COMMIT: `bd8ac7ad` -- Batch: upgrade-nested-backfill

- [x] **Scenario: An upgrade preserves an edited Ise configuration** (`givn/specs/upgrade-a-project/usecase.md`)

  **Design constraints**
  - Fixture: project-edited configuration that declares guidance and `default_rebuild`, so preservation is distinguishable from insertion.
  - Assert no diff, byte equality, and the `project-owned` report.
  - Step file `tests/steps/run_upgrade_steps.rs`; add the `given` binding for the guidance-and-default-rebuild fixture.

  - [x] COMMIT: `bd8ac7ad` -- Batch: upgrade-nested-backfill

  Batch commit: `COMMIT: bd8ac7ad -- Batch: upgrade-nested-backfill`

## Batch: documentation

Owning use cases: `givn/specs/configure-ise/usecase.md`, `givn/specs/upgrade-a-project/usecase.md`.

**Design constraints**
- `docs/ise.md` guidance key table gains `default_rebuild` with default `false`, both meanings, and the non-boolean refusal; the upgrade paragraph names the nested insertion and the untouched flow-style case.
- `docs/reference.md` gains the same facts in its reference voice.
- `README.md` keeps its current opt-in addon shape; add `default_rebuild` only where it already lists the guidance keys.

- [x] **Task: document the default rebuild setting**

  Update `docs/ise.md` and `docs/reference.md`, and `README.md` only where it already names the guidance keys.

  Batch commit: `COMMIT: fc43f44b -- Batch: documentation`
