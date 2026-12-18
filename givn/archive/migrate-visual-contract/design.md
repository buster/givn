# Design: migrate-visual-contract

## Overview

Givn 1.1.0 makes the declared user interface and the durable visual contract
mandatory. The release marks the cutover:

1. **Upgrade preparation boundary.** On the migration-free managed upgrade path,
   a project whose configuration version is below `1.1.0` receives one prepared
   normal visual migration change (`migrate-visual-contract-1-1-0`). The
   prepared change carries `visual-migration.yaml`, an honest `proposal.md`, and
   `config-lock.yaml`, records the actual managed upgrade commit, and is
   committed separately after the managed revision. Upgrade prints a strong
   action-required hint. It never creates or rewrites `docs/design/**`, token
   values, screen descriptions, reference steps, or project specifications.
   Repeated upgrades and existing migration changes preserve the prepared files
   byte-for-byte and create no second commit. The release migration catalog and
   pending `migration.yaml` detection keep precedence and their existing shape.
2. **Rejected legacy path boundary.** `src/visual/legacy.rs` and its acceptance
   branches are removed. An undeclared project is refused by `givn lint`,
   `givn lint --change`, `givn check design`, `givn check review`, and
   `givn archive` fresh and resume with one named refusal. `givn status` stays a
   read-only report that names the rejection and a pending prepared change.
   Historical archived changes remain readable and are never rewritten. Served
   guidance always renders the declared visual contract form; an undeclared
   project receives a missing-declaration notice in the served content.
3. **Normal visual migration boundary.** A migration change is a normal visual
   change: declare `user-interfaces`, add `docs/design/tokens.json`,
   `docs/design/design-system.md`, and screen descriptions, add
   `record visual reference` steps to existing `@e2e` scenarios, run the project
   harness for evidence under `evidence/visual/screens/`, and use the normal
   review, approval, and archive promotion flow. There is no
   `Baseline references:` grammar, no migration-only evidence path, and no
   import command. Legacy screenshots stay historical only. `none` and `cli`
   migrations need no screen references; a plain CLI keeps its transcript
   contract.
4. **Self-migration boundary.** This change also migrates the Givn repository
   itself to `user-interfaces: [cli, web]` and configuration version `1.1.0`:
   durable tokens, the development-report screen description, reference steps
   on the existing browser `@e2e` scenarios, and a screens-based browser
   evidence path in the E2E harness. The change therefore passes its own
   archive gate and proves the normal migration flow on a real browser suite.

The change does not rebuild and records no `Ise rebuild decision`, rebuild
axis, or `Rebuild execution`. `src/**`, `tests/**`, and `e2e` already cover the
new code; the self-migration adds `docs/design/**` to `keep:` in `givn/ise.yaml`.

## Decisions

- **Decides D1 (seed Q11): upgrade prepares the visual migration change.** On
  the migration-free managed upgrade path, `givn upgrade` compares the effective
  configuration version with `1.1.0`. A lower, missing, or unparseable marker
  triggers preparation; a resolved release catalog route or a pending release
  `migration.yaml` stays authoritative and prepares nothing visual. The visual
  migration change id is `migrate-visual-contract-1-1-0`. Its metadata file is
  `visual-migration.yaml` with schema version 1, `kind: visual-contract`,
  `source_version`, `target_version`, `tool_version`, and the actual
  `upgrade_commit`; the change directory holds an embedded honest
  `proposal.md` and a `config-lock.yaml` written through the existing lock
  writer. The preparation writes the change to a staging directory, atomically
  renames it into `givn/changes/<id>/`, and publishes a separate commit after
  the managed upgrade revision. Upgrade prints the strong hint naming the
  change id, `Givn 1.1.0`, the rejected legacy path, and
  `givn status --change migrate-visual-contract-1-1-0`. An existing
  `visual-migration.yaml` in any active change or an existing deterministic
  change directory is preserved byte-for-byte and reported; no second commit is
  created. Preparation failure after the managed revision reports the published
  revision, partial change state, and checkpoint recovery without reset.
  Realized in `src/visual/migration.rs` (`VisualMigrationChange`),
  `src/cli/visual_migration.rs` (`VisualMigrationPreparation`),
  `src/cli/upgrade.rs`, `src/cli/migration.rs`, and
  `assets/migrations/visual-contract/proposal.md`. Rejected: upgrade writing
  tokens or screen stubs because it invents design content; advisory-only
  upgrade because no concrete change or idempotence signal exists; reusing
  `migration.yaml` because release pending detection would misread the change
  as a release maintenance plan.
- **Decides D2 (seed Q11): the legacy visual path is rejected in 1.1.0.**
  `src/visual/legacy.rs` is deleted; its legacy contract parser, legacy review
  gate, legacy evidence checks, and migration advisory are removed. Only
  `UserInterfaces::Legacy` as absence detection remains, plus the
  declared-project refusal of legacy contract fields moved into
  `src/visual/contract.rs`. Every visual gate uses one shared refusal message:
  `no user interface declaration (no declared user interface value): the legacy
  visual path is rejected in Givn 1.1.0; add user-interfaces: [web], [tui],
  [cli], or [none] in givn/config.yaml (run `givn upgrade` to prepare the
  visual migration change)`. `givn lint` and `givn lint --change` emit a
  blocking legacy finding; `givn check design` bails with the refusal;
  `VisualReviewGate::check` returns the refusal finding for legacy effective
  interfaces; `givn archive` fresh and resume fail on that finding before
  mutation; `givn visual request|approve|reject` use the same refusal;
  `givn status` stays exit 0 and reports the refusal (plus a pending prepared
  change id when present); historical archived changes are never gated or
  rewritten for readability. The legacy `{{else}}` guidance branches and the
  `user_interfaces.declared` conditional are removed; declared guidance is
  served unconditionally, with the missing-declaration notice prepended for an
  undeclared project. Realized in `src/config/user_interfaces.rs`,
  `src/visual/contract.rs`, `src/visual/review.rs`, `src/integrity_hook.rs`,
  `src/cli/lint/mod.rs`, `src/cli/check.rs`, `src/cli/archive.rs`,
  `src/cli/status.rs`, `src/cli/instructions.rs`, `src/cli/eject.rs`,
  `src/skills/render.rs`, `assets/instructions/*.md`, and
  `assets/templates/{design,review}.md`. Rejected: keeping the legacy path
  accepted because 1.1.0 must not accept two layouts; deleting historical
  archives because history stays readable.
- **Decides D3 (seed Q11): migration is a normal visual change without
  baseline import.** The migration change reuses the existing declared visual
  contract gates and archive promotion. It adds no `Baseline references:`
  interpretation, no import command, and no migration-only evidence rule. Old
  files under `evidence/visual/<scenario-slug>/` or transcripts are historical
  inputs only; canonical references are promoted only from evidence produced by
  `@e2e` `record visual reference` steps and normal archive. Realized by the
  new `migrate-visual-contract` usecase/spec and existing
  `VisualReferenceSteps`, `VisualReviewGate`, `VisualDiffReport`,
  `VisualApproval`, and `ScreenReferencePromotion`; no new import component is
  added. Rejected: special migration evidence acceptance or baseline import
  because it bypasses the reference-step, diff, and approval rules.
- **Decides D4 (seed Q11): version trigger and release precedence.** The
  package version in `Cargo.toml` advances from `1.0.0` to `1.1.0`; the Cargo
  lock updates with it, and `env!("CARGO_PKG_VERSION")` supplies the upgrade
  target and the configuration version written by `givn init` and `givn
  upgrade`. The comparison helper used by upgrade treats a missing or
  unparseable configuration marker as below `1.1.0`. Pending release
  `migration.yaml` detection remains in `src/cli/migration.rs` unchanged, and
  release catalog routes are resolved before visual migration preparation. The
  visual marker `visual-migration.yaml` is separate so release pending
  detection and idempotence remain intact. Realized in `Cargo.toml`,
  `src/cli/upgrade.rs`, `src/cli/migration.rs` (the parseable-version guard for
  release route resolution; pending release `migration.yaml` detection stays
  unchanged), and `src/visual/migration.rs`. Rejected: legacy-layout heuristics because the
  version is the declared trigger; a release catalog bundle because a release
  maintenance plan cannot model the normal visual change flow.
- **Decides D5 (seed Q11): declared web/tui upgrade behavior.** Upgrade
  preserves every project-authored `docs/design/**` file and project-edited
  `givn/ise.yaml` byte-for-byte. For a declared `web` or `tui` project it asks
  `VisualRetention` whether `keep:` covers `docs/design/**` and reports an
  advisory naming `docs/design/**` and `keep` without rewriting the file; it
  also reports missing `docs/design/tokens.json`, missing
  `docs/design/design-system.md`, or missing screen descriptions as advisories
  without creating files. Existing managed upgrade, Ise backfill, and recovery
  behavior stay unchanged. Realized in `src/visual/retention.rs`,
  `src/cli/visual_migration.rs`, and `src/cli/upgrade.rs`. Rejected:
  rewriting `ise.yaml` or scaffolding missing visual files because upgrade
  must not invent or overwrite project-owned content.
- **Decides D6 (seed Q11): none and cli migrations.** Declaration validation
  remains the existing `user-interfaces` reader. A migration declaring `none`
  is exempt from visual artifacts and gates; a migration declaring `cli` keeps
  the transcript contract and needs no screen references; neither leaves the
  project undeclared. Realized by the existing `UserInterfaceDeclaration`,
  `VisualReviewGate`, and `check_cli_transcript`; the new migration scenarios
  pin the behavior. Rejected: requiring screen references for non-visual
  products because it invents screens.
- **Decides D7: the Givn repository migrates itself in this change.**
  `givn/config.yaml` records version `1.1.0` and `user-interfaces: [cli, web]`;
  `givn/ise.yaml` adds `docs/design/**` to `keep:`; the change adds
  `docs/design/tokens.json` derived from the existing
  `docs/design/design-system.md`, adds
  `docs/design/screens/development-report.md` with the six required sections
  and all canonical references, adds `record visual reference` steps to the ten
  existing browser `@e2e` scenarios, and updates the browser harness to write
  evidence under `<change>/evidence/visual/screens/<screen>/<size>--<state>.png`.
  The change's Visual Design Contract names `development-report` with its ten
  states; normal archive promotion creates the canonical references. Realized
  in `givn/config.yaml`, `givn/ise.yaml`, `docs/design/**`,
  `e2e/tests/harness/browser.rs`,
  `e2e/tests/steps/visual_reference_step_e2e_steps.rs`, and the delta features
  under `specs/inspect-development-history/`. Rejected: deferring the
  repository migration because the 1.1.0 archive gate would refuse this change
  and the real browser suite would not exercise the migration path.

## Visual Design Contract

- Interface: web
- Screens: development-report (generated, opened, linked-group, expanded, selected, zoomed, empty, lifecycle-actions, machine-readable, reported-activity)
- Persona: developer--primary-user, givn-maintainer--owner, agent--technical-role

The feature change introduces no new rendered screen of its own; the
self-migration establishes the durable visual contract for the existing
development report (`givn timeline`). Its browser screen is rendered by the
existing HTML report and driven through the existing Playwright browser driver
(`e2e/browser/package.json` pins Playwright `1.64.1`; no version change). The
declared web Screen capture sizes are `360x780` and `1920x1080` from
`docs/design/tokens.json`. Every state has one canonical reference per size;
the existing browser `@e2e` scenarios record the listed states through explicit
`record visual reference` steps. The CLI output, upgrade text, and served
instructions are covered by the named Persona lenses; no new visual styling is
introduced. The migration also satisfies the report's declared focus and
keymap contract: Escape collapses an expanded phase, links carry the accent
focus ring, and the browser test level walks `Tab` focus order and asserts
keyboard expansion, lane selection, and Escape collapse.

## Use-Case Traceability

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| `migrate-visual-contract`: normal visual migration, no baseline import, unfinished migration refused, `none`/`cli` declarations | D2, D3, D6; `src/visual/migration.rs`, `src/config/user_interfaces.rs`, existing visual gates | `visual-contract-migration`: "Consumer completes a prepared visual migration change and canonical references are promoted" (`@e2e`) plus the unfinished, legacy-evidence, no-import, `none`, and `cli` scenarios |
| `upgrade-a-project`: prepare visual migration change, strong hint, idempotence, existing change preservation, honest scaffold, declared project advisories, release precedence | D1, D4, D5; `src/cli/visual_migration.rs`, `src/cli/upgrade.rs`, `src/cli/migration.rs`, `src/visual/migration.rs`, `src/visual/retention.rs` | `apply-a-managed-upgrade`: the modified managed-upgrade scenarios and the new preparation, repetition, existing-change, honesty, release-precedence, declared-web, advisory, non-visual, and failure scenarios |
| `declare-user-interfaces`: absent declaration refused, status report, effective declaration gates | D2; `src/config/user_interfaces.rs`, `src/cli/status.rs`, `src/cli/lint/mod.rs` | `user-interface-declaration`: "Project lint refuses an undeclared legacy project", "Change-scoped lint refuses an undeclared legacy project", "Status reports the rejected legacy path and a prepared visual migration change" |
| `create-change`: undeclared design refused, declared guidance and templates only, frozen declaration | D2; `src/visual/contract.rs`, `src/cli/check.rs`, `src/cli/instructions.rs`, `src/cli/eject.rs`, `src/skills/render.rs` | `visual-design-contract`: "An undeclared project is refused by the design check", the three declared-guidance scenarios, the frozen-declaration scenario, project-lint refusal, and both ejected template scenarios |
| `verify-change`: undeclared review gate refusal, declared E2E smoke, guidance | D2; `src/visual/review.rs`, `src/integrity_hook.rs` | `visual-review-gate`: "A declared visual change with complete screen references passes review" (`@e2e`) plus the review refusal scenarios; legacy acceptance scenarios removed |
| `archive-change`: fresh and resume refusal for legacy projects, normal promotion | D2, D3; `src/cli/archive.rs`, `src/visual/review.rs`, `src/visual/archive.rs` | `screen-reference-promotion`: "A legacy project archive is refused before mutation" and "A legacy archive resume is refused before promotion"; existing promotion scenarios remain |
| `initialize-project`: unset declaration warns rejection | D2; `src/cli/init.rs` | `initialize-a-project`: "Init warns when no user interface declaration is chosen" |
| `inspect-development-history`: self-migration reference steps on existing browser scenarios | D7; `e2e/tests/harness/browser.rs`, `e2e/tests/steps/visual_reference_step_e2e_steps.rs`, `docs/design/**` | The ten modified `@e2e` scenarios in `development-report`, `development-record`, and `agent-activity-reporting` |

### Persona disposition

This change's self-migration is a `web` visual change, so the final review
records the confirmed Persona that reviewed the development report contract
and visual diff. `developer--primary-user` and `givn-maintainer--owner` are the
change's confirmed review lenses; `agent--technical-role` informs the served
guidance and migration instructions.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Reads the upgrade hint, completes or abandons the prepared migration change, and reviews the migrated development-report references. | D1, D3, D7; upgrade, migration, and archive scenarios |
| `agent--technical-role` | Follows declared guidance without a legacy branch, derives project-specific migration tasks, and records reference steps. | D2, D3; guidance, honesty, and migration scenarios |
| `givn-maintainer--owner` | Maintains the version boundary, metadata separation, legacy removal, self-migration, and normal promotion. | D1, D2, D4, D7; component table and architecture constraints |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing project pin; no toolchain or edition change. |
| Givn package version | `1.1.0` | The release version decision for this change; updates `Cargo.toml` and `Cargo.lock`. |
| Test runner and Gherkin harness | Existing `cargo nextest` / `cargo test` and `cucumber` 0.23.0 per `Cargo.lock` | Existing locked dependencies; no new dependency. |
| Playwright browser driver | `1.64.1` locked in `e2e/browser/package.json` | Existing browser tier; no version or dependency change. |
| JSON and YAML parsing | Existing `serde_json`, `serde_yaml_ng`, `sha2` per `Cargo.lock` | Reuse existing locked crates; no new dependency. |

No new crate is added. The new metadata file uses `serde_yaml_ng`; the proposal
asset uses the existing embedded-assets boundary. Test commands remain
`./run-tests.sh --non-e2e` (non-`@e2e` scenarios across `givn/specs/**` and the
change delta selected by `GIVN_FEATURES`) and `./run-tests.sh --e2e` (the
standalone `e2e` package). Single-scenario invocation:

```text
GIVN_FEATURES=givn/changes/migrate-visual-contract/specs \
  cargo test --locked --test features_runner -- --exact \
  'upgrade-a-project/apply-a-managed-upgrade.feature::A project below 1.1.0 receives a managed upgrade and a prepared visual migration change'
```

## Architecture Impact

```mermaid
flowchart LR
  CFG["givn/config.yaml version + user-interfaces"] --> UID["UserInterfaceDeclaration"]
  UID --> GATES["Visual design, lint, review, archive gates"]
  UPG["givn upgrade"] --> PREP["VisualMigrationPreparation"]
  PREP --> META["visual-migration.yaml + proposal + config-lock"]
  PREP --> VM["VisualMigrationChange"]
  VM --> DETECT["pending/existing detection"]
  PREP --> RET["VisualRetention keep advisory"]
  META --> CHANGE["normal change lifecycle"]
  CHANGE --> GATES
  GATES --> PROMO["ScreenReferencePromotion"]
  GATES --> REFUSE["legacy-path refusal"]
  BROWSER["Browser E2E record step"] --> EVID["evidence/visual/screens"]
  EVID --> GATES
  EVID --> PROMO
  PROMO --> DESIGN["docs/design/screens canonical references"]
```

Affected modules and assets:

| Location | Change |
|---|---|
| `src/visual/migration.rs` | New `VisualMigrationChange` Component: deterministic change id, `visual-migration.yaml` render/parse/detect, proposal rendering, existing-change detection. |
| `src/cli/visual_migration.rs` | New `VisualMigrationPreparation` Component: stage and commit the prepared change after the managed upgrade revision, strong hint, declared-project advisories, partial-failure reporting. |
| `src/cli/upgrade.rs`, `src/cli/migration.rs` | Version comparison below `1.1.0`, pending visual migration detection, release precedence preserved (a parseable-version guard skips release route resolution for a missing or unparseable marker), managed upgrade then visual preparation orchestration; pending release `migration.yaml` detection stays unchanged. |
| `src/config/user_interfaces.rs` | Shared legacy-path refusal message and declaration requirement helper; existing strict reader unchanged. |
| `src/visual/legacy.rs` | Deleted: legacy parser, legacy review gate, legacy evidence checks, and migration advisory removed. |
| `src/visual/contract.rs` | Receives the declared-project legacy-field refusal; undeclared design refusal goes through the shared user-interface refusal. |
| `src/visual/review.rs`, `src/integrity_hook.rs` | `VisualReviewGate` refuses `Legacy` instead of returning an empty passing outcome; dispatch is always the declared gate. |
| `src/visual/archive.rs`, `src/cli/archive.rs` | Guard remains fail-closed for legacy; archive/resume refusal happens before promotion. |
| `src/visual/retention.rs` | `keep:` coverage advisory helper used by upgrade; no rewriting. |
| `src/cli/lint/mod.rs`, `src/cli/check.rs`, `src/cli/status.rs` | Blocking legacy-path findings/refusals; status reports rejection and pending change id; legacy advisory branches removed. |
| `src/cli/instructions.rs`, `src/cli/eject.rs`, `src/skills/render.rs` | Remove `user_interfaces.declared` condition and legacy branches; serve declared guidance with a missing-declaration notice; eject declared templates. |
| `assets/instructions/{design,design-review,steps,specs,review}.md`, `assets/templates/{design,review}.md` | Remove legacy visual contract forms and keep one declared form. |
| `assets/migrations/visual-contract/proposal.md` | New embedded honest prepared-migration proposal asset. |
| `Cargo.toml`, `Cargo.lock` | Package version `1.1.0`. |
| `givn/config.yaml`, `givn/ise.yaml` | Self-migration declaration/version and `docs/design/**` keep entry. |
| `docs/design/tokens.json`, `docs/design/screens/development-report.md`, canonical references | Self-migration durable visual contract artifacts. |
| `e2e/tests/harness/browser.rs`, `e2e/tests/steps/visual_reference_step_e2e_steps.rs` | Generic screens evidence path resolver and `record visual reference` step. |
| `assets/config.yaml.tmpl`, `docs/reference.md`, `docs/glossary.md`, `docs/internals-glossary.md`, `docs/domain-model.md`, `docs/arc42/**` | Document `1.1.0`, the prepared migration, the rejected legacy path, and the self-migration vocabulary. |

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `VisualMigrationChange` | migrate-visual-contract | `givn upgrade`, `givn status`, `VisualMigrationPreparation` | `src/visual/migration.rs` | A second migration metadata format or a non-visual migration kind |
| `VisualMigrationPreparation` | upgrade-a-project | `givn upgrade` | `src/cli/visual_migration.rs` | A second upgrade-owned migration writer or release-owned visual bundle |
| `UserInterfaceDeclaration` | declare-user-interfaces | `givn init`, `givn status`, `givn lint`, `givn check design`, `givn check review`, `givn archive`, `givn visual`, `givn instructions`, `givn eject` | `src/config/user_interfaces.rs` | A second declaration source or per-change override beyond the lock |
| `VisualDesignContract` | create-change | `givn check design`, `givn check review`, `givn archive`, `givn lint --change` | `src/visual/contract.rs` | A second contract grammar or a competing approval contract |
| `VisualReviewGate` | verify-change | `givn check review`, `givn archive` fresh and resume | `src/visual/review.rs` | A separate gate outside the visual review gate |
| `ScreenReferencePromotion` | archive-change | `givn archive` fresh and resume | `src/visual/archive.rs` | Promotion to a second store or remote asset host |
| `VisualRetention` | configure-ise (ise-config) | `givn lint`, `givn check design`, `givn upgrade` advisory | `src/visual/retention.rs` | Retention rules beyond `keep:` coverage or a second Ise configuration reader |
| `ProjectInitialization` | initialize-project | `givn init` | `src/cli/init.rs` | A second initializer or a non-CLI setup path |

`src/cli/upgrade.rs` is the composition root; it calls `VisualMigrationPreparation`,
which uses `VisualMigrationChange`, `VisualRetention`, and the existing SCM
backend and lock writer. Internal helpers stay private. No new external
service, network boundary, or dependency is introduced.

## Data Model Changes

### Version and prepared migration metadata

`Cargo.toml` carries `version = "1.1.0"`; `Cargo.lock` records the same package
version after the locked build. `givn upgrade` target version and `givn init`
configuration version read `env!("CARGO_PKG_VERSION")` and therefore resolve to
`1.1.0`.

`givn/changes/migrate-visual-contract-1-1-0/visual-migration.yaml`:

```yaml
schema_version: 1
kind: visual-contract
source_version: "1.0.0"
target_version: "1.1.0"
tool_version: "1.1.0"
upgrade_commit: "<managed upgrade revision A>"
```

- `source_version` is the project's recorded `givn_config_version`; an absent
  marker renders `unknown` in metadata and still compares as below `1.1.0`.
- `target_version` and `tool_version` are the installed package version.
- `upgrade_commit` is the actual revision returned by the managed upgrade
  preparation.
- The file is written through a staging directory and atomic rename.
- `migration.yaml` is never created by visual migration preparation and
  `pending_migration_change` still reads only `migration.yaml`.
  `pending_visual_migration_change` reads only `visual-migration.yaml`.

Prepared scaffold:

- `proposal.md` is rendered from
  `assets/migrations/visual-contract/proposal.md` with the change id, source
  version, target version, and managed upgrade revision. It states the normal
  migration requirements, names the no-baseline-import rule, asks for
  project-specific task derivation, and carries no `DESIGN-REVIEW: PASS`,
  `REVIEW: PASS`, or implementation commit evidence.
- `config-lock.yaml` is written with the existing `write_for_change` rules:
  effective addon values, current user interface declaration (omitted for the
  legacy absence state so the migration's later declaration applies to the
  change), and the frozen visual approval policy.
- No `.givn-skip` file is written; the migration change derives its normal
  specification delta. No `design.md`, tasks, review, tokens, screen
  descriptions, reference steps, or project specs are written by preparation.

### Upgrade output and legacy refusal

The first below-1.1.0 preparation prints:

```text
ACTION REQUIRED: Givn 1.1.0 rejects the legacy visual path.
Prepared visual migration change 'migrate-visual-contract-1-1-0' at givn/changes/migrate-visual-contract-1-1-0 in commit <B>.
Complete it through the normal change lifecycle; visual checks refuse until it is finished.
Next: run `givn status --change migrate-visual-contract-1-1-0`.
```

The repeated/existing path prints:

```text
Visual migration change 'migrate-visual-contract-1-1-0' already exists; project is already prepared for migration.
```

The shared legacy refusal is one string constant used by the gates:

```text
no user interface declaration (no declared user interface value): the legacy visual path is rejected in Givn 1.1.0; add user-interfaces: [web], [tui], [cli], or [none] in givn/config.yaml (run `givn upgrade` to prepare the visual migration change)
```

`givn status` prints `User interfaces: legacy` on stdout and the refusal on
stderr; when a pending visual migration change exists, the stderr line also
names its change id. Historical archived changes remain readable without
running the refusal.

### Self-migration artifacts

- `givn/config.yaml`: `givn_config_version: "1.1.0"` and
  `user-interfaces: [cli, web]`.
- `givn/ise.yaml`: add `"docs/design/**"` to `keep:`; existing entries stay.
- `docs/design/tokens.json`: values derived from the existing
  `docs/design/design-system.md` (color roles, spacing `4/8/12/16/24/32`,
  typography `12/14/16/20/28`, motion `120 ms ease-out` with `reduced_motion`,
  the documented contrast pairs, and web capture sizes `360x780` and
  `1920x1080`).
- `docs/design/screens/development-report.md`: all six required sections
  (`Hierarchy`, `Layout`, `Overlays`, `Focus and keymap`, `Motion`,
  `References`) and embedded links for all ten states at both sizes:
  `development-report/360x780--<state>.png` and
  `development-report/1920x1080--<state>.png`, where `<state>` is one of
  `generated`, `opened`, `linked-group`, `expanded`, `selected`, `zoomed`,
  `empty`, `lifecycle-actions`, `machine-readable`, `reported-activity`.
- Browser evidence layout: `record visual reference "docs/design/screens/<screen>/<size>--<state>.<ext>"`
  maps to `<change>/evidence/visual/screens/<screen>/<size>--<state>.<ext>`.
  The harness derives the change directory from `GIVN_FEATURES` when it points
  under `givn/changes/<id>/specs`; when it runs against the permanent corpus it
  writes under the gitignored `target/visual-evidence/...` instead of mutating
  a change or archive. `GIVN_EVIDENCE_CAPTURE=0` still disables capture.
  The hardcoded `development-timeline` legacy `CHANGE_DIR` and legacy
  `evidence/visual/<scenario-slug>/` browser layout are removed.

### Command behavior

| Command | Behavior |
|---|---|
| `givn upgrade` | Runs the existing release pending/route handling first. On the migration-free path, detects an existing visual migration change, runs the managed upgrade, then prepares and commits the visual migration change and prints the strong hint; otherwise prints the existing managed-upgrade result. Reports declared-project retention/artifact advisories without rewriting. |
| `givn lint` / `givn lint --change` | Undeclared effective interfaces emit a blocking legacy-path finding and exit non-zero; historical archives are not linted as active changes. Declared project and change validation is unchanged. |
| `givn check design --change` | Undeclared effective interfaces are refused with the shared message; declared contract validation and the fresh-structure rule are unchanged. |
| `givn check review --change` | `VisualReviewGate::check` refuses `Legacy` with a finding; declared visual, approval, diff, persona, and rebuild behavior is unchanged. |
| `givn archive --change` | Fresh and resume run the same visual gate before mutation; legacy refusal leaves the active change or candidate untouched. Declared promotion and removal are unchanged. |
| `givn status` | Read-only report: `User interfaces: legacy` plus the refusal and any pending prepared change id; declared output unchanged; archived change status stays readable. |
| `givn instructions <id> --change` | Serves declared visual guidance unconditionally; an undeclared effective project receives the missing-declaration notice in the served content and no legacy form. |
| `givn eject <artifact>:template` | Renders declared form unconditionally; no legacy template branch. |
| `givn visual request\|approve\|reject --change` | Undeclared projects refuse with the shared message; declared behavior unchanged. |
| `givn init` | Still accepts an unset declaration; prints a warning naming `user-interfaces` and the 1.1.0 legacy-path rejection. Never scaffolds tokens or screen descriptions. |
| `givn new` | Unchanged normal change scaffold; no migration special case. |

## Instruction, Template, and Documentation Edits

| Artifact | Change |
|---|---|
| `assets/instructions/{design,design-review,steps,specs,review}.md` | Remove every legacy `{{else}}` visual contract branch and the `user_interfaces.declared` wrapper; keep the declared form unconditional and state the `1.1.0` legacy rejection. |
| `assets/templates/{design,review}.md` | Remove legacy branches and leave the declared form only. |
| `assets/migrations/visual-contract/proposal.md` | New embedded proposal asset for the prepared visual migration change. |
| `assets/config.yaml.tmpl` | Document that `user-interfaces` is required in 1.1.0 and that legacy absence is refused. |
| `docs/reference.md`, `docs/internals-glossary.md` | Document the `1.1.0` upgrade preparation, `visual-migration.yaml`, the shared refusal, and the migration flow; replace the legacy advisory statement. |
| `docs/glossary.md`, `docs/domain-model.md` | Record `Visual migration change` and update the Project configuration and Change aggregate responsibilities for version-triggered preparation and rejected legacy absence. |
| `docs/arc42/**` | Update the affected chapters and ADR amendments recorded in `arc42.md`; mark the earlier ADR-010/ADR-028 legacy-path wording as superseded by the migrate-visual-contract amendment. |
| `README.md` | Record the 1.1.0 required `user-interfaces` declaration, the rejected legacy path, and the `givn upgrade` prepared visual migration change in Quick Start and Configuration. |

## Step Definitions

One permanent step file per capability; no delta step copy is created. Shared
fixture builders live in the existing `tests/steps/visual_contract_support.rs`
and `e2e/tests/steps/visual_contract_support.rs`; browser support lives in
`e2e/tests/harness/browser.rs` and `e2e/tests/steps/development_timeline_support.rs`.

| Capability | Regular step file | E2E step file | Permanent merge target |
|---|---|---|---|
| `visual-contract-migration` | `tests/steps/visual_contract_migration_steps.rs` | `e2e/tests/steps/visual_contract_migration_e2e_steps.rs` | same files |
| `apply-a-managed-upgrade` | `tests/steps/run_upgrade_steps.rs` | `e2e/tests/steps/run_upgrade_steps.rs` | same files |
| `user-interface-declaration` | `tests/steps/user_interface_declaration_steps.rs` | `e2e/tests/steps/user_interface_declaration_e2e_steps.rs` | same files |
| `visual-design-contract` | `tests/steps/visual_design_contract_steps.rs` | none (no `@e2e` scenario) | same file |
| `visual-review-gate` | `tests/steps/visual_review_gate_steps.rs` | `e2e/tests/steps/visual_review_gate_steps.rs` | same files |
| `screen-reference-promotion` | `tests/steps/screen_reference_promotion_steps.rs` | `e2e/tests/steps/screen_reference_promotion_e2e_steps.rs` | same files |
| `initialize-a-project` | `tests/steps/initialize_a_project_steps.rs` | `e2e/tests/steps/initialize_a_project_e2e_steps.rs` | same files |
| `development-report` | `tests/steps/development_report_steps.rs` | `e2e/tests/steps/development_report_e2e_steps.rs` | same files |
| `development-record` | `tests/steps/development_record_steps.rs` | `e2e/tests/steps/development_record_e2e_steps.rs` | same files |
| `agent-activity-reporting` | `tests/steps/agent_activity_reporting_steps.rs` | `e2e/tests/steps/agent_activity_reporting_e2e_steps.rs` | same files |
| `visual-reference-step` (shared binding) | existing `tests/steps/visual_reference_step_steps.rs` | `e2e/tests/steps/visual_reference_step_e2e_steps.rs` | same files |

New step phrases and fixture bindings:

| Phrase | Kind | Location | Behavior |
|---|---|---|---|
| `a prepared visual migration change "<id>"` / `a legacy <web|library|CLI> project below Givn 1.1.0 with a prepared visual migration change` | Given | `visual_contract_migration_steps.rs`, `run_upgrade_steps.rs` | Seed a legacy project and its prepared change with metadata/proposal/lock; never seed `docs/design` content. |
| `the migration change declares ...` / `the migration change adds ...` | Given | `visual_contract_migration_steps.rs` | Seed declared interfaces, tokens, design-system, screen descriptions, or contracts for migration scenarios. |
| `the consumer completes the migration change with fresh visual reference evidence ...` / `the consumer completes the prepared migration change through normal review and archive` | When | `visual_contract_migration_e2e_steps.rs` | Drive `givn check tasks`/`check review`/`archive` through the compiled binary. |
| `the canonical file "<path>" equals the migration evidence` / `the directory "docs/design/screens" contains no file copied from the legacy screenshot` | Then | `visual_contract_migration_steps.rs`, `visual_contract_migration_e2e_steps.rs` | Compare canonical bytes and directory entries. |
| `a clean checkpointed legacy project with configuration version "<version>"` / `a clean checkpointed legacy project already prepared ...` / `a clean checkpointed legacy project with an existing visual migration change ...` | Given | `run_upgrade_steps.rs` | Build upgrade fixtures with the requested version, metadata, or existing change; run upgrade through the CLI. |
| `the visual migration metadata records ...` / `stdout contains "ACTION REQUIRED"` / `the prepared visual migration change has a proposal and a config lock` | Then | `run_upgrade_steps.rs`, `run_upgrade_steps.rs` E2E | Parse `visual-migration.yaml`, inspect the change directory, and assert the strong hint. |
| `preparing the visual migration change will fail while publishing the prepared change` | Given | `run_upgrade_steps.rs` | Inject a controlled failure at the preparation commit boundary and record the checkpoint/revision state. |
| `a clean checkpointed declared web project with project-authored visual contract files` / `... lacking "docs/design/**" in keep` / `... without "docs/design/tokens.json"` | Given | `run_upgrade_steps.rs` | Seed declared project files and record their bytes; no rewrite by upgrade. |
| `a clean checkpointed project declaring `user-interfaces: [<interface>]` with configuration version "1.0.0"` | Given | `run_upgrade_steps.rs` | Seed a declared `none`/`cli` project with recorded bytes. |
| `record visual reference "<canonical path>"` | Then | `e2e/tests/steps/visual_reference_step_e2e_steps.rs` | Parse the canonical path, resolve the active change evidence root, set the size viewport, scroll to the state anchor, and capture the screenshot. |

## Strict Mode

The runner uses `tests/features_runner.rs` with cucumber-rs `.fail_on_skipped()`
in both the normal and nextest paths; undefined or pending steps fail. The
not-implemented stub during RED is `unimplemented!("TODO")`; step bodies are
never empty. The standalone E2E runner `e2e/tests/e2e_runner.rs` uses the same
strict configuration and links no product crate. The setup task proves both
runners once with an undefined probe and removes the probes before baseline
work.

## Local Runnability & Digital Twins

The product is a local CLI with no server, database, queue, or network
dependency. Local run command:

```sh
cargo run -- upgrade
```

The browser E2E tier drives the existing `givn timeline` HTML report through
the locked Playwright driver over `file://`; no server, port, container, or
digital twin is required. The verification commands are
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. The non-`@e2e` runner
spawns the compiled binary in temporary project roots; the `@e2e` package
resolves the same binary through `GIVN_BIN`. Evidence capture writes only under
the active change when `GIVN_FEATURES` names `givn/changes/<id>/specs`, and
falls back to `target/visual-evidence/` or skips when `GIVN_EVIDENCE_CAPTURE=0`.

## E2E Smoke Test Infrastructure

- **Interface type:** CLI for the new migration, upgrade, declaration, design,
  review, archive, and init behavior; Web UI for the self-migration browser
  scenarios.
- **E2E runner command:** `./run-tests.sh --e2e` runs the standalone `e2e`
  package and selects `@e2e`; `./run-tests.sh --non-e2e` runs the regular
  corpus and excludes `@e2e`. Both receive the same `GIVN_FEATURES` path.
- **E2E step location:** one file per capability in `e2e/tests/steps/`, listed
  in the Step Definitions table; the shared `record visual reference` binding
  lives in `e2e/tests/steps/visual_reference_step_e2e_steps.rs`; shared fixture
  builders live in `e2e/tests/steps/visual_contract_support.rs`.
- **Local test infrastructure:** temporary project roots, fixture
  `givn/config.yaml` and `givn/commands.yaml`, fixture visual files, the built
  `givn` binary via `GIVN_BIN`, Node + locked Playwright for the browser tier,
  and `file://` report URLs; no external service or port is needed.
- **E2E framework choice and justification:** cucumber-rs in the standalone
  `e2e` package for the CLI boundary, and the existing Playwright browser driver
  for the browser UI boundary because the report renders HTML/CSS/JS.
- **E2E strict-mode proof:** `.fail_on_skipped()` in
  `e2e/tests/e2e_runner.rs`; an undefined or pending step fails the run. The
  setup task re-proves it with an undefined probe.

### Interaction Coverage Matrix

Every inventory entry in the owning use-case documents for the touched
capabilities is listed; unchanged entries keep their existing scenarios.

| Use case / capability inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `migrate-visual-contract` / `visual-contract-migration`: complete a prepared visual migration change | Consumer completes a prepared visual migration change and canonical references are promoted (added) | CLI | Spawn `givn upgrade`, then `givn check tasks`, `givn check review`, and `givn archive` in a prepared legacy web project; read stdout and canonical/archived evidence files. |
| `upgrade-a-project` / `apply-a-managed-upgrade`: run a managed upgrade (below-1.1.0 preparation, declared-project preservation, absent/edited/ise-disabled configuration are variants) | A clean project without migration requirements receives one managed upgrade commit (modified) | CLI | Spawn `givn upgrade` in a temp project and read stdout, revision shape, and prepared change files. |
| `upgrade-a-project` / `apply-a-managed-upgrade`: request project-state instructions with an unfinished 1.0 transition | Instructions surface an unfinished 1.0 transition | CLI | Spawn `givn instructions` and read stdout. |
| `upgrade-a-project` / `apply-a-managed-upgrade`: invoke a retired engine command | A consumer invoking a retired engine command is told it does not exist | CLI | Spawn `givn spec index` and read stderr. |
| `upgrade-a-project` / `apply-a-managed-upgrade`: invoke the retired history rewrite command | A consumer invoking the retired history rewrite command is told it does not exist | CLI | Spawn `givn rewrite-history` and read stderr. |
| `upgrade-a-project` / `apply-a-managed-upgrade`: archive a maintenance migration | A completed maintenance migration can be archived without a product specification | CLI | Spawn `givn archive` and read stdout/archive directory. |
| `declare-user-interfaces` / `user-interface-declaration`: declare user interfaces and observe the active gate | Consumer declares user interfaces and the visual contract gates become active | CLI | Spawn `givn check design --change` after writing `user-interfaces`. |
| `create-change` / `visual-design-contract`: request design guidance for a visual interface | Author requests the visual design contract guidance | CLI | Spawn `givn instructions design --change` and read stdout. |
| `create-change` / `visual-design-contract`: read synchronized design and step guidance | Synchronized guidance defines the contract approval and capture mechanics | CLI | Spawn `givn skills sync` and `givn instructions` and read stdout. |
| `create-change` / `visual-reference-step`: add a visual reference step mid-scenario | Consumer records a visual reference step and validates its canonical path | CLI | Spawn `givn check design` on a delta with reference steps and read stdout. |
| `verify-change` / `visual-review-gate`: run the review check on a visual change | A declared visual change with complete screen references passes review (modified) | CLI | Spawn `givn check review --change` against a declared fixture and read stdout/stderr. |
| `verify-change` / `visual-review-gate`: read visual review guidance | Review guidance requires the visual verdict and persona lenses | CLI | Spawn `givn instructions review --change` and read stdout. |
| `archive-change` / `screen-reference-promotion`: archive a visual change and promote approved references | Consumer archives a visual change and the approved references are promoted | CLI | Spawn `givn archive --change`; assert canonical bytes equal evidence and archived evidence remains. |
| `initialize-project` / `initialize-a-project`: select agent targets interactively | Consumer selects agent targets during interactive init | CLI/PTY | Drive `givn init` through the existing `script` PTY helper and read the terminal transcript. |
| `initialize-project` / `initialize-a-project`: initialize with noninteractive target selection | Consumer runs init non-interactively and gets opencode skills | CLI | Spawn `givn init --agents opencode` in a temp root and read stdout/config. |
| `initialize-project` / `initialize-a-project`: resynchronize selected targets | Consumer re-syncs skills after init and the selection is honoured | CLI | Spawn `givn skills sync` and inspect generated skills. |
| `inspect-development-history` / `development-report`: generate the development report for a change | Consumer generates the development report for a change (modified) | Web UI | Render the report and record `development-report/360x780--generated.png` and `...1920x1080--generated.png` through the Playwright browser driver. |
| `inspect-development-history` / `development-report`: open the report in a browser | Consumer opens the generated development report in a browser (modified) | Web UI | Navigate Playwright to the generated `report.html` and record the `opened` state at both sizes. |
| `inspect-development-history` / `development-report`: read a change's linked ideation | Consumer reads a change's linked ideation group (modified) | Web UI | Drive the report through Playwright, expand the linked group, and record the `linked-group` state at both sizes. |
| `inspect-development-history` / `development-report`: expand a workflow phase | Consumer expands a workflow phase and sees its lanes (modified) | Web UI | Click the implement-phase expander in Playwright and record the `expanded` state at both sizes. |
| `inspect-development-history` / `development-report`: select a timeline element | Consumer selects a timeline element and reads its details (modified) | Web UI | Click the `Architect.Scout` lane in Playwright and record the `selected` state at both sizes. |
| `inspect-development-history` / `development-report`: zoom the timeline | Consumer zooms the timeline to a shorter time range (modified) | Web UI | Click the zoom control in Playwright and record the `zoomed` state at both sizes. |
| `inspect-development-history` / `development-report`: open the report of a scope with no recorded activity | Consumer opens the report of a scope with no recorded activity (modified) | Web UI | Open the empty report in Playwright and record the `empty` state at both sizes. |
| `inspect-development-history` / `development-record`: run a lifecycle command | Consumer runs a lifecycle step and reads its recorded actions (modified) | Web UI | Render the report in Playwright and record the `lifecycle-actions` state at both sizes. |
| `inspect-development-history` / `development-record`: read the development record | Consumer reads the development record as machine-readable output (modified) | Web UI | Render the report in Playwright and record the `machine-readable` state at both sizes. |
| `inspect-development-history` / `agent-activity-reporting`: report agent activity from a supported harness | Consumer installs the agent reporter and its reported activity lands in the record (modified) | Web UI | Render the report in Playwright and record the `reported-activity` state at both sizes. |
| `archive-change` / `archive-proof`: archive a completed change | Consumer archives a completed change and receives a proven archive | CLI | Run `givn archive --change <id>` and read stdout/stderr. |
| `archive-change` / `archive-proof`: repair a blocked archive | Consumer repairs a blocked archive and the rerun proves it | CLI | Repair the fixture and rerun `givn archive`. |
| `archive-change` / `archive-proof`: inspect an unproven archive candidate | Consumer inspects an unproven archive candidate | CLI | Run `givn status --change <id>` and read archive state. |
| `archive-change` / `archive-proof`: archive a change after documentation-only review edits | Consumer archives a change after documentation-only review edits and the proof is reused | CLI | Run `givn archive` after a doc-only edit and read the receipt. |
| `archive-change` / `grouped-merge-for-new-capabilities`: archive a new capability | Consumer archives a new capability and the merged spec lands in its declared use case | CLI | Run `givn archive` and read the permanent spec. |
| `archive-change` / `preserve-scenario-docstrings`: archive a modified scenario | Consumer archives a modified scenario and the permanent spec keeps the docstring | CLI | Run `givn archive` and read the permanent feature. |
| `archive-change` / `extract-coverage-gate`: archive with coverage | Consumer archives a change with coverage enabled and the coverage summary appears in README | CLI | Run `givn archive` and read README. |
| `archive-change` / `enforce-post-merge-e2e-gate`: archive an E2E delta | Consumer archives a delta that adds e2e scenarios and is blocked without a configured runner | CLI | Run `givn archive` without a configured e2e runner and read stderr. |
| `archive-change` / `require-merged-step-definitions`: archive a change whose delta step definitions are already in the permanent test tree | Consumer archives a change whose delta step definitions are already in the permanent test tree | CLI | Run `givn archive` and read exit status. |
| `archive-change` / `require-durable-retained-paths`: archive a change whose declared retained paths survive the move (the refusal cases are regular variants) | Consumer archives a change whose declared retained paths survive the move | CLI | Run `givn archive` and read exit status. |
| `create-change` / `prose-consolidation`: request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions | CLI | Run `givn instructions specs --change visual-ui-review` and read stdout. |
| `create-change` / `prose-consolidation`: synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy | CLI | Run `givn skills sync` and read generated guidance. |
| `create-change` / `change-release-note`: create a change | A new change's proposal carries the release-note field | CLI | Run `givn new <id>` and read the proposal. |
| `create-change` / `change-release-note`: read the proposal guidance | The proposal guidance requires a release note | CLI | Run `givn instructions proposal --change <id>` and read stdout. |
| `create-change` / `change-release-note`: read the generated implementation guidance | The generated implementation guidance shares the release note | CLI | Run `givn instructions tasks` and read stdout. |
| `create-change` / `ise-rebuild-decision`: read the design guidance for a rebuilding change (design-review guidance and the three axes are variants) | The design guidance requires one Ise rebuild decision for a rebuilding change | CLI | Run `givn instructions design --change <id>` and read stdout; run `givn instructions design --change visual-ui-review` in an ISE-enabled project fixture (`a Givn project with the ise addon enabled and the skills synchronized`) for the ISE-conditional rebuild visual verification obligation; rebuild fixture checked with `givn check design`. |
| `create-change` / `rebuild-finding`: read the review guidance after a rebuild (the proposal guidance and the four outcomes are variants) | The review guidance requires one rebuild finding outcome before any fix | CLI | Run `givn instructions review --change visual-ui-review` in an ISE-enabled project fixture (`a Givn project with the ise addon enabled and the skills synchronized`) and read stdout. |
| `initialize-project` / `enable-optional-addons`: enable an optional addon (the Ise-configuration scaffold is a variant) | Consumer enables the outline addon and it is listed as enabled | CLI | Run `givn addons enable outline` and read the listing. |
| `initialize-project` / `enable-optional-addons`: disable an optional addon | A consumer disables another addon while ise stays enabled | CLI | Run `givn addons disable <name>` and read the listing. |
| `initialize-project` / `enable-optional-addons`: list the registered addons | A consumer lists addons and each declared default is reported | CLI | Run `givn addons list` and read stdout. |
| `initialize-project` / `enable-optional-addons`: list addons with their materialized files | Consumer lists addons and sees each addon's materialized files reported | CLI | Run `givn addons list` and read the file report. |
| `rebuild-in-working-tree` / `clean-replaceable-source`: remove the replaceable source, wholly without a path or for named component paths (both backends, the dry run, and every refusal are variants of this action) | Developer cleans the whole replaceable source from the working tree | CLI | Run `givn ise clean` and read the working tree and report. |
| `rebuild-in-working-tree` / `check-frozen-specification`: confirm that the Specification and the End-to-end tests stayed unchanged since the base revision (changed, missing, and added paths and an unknown revision are variants of this action) | Verifier confirms the Specification stayed frozen during the rebuild | CLI | Run `givn ise check --since HEAD~1` and read the report. |
| `rebuild-in-working-tree` / `check-frozen-specification`: report a sibling source change as outside a component's rebuild scope | A component check reports a sibling source change as outside scope | CLI | Run `givn ise check --since <base> src/component` and read the report. |
| `rebuild-in-working-tree` / `verify-rebuild-visuals`: rebuild a declared screen and re-record every canonical reference | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | CLI | Run `givn check review --change visual-rebuild`; assert exit 0 and `visual-diff.md` lists every canonical reference. |
| `verify-change` / `validate-artifact-ids`: check an unknown artifact | Consumer invokes givn check with an unknown artifact and gets a helpful error | CLI | Run `givn check <unknown>` and read stderr. |
| `verify-change` / `spec-overlap-gates`: detect a duplicate title | A duplicate title across two permanent spec files is a hard error | CLI | Run `givn lint` in a fixture with duplicate titles and assert exit 3. |
| `verify-change` / `spec-overlap-gates`: inspect duplicate JSON | The json output reports duplicate-title findings machine-readably | CLI | Run `givn lint --json` and parse stdout. |
| `verify-change` / `resolve-change-directories`: run integrity in a change | Consumer runs the integrity check on a change inside givn/changes and the correct directory is detected | CLI | Run `givn check review --change <id>` inside `givn/changes/`. |
| `verify-change` / `resolve-change-directories`: reject placeholder commit evidence | Integrity check detects a placeholder COMMIT hash in tasks.md and fails | CLI | Run `givn check review --change <id>` with a placeholder and assert failure. |
| `verify-change` / `check-specification-health`: lint the specification corpus (the three Ise-configuration findings are data variants of this action) | All clean .feature files report a clean summary on stdout | CLI | Run `givn lint` and read stdout and stderr. |
| `verify-change` / `givn-workflow-enforcement`: run the change-scoped checks | Consumer runs check tasks and receives a change verification receipt | CLI | Run `givn check tasks --change <id>` and read the receipt. |
| `verify-change` / `givn-workflow-enforcement`: run the design check on an enforced change | Consumer runs check design on an enforced change and is blocked without a decision | CLI | Run `givn check design --change <id>` and read exit status and stderr. |
| `verify-change` / `givn-workflow-enforcement`: run the review check on an enforced rebuild | Consumer runs check review on an enforced rebuild and receives the evidence failure | CLI | Run `givn check review --change <id>` and read exit status and stderr. |
| `verify-change` / `givn-workflow-enforcement`: request bare-check guidance without execution | Consumer invokes bare check and receives explicit non-executing guidance | CLI | Run `givn check` and read stdout. |
| `verify-change` / `givn-workflow-enforcement`: write a runner result | The result helper writes four counts without a scope | CLI | Run `givn test-result` and read the result file. |
| `verify-change` / `givn-workflow-enforcement`: run the review check on a change with use-case schema errors | Consumer runs review and receives every use-case schema problem in one pass | CLI | Run `givn check review --change <id>` and read stderr. |
| `verify-change` / `visual-diff-report`: read the generated visual diff report for an affected screen state | Consumer reads the generated visual diff report for an affected screen state | CLI | Run `givn check review --change diff-change`; read `visual-diff.md` and assert status, paths, and relative embeds. |
| `verify-change` / `visual-approval`: request visual approval for a visual change | Consumer requests visual approval and receives a pending request | CLI | Run `givn visual request --change visual-change` in a declared web fixture; assert exit 0, request JSON fields, and `visual-diff.md` embeds. |
| `verify-change` / `visual-approval`: approve a pending visual approval request | Consumer approves a pending visual approval and receives a receipt | CLI | Run `givn visual approve --change visual-change` against a pending request; assert exit 0 and receipt fields. |
| `verify-change` / `visual-approval`: reject a pending visual approval request | Consumer rejects a pending visual approval and receives a rejection receipt | CLI | Run `givn visual reject --change visual-change --note ...`; assert exit 0 and rejected receipt fields. |

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh`,
`merge-coverages.sh`). The change edits production source under `src/` and the
E2E harness under `e2e/`.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `features_runner` test binary and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `givn upgrade` preparation and legacy refusal paths are exercised by the upgrader and visual fixtures |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the migration and upgrade E2E scenarios drive `givn upgrade`, `givn check`, `givn archive`, and the browser report path |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E
package, generated code, benchmark-owned probes. Changed after result:
forbidden.

## External Boundary Cases

| Boundary | Wrong identity | Malformed shape | Timeout / partial | Replay |
|---|---|---|---|---|
| `givn/config.yaml` version | missing or unparseable marker treated as below `1.1.0` | malformed YAML refused before writes | managed upgrade later fails: report partial state | repeated upgrade sees prepared metadata or existing change |
| `visual-migration.yaml` / change id | existing change directory with a different id or user-owned content | malformed metadata or unreadable change state refuses preparation | commit failure reports managed revision A, partial change, and checkpoint recovery | repeated detection reports existing change byte-for-byte unchanged |
| Prepared migration proposal | wrong change id or placeholder left in build | asset missing or render failure | staging directory removed on write failure; atomic rename prevents partial publication | existing proposal is never overwritten |
| Legacy visual path | missing declaration vs removed key vs frozen lock | invalid declaration still refused by name | status remains readable; historical archive never rewritten | repeated lint/check/archive refuses with the same message |
| Legacy screenshot import | old `evidence/visual/<scenario-slug>/` | no baseline grammar or import command exists | migration without reference steps is refused by review | old screenshots remain historical, never canonical |
| Browser evidence path | unknown canonical target or wrong screen/state/size | malformed canonical path fails the step | missing browser/report path fails; capture disabled by `GIVN_EVIDENCE_CAPTURE=0` | rerun writes the same evidence path; permanent-corpus run falls back to deleted-free target path |
| Archive promotion / resume | legacy candidate or non-canonical path | missing evidence or unembedded target | refusal leaves candidate unproven and files untouched | resume re-runs the same gate and promotion plan idempotently |
| Upgrade failure | failure after managed commit A | failed staging write or commit leaves partial state | report names checkpoint, completed writes, published revisions, pending work | operator restores or fixes forward; no automatic reset or rollback claim |

Sensitivity checks cover identity (change id, metadata file distinction, version
marker), alternative coverage (`web`, `tui`, `none`, `cli`, legacy, declared,
synthetic release route), boundaries (`1.0.0` vs `1.1.0`, empty/missing
artifacts, 0/1 existing change), and precedence (release pending/routes before
visual preparation; declared lock over project absence; legacy refusal over
promotion).

## Risks and Limits

- **Undeclared projects are blocked until they migrate.** This is the intended
  1.1.0 cutover; the prepared change and strong hint provide the path, and
  historical archives stay readable. Mitigation: status names the pending
  change; migration flow is exercised end to end; `none`/`cli` migrations avoid
  unnecessary screen work.
- **A prepared change can be ignored.** The developer decides whether to carry
  it out. Mitigation: every visual gate refuses with the shared message naming
  `user-interfaces` and the prepared change hint; repeated upgrade preserves the
  change and reports it.
- **Version trigger is deliberately simple.** A declared project below 1.1.0
  or a manually current 0.x marker also receives the prepared change when the
  migration-free path runs. Mitigation: upgrade preserves project-authored
  visual files and reports missing artifacts/retention as advisories; the
  developer can complete or leave the prepared change, and once the config
  marker reaches 1.1.0 no new change is prepared.
- **Release migration precedence can defer visual preparation.** When a
  pending release migration owns the upgrade, no visual change is prepared.
  Mitigation: the precedence preserves the existing release contract and is
  covered by a scenario; the shipped 1.1.0 catalog has no route, and a future
  release route owns its own visual obligations.
- **Self-migration modifies permanent browser scenarios.** A reference step can
  drift from its assertion state or write the wrong evidence path. Mitigation:
  one generic `record visual reference` binding, a state-to-anchor map, unique
  canonical states per scenario, evidence-root resolution from `GIVN_FEATURES`,
  and the normal visual gate validates every step before archive.
- **Historical legacy archives remain as-is.** They are not converted,
  revalidated, or deleted. Mitigation: status/list remain read-only readable;
  the legacy parser/gate acceptance is removed, so old layout cannot be used
  for active changes.
- **No cryptographic guarantee is added.** This change keeps the existing
  digest-bound approval receipt behavior unchanged.

## Open Technical Questions

None. The binding user decisions settle the version trigger, the prepared
change, the legacy rejection, the normal migration flow, the declared-project
upgrade behavior, the `none`/`cli` paths, and the self-migration. The remaining
choices follow from the existing upgrade, lock, visual gate, archive, and
instruction architecture.
