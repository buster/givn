# Tasks: ise-default-keep

Owning use cases: `givn/specs/initialize-project/usecase.md` and `givn/specs/upgrade-a-project/usecase.md`.

All scenarios in this change are non-`@e2e`. No `@e2e` scenario is added or removed.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode `fail_on_skipped` in `tests/features_runner.rs`.
  - Single-scenario command: `GIVN_FEATURES=givn/changes/ise-default-keep/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<title>'`.
  - `verify.command` and `verify.e2e_command` unchanged.

  **Strict-mode proof.** `GIVN_FEATURES=<probe-dir> cargo nextest run --locked --test features_runner -- 'strict-mode-probe.feature::The undefined step fails the run'` exited 100 with `1 scenario failed` and `Step doesn't match any function`. The probe directory and feature were removed; no baseline file changed.

## Batch: ise-seed-enable

Owning use case: `givn/specs/initialize-project/usecase.md`.

**Design constraints (shared by the batch)**
- New `src/ise/scaffold.rs`: `SeedKind`, the ordered `SEED_ENTRIES` table, `KEEP_PLACEHOLDER`, `keep_entries`, and `render`.
- Probes: exact files use `Path::is_file`; `givn/specs/**` and `docs/design/**` count only when the directory holds at least one file beneath it; the walk does not follow symlinked directories.
- `src/ise/mod.rs` declares the module; `src/cli/addons.rs` calls the renderer instead of reading the raw template.
- `assets/ise.yaml.tmpl` replaces `keep: []` with `{{KEEP_BLOCK}}` and carries the comment from design.md.
- Rendering: empty seed writes `keep: []`; a non-empty seed writes a block list in table order; `e2e: []` and `source: []` stay empty; an existing file is never rewritten.
- `tests/steps/enable_optional_addons_ise_steps.rs` reads the written file through `givn::config::ise::IseConfig::load` and asserts block entries, empty `e2e:`/`source:`, and guidance values.
- Unit tests in `src/ise/scaffold.rs`: exact-file seed, directory seed, empty directory omitted, generated and historical paths never seeded, template placeholder required.

- [x] **Scenario: Enabling ise writes the setting and scaffolds the Ise configuration**

  Owning use case: `givn/specs/initialize-project/usecase.md`.
  - [x] COMMIT: `051467e7a2` -- Batch: ise-seed-enable

- [x] **Scenario: Enabling ise seeds the durable Specification paths that exist**

  Owning use case: `givn/specs/initialize-project/usecase.md`.
  - [x] COMMIT: `051467e7a2` -- Batch: ise-seed-enable

- [x] **Scenario: Enabling ise seeds neither an absent path nor a generated or historical path**

  Owning use case: `givn/specs/initialize-project/usecase.md`.
  - [x] COMMIT: `051467e7a2` -- Batch: ise-seed-enable

  Batch commit: `COMMIT: 051467e7a2 -- Batch: ise-seed-enable`

## Batch: ise-seed-upgrade

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

**Design constraints (shared by the batch)**
- `src/cli/migration.rs`: the `ise_config_absent` branch calls the shared renderer; the existing-file and guidance-backfill branches are unchanged.
- `tests/steps/run_upgrade_steps.rs`: reuse the shared scaffold assertion from `enable_optional_addons_ise_steps.rs`; the upgrade fixture already provides `givn/commands.yaml`, `givn/config.yaml`, `docs/glossary.md`, `docs/domain-model.md`, and the two arc42 chapters.
- The managed revision stages the seeded file through the existing allowlist path.

- [x] **Scenario: An upgrade writes and stages the Ise configuration when ise is effective and it is absent**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  - [x] COMMIT: `da222eca0d` -- Batch: ise-seed-upgrade

  Batch commit: `COMMIT: da222eca0d -- Batch: ise-seed-upgrade`

## Batch: ise-seed-docs

Owning use cases: `givn/specs/initialize-project/usecase.md` and `givn/specs/upgrade-a-project/usecase.md`.

- [x] **Task: record the durable documentation**

  Update `docs/ise.md`, `docs/reference.md`, `docs/glossary.md`, `docs/arc42/05-building-block-view.md`, and `docs/arc42/08-crosscutting-concepts.md` to match design.md. The planning pass already wrote these edits; this batch commits them with the behavior.

  Batch commit: `COMMIT: 60b2703071 -- Batch: ise-seed-docs`
