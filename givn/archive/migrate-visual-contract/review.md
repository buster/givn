# Review: migrate-visual-contract

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Implementation Evidence Check

### 0. `@e2e` tag integrity

`givn lint --change migrate-visual-contract` reports 12 feature files checked and exits 0. The final overlap receipt reports `net delta: 40 added, 19 modified, 35 removed`; the 59 active delta definitions are 45 non-`@e2e` and 14 `@e2e`, and no `@wip` tag remains.

Every active `@e2e` definition carries `@e2e`: the one added scenario in `visual-contract-migration` and the 13 modified scenarios in `apply-a-managed-upgrade`, `prose-consolidation`, `visual-review-gate`, `development-report`, `development-record`, and `agent-activity-reporting`. The 23 withdrawn legacy scenarios in `visual-review-gate.feature` include one base `@e2e` title, `A visual change with complete evidence passes review`. D2 withdraws the legacy acceptance path it covered; the declared `@e2e` smoke `A declared visual change with complete screen references passes review` is modified with `@e2e` and keeps the review action covered at the e2e level. No scenario was moved from `@e2e` to non-`@e2e` to bypass the e2e level, and `verify.e2e_command` runs 18 examples (14 definitions) green.

### 1. Empty or trivial step bodies

0 newly added or modified empty or trivial step bodies found across 19 changed step files (738 function bodies). The scan covered `{}`, whitespace-only bodies, bare `return`/`pass`, `unimplemented!`, and `todo!`. The only empty bodies are three pre-existing, unchanged narrative placeholders in `tests/steps/mod.rs` lines 351, 356, and 367 (`placeholder_step`, `removed_scenario_placeholder`, `no_existing_change`), required by `@givn.removed` parsing and fixture setup. The review-closure steps added in `e2e/tests/steps/development_report_e2e_steps.rs` and `tests/steps/run_upgrade_steps.rs` drive the real browser or CLI and assert its output or state.

### 2. Scenario commit evidence

Every checked scenario in `tasks.md` names a reachable commit containing production or regression content; shared revisions carry a `Batch:` label.

| Revision | Batch | Scenarios | Production or regression content | Verdict |
|---|---|---|---|---|
| `bb7cbf86f5` | upgrade-preparation-core | 7 | `src/cli/upgrade.rs`, `src/cli/visual_migration.rs`, `src/visual/migration.rs`, `src/visual/mod.rs`, `assets/migrations/visual-contract/proposal.md`, `Cargo.toml`, `Cargo.lock`, `tests/steps/run_upgrade_steps.rs` | yes |
| `815040092f` | upgrade-declared-project-preservation | 6 | `src/cli/upgrade.rs`, `src/cli/visual_migration.rs`, `src/visual/retention.rs`, `tests/steps/run_upgrade_steps.rs` | yes |
| `9a128cad57` | legacy-refusal-lint-design-guidance | 13 | 13 files under `src/` (lint, check, status, init, instructions, eject, skills render, user interfaces), 9 test files, 8 guidance/template assets | yes |
| `a16e5da90a` | legacy-refusal-review-archive | 5 | `src/cli/archive.rs`, `src/visual/review.rs`, `tests/steps/screen_reference_promotion_steps.rs`, `tests/steps/visual_contract_support.rs` | yes |
| `25ad6c2baa` | migration-normal-change | 5 | `src/visual/review.rs`, `tests/steps/screen_reference_promotion_steps.rs`, `tests/steps/visual_contract_migration_steps.rs`, `tests/steps/visual_review_gate_steps.rs` | yes |
| `0e7cbda8c3` | e2e-upgrade-and-migration | 2 | `e2e/tests/steps/visual_contract_migration_e2e_steps.rs` (real CLI e2e acceptance), transcript | yes |
| `24c298756e` | e2e-review-gate | 1 | `e2e/tests/steps/visual_reference_step_e2e_steps.rs` (e2e fixture guards) | yes |
| `947efe2429` | e2e-self-migration-browser-references | 10 | `givn/config.yaml`, `givn/ise.yaml`, `docs/design/tokens.json`, `docs/design/screens/development-report.md`, and the 20 browser-recorded evidence files the scenarios assert; the reference steps live in the modified browser scenarios and their binding in `e2e/tests/steps/visual_reference_step_e2e_steps.rs` | yes |
| `017f0f719e` | review-closure-tests | 7 | `assets/timeline/report.html`, `src/cli/upgrade.rs`, `src/cli/migration.rs`, `e2e/tests/steps/development_report_e2e_steps.rs`, `tests/steps/run_upgrade_steps.rs`, `tests/steps/visual_contract_support.rs`, delta specs/docs | yes |

The review-closure commit also extends the existing modified scenarios for the expanded/selected/empty report states and the legacy status report; those entries retain their original batch revisions and their behavior is exercised by the same check-tasks receipt at `6059579d` (51 non-e2e and 18 e2e examples, zero failed or skipped).

### 3. Declared Components exist and consumers use their interfaces

| Component interface | Implementing Component | Present | Consumers use only the interface |
|---|---|---|---|
| `VisualMigrationChange` | `src/visual/migration.rs` | yes | `src/cli/upgrade.rs`, `src/cli/status.rs`, `src/cli/visual_migration.rs` |
| `VisualMigrationPreparation` | `src/cli/visual_migration.rs` | yes | `src/cli/upgrade.rs` (composition root) |
| `UserInterfaceDeclaration` | `src/config/user_interfaces.rs` | yes | `src/cli/init.rs`, `src/cli/status.rs`, `src/cli/lint/mod.rs`, `src/cli/check.rs`, `src/cli/archive.rs`, `src/visual/approval.rs`, `src/cli/instructions.rs`, `src/config/lock.rs`, `src/cli/eject.rs` |
| `VisualDesignContract` | `src/visual/contract.rs` | yes | `src/cli/check.rs`, `src/visual/review.rs`, `src/cli/archive.rs`, `src/cli/lint/mod.rs` |
| `VisualReviewGate` | `src/visual/review.rs` | yes | `src/integrity_hook.rs` (`check review`), `src/cli/archive.rs` fresh and resume |
| `ScreenReferencePromotion` | `src/visual/archive.rs` | yes | `src/cli/archive.rs` fresh and resume |
| `VisualRetention` | `src/visual/retention.rs` | yes | `src/cli/lint/ise_config.rs`, `src/cli/check.rs`, `src/cli/visual_migration.rs` |
| `ProjectInitialization` | `src/cli/init.rs` | yes | `src/cli/init.rs` CLI adapter |

`src/visual/legacy.rs` is deleted; `src/visual/mod.rs` exports the surviving modules. `src/cli/upgrade.rs` is the composition root for visual migration preparation, and `VisualMigrationPreparation` calls `VisualMigrationChange`, `VisualRetention`, the SCM backend, and the existing lock writer through their module interfaces. No consumer imports a private implementation type instead of a declared Component interface; responsibility, dependency direction (`config` <- `visual` <- `cli`), adapter separation (CLI, SCM, embedded assets, filesystem), and decomposition were confirmed against the source and the advisory outline. Confirmed Personas are review lenses only; no Persona was invented or promoted.

### 4. Strict-mode proof

Present in `tasks.md` setup and E2E setup tasks: an undefined regular step probe `/tmp/givn-visual-strict-regular.hK9nvd/probe.feature` failed with `Step doesn't match any function` and exit 101; an undefined `@e2e` step probe `/tmp/givn-e2e-strict-Fzck94/probe.feature` failed with `Step doesn't match any function` and exit 1; both probes were removed and baseline runs passed. `.fail_on_skipped()` is configured in `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`.

### 5. `@e2e` Then-step assertions

| `@e2e` Scenario | Real-interface assertion present? | Driven via real interface | Downgraded? |
|---|---|---|---|
| Consumer completes a prepared visual migration change and canonical references are promoted | yes: exit 0, project declaration, canonical bytes equal evidence, archived evidence retained | compiled `givn` binary via `GIVN_BIN` | no |
| A clean project without migration requirements receives one managed upgrade commit | yes: exit success, version, one allowlist-only revision, no migration change, terminal transcript | compiled `givn` binary via `GIVN_BIN` | no |
| Canonical E2E policy is emitted by specs instructions | yes: stdout contains the canonical policy, declared evidence layout, and no legacy wording | compiled `givn` binary via `GIVN_BIN` | no |
| A declared visual change with complete screen references passes review | yes: exit 0 after `givn check review --change` | compiled `givn` binary via `GIVN_BIN` | no |
| Consumer generates the development report for a change | yes: CLI path, report phases/placement, and browser capture at both capture sizes | compiled `givn timeline` plus Playwright `BrowserDriver` over `file://` | no |
| Consumer opens the generated development report in a browser (change, topic) | yes: browser title, heading, landmarks, current state, phases, longest step, mobile layout | Playwright `BrowserDriver` over `file://` | no |
| Consumer reads a change's linked ideation group | yes: rendered ideation group order, names, statuses, expanded lanes | Playwright `BrowserDriver` | no |
| Consumer expands a workflow phase and sees its lanes | yes: vertical axis, lanes, zoom controls, focus order and focus ring, Enter/Space/Escape behavior | Playwright `BrowserDriver` | no |
| Consumer selects a timeline element and reads its details | yes: selected lane, log facts, tool call id, bounded content region, keyboard lane selection | Playwright `BrowserDriver` | no |
| Consumer zooms the timeline to a shorter time range | yes: rendered range narrows, reduced motion removes transitions, bounded ticks, mobile state | Playwright `BrowserDriver` | no |
| Consumer opens the report of a scope with no recorded activity | yes: empty state heading/sentence/link, zero workflow DOM, focus order and focus ring | Playwright `BrowserDriver` | no |
| Consumer runs a lifecycle step and reads its recorded actions | yes: status/history CLI assertions and browser capture of the report | compiled `givn` binary plus Playwright `BrowserDriver` | no |
| Consumer reads the development record as machine-readable output | yes: every entry with kind, scope, duration; browser capture | compiled `givn` binary plus Playwright `BrowserDriver` | no |
| Consumer installs the agent reporter and its reported activity lands in the record (omp, opencode, claude, maki) | yes: reporter run, record JSON fields, best-effort description, untracked history, browser capture | compiled `givn` binary, generated harness reporters, plus Playwright `BrowserDriver` | no |

Every `@e2e` Then asserts an observable result at the named interface; no scenario relies only on repository state, and no browser scenario uses HTTP or in-page `fetch()`.

### 6. Browser-UI classification

The development report rendered by `givn timeline` is HTML/CSS/JS and therefore a Web UI. The ten development-report, development-record, and agent-activity-reporting `@e2e` scenarios render that report and drive it through the locked Playwright driver (`e2e/browser/package.json` pins 1.64.1) over `file://`, with `prefers-reduced-motion: reduce` emulated and animations disabled for captures. The migration, upgrade, guidance, and review actions are CLI surfaces with no rendered page; the opposite classification (a rendered page is a Web UI) does not hold for them and a browser driver is not applicable. The declared `none` and `cli` migration paths keep their documented exemptions and transcript contract.

### 7. E2E test-level check

Canonical E2E policy read with `givn instructions specs --change migrate-visual-contract`. Each normalized interaction entry has one `@e2e` scenario; variants and error cases are regular scenarios.

| Capability | Added `@e2e` scenarios | Distinct actions? | Over-produced? |
|---|---|---|---|
| `visual-contract-migration` | 1 added | yes: complete a prepared visual migration change | no |
| `apply-a-managed-upgrade` | 0 added; 1 modified existing | existing managed upgrade action | no |
| `prose-consolidation` | 0 added; 1 modified existing | existing canonical E2E guidance request | no |
| `visual-review-gate` | 0 added; 1 modified existing | existing review check action, moved to the declared path | no |
| `development-report`, `development-record`, `agent-activity-reporting` | 0 added; 10 modified existing | existing report, record, and reporter actions keep their one smoke each; reference steps added | no |
| `user-interface-declaration`, `screen-reference-promotion`, `initialize-a-project` | 0 added | existing actions only; new scenarios are regular variants | no |

`verify.command` is `./run-tests.sh --non-e2e` (regular tags `not @e2e and not @givn.removed`) and `verify.e2e_command` is `./run-tests.sh --e2e` (the standalone `e2e` package selects `@e2e` and excludes `@givn.removed`), read literally from `givn/commands.yaml`; both receive the same `GIVN_FEATURES` path from `givn check tasks`.

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | receipt at `6059579d`: 51 total, 51 passed, 0 failed, 0 skipped | receipt at `6059579d`: 18 total, 18 passed, 0 failed, 0 skipped | yes |

This is not an adopted rebuild, so no component test level applies.

### 8. Duplicate-implementation check

`verify.e2e_command` invokes `./run-tests.sh --e2e`, which builds the product and ready fixture and runs `(cd e2e && CARGO_TARGET_DIR=target/e2e-package cargo test --locked --manifest-path ../Cargo.toml --test e2e_runner)`. The target is `e2e/tests/e2e_runner.rs`, which loads `e2e/tests/steps/` and the harness and reads the shared feature corpus through `GIVN_FEATURES`; `e2e/Cargo.lock` is checked for product packages.

| Capability | File(s) verify.e2e_command invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| all added, modified, and retained `@e2e` actions | `e2e/tests/e2e_runner.rs`, `e2e/tests/steps/*.rs`, `e2e/tests/harness/*.rs` | No second `@e2e` package or parallel `@e2e` implementation. `tests/steps/` holds the component-tier step definitions and drives the same compiled binary; its `*_e2e_steps.rs` names are component bindings compiled with the product crate, not the standalone `@e2e` package. The only untracked entries are generated verification and `visual-diff.md` files. | no |

### 9. Design.md conformance check

| Decision or area | `design.md` says | Actually built | Matches? | Adjustment recorded in design.md? |
|---|---|---|---|---|
| D1 upgrade preparation boundary | Below-1.1.0 migration-free upgrade prepares `migrate-visual-contract-1-1-0` with `visual-migration.yaml`, proposal, config lock, separate commit, strong hint; existing changes preserved; release precedence | `src/visual/migration.rs`, `src/cli/visual_migration.rs`, `src/cli/upgrade.rs`, `src/cli/migration.rs`, `assets/migrations/visual-contract/proposal.md`; scenarios and e2e | yes | yes (parseable-version guard recorded) |
| D2 rejected legacy path | `legacy.rs` deleted; shared refusal in lint, check design, review, archive, visual, status; guidance branches removed; historical archives readable | shared `LEGACY_VISUAL_PATH_REFUSAL` in `src/config/user_interfaces.rs`; `src/visual/legacy.rs` absent; guidance/template conditionals removed; scenarios and e2e | yes | n/a |
| D3 normal visual migration | No `Baseline references:` grammar, no import command or migration-only evidence; legacy screenshots historical only | existing declared gates and promotion only; new migration scenarios assert refusal and no copied legacy evidence | yes | n/a |
| D4 version trigger, release precedence, package version | `Cargo.toml` 1.1.0; missing/unparseable marker below 1.1.0; release pending detection and catalog routes before visual preparation; separate `visual-migration.yaml` | `Cargo.toml` 1.1.0, `Cargo.lock`; `is_version_below_target` plus the parseable-version guard in `src/cli/migration.rs`; release precedence scenario; `migration.yaml` reading unchanged | yes | yes (guard and affected-module row recorded) |
| D5 declared web/tui upgrade behavior | Preserve project-authored visual files and `ise.yaml` byte-for-byte; retention and missing-artifact advisories; no invented content | `VisualRetention::keep_coverage_advisory`, `VisualMigrationPreparation::report_declared_project_advisories`, scenarios cover preserved bytes, retained/retention advisories, missing artifacts, unreadable Ise advisory | yes | yes (review-closure scenarios recorded) |
| D6 `none` and `cli` migrations | No screen references; CLI keeps transcript contract; neither stays undeclared | declaration reader gates, migration scenarios, review gate scenarios | yes | n/a |
| D7 Givn self-migration and repository files | Config 1.1.0 with `[cli, web]`, `docs/design/tokens.json`, development-report screen description, 20 references, browser harness screens evidence path, ten reference-step scenarios | files exist; `e2e/tests/harness/browser.rs` resolves `GIVN_FEATURES` change evidence with `target/visual-evidence` fallback; ten scenarios record both sizes; archive promotion pending | yes | yes (keyboard/focus conformance and README documentation recorded) |
| Visual Design Contract, Components, commands, file layout | Existing commands and component modules; no new crate; Playwright 1.64.1; CLI/file layout per tables | matches module table and affected paths; `src/cli/migration.rs` now carries the parseable-version guard; no new dependency; Playwright locked | yes | yes (affected-module and documentation rows updated) |
| Interaction Coverage Matrix | Every inventory entry of the touched owning use cases listed | 67 matrix rows match 67 inventory entries with no extras | yes | yes (41 unchanged rows added during review closure) |

No substantive deviation, command change, file-layout change, or Component-interface change remains. The review closure's report keyboard/focus conformance and coverage scenarios were recorded in `design.md`; `design-review.md` remains the signed design review for this plan.

### 10. Interaction coverage verification

All 67 inventory entries in the owning use-case documents (`archive-change`, `create-change`, `declare-user-interfaces`, `initialize-project`, `migrate-visual-contract`, `rebuild-in-working-tree`, `upgrade-a-project`, `verify-change`, and `inspect-development-history`) map to 67 matrix rows, an existing `@e2e` scenario with a matching title, and the promised driving mechanism confirmed in the e2e step definitions and harness.

| Inventory entry | Matrix row exists? | @e2e scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| `archive-change` / `archive-proof`: archive a completed change | yes | Consumer archives a completed change and receives a proven archive | Run `givn archive --change <id>` and read stdout/stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `archive-proof`: repair a blocked archive | yes | Consumer repairs a blocked archive and the rerun proves it | Repair the fixture and rerun `givn archive`. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `archive-proof`: inspect an unproven archive candidate | yes | Consumer inspects an unproven archive candidate | Run `givn status --change <id>` and read archive state. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `archive-proof`: archive a change after documentation-only review edits | yes | Consumer archives a change after documentation-only review edits and the proof is reused | Run `givn archive` after a doc-only edit and read the receipt. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `grouped-merge-for-new-capabilities`: archive a new capability | yes | Consumer archives a new capability and the merged spec lands in its declared use case | Run `givn archive` and read the permanent spec. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `preserve-scenario-docstrings`: archive a modified scenario | yes | Consumer archives a modified scenario and the permanent spec keeps the docstring | Run `givn archive` and read the permanent feature. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `extract-coverage-gate`: archive with coverage | yes | Consumer archives a change with coverage enabled and the coverage summary appears in README | Run `givn archive` and read README. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `enforce-post-merge-e2e-gate`: archive an E2E delta | yes | Consumer archives a delta that adds e2e scenarios and is blocked without a configured runner | Run `givn archive` without a configured e2e runner and read stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `require-merged-step-definitions`: archive a change whose delta step definitions are already in the permanent test tree | yes | Consumer archives a change whose delta step definitions are already in the permanent test tree | Run `givn archive` and read exit status. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `require-durable-retained-paths`: archive a change whose declared retained paths survive the move (the refusal cases are regular variants) | yes | Consumer archives a change whose declared retained paths survive the move | Run `givn archive` and read exit status. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `archive-change` / `screen-reference-promotion`: archive a visual change and promote the approved references | yes | Consumer archives a visual change and the approved references are promoted | Spawn `givn archive --change`; assert canonical bytes equal evidence and archived evidence remains. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `prose-consolidation`: request canonical E2E guidance | yes | Canonical E2E policy is emitted by specs instructions | Run `givn instructions specs --change visual-ui-review` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `prose-consolidation`: synchronize and inspect generated E2E guidance | yes | Generated guidance points to the canonical E2E policy | Run `givn skills sync` and read generated guidance. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `visual-design-contract`: request the design guidance for a visual interface | yes | Author requests the visual design contract guidance | Spawn `givn instructions design --change` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `visual-design-contract`: read the synchronized design and step guidance | yes | Synchronized guidance defines the contract approval and capture mechanics | Spawn `givn skills sync` and `givn instructions` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `change-release-note`: create a change | yes | A new change's proposal carries the release-note field | Run `givn new <id>` and read the proposal. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `change-release-note`: read the proposal guidance | yes | The proposal guidance requires a release note | Run `givn instructions proposal --change <id>` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `change-release-note`: read the generated implementation guidance | yes | The generated implementation guidance shares the release note | Run `givn instructions tasks` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `ise-rebuild-decision`: read the design guidance for a rebuilding change (design-review guidance and the three axes are variants) | yes | The design guidance requires one Ise rebuild decision for a rebuilding change | Run `givn instructions design --change <id>` and read stdout; run `givn instructions design --change visual-ui-review` in an ISE-enabled project fixture (`a Givn project with the ise addon enabled and the skills synchronized`) for the ISE-conditional rebuild visual verification obligation; rebuild fixture checked with `givn check design`. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `rebuild-finding`: read the review guidance after a rebuild (the proposal guidance and the four outcomes are variants) | yes | The review guidance requires one rebuild finding outcome before any fix | Run `givn instructions review --change visual-ui-review` in an ISE-enabled project fixture (`a Givn project with the ise addon enabled and the skills synchronized`) and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `create-change` / `visual-reference-step`: add a visual reference step mid-scenario | yes | Consumer records a visual reference step and validates its canonical path | Spawn `givn check design` on a delta with reference steps and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `declare-user-interfaces` / `user-interface-declaration`: declare user interfaces in `givn/config.yaml` and observe the active gate | yes | Consumer declares user interfaces and the visual contract gates become active | Spawn `givn check design --change` after writing `user-interfaces`. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `initialize-project` / `initialize-a-project`: select agent targets in the interactive terminal (the fresh default addon posture is asserted here) | yes | Consumer selects agent targets during interactive init | Drive `givn init` through the existing `script` PTY helper and read the terminal transcript. | PTY `script` helper drives `givn init` and reads the terminal transcript | yes |
| `initialize-project` / `initialize-a-project`: initialize with an explicit noninteractive target selection (SCM backend, no-SCM, and `--no-addons` are precondition variants) | yes | Consumer runs init non-interactively and gets opencode skills | Spawn `givn init --agents opencode` in a temp root and read stdout/config. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `initialize-project` / `initialize-a-project`: resynchronize selected targets | yes | Consumer re-syncs skills after init and the selection is honoured | Spawn `givn skills sync` and inspect generated skills. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `initialize-project` / `enable-optional-addons`: enable an optional addon (the Ise-configuration scaffold is a variant) | yes | Consumer enables the outline addon and it is listed as enabled | Run `givn addons enable outline` and read the listing. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `initialize-project` / `enable-optional-addons`: disable an optional addon | yes | A consumer disables another addon while ise stays enabled | Run `givn addons disable <name>` and read the listing. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `initialize-project` / `enable-optional-addons`: list the registered addons | yes | A consumer lists addons and each declared default is reported | Run `givn addons list` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `initialize-project` / `enable-optional-addons`: list addons with their materialized files | yes | Consumer lists addons and sees each addon's materialized files reported | Run `givn addons list` and read the file report. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `migrate-visual-contract` / `visual-contract-migration`: complete a prepared visual migration change | yes | Consumer completes a prepared visual migration change and canonical references are promoted | Spawn `givn upgrade`, then `givn check tasks`, `givn check review`, and `givn archive` in a prepared legacy web project; read stdout and canonical/archived evidence files. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `rebuild-in-working-tree` / `clean-replaceable-source`: remove the replaceable source, wholly without a path or for named component paths (both backends, the dry run, and every refusal are variants of this action) | yes | Developer cleans the whole replaceable source from the working tree | Run `givn ise clean` and read the working tree and report. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `rebuild-in-working-tree` / `check-frozen-specification`: confirm that the Specification and the End-to-end tests stayed unchanged since the base revision (changed, missing, and added paths and an unknown revision are variants of this action) | yes | Verifier confirms the Specification stayed frozen during the rebuild | Run `givn ise check --since HEAD~1` and read the report. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `rebuild-in-working-tree` / `check-frozen-specification`: report a sibling source change as outside a component's rebuild scope | yes | A component check reports a sibling source change as outside scope | Run `givn ise check --since <base> src/component` and read the report. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `rebuild-in-working-tree` / `verify-rebuild-visuals`: rebuild a declared screen and re-record every canonical reference | yes | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | Run `givn check review --change visual-rebuild`; assert exit 0 and `visual-diff.md` lists every canonical reference. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `upgrade-a-project` / `apply-a-managed-upgrade`: run a managed upgrade (a below-1.1.0 project preparing a visual migration change, a declared web project preserving its files, and an absent, edited, or `ise`-disabled Ise configuration are precondition variants) | yes | A clean project without migration requirements receives one managed upgrade commit | Spawn `givn upgrade` in a temp project and read stdout, revision shape, and prepared change files. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `upgrade-a-project` / `apply-a-managed-upgrade`: request project-state instructions with an unfinished 1.0 transition | yes | Instructions surface an unfinished 1.0 transition | Spawn `givn instructions` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `upgrade-a-project` / `apply-a-managed-upgrade`: invoke a retired engine command | yes | A consumer invoking a retired engine command is told it does not exist | Spawn `givn spec index` and read stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `upgrade-a-project` / `apply-a-managed-upgrade`: invoke the retired history rewrite command | yes | A consumer invoking the retired history rewrite command is told it does not exist | Spawn `givn rewrite-history` and read stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `upgrade-a-project` / `apply-a-managed-upgrade`: archive a maintenance migration | yes | A completed maintenance migration can be archived without a product specification | Spawn `givn archive` and read stdout/archive directory. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `validate-artifact-ids`: check an unknown artifact | yes | Consumer invokes givn check with an unknown artifact and gets a helpful error | Run `givn check <unknown>` and read stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `visual-review-gate`: run the review check on a visual change | yes | A declared visual change with complete screen references passes review | Spawn `givn check review --change` against a declared fixture and read stdout/stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `visual-review-gate`: read the visual review guidance | yes | Review guidance requires the visual verdict and persona lenses | Spawn `givn instructions review --change` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `spec-overlap-gates`: detect a duplicate title | yes | A duplicate title across two permanent spec files is a hard error | Run `givn lint` in a fixture with duplicate titles and assert exit 3. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `spec-overlap-gates`: inspect duplicate JSON | yes | The json output reports duplicate-title findings machine-readably | Run `givn lint --json` and parse stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `resolve-change-directories`: run integrity in a change | yes | Consumer runs the integrity check on a change inside givn/changes and the correct directory is detected | Run `givn check review --change <id>` inside `givn/changes/`. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `resolve-change-directories`: reject placeholder commit evidence | yes | Integrity check detects a placeholder COMMIT hash in tasks.md and fails | Run `givn check review --change <id>` with a placeholder and assert failure. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `check-specification-health`: lint the specification corpus (the three Ise-configuration findings are data variants of this action) | yes | All clean .feature files report a clean summary on stdout | Run `givn lint` and read stdout and stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `givn-workflow-enforcement`: run the change-scoped checks | yes | Consumer runs check tasks and receives a change verification receipt | Run `givn check tasks --change <id>` and read the receipt. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `givn-workflow-enforcement`: run the design check on an enforced change | yes | Consumer runs check design on an enforced change and is blocked without a decision | Run `givn check design --change <id>` and read exit status and stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `givn-workflow-enforcement`: run the review check on an enforced rebuild | yes | Consumer runs check review on an enforced rebuild and receives the evidence failure | Run `givn check review --change <id>` and read exit status and stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `givn-workflow-enforcement`: request bare-check guidance without execution | yes | Consumer invokes bare check and receives explicit non-executing guidance | Run `givn check` and read stdout. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `givn-workflow-enforcement`: write a runner result | yes | The result helper writes four counts without a scope | Run `givn test-result` and read the result file. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `givn-workflow-enforcement`: run the review check on a change with use-case schema errors | yes | Consumer runs review and receives every use-case schema problem in one pass | Run `givn check review --change <id>` and read stderr. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `visual-diff-report`: read the generated visual diff report for an affected screen state | yes | Consumer reads the generated visual diff report for an affected screen state | Run `givn check review --change diff-change`; read `visual-diff.md` and assert status, paths, and relative embeds. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `visual-approval`: request visual approval for a visual change | yes | Consumer requests visual approval and receives a pending request | Run `givn visual request --change visual-change` in a declared web fixture; assert exit 0, request JSON fields, and `visual-diff.md` embeds. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `visual-approval`: approve a pending visual approval request | yes | Consumer approves a pending visual approval and receives a receipt | Run `givn visual approve --change visual-change` against a pending request; assert exit 0 and receipt fields. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `verify-change` / `visual-approval`: reject a pending visual approval request | yes | Consumer rejects a pending visual approval and receives a rejection receipt | Run `givn visual reject --change visual-change --note ...`; assert exit 0 and rejected receipt fields. | Compiled `givn` binary via `GIVN_BIN` / `e2e/tests/harness`; asserts exit status, stdout/stderr, or generated files | yes |
| `inspect-development-history` / `development-record`: run a lifecycle command | yes | Consumer runs a lifecycle step and reads its recorded actions | Render the report in Playwright and record the `lifecycle-actions` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-record`: read the development record | yes | Consumer reads the development record as machine-readable output | Render the report in Playwright and record the `machine-readable` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `agent-activity-reporting`: report agent activity from a supported harness | yes | Consumer installs the agent reporter and its reported activity lands in the record | Render the report in Playwright and record the `reported-activity` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-report`: generate the development report for a change | yes | Consumer generates the development report for a change | Render the report and record `development-report/360x780--generated.png` and `...1920x1080--generated.png` through the Playwright browser driver. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-report`: open the report in a browser | yes | Consumer opens the generated development report in a browser | Navigate Playwright to the generated `report.html` and record the `opened` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-report`: read a change's linked ideation | yes | Consumer reads a change's linked ideation group | Drive the report through Playwright, expand the linked group, and record the `linked-group` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-report`: open the report of a scope with no recorded activity | yes | Consumer opens the report of a scope with no recorded activity | Open the empty report in Playwright and record the `empty` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-report`: expand a workflow phase | yes | Consumer expands a workflow phase and sees its lanes | Click the implement-phase expander in Playwright and record the `expanded` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-report`: select a timeline element | yes | Consumer selects a timeline element and reads its details | Click the `Architect.Scout` lane in Playwright and record the `selected` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |
| `inspect-development-history` / `development-report`: zoom the timeline | yes | Consumer zooms the timeline to a shorter time range | Click the zoom control in Playwright and record the `zoomed` state at both sizes. | Playwright `BrowserDriver` over `file://` navigates/clicks/evaluates the rendered report and captures the visual evidence | yes |

### 11. Local environment check

`cargo run --quiet -- instructions` (the `run.command` in `givn/commands.yaml`) exits 0 and prints the instruction contract; the design's `cargo run -- upgrade` is the same local CLI entry point and no server, port, database, container, or digital twin exists. The browser tier uses only `file://` report URLs and the locked Playwright driver. No digital twin is required or omitted.

### Findings found and fixed during review closure

1. **Report keyboard and focus contract.** The development-report Screen description and design system require Tab focus order with a visible 2 px accent focus ring, Enter/Space phase expansion and lane selection, and Escape collapse; the report had no Escape handler, links lacked the accent focus ring, and the browser test level had no focus or keymap assertions. Fixed in `017f0f71` (`assets/timeline/report.html`, `e2e/tests/steps/development_report_e2e_steps.rs`) and the expanded, selected, and empty delta scenarios now assert the contract in the real browser; recorded in `design.md`.
2. **Unparseable configuration version marker.** Release route resolution parsed the marker before the below-1.1.0 visual trigger, so `incompatible` and `1.2.3.4` markers failed `givn upgrade` instead of being treated as below `1.1.0`. Fixed in `017f0f71` with `is_parseable_version` in `src/cli/migration.rs` and the guard in `src/cli/upgrade.rs`; the new version-marker Scenario Outline covers absent, unparseable, and extra-component markers.
3. **Coverage gaps (bucket 2).** Added regular scenario variants and fixtures in `017f0f71` for malformed metadata field validation (`schema_version`, `kind`, empty field), the missing/unparseable version marker, metadata in another active change, retained and no-file retention advisory branches, the unreadable Ise advisory branch, and legacy approve/reject decisions; completed the 41 missing unchanged rows of the Interaction Coverage Matrix; extended the status scenario with an unrelated active change to cover the pending-change scan filter. Added the `visual-approval` capability routing row in `proposal.md` for the new legacy decision scenario.
4. **README and documentation.** README Quick Start and Configuration now record the required `user-interfaces` declaration in 1.1.0, the rejected legacy path, and the `givn upgrade` prepared migration change. `docs/reference.md` status wording and the earlier ADR-010/ADR-028 legacy-path statements were updated or marked superseded. The `migrate-visual-contract` use-case Trigger no longer names `givn upgrade` as mechanism vocabulary.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | The delta use-case documents for `migrate-visual-contract`, `upgrade-a-project`, `declare-user-interfaces`, `create-change`, `verify-change`, `archive-change`, `initialize-project`, and `rebuild-in-working-tree`, plus `inspect-development-history`, keep their goals, rules, guarantees, capabilities, and interaction inventories; the new migration rules match D1-D7 and the scenarios | yes |
| Capability ownership and typed relationships preserved | `visual-contract-migration` is NEW in `migrate-visual-contract`; existing capabilities remain under their owners; `visual-approval` is extended under `verify-change`; Includes and Extends edges are unchanged | yes |
| Confirmed Persona-relevant outcomes preserved | `developer--primary-user`, `givn-maintainer--owner`, and `agent--technical-role` remain review lenses; no Persona invented or promoted | yes |
| Actors remain distinct from Persona biographies | Gherkin names Developer and supporting roles; Persona files remain stakeholder review context | yes |
| Use-case scope rejection criteria | No goal conjunction, missing primary actor, placement failure, mutation under an observing goal, unreferenced extension, inconsistent precondition, mechanism vocabulary in Goal/Trigger/guarantees, channel-shaped name, oversized leaf, or relationship misuse is present in the new or changed use-case text | yes |
| Migration ledger and coverage evidence, if applicable | Not an adopted rebuild or migration ledger; coverage evidence is recorded below | n/a |

PERSONAS: developer--primary-user

| Confirmed Persona | Goal | Finding | Persona review |
|---|---|---|---|
| `developer--primary-user` | Receive the upgrade hint, complete or abandon the prepared visual migration change, and read the migrated development report | No unresolved finding; the hint, scaffold, declared gate refusals, and rendered report states support the goal | Reviewed; satisfied |
| `givn-maintainer--owner` | Maintain the 1.1.0 boundary, metadata separation, legacy removal, self-migration, and normal promotion | No unresolved finding; metadata, version guard, preservation, and promotion evidence are consistent | Reviewed; satisfied |
| `agent--technical-role` | Follow declared-only guidance, derive migration tasks, and record reference steps | No unresolved finding; guidance has no legacy branch, the migration proposal asks for project-specific tasks, and reference steps are the explicit contract | Reviewed; satisfied |

## Deferred mandatory checks

None. No mandatory check was deferred and no operator decision is required.

## Visual Review

Contract: `Interface: web`; Screen `development-report`; states `generated`, `opened`, `linked-group`, `expanded`, `selected`, `zoomed`, `empty`, `lifecycle-actions`, `machine-readable`, `reported-activity`; declared web capture sizes `360x780` and `1920x1080` from `docs/design/tokens.json`. The frozen `visual-approval` policy is `optional` in `config-lock.yaml`, so no Visual approval receipt is required; no human approval question applies.

Evidence completeness: every `record visual reference` step resolves to `evidence/visual/screens/development-report/<size>--<state>.png`. All 20 files are present, non-empty, have a valid PNG header, and match their declared capture dimensions (validated 20/20). The generated `visual-diff.md` lists all 20 references as `new`, with `(none)` before and relative `after` embeds, and lists no changed or removed references. The listed removed references are none; the contract has no `Removed references` entries.

| @e2e Scenario | Screen | Screen capture size | Evidence file (seen) | Present and non-empty? |
|---|---|---|---|---|
| Consumer generates the development report for a change | development-report | 360x780, 1920x1080 | `360x780--generated.png`, `1920x1080--generated.png` | yes, valid PNG and dimensions |
| Consumer opens the generated development report in a browser | development-report | 360x780, 1920x1080 | `360x780--opened.png`, `1920x1080--opened.png` | yes, valid PNG and dimensions |
| Consumer reads a change's linked ideation group | development-report | 360x780, 1920x1080 | `360x780--linked-group.png`, `1920x1080--linked-group.png` | yes, valid PNG and dimensions |
| Consumer expands a workflow phase and sees its lanes | development-report | 360x780, 1920x1080 | `360x780--expanded.png`, `1920x1080--expanded.png` | yes, valid PNG and dimensions |
| Consumer selects a timeline element and reads its details | development-report | 360x780, 1920x1080 | `360x780--selected.png`, `1920x1080--selected.png` | yes, valid PNG and dimensions |
| Consumer zooms the timeline to a shorter time range | development-report | 360x780, 1920x1080 | `360x780--zoomed.png`, `1920x1080--zoomed.png` | yes, valid PNG and dimensions |
| Consumer opens the report of a scope with no recorded activity | development-report | 360x780, 1920x1080 | `360x780--empty.png`, `1920x1080--empty.png` | yes, valid PNG and dimensions |
| Consumer runs a lifecycle step and reads its recorded actions | development-report | 360x780, 1920x1080 | `360x780--lifecycle-actions.png`, `1920x1080--lifecycle-actions.png` | yes, valid PNG and dimensions |
| Consumer reads the development record as machine-readable output | development-report | 360x780, 1920x1080 | `360x780--machine-readable.png`, `1920x1080--machine-readable.png` | yes, valid PNG and dimensions |
| Consumer installs the agent reporter and its reported activity lands in the record | development-report | 360x780, 1920x1080 | `360x780--reported-activity.png`, `1920x1080--reported-activity.png` | yes, valid PNG and dimensions |

The vision review ran in this recorded context and saw every listed state screenshot at both capture sizes (`360x780--<state>.png` and `1920x1080--<state>.png` for all ten states). Baseline holds: one real page title and `h1` heading (`Development report`), `header` and `main` landmarks, every control visibly labelled or accessibly named, no internal state identifier in the rendered chrome, no duplicated visible content (the text view steps aside when the hybrid view renders), a designed empty-state presentation with heading, sentence, and link back, configured language `en` with English copy, and reduced motion honored (emulated `prefers-reduced-motion: reduce` with transitions removed and asserted by the zoom step). Interaction review covers the Screen description's keymap, focus, overlay, and motion rules: there is no overlay, the lane log is an inline labelled region, focus order and the 2 px accent focus ring are asserted by a real Tab walk, Enter/Space expansion and lane selection and Escape collapse are asserted through real key presses, and reduced motion is asserted. No finding names a contract rule or failed Persona goal; all three Persona findings have the outcome `satisfied`.

VISUAL-REVIEW: PASS

## Retirements

N/A: no capability is tagged `@givn.retired`. The 35 `@givn.removed` delta entries withdraw legacy-acceptance scenarios and the superseded legacy `@e2e` title; no capability is retired.

## Arc42 implementation conformance

`arc42.md` has all 12 rows with explicit Yes and a reason; all twelve chapters are marked affected and were opened and compared against `design.md`, `tasks.md`, and the implementation.

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? |
|---|---|---|---|---|---|---|
| Visual interface contract capability row and 1.1.0 migration | `docs/arc42/01-introduction-and-goals.md` | Yes: row updated | Overview, D1-D7 | all batches | chapter row; migration and gate implementation | yes |
| TC-56 declaration/refusal, TC-57 durable contract, TC-58 approval policy | `docs/arc42/02-architecture-constraints.md` | Yes: TC-56, TC-57, TC-58 updated | Decisions D2-D6 | refusal, upgrade, migration, approval batches | `src/config/user_interfaces.rs`, `src/visual/`, `src/cli/upgrade.rs`, review/archive gates | yes |
| Project configuration and scope cutover | `docs/arc42/03-context-and-scope.md` | Yes: configuration row and scope bullet updated | Overview, Data Model | upgrade/migration batches | configuration reader and prepared change | yes |
| Strategy: rejected legacy path and normal visual migration | `docs/arc42/04-solution-strategy.md` | Yes: strategy row and paragraph updated | Overview | all batches | shared visual Components behind existing commands | yes |
| Building blocks `cli::visual_migration`, `visual::migration`, `cli::upgrade` | `docs/arc42/05-building-block-view.md` | Yes: module rows updated | Architecture Impact, Component table | all batches | `src/cli/visual_migration.rs`, `src/visual/migration.rs`, `src/cli/upgrade.rs` | yes |
| Runtime 6.6, 6.23, 6.24 upgrade preparation and declared-only gate | `docs/arc42/06-runtime-view.md` | Yes: sections updated and 6.24 added | Command behavior, Gate dispatch | upgrade/migration/review batches | command paths, scenarios, and diagrams | yes |
| Deployment 1.1.0, prepared change files, 7.5 upgrade | `docs/arc42/07-deployment-view.md` | Yes: footprint, rows, and 7.5 updated | Data Model, Command behavior | upgrade/migration batches | prepared change files and config version | yes |
| Crosscutting 8.11a lock, 8.17 visual discipline, declaration/evidence/legacy sections | `docs/arc42/08-crosscutting-concepts.md` | Yes: sections updated | Data Model, Command Ownership | all batches | lock writer, refusal message, retention, and gates | yes |
| ADR-010, ADR-023, ADR-028 amendments and superseded wording | `docs/arc42/09-architecture-decisions.md` and ADR files | Yes: current-amendment rows and amendments present | Decisions D1-D7 | docs batches and review closure | `ADR-010-manifest-overlay.md`, `ADR-023-versioned-config-upgrade.md`, `ADR-028-hooks-and-mandatory-checks.md` | yes |
| QC-17, QC-18, QC-19 quality requirements | `docs/arc42/10-quality-requirements.md` | Yes: QC-17/18 updated and QC-19 added | Decisions D2-D6 | review/archive/upgrade batches | lint/check/review/archive/upgrade evidence | yes |
| R-146-R-148 and R-182-R-183 risks | `docs/arc42/11-risks-and-technical-debt.md` | Yes: risk rows updated/added | Risks and Limits | all batches | refusal and preservation evidence | yes |
| Chapter 12 glossary link and domain model | `docs/arc42/12-glossary.md`, `docs/glossary.md`, `docs/domain-model.md` | Yes: term and project configuration record updated; chapter 12 links the glossary | Decisions, Data Model | documentation batches | glossary term, internal term, domain model row | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every relevant Arc42 fact or decision is represented in `design.md` and mapped to tasks.
- [x] The completed implementation follows those facts and decisions; evidence names built files, commands, tests, or observable results.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapters and the change assessment.
- [x] No mismatch remains; the ADR superseded wording and affected-module record were corrected and checked here.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` holds the change's terms: `Visual migration change` is added with genus, contrast, and the concrete `migrate-visual-contract-1-1-0` sentence; `docs/internals-glossary.md` records `visual-migration.yaml` as a technical term distinct from release `migration.yaml`. The specs, design, code symbols (`VisualMigrationChange`, `VisualMigrationPreparation`, `VisualRetention`, `UserInterfaceDeclaration`), and guidance use `User interface`, `Screen`, `Screen capture size`, `Screen state`, `Screen description`, `Screen reference`, `Visual Design Contract`, `Visual evidence`, `Visual reference step`, `Visual diff report`, and `Visual approval receipt` consistently; no stale legacy-acceptance wording remains in README, reference, glossary, or ADR entry points (the earlier ADR paragraphs are marked superseded).

Structural impact: the change adds no bounded context, aggregate, or relationship. `docs/domain-model.md` keeps its established diagram and relationships; the Project configuration row now records the 1.1.0 rejected legacy path and upgrade-prepared visual migration change and links `upgrade-a-project`. No structural diagram edit was required, so the rendered model remains unchanged.

## Coverage

**Coverage result:** `GIVN_FEATURES=givn/changes/migrate-visual-contract/specs ./measure-coverage.sh` and `./merge-coverages.sh` on the committed candidate: changed production lines covered `940/1023` (91.9%); merged instrumented source lines `12543/29514` (42.5%); non-E2E report `9702/29514` (32.9%); E2E report `10961/29514` (37.1%). The delta-scoped percentages reflect the delta corpus; the archive coverage gate re-measures the merged candidate and is authoritative. Branch instrumentation reports 0/0 under the pinned stable Rust 1.97.1 toolchain (`cargo-llvm-cov --branch` needs nightly), the project's coverage command reports `0/0` branches and README `n/a`, and no instrumentation was removed.

## Coverage gap classification

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| `src/visual/migration.rs` metadata read I/O error (65-69), embedded proposal asset missing (153-156) | 65-69, 153-156 | Legitimately hard to test (defensive I/O and compile-time embedded asset invariant) | The metadata path is found by `is_file` before reading; a read failure needs an injected filesystem error. `Assets::get_str` reads a compile-time embedded asset, so the error arm is unreachable without a broken build. |
| `src/cli/visual_migration.rs` write/rename/staging/lock/proposal I/O failures (122-134, 145-176, 238-270, 299-330), existing-change guard (114), and `ise` absent after backfill (59) | 59, 92, 114, 122-134, 145-176, 238-270, 299-330 | Legitimately hard to test (defensive I/O, unreachable backfill guard, and CLI has no fake filesystem/SCM boundary) | The post-rename commit failure is covered by the pre-commit hook scenario (report_failure output and partial state). Other write, rename, stale-staging, relative-path, and walk failures require injected OS/SCM failure; the existing-change guard is defensive after the pre-check; the `Ok(None)` Ise branch is unreachable after the managed upgrade writes an absent Ise configuration; the screen-description load error is a read-dir/read-file I/O error only. The unreadable Ise advisory branch is now covered by the new scenario. |
| `src/cli/instructions.rs` default-rebuild implement plumbing (281, 290), project-level instruction lookup (339) | 281, 290, 339 | Covered by retained permanent corpus after delta merge (not a gap) | The retained `obtain-effective-guidance` and `default-rebuild` scenarios exercise these branches in the merged candidate; the new legacy guidance notice runs through the covered shared renderer. |
| `src/cli/status.rs` display-branch call sites (85, 105, 108, 122) | 85, 105, 108, 122 | Covered by retained permanent corpus after delta merge (not a gap) | The legacy status scenario covers the new refusal path; the remaining JSON/no-change/single-change display branches are pre-existing and exercised by retained permanent status scenarios in the merged candidate. |
| `src/visual/approval.rs` request refusal (207) | 207 | Covered by retained permanent corpus after delta merge; new approve/reject refusal covered by the review-closure scenario | The retained `A legacy project cannot request visual approval` scenario covers request; `017f0f71` covers approve and reject. |
| `src/visual/contract.rs` declared legacy-field refusals and non-visual durable-validation return (51-70, 76, 224) | 51-70, 76, 224 | Covered by retained permanent corpus after delta merge (not a gap) | Retained permanent `visual-design-contract` and `user-interface-declaration` scenarios assert these refusal messages and the non-visual return. |
| `src/cli/upgrade.rs` error-propagation `?` lines (84, 88) and unreachable no-managed-revision guard (138); `src/integrity_hook.rs` no-project-root guard (117) and config-read propagation (123) | 84, 88, 138; 117, 123 | Legitimately hard to test (defensive error propagation and guards) | The normal and failure paths are covered; the remaining lines are `?` error arms and invariant guards that require an earlier unexpected failure or a change directory outside the project root. |
| Coverage instrumentation | branch 0/0 | Legitimately hard to test (toolchain constraint) | Pinned stable Rust rejects branch coverage; no instrumentation was removed and the archive gate re-measures the candidate. |
| New/changed behavior validation gaps | schema/kind/empty metadata fields; missing/unparseable/extra version markers; other-change metadata; retention positive and no-file branches; unreadable Ise advisory; legacy approve/reject | Missing test coverage (bucket 2) | Fixed in `017f0f71` with the new regular scenarios and step bindings; all are executed by the 51-scenario non-e2e receipt. |

No dead code remains, no missing test coverage or external-input validation gap remains, and no other gap is excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "migrate-visual-contract",
  "status": "passed",
  "head": "6059579de150a947adf6428a1ac440a5df25c636",
  "command": "./run-tests.sh --non-e2e",
  "result": {"total": 51, "passed": 51, "failed": 0, "skipped": 0},
  "test_levels": {
    "non_e2e": {"status": "passed", "total": 51, "passed": 51, "failed": 0, "skipped": 0},
    "e2e": {"status": "passed", "total": 18, "passed": 18, "failed": 0, "skipped": 0}
  },
  "finished_at_unix": 1797614364
}
```

**Receipt status:** passed (51 non-e2e and 18 e2e examples, zero failed or skipped, receipt at `6059579d`).

## Overlap dispositions

For every non-contradiction shape-match finding involving this change's delta, one row. Same-capability pairs are variants; cross-capability pairs are boundaries. The one contradiction-flagged shape finding is exempted from this table by ADR-037 and recorded as a boundary in the following subsection.

| Scenario A | Scenario B | Decision |
|---|---|---|
| Canonical policy uses transcripts for terminal interfaces | Canonical policy requires evidence for every declared UI state | variant |
| An undeclared project is refused by the design check | Project lint refuses an undeclared project even when a change carries a frozen declaration | variant |
| An undeclared project is refused by the design check | A legacy project cannot record a visual approval decision | boundary |
| An undeclared project is refused by the design check | An undeclared project is refused by the review gate | boundary |
| An undeclared project is refused by the design check | A legacy project is refused by review under a required approval policy | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A legacy project cannot record a visual approval decision | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | An undeclared project is refused by the review gate | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A legacy project is refused by review under a required approval policy | boundary |
| Project lint refuses an undeclared legacy project | Change-scoped lint refuses an undeclared legacy project | variant |
| A none migration declares none without screen references | A cli migration declares cli and keeps the transcript contract | variant |
| Malformed visual migration metadata is refused without overwriting it | Malformed visual migration metadata variants are refused without overwriting them | variant |
| A legacy project cannot record a visual approval decision | An undeclared project is refused by the review gate | boundary |
| A legacy project cannot record a visual approval decision | A legacy project is refused by review under a required approval policy | boundary |
| An undeclared project is refused by the review gate | A legacy project is refused by review under a required approval policy | variant |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A declared visual change with complete screen references passes review | boundary |
| Archive accepts a declared visual change with a required approved receipt | A declared visual change with complete screen references passes review | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A declared visual change with complete screen references passes review | boundary |
| Archive accepts a backend-only declared change without promotion | A declared visual change with complete screen references passes review | boundary |
| A declared web change is accepted while docs/design is retained in keep | A declared visual change with complete screen references passes review | boundary |
| Canonical policy classifies a browser-rendered page as a Web UI | Canonical policy uses transcripts for terminal interfaces | variant |
| Canonical policy classifies a browser-rendered page as a Web UI | Canonical policy requires evidence for every declared UI state | variant |
| Design guidance names the default viewports | Canonical policy uses transcripts for terminal interfaces | boundary |
| Design guidance names the default viewports | Canonical policy requires evidence for every declared UI state | boundary |
| Design-review guidance requires an approved contract | Canonical policy uses transcripts for terminal interfaces | boundary |
| Design-review guidance requires an approved contract | Canonical policy requires evidence for every declared UI state | boundary |
| Design guidance requires breakpoints and accessibility | Canonical policy uses transcripts for terminal interfaces | boundary |
| Design guidance requires breakpoints and accessibility | Canonical policy requires evidence for every declared UI state | boundary |
| Design-review guidance records the persona review | Canonical policy uses transcripts for terminal interfaces | boundary |
| Design-review guidance records the persona review | Canonical policy requires evidence for every declared UI state | boundary |
| A declared tui change naming a mismatched interface is refused | An undeclared project is refused by the design check | variant |
| A declared tui change naming a mismatched interface is refused | Project lint refuses an undeclared project even when a change carries a frozen declaration | variant |
| A declared tui change naming a mismatched interface is refused | A legacy project cannot record a visual approval decision | boundary |
| A declared tui change naming a mismatched interface is refused | An undeclared project is refused by the review gate | boundary |
| A declared tui change naming a mismatched interface is refused | A legacy project is refused by review under a required approval policy | boundary |
| A trailing comma in a Screens line is accepted | A declared visual change with complete screen references passes review | boundary |
| A backend-only declared change records Visual change none with a reason | A declared visual change with complete screen references passes review | boundary |
| A fresh declared web change establishes the visual contract structure | A declared visual change with complete screen references passes review | boundary |
| A legacy project without a declaration keeps the existing contract behavior | A declared visual change with complete screen references passes review | boundary |
| A declared project refuses a legacy Visual Design Contract field | An undeclared project is refused by the design check | variant |
| A declared project refuses a legacy Visual Design Contract field | Project lint refuses an undeclared project even when a change carries a frozen declaration | variant |
| A declared project refuses a legacy Visual Design Contract field | A legacy project cannot record a visual approval decision | boundary |
| A declared project refuses a legacy Visual Design Contract field | An undeclared project is refused by the review gate | boundary |
| A declared project refuses a legacy Visual Design Contract field | A legacy project is refused by review under a required approval policy | boundary |
| Change-scoped lint refuses a legacy field in a declared project | An undeclared project is refused by the design check | variant |
| Change-scoped lint refuses a legacy field in a declared project | Project lint refuses an undeclared project even when a change carries a frozen declaration | variant |
| Change-scoped lint refuses a legacy field in a declared project | A legacy project cannot record a visual approval decision | boundary |
| Change-scoped lint refuses a legacy field in a declared project | An undeclared project is refused by the review gate | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A legacy project is refused by review under a required approval policy | boundary |
| A declared project refuses the legacy Interface terminal form | An undeclared project is refused by the design check | variant |
| A declared project refuses the legacy Interface terminal form | Project lint refuses an undeclared project even when a change carries a frozen declaration | variant |
| A declared project refuses the legacy Interface terminal form | A legacy project cannot record a visual approval decision | boundary |
| A declared project refuses the legacy Interface terminal form | An undeclared project is refused by the review gate | boundary |
| A declared project refuses the legacy Interface terminal form | A legacy project is refused by review under a required approval policy | boundary |
| The ejected review template shows only the declared evidence layout | The ejected review template always carries the declared evidence layout | variant |
| Consumer records a visual reference step and validates its canonical path | A declared visual change with complete screen references passes review | boundary |
| A visual reference step with a malformed path is refused | An undeclared project is refused by the design check | boundary |
| A visual reference step with a malformed path is refused | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A visual reference step with a malformed path is refused | A legacy project cannot record a visual approval decision | boundary |
| A visual reference step with a malformed path is refused | An undeclared project is refused by the review gate | boundary |
| A visual reference step with a malformed path is refused | A legacy project is refused by review under a required approval policy | boundary |
| An affected screen state without a visual reference step is refused | An undeclared project is refused by the design check | boundary |
| An affected screen state without a visual reference step is refused | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| An affected screen state without a visual reference step is refused | A legacy project cannot record a visual approval decision | boundary |
| An affected screen state without a visual reference step is refused | An undeclared project is refused by the review gate | boundary |
| An affected screen state without a visual reference step is refused | A legacy project is refused by review under a required approval policy | boundary |
| A TUI visual reference step names the canonical SVG path | A declared visual change with complete screen references passes review | boundary |
| A visual reference step naming a screen state absent from the design is refused | An undeclared project is refused by the design check | boundary |
| A visual reference step naming a screen state absent from the design is refused | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A visual reference step naming a screen state absent from the design is refused | A legacy project cannot record a visual approval decision | boundary |
| A visual reference step naming a screen state absent from the design is refused | An undeclared project is refused by the review gate | boundary |
| A visual reference step naming a screen state absent from the design is refused | A legacy project is refused by review under a required approval policy | boundary |
| The none declaration keeps the project exempt | A declared visual change with complete screen references passes review | boundary |
| The cli declaration keeps the transcript contract | A declared visual change with complete screen references passes review | boundary |
| A cli declaration passes check design with a cli contract | A declared visual change with complete screen references passes review | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A declared visual change with complete screen references passes review | boundary |
| A cli declaration without a visual contract passes review | A declared visual change with complete screen references passes review | boundary |
| A cli change recording Visual change none passes review | A declared visual change with complete screen references passes review | boundary |
| A hybrid cli change uses the transcript contract | A declared visual change with complete screen references passes review | boundary |
| A screen description missing a required section is refused | An undeclared project is refused by the design check | boundary |
| A screen description missing a required section is refused | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A screen description missing a required section is refused | A legacy project cannot record a visual approval decision | boundary |
| A screen description missing a required section is refused | An undeclared project is refused by the review gate | boundary |
| A screen description missing a required section is refused | A legacy project is refused by review under a required approval policy | boundary |
| A web token set must declare the default browser viewports | An undeclared project is refused by the design check | boundary |
| A web token set must declare the default browser viewports | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A web token set must declare the default browser viewports | A legacy project cannot record a visual approval decision | boundary |
| A web token set must declare the default browser viewports | An undeclared project is refused by the review gate | boundary |
| A web token set must declare the default browser viewports | A legacy project is refused by review under a required approval policy | boundary |
| givn addons disable when already disabled is idempotent | A declared visual change with complete screen references passes review | boundary |
| Init does not scaffold tokens or screen descriptions | A none migration declares none without screen references | boundary |
| Init does not scaffold tokens or screen descriptions | A cli migration declares cli and keeps the transcript contract | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A declared visual change with complete screen references passes review | boundary |
| The check passes on a complete README | A declared visual change with complete screen references passes review | boundary |
| Updated impact decision passes the review | A declared visual change with complete screen references passes review | boundary |
| A disabled addon needs no impact decision | A declared visual change with complete screen references passes review | boundary |
| A recorded impact decision passes the review | A declared visual change with complete screen references passes review | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A declared visual change with complete screen references passes review | boundary |
| An approved adopted rebuild passes review when approval is required | A declared visual change with complete screen references passes review | boundary |
| Integrity hook fails on placeholder commit hash | An undeclared project is refused by the design check | boundary |
| Integrity hook fails on placeholder commit hash | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Integrity hook fails on placeholder commit hash | A legacy project cannot record a visual approval decision | boundary |
| Integrity hook fails on placeholder commit hash | An undeclared project is refused by the review gate | boundary |
| Integrity hook fails on placeholder commit hash | A legacy project is refused by review under a required approval policy | boundary |
| Integrity hook fails on missing step-definition file | An undeclared project is refused by the design check | boundary |
| Integrity hook fails on missing step-definition file | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Integrity hook fails on missing step-definition file | A legacy project cannot record a visual approval decision | boundary |
| Integrity hook fails on missing step-definition file | An undeclared project is refused by the review gate | boundary |
| Integrity hook fails on missing step-definition file | A legacy project is refused by review under a required approval policy | boundary |
| Integrity hook fails on empty step-definition file | An undeclared project is refused by the design check | boundary |
| Integrity hook fails on empty step-definition file | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Integrity hook fails on empty step-definition file | A legacy project cannot record a visual approval decision | boundary |
| Integrity hook fails on empty step-definition file | An undeclared project is refused by the review gate | boundary |
| Integrity hook fails on empty step-definition file | A legacy project is refused by review under a required approval policy | boundary |
| Integrity hook passes when arc42 is disabled | A declared visual change with complete screen references passes review | boundary |
| Integrity hook fails on unedited arc42 chapter | An undeclared project is refused by the design check | boundary |
| Integrity hook fails on unedited arc42 chapter | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Integrity hook fails on unedited arc42 chapter | A legacy project cannot record a visual approval decision | boundary |
| Integrity hook fails on unedited arc42 chapter | An undeclared project is refused by the review gate | boundary |
| Integrity hook fails on unedited arc42 chapter | A legacy project is refused by review under a required approval policy | boundary |
| Integrity hook passes on edited arc42 chapter | A declared visual change with complete screen references passes review | boundary |
| Archive refuses a change without a signed design-review | An undeclared project is refused by the design check | boundary |
| Archive refuses a change without a signed design-review | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Archive refuses a change without a signed design-review | A legacy project cannot record a visual approval decision | boundary |
| Archive refuses a change without a signed design-review | An undeclared project is refused by the review gate | boundary |
| Archive refuses a change without a signed design-review | A legacy project is refused by review under a required approval policy | boundary |
| A recorded self-review is accepted | A declared visual change with complete screen references passes review | boundary |
| An independent review by a different context is accepted | A declared visual change with complete screen references passes review | boundary |
| A self-review cannot satisfy a recorded independent request | An undeclared project is refused by the design check | boundary |
| A self-review cannot satisfy a recorded independent request | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A self-review cannot satisfy a recorded independent request | A legacy project cannot record a visual approval decision | boundary |
| A self-review cannot satisfy a recorded independent request | An undeclared project is refused by the review gate | boundary |
| A self-review cannot satisfy a recorded independent request | A legacy project is refused by review under a required approval policy | boundary |
| Review rejects add-on configuration drift | An undeclared project is refused by the design check | boundary |
| Review rejects add-on configuration drift | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Review rejects add-on configuration drift | A legacy project cannot record a visual approval decision | boundary |
| Review rejects add-on configuration drift | An undeclared project is refused by the review gate | boundary |
| Review rejects add-on configuration drift | A legacy project is refused by review under a required approval policy | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A declared visual change with complete screen references passes review | boundary |
| Check design refuses an enforced change without a rebuild decision | An undeclared project is refused by the design check | boundary |
| Check design refuses an enforced change without a rebuild decision | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Check design refuses an enforced change without a rebuild decision | A legacy project cannot record a visual approval decision | boundary |
| Check design refuses an enforced change without a rebuild decision | An undeclared project is refused by the review gate | boundary |
| Check design refuses an enforced change without a rebuild decision | A legacy project is refused by review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A declared visual change with complete screen references passes review | boundary |
| Check design refuses a target outside the project | An undeclared project is refused by the design check | boundary |
| Check design refuses a target outside the project | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Check design refuses a target outside the project | A legacy project cannot record a visual approval decision | boundary |
| Check design refuses a target outside the project | An undeclared project is refused by the review gate | boundary |
| Check design refuses a target outside the project | A legacy project is refused by review under a required approval policy | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A declared visual change with complete screen references passes review | boundary |
| Check review accepts a whole-system clean for a component rebuild | A declared visual change with complete screen references passes review | boundary |
| Check review accepts a truncated command label with structured evidence | A declared visual change with complete screen references passes review | boundary |
| Independent review accepts a reviewer context matching the author | A declared visual change with complete screen references passes review | boundary |
| Design review and final review may record different reviewer contexts | A declared visual change with complete screen references passes review | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A declared visual change with complete screen references passes review | boundary |
| A spaced and mixed-case self-review spelling is accepted | A declared visual change with complete screen references passes review | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A declared visual change with complete screen references passes review | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | An undeclared project is refused by the design check | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A legacy project cannot record a visual approval decision | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | An undeclared project is refused by the review gate | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A legacy project is refused by review under a required approval policy | boundary |
| Review passes when a shape match exists only between permanent scenarios | A declared visual change with complete screen references passes review | boundary |
| A modified delta matching its merge target in the same capability is allowed | A declared visual change with complete screen references passes review | boundary |
| A removed delta referencing its target by title is allowed | A declared visual change with complete screen references passes review | boundary |
| The default scope excludes the archive tree | A declared visual change with complete screen references passes review | boundary |
| givn check with known artifact proceeds to run hooks | A declared visual change with complete screen references passes review | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A declared visual change with complete screen references passes review | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A declared visual change with complete screen references passes review | boundary |
| Non-approved inputs do not invalidate the approval receipt | A declared visual change with complete screen references passes review | boundary |
| A visual change with complete evidence passes review | A declared visual change with complete screen references passes review | variant |
| Review guidance requires the visual verdict and persona lenses | Canonical policy uses transcripts for terminal interfaces | boundary |
| Review guidance requires the visual verdict and persona lenses | Canonical policy requires evidence for every declared UI state | boundary |
| A visual change with incomplete evidence fails review | An undeclared project is refused by the design check | boundary |
| A visual change with incomplete evidence fails review | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A visual change with incomplete evidence fails review | A legacy project cannot record a visual approval decision | boundary |
| A visual change with incomplete evidence fails review | An undeclared project is refused by the review gate | variant |
| A visual change with incomplete evidence fails review | A legacy project is refused by review under a required approval policy | variant |
| A change without a visual contract is exempt from the visual gate | A declared visual change with complete screen references passes review | variant |
| A terminal change passes review with a transcript | A declared visual change with complete screen references passes review | variant |
| A change that declares no visual interface is exempt | A declared visual change with complete screen references passes review | variant |
| A web contract with complete state evidence passes review | A declared visual change with complete screen references passes review | variant |
| A visual change with a confirmed persona disposition passes review | A declared visual change with complete screen references passes review | variant |
| A deferral with an operator decision passes review | A declared visual change with complete screen references passes review | variant |
| A change without a visual interface passes review with a reasoned none | A declared visual change with complete screen references passes review | variant |
| A machine-only CLI records not applicable and passes review | A declared visual change with complete screen references passes review | variant |
| A change that declares the interface none passes with a reasoned none | A declared visual change with complete screen references passes review | variant |
| A declared visual change with missing screen reference evidence is refused | An undeclared project is refused by the design check | boundary |
| A declared visual change with missing screen reference evidence is refused | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A declared visual change with missing screen reference evidence is refused | A legacy project cannot record a visual approval decision | boundary |
| A declared visual change with missing screen reference evidence is refused | An undeclared project is refused by the review gate | variant |
| A declared visual change with missing screen reference evidence is refused | A legacy project is refused by review under a required approval policy | variant |
| A backend-only declared change passes review without visual evidence | A declared visual change with complete screen references passes review | variant |
| Review guidance names the declared evidence layout and verdict | Canonical policy uses transcripts for terminal interfaces | boundary |
| Review guidance names the declared evidence layout and verdict | Canonical policy requires evidence for every declared UI state | boundary |
| A required approval policy refuses review with only an agent PASS | An undeclared project is refused by the design check | boundary |
| A required approval policy refuses review with only an agent PASS | Project lint refuses an undeclared project even when a change carries a frozen declaration | boundary |
| A required approval policy refuses review with only an agent PASS | A legacy project cannot record a visual approval decision | boundary |
| A required approval policy refuses review with only an agent PASS | An undeclared project is refused by the review gate | variant |
| A required approval policy refuses review with only an agent PASS | A legacy project is refused by review under a required approval policy | variant |
| A declared visual change with an approved receipt passes review when required | A declared visual change with complete screen references passes review | variant |
| A project without the visual approval policy key requires no approval receipt | A declared visual change with complete screen references passes review | variant |
| An explicit optional approval policy requires no approval receipt | A declared visual change with complete screen references passes review | variant |
| A backend-only declared change requires no approval receipt under a required policy | A declared visual change with complete screen references passes review | variant |
| A declared none project passes review under a required approval policy | A declared visual change with complete screen references passes review | variant |
| A declared cli change passes review under a required approval policy | A declared visual change with complete screen references passes review | variant |
| A legacy project passes review under a required approval policy | A declared visual change with complete screen references passes review | variant |

### Contradiction-flagged shape advisories

The one contradiction-flagged shape finding pairs unrelated permanent and delta scenarios whose extracted facts contradict; it is a boundary, not a merge candidate.

| Scenario A | Scenario B | Decision |
|---|---|---|
| A CLI product forwards the product's exit code | A declared visual change with complete screen references passes review | boundary |

## Split-or-keep

| Scenario | Decision | Reason |
|---|---|---|
| `A project below 1.1.0 receives a managed upgrade and a prepared visual migration change` | keep | One atomic below-1.1.0 upgrade outcome: managed revision A, prepared commit B, metadata, no design content, and the strong hint. Splitting would separate the managed and prepared revision assertions that define the single upgrade behavior. |

## Removed and added scenario pairs

The 35 removed entries are the withdrawn legacy-acceptance scenarios. The added scenarios that supersede a removed one are:

| Removed scenario | New scenario | Relation |
|---|---|---|
| The legacy advisory from lint does not change the exit code | Project lint refuses an undeclared legacy project | supersedes (advisory becomes blocking refusal) |
| A legacy project without a declaration keeps the existing contract behavior | An undeclared project is refused by the design check | supersedes |
| Undeclared project design guidance shows only the legacy visual contract form | Undeclared project design guidance serves the declared form and names the missing declaration | supersedes |
| Undeclared project step and review guidance keeps the legacy layout | Undeclared project step and review guidance serves the declared layout and names the missing declaration | supersedes |
| Undeclared project specs guidance keeps the legacy evidence layout | Undeclared project specs guidance serves the declared evidence layout and names the missing declaration | supersedes |
| An undeclared legacy change reports a migration advisory for declared-only markers | An undeclared project is refused by the design check | supersedes |
| Project lint reports the migration advisory for an active legacy change | Project lint refuses an undeclared project even when a change carries a frozen declaration | supersedes |
| Project lint ignores a change with a frozen declaration after the project key is removed | Project lint refuses an undeclared project even when a change carries a frozen declaration | supersedes |
| The ejected design template keeps only the legacy visual contract form | The ejected design template always carries the declared visual contract form | supersedes |
| The ejected review template keeps only the legacy evidence layout | The ejected review template always carries the declared evidence layout | supersedes |
| A legacy project archive leaves the legacy evidence layout untouched | A legacy project archive is refused before mutation | supersedes |
| A visual change with complete evidence passes review | A declared visual change with complete screen references passes review | supersedes (declared path; the legacy title is withdrawn) |
| A legacy project passes review under a required approval policy | A legacy project is refused by review under a required approval policy | supersedes |

The remaining added scenarios (migration completion and refusal variants, prepared upgrade change and preservation/advisory/failure variants, visual approval legacy decision refusal, init warning) are unrelated new behavior; the remaining removed legacy acceptance titles are superseded by existing permanent declared-path scenarios, not by new added titles.

## Advisory outline evidence

`givn outline report --json` (schema 5) analyzed the production Rust units under `src/` (456 units, 0 unsupported). Changed units include `src/visual/migration.rs` (`VisualMigrationChange`: deterministic change id, below-target comparison, proposal render, existing-change detection), `src/cli/visual_migration.rs` (`VisualMigrationPreparation`: staged change creation, commit, hint, advisories, failure report), `src/cli/upgrade.rs` (managed upgrade then visual preparation orchestration), `src/cli/migration.rs` (parseable-version guard and release route resolution), `src/visual/retention.rs` (`VisualRetention`: durable files, retention advisory, refusal), `src/visual/review.rs` (`VisualReviewGate`), `src/visual/approval.rs` (`VisualApproval`), `src/visual/contract.rs` (`VisualDesignContract`), and `src/config/user_interfaces.rs` (`UserInterfaceDeclaration`). Their names and call order state the domain operations in the project's vocabulary; responsibilities are cohesive, interfaces narrow, and dependencies directed from CLI adapters toward the visual and configuration Components. Omitted from the outline: `assets/timeline/report.html` (HTML/CSS/JS asset, assessed directly from source for the Escape handler and focus styles), `assets/**` Markdown/YAML/instruction assets, `e2e/**` acceptance package (not production source), shell scripts, and documentation. No substantive readability finding remains.

## README impact decision

README-IMPACT: updated - Quick Start, Configuration

Quick Start now records that an unset `--user-interfaces` declaration warns that Givn 1.1.0 rejects the legacy visual path and that `givn upgrade` prepares `migrate-visual-contract-1-1-0` for a project below 1.1.0. Configuration now marks `user-interfaces` as required in 1.1.0 and adds the `givn upgrade` prepared-migration behavior. Detailed contract and command reference remain in `docs/reference.md`.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 new empty step bodies, all 53 scenario commits verified, all promised Components exist, consumers use declared interfaces, strict-mode proof present, no downgraded `@e2e` scenarios, no browser HTTP/fetch substitute, no over-produced e2e coverage).
- [x] Scenario execution evidence recorded per scope in the change verification receipt; review does not re-run the suite. Both test levels recorded (`non_e2e` 51/51, `e2e` 18/18, zero failed and skipped).
- [x] Every coverage gap is classified under the three buckets; new validation and advisory tests added, remaining I/O and defensive gaps justified, no redundant unit tests added.
- [x] No `@wip` tags remain; no implementation detail in the delta spec.
- [x] Canonical E2E policy read; every normalized action has one `@e2e` scenario; variants are regular scenarios; every E2E scenario has a real-interface assertion and the reviewed driver; browser UI is never replaced by HTTP/fetch.
- [x] The exact file(s) `verify.e2e_command` invokes were read and the tree including untracked files was searched for a parallel `@e2e` implementation.
- [x] Design match: commands, file layout, and framework/driver match `design.md`; small adjustments are recorded there and no substantive deviation remains.
- [x] Interaction coverage maps every inventory entry to a matrix row, an existing `@e2e` scenario, and the promised driving mechanism (67/67).
- [x] The local run command starts the CLI cleanly; no server, database, container, or digital twin exists.
- [x] No finding is excused outside the three buckets.
- [x] Ubiquitous language and the domain model match the implementation; glossary, ADR, README, and reference wording are current.
- [x] Arc42 implementation conformance is clean and the advisory outline evidence is disclosed.

REVIEW: PASS
