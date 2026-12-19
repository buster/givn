# Tasks: migrate-visual-contract

Owning use cases: `migrate-visual-contract`, `upgrade-a-project`,
`declare-user-interfaces`, `create-change`, `verify-change`, `archive-change`,
`initialize-project`, `rebuild-in-working-tree`, and
`inspect-development-history`. The delta use-case documents live under
`givn/changes/migrate-visual-contract/specs/<id>/usecase.md` and archive to
`givn/specs/<id>/usecase.md`; each task names the durable path and the delta
scenario file.

This change records 94 delta scenario entries: 40 `@givn.added`, 19
`@givn.modified`, and 35 `@givn.removed`. The 59 active scenarios comprise 45
non-`@e2e` scenarios and 14 `@e2e` scenarios. The 35 removed entries withdraw
legacy-acceptance scenarios and the superseded legacy E2E title; they are
listed here as withdrawal scope for the archive merge, not as separate scenario
tasks. All boxes start unchecked; record the actual batch commit on each
scenario line when the batch passes. Non-`@e2e` batches run first, then the
`@e2e` setup and batches.

## Setup

- [x] **Task: prove runner strict mode and create the per-capability step skeletons**

  **Design constraints**

  - Runner `./run-tests.sh --non-e2e`; strict mode `.fail_on_skipped()` in
    `tests/features_runner.rs`; not-implemented stub `unimplemented!("TODO")`;
    no empty step bodies.
  - Single-scenario command:
    `GIVN_FEATURES=givn/changes/migrate-visual-contract/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<scenario title>'`.
  - Create `tests/steps/visual_contract_migration_steps.rs` and
    `e2e/tests/steps/visual_contract_migration_e2e_steps.rs`; extend
    `tests/steps/run_upgrade_steps.rs` and
    `tests/steps/visual_review_gate_steps.rs` for the new phrase bindings;
    register new modules in `tests/steps/mod.rs` and
    `e2e/tests/steps/mod.rs`.
  - Extend both `visual_contract_support.rs` files with prepared-migration,
    declared-project advisory, malformed-metadata, and upgrade failure fixture
    helpers.
  - `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is
    `./run-tests.sh --e2e`; both stay configured.

  **Strict-mode proof:** run one undefined-step probe through
  `tests/features_runner.rs` and confirm a non-zero exit with
  `Step doesn't match any function`; paste the command and output, remove the
  probe, and re-run the baseline at exit 0. Do the same for
  `e2e/tests/e2e_runner.rs` before the E2E setup task.

  **Strict-mode proof (recorded).** Probe `/tmp/givn-visual-strict-regular.hK9nvd/probe.feature`
  held `Given a phrase that no step definition binds`. Command:
  `GIVN_FEATURES=<probe>/probe.feature cargo test --locked --test features_runner -- --exact 'probe.feature::Strict mode probe'`.
  Output: `1 scenario (1 failed)` / `1 step (1 failed)` /
  `Step doesn't match any function`, exit 101. The probe directory was removed.
  Baseline re-run at exit 0:
  `GIVN_FEATURES=givn/specs/upgrade-a-project cargo test --locked --test features_runner -- --exact 'apply-a-managed-upgrade.feature::An unclean project is protected from automatic migration commits'`
  (1 passed). Created `tests/steps/visual_contract_migration_steps.rs` and
  `e2e/tests/steps/visual_contract_migration_e2e_steps.rs`, registered both
  modules, and added the prepared-migration, declared-project advisory,
  malformed-metadata, and upgrade failure fixture helpers to both
  `visual_contract_support.rs` files.

## Batch: upgrade-preparation-core

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
Components: `VisualMigrationPreparation`, `VisualMigrationChange`,
`VisualRetention`, and the existing lock/SCM/upgrade helpers.

**Design constraints (shared by the batch)**

- `Cargo.toml` and `Cargo.lock` carry version `1.1.0`; `upgrade_target_version`
  and `givn init` resolve it from `env!("CARGO_PKG_VERSION")`.
- On the migration-free managed upgrade path, a config version below `1.1.0`
  (missing or unparseable marker included) creates
  `givn/changes/migrate-visual-contract-1-1-0` in a staging directory, atomically
  renames it, writes `visual-migration.yaml` (`schema_version: 1`,
  `kind: visual-contract`, `source_version`, `target_version`, `tool_version`,
  `upgrade_commit`), `proposal.md` from
  `assets/migrations/visual-contract/proposal.md`, and `config-lock.yaml`;
  publishes separate commit B after managed revision A; prints the strong
  `ACTION REQUIRED` hint naming `Givn 1.1.0`, `legacy visual path`, the change
  id, and `givn status --change migrate-visual-contract-1-1-0`.
- Release pending `migration.yaml` detection and release catalog routes keep
  precedence; `visual-migration.yaml` is never read by
  `pending_migration_change`.
- Existing `visual-migration.yaml` or deterministic active/archived change
  directory is preserved byte-for-byte and reported; no second migration commit.
- Preparation creates or rewrites no `docs/design/` file, token, screen
  description, reference step, project spec, `.givn-skip`, or fabricated
  review/implementation evidence.
- A preparation failure after managed revision A reports the published managed
  revision, partial change state, pending work, and checkpoint recovery without
  reset or rollback claim.

- [x] **Scenario: A project below 1.1.0 receives a managed upgrade and a prepared visual migration change**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: legacy fixture at config version `1.0.0`; upgrade publishes
  managed revision A and separate prepared change commit B; metadata records
  actual commit A and target/tool `1.1.0`; proposal and config lock exist; no
  `docs/design` or user spec changes; stdout carries the strong hint substrings.
  Scenario file: `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: bb7cbf86f53a5bfa721a50be55a88474ea000121 -- Batch: upgrade-preparation-core

- [x] **Scenario: Repeating the upgrade does not duplicate the prepared visual migration change**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: prepared fixture; repeated upgrade makes no new commit,
  preserves metadata/proposal bytes, reports `already prepared for migration`
  and names `migrate-visual-contract-1-1-0`. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: bb7cbf86f53a5bfa721a50be55a88474ea000121 -- Batch: upgrade-preparation-core

- [x] **Scenario: An existing visual migration change is never overwritten**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: existing change directory `migrate-visual-contract-1-1-0`
  without metadata; proposal/metadata bytes remain identical; report identifies
  the existing change; no new migration commit. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: bb7cbf86f53a5bfa721a50be55a88474ea000121 -- Batch: upgrade-preparation-core

- [x] **Scenario: The prepared visual migration change remains honest until the project review passes**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: prepared proposal asks for project-specific task
  derivation; no `DESIGN-REVIEW: PASS`, `REVIEW: PASS`, implementation commit,
  tokens, screen descriptions, canonical references, or visual reference steps
  are written. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: bb7cbf86f53a5bfa721a50be55a88474ea000121 -- Batch: upgrade-preparation-core

- [x] **Scenario: A pending release migration is preserved instead of preparing a visual migration change**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: synthetic release route/pending plan keeps precedence;
  no `visual-migration.yaml` and no visual migration change is prepared; release
  route/report behavior is preserved. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: bb7cbf86f53a5bfa721a50be55a88474ea000121 -- Batch: upgrade-preparation-core

- [x] **Scenario: Malformed visual migration metadata is refused without overwriting it**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: malformed `visual-migration.yaml` causes a nonzero
  refusal naming the malformed visual migration metadata; recorded bytes stay
  identical; no new change is prepared. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: bb7cbf86f53a5bfa721a50be55a88474ea000121 -- Batch: upgrade-preparation-core

- [x] **Scenario: A visual migration preparation failure reports the published managed revision and partial state**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: inject failure while publishing the prepared change after
  managed revision A; report names the failed preparation operation, published
  revision, partial files, pending work, and checkpoint recovery; no reset,
  clean, or rollback promise. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: bb7cbf86f53a5bfa721a50be55a88474ea000121 -- Batch: upgrade-preparation-core

## Batch: upgrade-declared-project-preservation

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
Components: `VisualMigrationPreparation`, `VisualRetention`, and existing
managed-upgrade behavior.

**Design constraints (shared by the batch)**

- Declared `web`/`tui` project-authored files under `docs/design/` and
  project-edited `givn/ise.yaml` stay byte-for-byte unchanged.
- `VisualRetention` reports a missing `docs/design/**` `keep:` coverage advisory
  naming `docs/design/**` and `keep` without rewriting `givn/ise.yaml`.
- Missing `docs/design/tokens.json`, `docs/design/design-system.md`, or screen
  descriptions are reported as advisories and never created; upgrade never
  invents design content.
- `none` and `cli` declarations create no `docs/design/` scaffold; existing
  managed-only behavior and no-migration announcement remain for current
  projects.

- [x] **Scenario: A clean Fossil project receives the same managed upgrade revision shape**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: current-version Fossil fixture; one allowlist-only
  managed check-in and no migration change. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 815040092f44ae478a9b13e3cd82e88419c8a692 -- Batch: upgrade-declared-project-preservation

- [x] **Scenario: A local-only upgrade publishes rule removals without AGENTS.md**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: current-version local-only fixture; one managed revision
  removes the generated skill from tracking while keeping the refreshed file on
  disk and leaving `AGENTS.md` untouched. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 815040092f44ae478a9b13e3cd82e88419c8a692 -- Batch: upgrade-declared-project-preservation

- [x] **Scenario: An upgrade preserves project-authored visual contract files byte-for-byte for a declared web project**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: record tokens, design-system, screen description, and
  canonical reference bytes; upgrade revision has no `docs/design` diff and all
  bytes match. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 815040092f44ae478a9b13e3cd82e88419c8a692 -- Batch: upgrade-declared-project-preservation

- [x] **Scenario: An upgrade reports an unretained docs/design contract without rewriting the Ise configuration**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: declared web project with `ise` effective and `keep:`
  lacking `docs/design/**`; stdout advisory names `docs/design/**` and `keep`;
  recorded `givn/ise.yaml` bytes stay identical and the revision has no
  `givn/ise.yaml` diff. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 815040092f44ae478a9b13e3cd82e88419c8a692 -- Batch: upgrade-declared-project-preservation

- [x] **Scenario: An upgrade does not invent missing visual contract artifacts for a declared project**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: declared web project without tokens; stdout names
  `docs/design/tokens.json`; no tokens file and no screen description is
  created. Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 815040092f44ae478a9b13e3cd82e88419c8a692 -- Batch: upgrade-declared-project-preservation

- [x] **Scenario Outline: A declared non-visual project needs no screen reference scaffold**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: `none` and `cli` declarations at `1.0.0`; no `docs/design`
  files are created and recorded project files stay byte-for-byte unchanged.
  Scenario file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 815040092f44ae478a9b13e3cd82e88419c8a692 -- Batch: upgrade-declared-project-preservation

## Batch: legacy-refusal-lint-design-guidance

Owning use cases: `givn/specs/declare-user-interfaces/usecase.md`,
`givn/specs/create-change/usecase.md`,
`givn/specs/initialize-project/usecase.md`.
Components: `UserInterfaceDeclaration`, `VisualDesignContract`,
`ProjectInitialization`, and guidance rendering.

**Design constraints (shared by the batch)**

- Shared refusal string:
  `no user interface declaration (no declared user interface value): the legacy visual path is rejected in Givn 1.1.0; add user-interfaces: [web], [tui], [cli], or [none] in givn/config.yaml (run `givn upgrade` to prepare the visual migration change)`.
- `givn lint` and `givn lint --change` emit a blocking legacy-path finding and
  exit non-zero; `givn status` stays exit 0 and reports the refusal plus a
  pending prepared change id when present; `givn check design` bails with the
  refusal for undeclared effective interfaces.
- Remove all legacy `{{else}}` guidance and template branches and the
  `user_interfaces.declared` conditional; serve the declared form always, with
  the missing-declaration notice prepended when undeclared.
- Remove the 10 legacy scenarios from `visual-design-contract.feature`, 1 from
  `user-interface-declaration.feature`, and the legacy acceptance branches in
  `src/visual/legacy.rs`; keep declared-project legacy-field refusals in
  `src/visual/contract.rs`.
- `givn init` still accepts an unset declaration but warns; it never scaffolds
  tokens or screen descriptions.

- [x] **Scenario: Project lint refuses an undeclared legacy project**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.
  Design constraints: blocking legacy finding; exit non-zero; stderr names the
  rejection and `user-interfaces`; config bytes unchanged. Scenario file:
  `givn/changes/migrate-visual-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Change-scoped lint refuses an undeclared legacy project**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.
  Design constraints: `givn lint --change legacy-change` exits non-zero with
  the shared refusal and preserves config bytes. Scenario file:
  `givn/changes/migrate-visual-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Status reports the rejected legacy path and a prepared visual migration change**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.
  Design constraints: status exits 0; stdout `User interfaces: legacy`; stderr
  contains `no user interface declaration`, the rejection, and
  `migrate-visual-contract-1-1-0`. Scenario file:
  `givn/changes/migrate-visual-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Guidance uses the change's frozen declaration when the project declaration is removed**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: locked change keeps declared `Screens:` form; project
  fallback after key removal also serves declared form with `user-interfaces`
  notice and never `Viewports:`. Scenario file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: An undeclared project is refused by the design check**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: `givn check design --change legacy-change` exits non-zero
  with the shared refusal naming the rejection and `user-interfaces`. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Undeclared project design guidance serves the declared form and names the missing declaration**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: stdout serves declared `Interface: web | tui | cli | none`,
  `Screens:`, `record visual reference`, and the rejection notice; no legacy
  form or legacy layout. Scenario file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Undeclared project step and review guidance serves the declared layout and names the missing declaration**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: steps and review guidance contain declared reference
  steps, `evidence/visual/screens/`, `visual-diff.md`, and the rejection notice;
  no legacy layout. Scenario file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Undeclared project specs guidance serves the declared evidence layout and names the missing declaration**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: specs guidance contains declared evidence layout and
  reference steps plus the rejection notice; no legacy slug layout. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Project lint refuses an undeclared project even when a change carries a frozen declaration**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: after project key removal, project `givn lint` exits
  non-zero with the shared refusal despite the locked change declaration.
  Scenario file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: The ejected design template always carries the declared visual contract form**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: undeclared initialized project ejects declared form; no
  `Viewports:` or legacy evidence path. Scenario file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: The ejected review template always carries the declared evidence layout**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: undeclared initialized project ejects declared evidence
  layout with `evidence/visual/screens/` and `visual-diff.md`, no legacy slug
  layout. Scenario file:
  `givn/changes/migrate-visual-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Init warns when no user interface declaration is chosen**

  Owning use case: `givn/specs/initialize-project/usecase.md`.
  Design constraints: `givn init --agents opencode` exits 0; config has no
  `user-interfaces` key; stdout names the 1.1.0 legacy rejection and
  `user-interfaces`; no tokens or screen descriptions are created. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

- [x] **Scenario: Canonical E2E policy is emitted by specs instructions**

  Owning use case: `givn/specs/create-change/usecase.md`.
  Design constraints: specs guidance serves the declared visual-contract
  evidence policy (`record visual reference`, `evidence/visual/screens/`,
  `docs/design/tokens.json`) and omits the removed legacy viewport wording;
  the proposal records the `prose-consolidation` routing decision. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/create-change/prose-consolidation.feature`.

  - [x] COMMIT: 9a128cad5798f43b4d2aa89da942758325d5d2e2 -- Batch: legacy-refusal-lint-design-guidance

## Batch: legacy-refusal-review-archive

Owning use cases: `givn/specs/verify-change/usecase.md`,
`givn/specs/archive-change/usecase.md`.
Components: `VisualReviewGate`, `ScreenReferencePromotion`, and archive gates.

**Design constraints (shared by the batch)**

- `VisualReviewGate::check` returns the shared refusal finding for effective
  `Legacy` instead of an empty passing outcome; the integrity hook always uses
  the declared gate; archive fresh and resume run the gate before mutation.
- `givn status --change <archived>` and historical archive evidence stay
  readable and byte-for-byte untouched; no legacy acceptance is restored.
- Remove the 23 legacy-acceptance scenarios from
  `visual-review-gate.feature`; the modified declared scenario becomes the
  `visual-review-gate` `@e2e` smoke and the interaction inventory row is updated.
- Archive removes the old legacy-layout-promotion scenario and refuses legacy
  projects before promotion; declared promotion remains unchanged.

- [x] **Scenario: An undeclared project is refused by the review gate**

  Owning use case: `givn/specs/verify-change/usecase.md`.
  Design constraints: `givn check review` exits non-zero with the shared refusal
  naming the rejection and `user-interfaces`. Scenario file:
  `givn/changes/migrate-visual-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: a16e5da90abc10c6c0d7bde0572fda1153746286 -- Batch: legacy-refusal-review-archive

- [x] **Scenario: A legacy project is refused by review under a required approval policy**

  Owning use case: `givn/specs/verify-change/usecase.md`.
  Design constraints: legacy fixture with required policy refuses with the
  shared refusal rather than passing without a receipt. Scenario file:
  `givn/changes/migrate-visual-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: a16e5da90abc10c6c0d7bde0572fda1153746286 -- Batch: legacy-refusal-review-archive

- [x] **Scenario: A legacy project archive is refused before mutation**

  Owning use case: `givn/specs/archive-change/usecase.md`.
  Design constraints: `givn archive --change legacy-change` exits non-zero with
  the shared refusal; the change stays active; `docs/design/screens` receives no
  legacy evidence. Scenario file:
  `givn/changes/migrate-visual-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: a16e5da90abc10c6c0d7bde0572fda1153746286 -- Batch: legacy-refusal-review-archive

- [x] **Scenario: A historical legacy archive stays readable**

  Owning use case: `givn/specs/archive-change/usecase.md`.
  Design constraints: `givn status --change legacy-history` exits 0 with archived
  and proven-archive output; recorded archived legacy evidence bytes stay
  identical. Scenario file:
  `givn/changes/migrate-visual-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: a16e5da90abc10c6c0d7bde0572fda1153746286 -- Batch: legacy-refusal-review-archive

- [x] **Scenario: A legacy archive resume is refused before promotion**

  Owning use case: `givn/specs/archive-change/usecase.md`.
  Design constraints: unproven legacy candidate resume exits non-zero with the
  shared refusal, remains unproven, and adds no promoted files. Scenario file:
  `givn/changes/migrate-visual-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: a16e5da90abc10c6c0d7bde0572fda1153746286 -- Batch: legacy-refusal-review-archive

## Batch: migration-normal-change

Owning use case: `givn/specs/migrate-visual-contract/usecase.md`.
Components: existing `UserInterfaceDeclaration`, declared visual Components,
`VisualReviewGate`, and `ScreenReferencePromotion`.

**Design constraints (shared by the batch)**

- Migration is a normal visual change: no `Baseline references:` grammar, no
  import command, and no migration-only evidence rule.
- Old screenshots under `evidence/visual/<scenario-slug>/` stay historical only;
  canonical promotion uses only reference-step evidence.
- A `none` migration declares `none` with no screen references; a `cli`
  migration declares `cli` and keeps `evidence/visual/<scenario-slug>/transcript.txt`.
- The prepared-change scaffold and normal gates remain; no design content is
  invented.
- Remove no legacy scenario from this new capability; the E2E completion
  scenario is in the E2E batch below.

- [x] **Scenario: An unfinished migration change leaves the legacy visual path refused**

  Owning use case: `givn/specs/migrate-visual-contract/usecase.md`.
  Design constraints: prepared legacy project `givn lint` exits non-zero with
  the shared rejection; old legacy evidence bytes stay unchanged. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/migrate-visual-contract/visual-contract-migration.feature`.

  - [x] COMMIT: 25ad6c2baa8ad0a4cb64d2dd5bca5f3a209be24f -- Batch: migration-normal-change

- [x] **Scenario: A migration change cannot use legacy screenshots as visual evidence**

  Owning use case: `givn/specs/migrate-visual-contract/usecase.md`.
  Design constraints: declared web migration with only a legacy screenshot and
  no reference step is refused by `givn check review`; no canonical file is
  promoted. Scenario file:
  `givn/changes/migrate-visual-contract/specs/migrate-visual-contract/visual-contract-migration.feature`.

  - [x] COMMIT: 25ad6c2baa8ad0a4cb64d2dd5bca5f3a209be24f -- Batch: migration-normal-change

- [x] **Scenario: A migration change never imports legacy screenshots into canonical references**

  Owning use case: `givn/specs/migrate-visual-contract/usecase.md`.
  Design constraints: legacy screenshot remains historical; canonical bytes come
  only from fresh reference evidence at `evidence/visual/screens/...`. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/migrate-visual-contract/visual-contract-migration.feature`.

  - [x] COMMIT: 25ad6c2baa8ad0a4cb64d2dd5bca5f3a209be24f -- Batch: migration-normal-change

- [x] **Scenario: A none migration declares none without screen references**

  Owning use case: `givn/specs/migrate-visual-contract/usecase.md`.
  Design constraints: `user-interfaces: [none]` design check passes without
  `docs/design/tokens.json` or `docs/design/screens/`. Scenario file:
  `givn/changes/migrate-visual-contract/specs/migrate-visual-contract/visual-contract-migration.feature`.

  - [x] COMMIT: 25ad6c2baa8ad0a4cb64d2dd5bca5f3a209be24f -- Batch: migration-normal-change

- [x] **Scenario: A cli migration declares cli and keeps the transcript contract**

  Owning use case: `givn/specs/migrate-visual-contract/usecase.md`.
  Design constraints: `user-interfaces: [cli]` change with transcript evidence
  passes review with no `docs/design/tokens.json` or `docs/design/screens/`.
  Scenario file:
  `givn/changes/migrate-visual-contract/specs/migrate-visual-contract/visual-contract-migration.feature`.

  - [x] COMMIT: 25ad6c2baa8ad0a4cb64d2dd5bca5f3a209be24f -- Batch: migration-normal-change

## E2E setup

- [x] **Task: set up the E2E steps, browser evidence binding, and strict-mode proof**

  **Design constraints**

  - `e2e/tests/steps/visual_contract_migration_e2e_steps.rs` exists and is
    registered in `e2e/tests/steps/mod.rs`; `e2e/tests/steps/visual_reference_step_e2e_steps.rs`
    binds `Then record visual reference "<canonical path>"`; shared e2e fixtures
    live in `e2e/tests/steps/visual_contract_support.rs`.
  - `e2e/tests/harness/browser.rs` resolves `<change>/evidence/visual/screens/<screen>/<size>--<state>.<ext>`
    from `GIVN_FEATURES` (`givn/changes/<id>/specs`), uses the state-to-anchor
    map for `development-report`, falls back to `target/visual-evidence/...`
    for the permanent corpus, and keeps `GIVN_EVIDENCE_CAPTURE=0`.
  - `verify.e2e_command` remains `./run-tests.sh --e2e`.
  - Prove strict mode with an undefined probe, remove the probe, and re-run the
    baseline at exit 0; paste the command and output in this task.

  **Strict-mode proof (recorded).** Probe `/tmp/givn-e2e-strict-Fzck94/probe.feature`
  held `Given a phrase that no e2e step definition binds` in an `@e2e` scenario.
  Command: `GIVN_FEATURES=<probe>/probe.feature GIVN_BIN=$PWD/target/debug/givn GIVN_EVIDENCE_CAPTURE=0 CARGO_TARGET_DIR=$PWD/target/e2e-package cargo test --locked --manifest-path e2e/Cargo.toml --test e2e_runner`.
  Output: `1 scenario (1 failed)` / `1 step (1 failed)` /
  `Step doesn't match any function`, exit status 1. The probe directory was
  removed. Baseline re-run at exit 0:
  `GIVN_FEATURES=givn/changes/migrate-visual-contract/specs GIVN_CUCUMBER_TAGS='@e2e and @visual-review-gate' ./run-tests.sh --e2e`
  (1 scenario, 9 steps passed). Added the `record visual reference` binding in
  `visual_reference_step_e2e_steps.rs`; `browser.rs` resolves
  `<change>/evidence/visual/screens/...` from `GIVN_FEATURES` with the
  `target/visual-evidence/...` fallback, the `development-report` state anchor
  map, and the `GIVN_EVIDENCE_CAPTURE=0` guard; removed the legacy
  `development-timeline` layout and wired one shared browser session across
  report generation, record, and agent-activity scenarios. No server, database,
  or digital twin is required: the runner drives `GIVN_BIN` and the locked
  Playwright driver over `file://` URLs.

## Batch: e2e-upgrade-and-migration

Owning use cases: `givn/specs/upgrade-a-project/usecase.md`,
`givn/specs/migrate-visual-contract/usecase.md`.
Components: the `givn upgrade` composition root and migration change lifecycle.

**Design constraints (shared by the batch)**

- Drive the compiled `givn` binary through `GIVN_BIN` in temporary project
  roots; assert stdout/stderr, revisions, metadata, and canonical/archive
  files.
- The upgrade action keeps exactly one `@e2e` scenario (the modified managed
  upgrade scenario); the prepared migration completion action is its own
  `@e2e` scenario.
- The prepared-change normal lifecycle runs `givn check tasks`, `givn check
  review`, and `givn archive`; archive promotes canonical references and keeps
  archived evidence.

- [x] **Scenario: A clean project without migration requirements receives one managed upgrade commit**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.
  Design constraints: `@e2e`; current-version stale fixture; one allowlist-only
  managed revision, no migration change, terminal transcript captured. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 0e7cbda8c36fe3a7acd5956fddb05552ea1e2942 -- Batch: e2e-upgrade-and-migration

- [x] **Scenario: Consumer completes a prepared visual migration change and canonical references are promoted**

  Owning use case: `givn/specs/migrate-visual-contract/usecase.md`.
  Design constraints: `@e2e`; prepared legacy web project gets declared
  `[web]`, tokens, design system, screen description, reference steps, evidence,
  normal review/archive; canonical bytes equal evidence and archived evidence
  stays. Scenario file:
  `givn/changes/migrate-visual-contract/specs/migrate-visual-contract/visual-contract-migration.feature`.

  - [x] COMMIT: 0e7cbda8c36fe3a7acd5956fddb05552ea1e2942 -- Batch: e2e-upgrade-and-migration

## Batch: e2e-review-gate

Owning use case: `givn/specs/verify-change/usecase.md`.
Component: `VisualReviewGate`.

**Design constraints (shared by the batch)**

- The declared visual review scenario is the single `visual-review-gate`
  `@e2e` smoke; drive `givn check review --change` in a declared web fixture and
  assert exit 0 with complete screen references, verdict, Persona, and run
  declaration.

- [x] **Scenario: A declared visual change with complete screen references passes review**

  Owning use case: `givn/specs/verify-change/usecase.md`.
  Design constraints: `@e2e`; modified permanent scenario with declared web
  fixture, reference steps at both sizes, valid evidence, review verdict,
  Persona, and complete run declaration; exit 0. Scenario file:
  `givn/changes/migrate-visual-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 24c298756e9d94e135e9fe8c1179b915448e0609 -- Batch: e2e-review-gate

## Batch: e2e-self-migration-browser-references

Owning use case: `givn/specs/inspect-development-history/usecase.md` (capability
reference steps; no usecase contract behavior change).
Components: `e2e/tests/harness/browser.rs`,
`e2e/tests/steps/visual_reference_step_e2e_steps.rs`, and the development-report
browser step modules.

**Design constraints (shared by the batch)**

- Add `docs/design/tokens.json` derived from `docs/design/design-system.md`,
  `docs/design/screens/development-report.md` with six required sections and
  all 20 canonical references (ten states at `360x780` and `1920x1080`), and
  update `givn/config.yaml` to version `1.1.0`, `user-interfaces: [cli, web]`,
  and `givn/ise.yaml` `keep:` with `docs/design/**`.
- Each modified browser scenario records its assigned unique state through the
  two `record visual reference` steps; the generic step resolves the active
  change evidence root, sets the size viewport, scrolls to the state anchor,
  and captures the screenshot.
- Keep the existing browser assertions and `@e2e` status; keep the existing
  `GIVN_EVIDENCE_CAPTURE=0` guard and `target/visual-evidence` fallback.
- These ten modified scenarios remain the self-migration's normal visual
  change; canonical references are promoted only by archive.

- [x] **Scenario: Consumer generates the development report for a change**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `generated` reference steps at both sizes; harness
  opens/reuses the report and captures under `development-report/`. Scenario
  file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-report.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario Outline: Consumer opens the generated development report in a browser**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `opened` reference steps at both sizes; both
  `change`/`topic` Examples keep the browser assertions. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-report.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario: Consumer expands a workflow phase and sees its lanes**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `expanded` reference steps at both sizes; anchor is
  the implement phase region. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-report.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario: Consumer reads a change's linked ideation group**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `linked-group` reference steps at both sizes; anchor
  is `#hybrid-ideation`. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-report.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario: Consumer selects a timeline element and reads its details**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `selected` reference steps at both sizes; anchor is
  `#lane-log-implement`. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-report.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario: Consumer zooms the timeline to a shorter time range**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `zoomed` reference steps at both sizes; anchor is the
  implement phase region. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-report.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario: Consumer opens the report of a scope with no recorded activity**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `empty` reference steps at both sizes beside the
  existing empty-state assertion; no workflow phase is drawn. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-report.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario: Consumer runs a lifecycle step and reads its recorded actions**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `lifecycle-actions` reference steps at both sizes;
  keep the recorded status command assertions. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-record.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario: Consumer reads the development record as machine-readable output**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `machine-readable` reference steps at both sizes;
  keep the complete-entry assertions. Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/development-record.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references

- [x] **Scenario Outline: Consumer installs the agent reporter and its reported activity lands in the record**

  Owning use case: `givn/specs/inspect-development-history/usecase.md`.
  Design constraints: add `reported-activity` reference steps at both sizes;
  preserve all four target Examples and the terminal transcript assertion.
  Scenario file:
  `givn/changes/migrate-visual-contract/specs/inspect-development-history/agent-activity-reporting.feature`.

  - [x] COMMIT: 947efe242921cb3ae9852eba638c7aa2146f2e07 -- Batch: e2e-self-migration-browser-references


## Batch: review-closure-tests

Owning use cases: `upgrade-a-project`, `verify-change`, `create-change`,
`declare-user-interfaces`.

**Design constraints (shared by the batch)**

- Close the review coverage gaps with regular scenario variants and the
  report's declared keyboard and focus contract; observable behavior and
  Component interfaces stay within the reviewed design.
- Each new scenario records the review-closure batch revision; the extended
  existing scenarios keep their original batch revision while this commit adds
  their keyboard/focus, pending-change, and defensive-branch assertions.

- [x] **Scenario: Malformed visual migration metadata variants are refused without overwriting them**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  Design constraints: review-closure coverage scenario. Scenario file: `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 017f0f719eead2500a370fdc4068b3a7dc9c60d0 -- Batch: review-closure-tests

- [x] **Scenario: A project with a missing or unparseable configuration version receives the prepared visual migration change**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  Design constraints: review-closure coverage scenario. Scenario file: `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 017f0f719eead2500a370fdc4068b3a7dc9c60d0 -- Batch: review-closure-tests

- [x] **Scenario: A visual migration metadata file in another active change prevents a second prepared change**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  Design constraints: review-closure coverage scenario. Scenario file: `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 017f0f719eead2500a370fdc4068b3a7dc9c60d0 -- Batch: review-closure-tests

- [x] **Scenario: An upgrade accepts a retained docs/design contract without a retention advisory**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  Design constraints: review-closure coverage scenario. Scenario file: `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 017f0f719eead2500a370fdc4068b3a7dc9c60d0 -- Batch: review-closure-tests

- [x] **Scenario: An upgrade reports the missing retention entry when no durable visual files exist**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  Design constraints: review-closure coverage scenario. Scenario file: `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 017f0f719eead2500a370fdc4068b3a7dc9c60d0 -- Batch: review-closure-tests

- [x] **Scenario: An upgrade reports an unreadable Ise configuration advisory without rewriting it**

  Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

  Design constraints: review-closure coverage scenario. Scenario file: `givn/changes/migrate-visual-contract/specs/upgrade-a-project/apply-a-managed-upgrade.feature`.

  - [x] COMMIT: 017f0f719eead2500a370fdc4068b3a7dc9c60d0 -- Batch: review-closure-tests

- [x] **Scenario: A legacy project cannot record a visual approval decision**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: review-closure coverage scenario. Scenario file: `givn/changes/migrate-visual-contract/specs/verify-change/visual-approval.feature`.

  - [x] COMMIT: 017f0f719eead2500a370fdc4068b3a7dc9c60d0 -- Batch: review-closure-tests

---

**Done when:** every box checked with a batch commit, both
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full suite,
`givn lint --change migrate-visual-contract` has no blocking findings, the 35
removed legacy scenarios and superseded legacy `@e2e` title are withdrawn by
normal archive merge, and the merged step definitions cover every delta phrase.
