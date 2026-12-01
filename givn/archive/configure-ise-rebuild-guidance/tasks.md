# Tasks: configure-ise-rebuild-guidance

Owning use cases: `givn/specs/configure-ise/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`, `givn/specs/create-change/usecase.md`, `givn/specs/upgrade-a-project/usecase.md`, `givn/specs/initialize-project/usecase.md`.

All scenarios in this change are non-`@e2e`. No `@e2e` scenario is added, and every touched capability keeps its existing `@e2e` smoke scenario, so there is no `@e2e` batch in this task list.

## Setup

- [x] **Batch: runner-and-strict-mode** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Runner: `./run-tests.sh --non-e2e` (default `nextest`, fallback `cargo` through `GIVN_TEST_RUNNER`), tagged `not @e2e and not @givn.removed`.
  - Test binary: `tests/features_runner.rs`, already present; it executes `givn/specs/**` plus `GIVN_FEATURES`.
  - Strict mode: `.fail_on_skipped()` on the Cucumber builder, exit 1 when `stats.failed > 0 || stats.skipped > 0`.
  - Step files: one per capability, already present (`tests/steps/ise_config_steps.rs`, `change_strategy_steps.rs`, `serve_extended_rules_steps.rs`, `run_upgrade_steps.rs`, `enable_optional_addons_ise_steps.rs`).
  - Single-scenario command: `GIVN_FEATURES=givn/changes/configure-ise-rebuild-guidance/specs cargo nextest run --locked --test features_runner -- '<usecase>/<capability>.feature::<title>'`.
  - `verify.command` stays `./run-tests.sh --non-e2e`; `verify.e2e_command` stays `./run-tests.sh --e2e`.

  Work: confirm the runner and strict mode by pasting the command and a non-zero-exit proof for one undefined delta step, then restore the passing baseline with the delta scenarios still `@wip`. Record the proof in this task.

  **Proof (2026-12-01)**
  - Probe: `/tmp/opencode/ise-probe/probe.feature` with `Given this phrase has no step definition anywhere`.
  - Command: `GIVN_FEATURES=/tmp/opencode/ise-probe cargo nextest run --locked --test features_runner -- 'probe.feature'`
  - Result: `1 test run: 0 passed, 1 failed, 0 skipped`; `panic: 1 step failed`; exit 100.
  - Baseline restored: the probe lives outside the repository; `./run-tests.sh --non-e2e` exits 0 with `1069 passed, 116 skipped`.

- [x] COMMIT: 3ef7873 -- Batch: runner-and-strict-mode

## Batch: ise-guidance-schema

Owning use case: `givn/specs/configure-ise/usecase.md`.

**Design constraints (shared by the batch)**
- `src/config/ise.rs`: `IseConfig` gains `guidance: IseGuidance` and `pub fn guidance(&self) -> IseGuidance`.
- `IseGuidance { scope: IseGuidanceScope, access: IseGuidanceAccess, outcome: IseGuidanceOutcome, fresh_subagent: bool }`, `Default` = `Component`, `WorkingTree`, `Adopt`, `false`.
- `scan_top_level_keys` accepts `["keep", "e2e", "source", "guidance"]`; `REQUIRED_KEYS` stays `["keep", "e2e", "source"]`.
- `IseConfigDocument` gains `#[serde(default)] guidance: Option<IseGuidanceDocument>` with `#[serde(deny_unknown_fields)]`.
- `IseGuidanceDocument` fields are `Option<serde_yaml_ng::Value>`; `resolve()` accepts `component`/`system`, `working-tree`, `adopt`, and booleans, and returns `IseConfigError::InvalidGuidance { field, value, supported }` naming `guidance.scope`, `guidance.access`, `guidance.outcome`, or `guidance.fresh_subagent`.
- Refusal text example: `'guidance.access' value 'clean-room' is not supported; supported values: working-tree`. `Display` keeps the `givn/ise.yaml: ` prefix.
- Unknown nested key surfaces as `Malformed` naming the key.
- `assets/ise.yaml.tmpl` gains the `guidance:` block with comments and defaults; the block is the `GUIDANCE_SCAFFOLD` constant and a unit test asserts the template ends with it.

- [x] **Scenario: An Ise configuration omitting guidance uses default guidance values** (`givn/specs/configure-ise/usecase.md`)

  **Design constraints**
  - Absent `guidance:` resolves to defaults with no warning and no write; `givn lint` exits 0.
  - Step file: `tests/steps/ise_config_steps.rs`.
  - Bound phrases: `an ise-enabled project selecting opencode whose Ise configuration omits the guidance section`, plus shared `stderr contains no Ise-configuration error`.
  - [x] COMMIT: 3ef7873 -- Batch: ise-guidance-schema

- [x] **Scenario: An Ise configuration with valid guidance settings is accepted** (`givn/specs/configure-ise/usecase.md`)

  **Design constraints**
  - A `guidance:` block with `scope: system`, `access: working-tree`, `outcome: adopt`, `fresh_subagent: true` parses and `givn lint` exits 0.
  - Sensitivity: the accepted value is not the default `component`, so a hard-coded default would not satisfy the scenario.
  - Step file: `tests/steps/ise_config_steps.rs`.
  - [x] COMMIT: 3ef7873 -- Batch: ise-guidance-schema

- [x] **Scenario Outline: An invalid or unsupported guidance setting is refused by name and left unchanged** (`givn/specs/configure-ise/usecase.md`)

  **Design constraints**
  - Each `Examples` row must name the offending value or key on stderr and leave the recorded bytes unchanged.
  - `clean-room` and `discard` are unsupported, not unknown: the message names the field and the supported list.
  - Unknown scope value `module`, unknown nested key `mode`, and non-boolean `fresh_subagent: "yes"` are refused.
  - Step file: `tests/steps/ise_config_steps.rs`; the existing `whose Ise configuration <mutation> and whose bytes are recorded` phrase is reused.
  - [x] COMMIT: 3ef7873 -- Batch: ise-guidance-schema

- [x] **Scenario: Enabling ise writes the setting and scaffolds the Ise configuration** (`givn/specs/initialize-project/usecase.md`)

  **Design constraints**
  - `assets/ise.yaml.tmpl` gains `guidance:` with defaults and comments, so the first scaffold carries it.
  - `src/cli/addons.rs::scaffold_ise_config` is unchanged: write when absent, preserve a regular file, refuse a non-regular path.
  - Step file: `tests/steps/enable_optional_addons_ise_steps.rs`; the existing `the Ise configuration names exactly keep, e2e, and source` phrase is extended to assert the four keys and the guidance defaults.
  - [x] COMMIT: 3ef7873 -- Batch: ise-guidance-schema

  Batch commit: `COMMIT: 3ef7873 -- Batch: ise-guidance-schema`

## Batch: instruction-guidance-rendering

Owning use cases: `givn/specs/obtain-effective-guidance/usecase.md`, `givn/specs/create-change/usecase.md`.

**Design constraints (shared by the batch)**
- `src/cli/instructions.rs`: `with_configured_guidance(content, artifact, ise_effective, project_root)` appends the section only for `design`, `ise`, and `steps` while `addons.ise` is effective.
- `Ok(Some(config))` uses `config.guidance()`; `Ok(None)` uses `IseGuidance::default()` silently; `Err(error)` prints `warning: {error}; serving the built-in Ise guidance with defaults` to stderr and uses the defaults.
- Section heading: `## Configured Ise guidance`. For `design` and `ise` the body lists `- Rebuild scope:`, `- Rebuild access:`, `- Rebuild outcome:` and the advisory paragraph naming `Ise rebuild decision`; `fresh_subagent: true` adds `- Fresh subagent rebuild guidance: true` and the fresh-subagent paragraph.
- For `steps`, the section appears only when `fresh_subagent` is `true` and carries the fresh-subagent bullet and paragraph without the three axis bullets.
- The same `content` reaches the text path and the JSON `instruction` field; `id`, `generates`, `requires`, and `skill_to_load` are unchanged.
- Appending never edits the built-in text, so the six rebuild obligations and the existing vocabulary stay intact.

- [x] **Scenario: The ise instruction reflects configured rebuild guidance and fresh subagent setting** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Fixture writes `guidance: {scope: system, access: working-tree, outcome: adopt, fresh_subagent: true}`.
  - Assert the three axis bullets with the configured values, the advisory paragraph, and the fresh-subagent paragraph.
  - Step file: `tests/steps/serve_extended_rules_steps.rs`.
  - [x] COMMIT: ba07e4f -- Batch: instruction-guidance-rendering

- [x] **Scenario: The ise instruction omits fresh subagent guidance when fresh_subagent is false** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - Fixture writes `fresh_subagent: false` with `scope: component`.
  - Assert the three axis bullets and the absence of the fresh-subagent bullet and paragraph.
  - Step file: `tests/steps/serve_extended_rules_steps.rs`.
  - [x] COMMIT: ba07e4f -- Batch: instruction-guidance-rendering

- [x] **Scenario: The steps instruction includes fresh subagent rebuild guidance when fresh_subagent is true** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - `givn instructions steps` appends only the fresh-subagent bullet and paragraph; no axis bullets.
  - Step file: `tests/steps/serve_extended_rules_steps.rs`; the existing `the author requests the steps instructions through the Givn CLI` phrase is reused.
  - [x] COMMIT: ba07e4f -- Batch: instruction-guidance-rendering

- [x] **Scenario: A malformed Ise configuration warns on stderr and falls back to default guidance when serving instructions** (`givn/specs/obtain-effective-guidance/usecase.md`)

  **Design constraints**
  - The command exits 0; stderr carries the warning naming `givn/ise.yaml`; stdout carries the default `component`/`working-tree`/`adopt` guidance.
  - No file is written; `givn lint` remains the strict reader.
  - Step file: `tests/steps/serve_extended_rules_steps.rs`.
  - [x] COMMIT: ba07e4f -- Batch: instruction-guidance-rendering

- [x] **Scenario: The design guidance reflects the configured Ise rebuild guidance** (`givn/specs/create-change/usecase.md`)

  **Design constraints**
  - `givn instructions design --change <id>` appends the same configured section as `ise`.
  - Assert the configured axis values, the advisory-not-guarantee sentence, and the fresh-subagent paragraph.
  - Step file: `tests/steps/change_strategy_steps.rs`, reusing `request_change_guidance(env, "design")`.
  - [x] COMMIT: ba07e4f -- Batch: instruction-guidance-rendering

  Batch commit: `COMMIT: ba07e4f -- Batch: instruction-guidance-rendering`

## Batch: upgrade-guidance-backfill

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

**Design constraints (shared by the batch)**
- `src/config/ise.rs::backfill_guidance(existing: &str) -> Option<String>`: `None` for a flow-style top-level mapping, a document whose scan refuses, a missing required key, or an existing `guidance:`; otherwise `Some(format!("{}\n\n{GUIDANCE_SCAFFOLD}", existing.trim_end_matches(|c| c == '\n' || c == '\r')))`.
- `src/cli/migration.rs`: `prepare_managed_upgrade` snapshot includes an existing `givn/ise.yaml` when `ise` is effective; `apply_managed_upgrade` writes the backfill, pushes `givn/ise.yaml (updated with default guidance)`, prints `  updated  givn/ise.yaml  (default guidance backfilled)`, and sets `ise_config_written = true`.
- `None` prints `  exists   givn/ise.yaml  (project-owned; not staged)` and stages nothing.
- The backfill is not gated on a version bump; a second run sees `guidance:` and stages nothing.
- `ise` off reads and writes nothing.

- [x] **Scenario: An upgrade writes and stages the Ise configuration when ise is effective and it is absent** (`givn/specs/upgrade-a-project/usecase.md`)

  **Design constraints**
  - The written scaffold is `assets/ise.yaml.tmpl`, which now includes `guidance:`; assert the four keys and the default values, not only the three key names.
  - Step file: `tests/steps/run_upgrade_steps.rs`.
  - [x] COMMIT: 6baf576 -- Batch: upgrade-guidance-backfill

- [x] **Scenario: An upgrade backfills default guidance into an existing Ise configuration without guidance** (`givn/specs/upgrade-a-project/usecase.md`)

  **Design constraints**
  - Fixture: `EDITED_ISE_CONFIG` bytes (keep, e2e, source, no guidance), committed.
  - Assert staged `givn/ise.yaml`, preserved `keep`/`e2e`/`source` bytes, appended `guidance:` with comments, and the `updated with default guidance` report.
  - Step file: `tests/steps/run_upgrade_steps.rs`.
  - [x] COMMIT: 6baf576 -- Batch: upgrade-guidance-backfill

- [x] **Scenario: Repeating an upgrade after the Ise configuration scaffold creates no second revision** (`givn/specs/upgrade-a-project/usecase.md`)

  **Design constraints**
  - Fixture: an upgrade-written Ise configuration that already carries `guidance:`.
  - Assert `already up to date`, no second managed revision, unchanged bytes.
  - Step file: `tests/steps/run_upgrade_steps.rs`.
  - [x] COMMIT: 6baf576 -- Batch: upgrade-guidance-backfill

- [x] **Scenario: An upgrade preserves an edited Ise configuration** (`givn/specs/upgrade-a-project/usecase.md`)

  **Design constraints**
  - Fixture: a project-edited Ise configuration that already declares `guidance:` so preservation is distinguishable from backfill.
  - Assert no diff for `givn/ise.yaml`, byte equality, and the `project-owned` report.
  - Step file: `tests/steps/run_upgrade_steps.rs`; add a `given` binding for the guidance-declaring edited configuration.
  - [x] COMMIT: 6baf576 -- Batch: upgrade-guidance-backfill

  Batch commit: `COMMIT: 6baf576 -- Batch: upgrade-guidance-backfill`

## Batch: documentation

Owning use cases: `givn/specs/configure-ise/usecase.md`, `givn/specs/upgrade-a-project/usecase.md`.

**Design constraints**
- `docs/ise.md` and `docs/reference.md` document `guidance:` with its defaults, its advisory role, and the `givn upgrade` backfill.
- `assets/config.yaml.tmpl` keeps `addons:` a flat boolean map; no new addon key.
- The arc42 chapters and `docs/glossary.md` already carry the change from the arc42-docs artifact; only user-facing docs remain.

- [x] **Task: document the guidance section and the backfill**

  Add the `guidance:` schema, defaults, refusals, advisory role, and the one-time `givn upgrade` backfill to `docs/ise.md` and `docs/reference.md`. Keep `docs/glossary.md` as the single vocabulary authority.

  Batch commit: `COMMIT: a5319f9 -- Batch: documentation`
