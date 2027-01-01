# Tasks: rename-knowledge-addon-to-kokomo

Behavior batches. Non-@e2e first, then @e2e. One commit may serve several
scenarios in a batch.

Legend: an unchecked box is pending · `[x]` done only when the batch commit is filled in.
Check boxes immediately after each batch — tasks.md must always reflect true
state.

## Scenario revisions

Allowed:

- one batch commit for a behavior batch;
- a shared `COMMIT:` revision with a `Batch: <name>` label and a commit
  message that names the batch;
- a real revision that exists and is reachable from `HEAD`.

Not allowed:

- a placeholder, invented, or non-existent hash;
- a revision not reachable from `HEAD`;
- a checked scenario without a `COMMIT:` line;
- a shared revision without a `Batch:` label;
- a commit message that names neither the scenario nor its batch;
- a comment-only, tag-only, task-only, or feature-only change presented as
  behavior evidence.

`givn check tasks` mechanically verifies the revision and batch label; review
checks the implementation and tests.

---

## Strict-mode proof (do first)

Empty/no-op steps are indistinguishable from PASS in most runners. Prove the
runner rejects an unimplemented step before any scenario work.

- [x] **Proof-of-strictness**: run the runner against a step using the
      not-implemented stub (see design.md) and confirm a non-zero exit.
      ```
      $ GIVN_FEATURES=givn/changes/rename-knowledge-addon-to-kokomo/specs \
        cargo test --locked --test features_runner -- \
        --name "Term and Persona records require the shared owner"
      Feature: check-knowledge-base
        Scenario: Term and Persona records require the shared owner
         ✘  Given a kokomo-enabled project with a valid knowledge vault
            Step failed:
            Defined: givn/changes/rename-knowledge-addon-to-kokomo/specs/govern-knowledge-base/check-knowledge-base.feature:13:5
            Matched: tests/steps/knowledge_vault_steps.rs:103:1
            Step panicked. Captured output: not yet implemented
      [Summary]
      1 feature
      1 scenario (1 failed)
      1 step (1 failed)
      error: test failed, to rerun pass `--test features_runner`
      exit status: 1
      ```
      Then replace the probe with the real assertion and re-run so the corpus
      returns to its passing baseline. Both runners already enforce strict
      mode: `.fail_on_skipped()` at `tests/features_runner.rs:58` with the
      exit rule at `:78-80`, and `.fail_on_skipped()` at
      `e2e/tests/e2e_runner.rs:47` with the exit rule at `:68-70`; no flag
      change is expected.

---

## Tasks

## Domain Constraints

> Record the owning `usecase.md` and the design constraints the implementer
> needs. Guarantees, rules, confirmed Persona constraints, and ideation
> decisions stay in their owning documents and are not copied verbatim.

| Scenario / capability | Owning `usecase.md` | Design constraints |
|---|---|---|
| `enable-optional-addons` (3 non-@e2e, 1 `@givn.removed` record) | `givn/specs/initialize-project/usecase.md` | Registry entry `id: "kokomo"`, `default_enabled: false`, `Materialization::FilesAndSkill { files: &["knowledge/vaultdb-schema.yaml", "knowledge/CONVENTIONS.md"], skill: "givn-kokomo" }`; `Addons::NAMES` swaps `"knowledge"` for `"kokomo"` in place; `Addons::RETIRED` gains `("knowledge", "kokomo")` (array length 4); `config::lock` opt-in list becomes `["ise", "kokomo"]`; the retired key is refused by the existing `overlay.rs` path with no alias. |
| `initialize-a-project` (1 `@e2e`) | `givn/specs/initialize-project/usecase.md` | A fresh `givn init` writes explicit `true` keys for the seven default-on addons and omits `ise` and `kokomo`; `assets/default-manifest.yaml:69`, `assets/config.yaml.tmpl:202-205`, and `givn/config.yaml:231` rename the key. |
| `check-knowledge-base` (28 non-@e2e, 1 `@e2e`, 1 `@givn.removed` record) | `givn/specs/govern-knowledge-base/usecase.md` | `src/cli/knowledge.rs` → `src/kokomo/check.rs`; `Commands::Kokomo` + `KokomoCommands { Check { json }, Status { json } }` replace `Commands::Knowledge`; `command_tree` applies `without_subcommand(command, "kokomo")` when the addon is off, exactly as it does for `"ise"`; the command names are `givn kokomo check` and `givn kokomo status`; no `sync` variant exists. Vault validation rules, record paths, and the `knowledge base valid` / `knowledge check failed` wording are unchanged. |
| `derive-discovery-flow` (5 non-@e2e, 1 `@e2e`, 2 `@givn.removed` records) | `givn/specs/govern-knowledge-base/usecase.md` | `src/cli/knowledge_flow.rs` → `src/kokomo/flow.rs`; `kokomo::discovery_state` feeds `givn instructions` and `givn status`; the derived steps and `render_text` output are byte-identical; `manifest.addons.kokomo` is the only gate. |
| `instruction-integrity` (3 non-@e2e, 1 `@givn.removed` record) | `givn/specs/fragments/fragment.md` (capability `instruction-integrity`) | `default_skill_names` lists `givn-kokomo`; `resolved_skill_names` and `reconcile_addon_artifacts` read `manifest.addons.kokomo`; `RETIRED_MANAGED_SKILLS` gains `givn-knowledge` with `retired_skill_replacement("givn-knowledge") == "givn-kokomo"`; `assets/instructions/kokomo.md` is registered in `POLICY_INSTRUCTION_IDS` and `ADDON_BOUND_INSTRUCTION_IDS` as `("kokomo", "kokomo")`; the 42 `{{#if addons.knowledge}}` conditionals become `{{#if addons.kokomo}}`. |
| `check-specification-health` (2 non-@e2e) | `givn/specs/verify-change/usecase.md` | Persona resolution goes through `crate::kokomo::persona_ids`; the step's precondition sets the `kokomo` key in `givn/config.yaml`. |
| `visual-review-gate` (2 non-@e2e) | `givn/specs/verify-change/usecase.md` | Same `crate::kokomo::persona_ids` resolver from `src/visual/review.rs`; the vault phrase is the renamed `the project has a valid knowledge vault with the kokomo addon enabled`. |
| `measure-scenario-coverage` (15 non-@e2e, 1 `@givn.removed` record) | `givn/specs/measure-scenario-coverage/usecase.md` | `src/coverage/knowledge.rs` gate reads `manifest.addons.kokomo` and bails `kokomo addon is disabled: run \`givn addons enable kokomo\` before using --knowledge selectors`; the `--knowledge` flag, the `Knowledge trace:` text, and the JSON `knowledge` object keep their names. |

- [x] Set up step definitions and configure the runner in strict mode. No new
      step file is created: every phrase edits a durable binding in the file
      that already owns the capability (see `design.md` Step Definitions).
      Proof-of-strictness above must be filled in first.
      - component: `./run-tests.sh --non-e2e` runs `tests/features_runner.rs`
        (cucumber-rs, `.fail_on_skipped()` at `:58`, non-zero exit when
        `failed > 0 || skipped > 0` at `:78-80`);
      - e2e: `./run-tests.sh --e2e` runs the standalone `e2e` package
        (`e2e/tests/e2e_runner.rs`, `.fail_on_skipped()` at `:47`, non-zero
        exit when `failed > 0 || skipped > 0 || total() == 0` at `:68-70`);
      - not-implemented stub: `todo!()` / `unimplemented!()`; never an empty
        step body.
      `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command`
      is `./run-tests.sh --e2e` (already configured in `givn/commands.yaml`).

---

## Batch 1: kokomo-addon-registry-and-retirement

The addon id, its config key, its assets, and its declared default. Nothing
outside the registry, config, and asset layers changes in this batch.

- [x] Scenario: `givn init --no-addons writes an explicit false for every addon including ise`
  - Owning contract: `givn/specs/initialize-project/usecase.md` (capability `enable-optional-addons`).
  - Design constraints:
    - `Addons::NAMES` (`src/config/manifest.rs:313-323`) replaces `"knowledge"` with `"kokomo"` in place (array length stays 9, order unchanged); `Addons::entries` (`:337-349`), `Default` (`:392-406`), and the `Deserialize` arm (`:439`) follow.
    - `assets/default-manifest.yaml:69` and `givn/config.yaml:231` rename the key to `kokomo: false`; `assets/config.yaml.tmpl:202-205` documents `kokomo: false` and `givn addons enable|disable kokomo`.
    - The scenario names the exact registry set; the step at `tests/steps/enable_optional_addons_ise_steps.rs:102` compares the scenario string against `Addons::NAMES`, so this scenario fails until the registry list is renamed.
  - Files created/modified: `src/config/manifest.rs`, `src/config/addons.rs`, `assets/default-manifest.yaml`, `assets/config.yaml.tmpl`, `givn/config.yaml`.
  - [x] Implement the scenario and its tests in the order design.md and this
        task describe. Files created/modified: see above. Run the scenario.
        Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-addon-registry-and-retirement`

- [x] Scenario: `The retired knowledge addon key is refused with the kokomo replacement`
  - Owning contract: `givn/specs/initialize-project/usecase.md` (capability `enable-optional-addons`).
  - Design constraints:
    - `Addons::RETIRED` (`src/config/manifest.rs:330-334`) gains `("knowledge", "kokomo")`, so `Addons::RETIRED` is `[(&'static str, &'static str); 4]`.
    - The refusal comes from the existing paths and needs no new message: `src/config/overlay.rs:105-134` (config validation, used by `givn addons list`) and `src/cli/addons.rs:617-641` (`validate_addon_name`); both print `retired addon setting 'addons.knowledge' … rename it manually to 'addons.kokomo'` with no alias.
    - `src/cli/upgrade.rs:276-300` already consults `replacement_for_retired`, so it refuses the old key with no edit.
    - The scenario's steps are already bound (`tests/steps/addon_artifact_report_steps.rs:23,248,168,176`).
  - Files created/modified: `src/config/manifest.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-addon-registry-and-retirement`

- [x] Scenario: `Enabling the kokomo addon scaffolds the refined vault without a use-case index`
  - Owning contract: `givn/specs/initialize-project/usecase.md` (capability `enable-optional-addons`).
  - Design constraints:
    - `KNOWN_ADDONS` entry id `"kokomo"`, `default_enabled: false`, `Materialization::FilesAndSkill { files: &["knowledge/vaultdb-schema.yaml", "knowledge/CONVENTIONS.md"], skill: "givn-kokomo" }` (`src/config/addons.rs:92-100`).
    - Rename `assets/addons/knowledge/` to `assets/addons/kokomo/` and follow it in `src/cli/addons.rs:226-240` (`scaffold_document_at` asset strings) and in the moved vault code (`src/kokomo/vault.rs`).
    - `src/cli/addons.rs` enable branch (`:185-198`) keys on `"kokomo"`; the disable branch (`:604-610`), `addon_skill_name` (`:902-905`), and `remove_skill_addon_files` (`:915-936`) follow.
    - `src/cli/addon_report.rs:70` compares `addon.id == "kokomo"`.
    - Unit tests updated in the same batch: `src/config/addons.rs:147-172` (rename the test and its ids), `src/config/lock.rs:63,302,320,391`, `src/cli/addons.rs:1122-1151`.
    - `src/config/lock.rs:63` opt-in list becomes `["ise", "kokomo"]`.
  - Files created/modified: `src/config/addons.rs`, `src/config/lock.rs`, `src/cli/addons.rs`, `src/cli/addon_report.rs`, `assets/addons/kokomo/**` (renamed), `src/kokomo/vault.rs` (new, moved from `src/cli/addons.rs:244-346`).
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-addon-registry-and-retirement`

- [x] Scenario: `Consumer selects agent targets during interactive init`
      (`@e2e`, `initialize-a-project`)
  - Owning contract: `givn/specs/initialize-project/usecase.md` (capability `initialize-a-project`).
  - Design constraints:
    - The scenario asserts `the active addon settings do not name "kokomo"`; the steps at `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs:21,73` already parameterize the addon name, so no step edit is needed.
    - The fresh `givn/config.yaml` must carry no `kokomo:` key; `assets/config.yaml.tmpl` documents it only in the commented block (`:202-205`).
    - Real interface is the CLI through a real PTY driven by `script`; `./run-tests.sh --e2e` builds `givn` and exports `GIVN_BIN`; the terminal transcript lands under the change's `evidence/visual/<scenario-slug>/`, which requires `GIVN_FEATURES=givn/changes/rename-knowledge-addon-to-kokomo/specs`.
    - This @e2e scenario belongs to this batch because it asserts the reset addon posture; it passes before the rename and must keep passing after it.
  - Files created/modified: no production file beyond the batch above.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-addon-registry-and-retirement`

---

## Batch 2: kokomo-hermetic-module-and-cli

The module move and the command surface.

- [x] Scenario: `The kokomo command is hidden while the kokomo addon is disabled`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - `src/lib.rs:19` gains `pub mod kokomo;` beside `pub mod ise;`; `src/cli/mod.rs:17-18` removes `pub mod knowledge;` and `pub mod knowledge_flow;`.
    - `git mv src/cli/knowledge.rs src/kokomo/check.rs` and `git mv src/cli/knowledge_flow.rs src/kokomo/flow.rs`; `check.rs` helpers used by `flow.rs` (`collect_markdown`, `linked_ids`, `parse_frontmatter`, `single_wikilink_id`, `string_field`) become `pub(super)`.
    - `src/kokomo/mod.rs` is the only public surface: `check(bool) -> Result<i32>`, `status(bool) -> Result<()>`, `validate_vault(&Path, Option<&str>) -> Result<()>`, `persona_ids(&Path) -> Vec<String>`, `discovery_state(&Path) -> DiscoveryState`, `scaffold_vault() -> Result<()>`, `sync_suite(&Path) -> Result<()>`, `refresh_contract_assets(&Path) -> Result<()>`, plus the re-exported `DiscoveryState`, `DiscoveryStep`, `DraftRecord`, `StepStatus`, `KNOWLEDGE_FOLDERS`, and `KNOWLEDGE_TEMPLATES`. No caller imports `kokomo::check`, `kokomo::flow`, or `kokomo::vault` directly.
    - `Commands::Kokomo { #[command(subcommand)] command: KokomoCommands }` replaces `Commands::Knowledge` (`src/main.rs:106-110`); `enum KokomoCommands { Check { json }, Status { json } }` replaces `KnowledgeCommands` (`:467-481`); the dispatch arm calls `givn::kokomo::check(json)` / `givn::kokomo::status(json)` (`:685-694`). No `src/cli/kokomo.rs` adapter is added.
    - `command_tree` (`src/main.rs:612-628`) applies `without_subcommand(command, "ise")` and `without_subcommand(command, "kokomo")` independently, using the existing helper at `:636-653`.
    - The scenario asserts `stdout does not contain "  kokomo "` (clap's column layout) and `stderr contains "unrecognized subcommand 'kokomo'"` for `givn kokomo check`, `givn kokomo status`, and `givn kokomo --help`.
    - Consumers repointed in the same batch: `src/cli/check.rs:34`, `src/cli/archive.rs:148,430`, `src/cli/new.rs:28`, `src/cli/lint/hygiene.rs:137`, `src/visual/review.rs:468`, `src/cli/status.rs:1,25,566`, `src/cli/instructions.rs:1,2218`, `src/cli/addons.rs:302,328,333,1145`.
  - Files created/modified: `src/lib.rs`, `src/cli/mod.rs`, `src/main.rs`, `src/kokomo/{mod,check,flow}.rs`, and every consumer listed above.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `The removed kokomo sync subcommand is refused`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - `KokomoCommands` declares only `Check` and `Status`; there is no `Sync` variant and no hidden alias, so clap reports `unrecognized subcommand 'sync'` on stderr with a non-zero exit while the addon is enabled.
    - No production code beyond batch 2; the scenario protects the absence of the command.
  - Files created/modified: none beyond batch 2.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Term and Persona records require the shared owner`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - The scenario's precondition phrase is `a kokomo-enabled project with a valid knowledge vault`; bind it by renaming `tests/steps/knowledge_vault_steps.rs:103` (`#[given("a knowledge-enabled project with a valid knowledge vault")]`), whose body runs `givn addons enable kokomo` and its assertion message.
    - The finding wording `owner \`kokomo\` does not match type \`Term\` (expected \`shared\`)` is produced by the unchanged ownership check in `src/kokomo/check.rs`; no validation rule changes.
  - Files created/modified: `tests/steps/knowledge_vault_steps.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Process records reject legacy command and policy lists`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding from the previous task; the forbidden reverse fields are `FORBIDDEN_REVERSE_FIELDS` in `src/kokomo/check.rs` (unchanged).
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Command and Event records reject a direct context link`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `context` reverse-field refusal for `Command` and `Event` stays in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Policy records reject a mirrored rule list`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `rules` reverse-field refusal for `Policy` stays in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A draft story with partial acceptance criteria is not blocked`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; rule coverage and process inclusion run only for `reviewed`/`approved` Stories (unchanged in `src/kokomo/check.rs`).
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A reviewed story with an uncovered planned rule is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the unreferenced-`RULE-002` finding is produced by the planning consistency check in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A reviewed story keeps its backbone process when acceptance criteria use a read model`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; a ReadModel-backed acceptance criterion does not count as a derived Story process (unchanged in `src/kokomo/check.rs`).
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A reviewed story missing a derived process is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `PROC-002` and `PROC-003` findings come from the Story process inclusion check in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A story body with a wikilink is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `Story body` / `wikilink` finding comes from the body hygiene check in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A story body copying another record's text is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the copied-text finding names the source record and the copied field (`src/kokomo/check.rs`, unchanged).
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `An obsolete usecases collection record is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; `KNOWLEDGE_FOLDERS` in `src/kokomo/check.rs` still excludes `usecases`, and `knowledge/usecases` is still absent from the scaffold.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A change index record rejects a usecases relation list`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; `usecases` is still an unknown frontmatter field for `Change` in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Feedback targets are limited to domain records`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `Feedback.targets` type restriction stays in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A change-implemented story requires tagged Gherkin scenarios for its acceptance criteria`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `@AC-*` coverage gate for `Change.implements` Stories stays in `src/kokomo/check.rs` and is reached through `givn kokomo check`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A change-implemented story passes when its acceptance criteria have tagged scenarios`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `@AC-001` Gherkin scenario step at `tests/steps/knowledge_vault_steps.rs:149` is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A Gherkin acceptance tag without an acceptance criterion record is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the unresolved-tag finding stays in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A term cross-reference to a non-term record is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; `Term.see_also` targets only `Term` (unchanged in `src/kokomo/check.rs`).
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Planning schema fields on Process, Story, and Decision pass validation`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the planning fields (`Process.backbone_order`, `Process.backbone_role`, `Story.order`, `Story.depends_on`, `Decision.affects`) are unchanged in the schema and in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A leftover kokomo state directory is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; `kokomo/state` is still rejected by the unchanged state-directory gate in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A change implementing a draft story is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `Change.implements` approval gate is unchanged in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A change implementing an approved story with a draft upstream dependency is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the draft-upstream gate is unchanged in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A cycle in story dependencies is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `Story.depends_on` cycle detection is unchanged in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A reviewed record referencing a deprecated target is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the deprecated-target ban is unchanged in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Duplicate story order within the same milestone is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the per-milestone `Story.order` uniqueness check is unchanged in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A non-integer planning order is rejected`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the `field \`order\` must be an integer` finding is unchanged in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `A story dependency list must contain wikilinks`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - Shared precondition binding; the non-wikilink relation-value finding is unchanged in `src/kokomo/check.rs`.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Instructions in knowledge mode guide to the earliest incomplete discovery step`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `derive-discovery-flow`).
  - Design constraints:
    - `src/cli/instructions.rs:697` and `:835-839` read `manifest.addons.kokomo`; the no-active-change branch renders `kokomo::discovery_state(&project_root)`.
    - The scenario's precondition is the shared `a kokomo-enabled project with a valid knowledge vault` binding; the served instruction output is unchanged apart from the addon id.
  - Files created/modified: `src/cli/instructions.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Instructions in knowledge mode surface open feedback and draft records for incremental feature requests`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `derive-discovery-flow`).
  - Design constraints:
    - Same `manifest.addons.kokomo` gate and `kokomo::discovery_state` derivation as the previous task; the `FB-001`/`ST-001`/`draft` output is unchanged.
  - Files created/modified: none beyond the previous task.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Status in knowledge mode reports discovery progress without leaking into ideation mode`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `derive-discovery-flow`).
  - Design constraints:
    - `src/cli/status.rs:25` gates `load_discovery` on `manifest.addons.kokomo` and imports `DiscoveryState` from `crate::kokomo`.
    - The `givn addons disable kokomo` half of the scenario asserts that the `Discovery` block and `ST-001` disappear once the renamed addon is off.
  - Files created/modified: `src/cli/status.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Creating a change in knowledge mode refuses an invalid knowledge vault`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `derive-discovery-flow`).
  - Design constraints:
    - `src/cli/new.rs:27` gates the vault check on `manifest.addons.kokomo` and calls `crate::kokomo::validate_vault`; the `knowledge check failed` context name and the `TERM-003` finding are unchanged.
  - Files created/modified: `src/cli/new.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`

- [x] Scenario: `Enabling the kokomo addon does not create a kokomo state directory`
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `derive-discovery-flow`).
  - Design constraints:
    - `kokomo::scaffold_vault` creates only `knowledge/` collections, templates, and the embedded `kokomo/` suite; it never creates `kokomo/state`.
    - The scenario's `Given an initialized project` step is already bound; the `When`/`Then` are generic.
  - Files created/modified: none beyond the move.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9501e5854e05ac38a36792e5b6e313a739b4307e -- Batch: `kokomo-hermetic-module-and-cli`


---

## Batch 3: kokomo-skills-instructions-and-personas

The served instruction, the addon skill, the retirement of `givn-knowledge`, and
the 42 template conditionals.

- [x] Scenario: `Knowledge mode serves and installs only Kokomo discovery guidance`
  - Owning contract: `givn/specs/fragments/fragment.md` (capability `instruction-integrity`).
  - Design constraints:
    - `git mv assets/instructions/knowledge.md assets/instructions/kokomo.md` (heading `# Instruction: kokomo`); `src/cli/instructions.rs:13-32` lists `"kokomo"` in `POLICY_INSTRUCTION_IDS` and `:37` becomes `("kokomo", "kokomo")`; `:84-88` and `:697` read `manifest.addons.kokomo`.
    - `git mv assets/skills/givn-knowledge assets/skills/givn-kokomo` (`name: givn-kokomo`); `src/skills/render.rs:159` lists `"givn-kokomo"`; `:29` swaps `"knowledge"` for `"kokomo"` in `KNOWN_ADDON_KEYS`; `:43` reads `manifest.addons.kokomo`.
    - `src/skills/targets.rs:262,292,343-354,398-438,717` read `manifest.addons.kokomo`; `RETIRED_MANAGED_SKILLS` (`:527`) gains `"givn-knowledge"`; `retired_skill_replacement` (`:531-536`) gains `"givn-knowledge" => "givn-kokomo"`.
    - The 42 `{{#if addons.knowledge}}` lines in the 16 asset files become `{{#if addons.kokomo}}`; the three `givn instructions knowledge` directions become `givn instructions kokomo`.
    - Step edits in `tests/steps/knowledge_ideation_isolation_steps.rs`: `:97`, `:105`, `:113`, `:132`, `:154`, `:174-209` (see design.md Step binding plan).
    - `tests/common/instruction_references.rs:40` becomes `("kokomo", "kokomo")`.
    - Unit tests updated in the same batch: `src/skills/targets.rs:1596-1652`, `src/cli/addons.rs:1182-1186`.
  - Files created/modified: `assets/instructions/kokomo.md` (renamed), `assets/skills/givn-kokomo/SKILL.md.tmpl` (renamed), 16 asset files, `src/cli/instructions.rs`, `src/skills/render.rs`, `src/skills/targets.rs`, `tests/steps/knowledge_ideation_isolation_steps.rs`, `tests/common/instruction_references.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-skills-instructions-and-personas`

- [x] Scenario: `Ideation mode serves and installs only the legacy ideation guidance`
  - Owning contract: `givn/specs/fragments/fragment.md` (capability `instruction-integrity`).
  - Design constraints:
    - Same batch implementation: with the `kokomo` addon off, `resolved_skill_names` filters `givn-kokomo` out and keeps `givn-ideation`; `givn instructions kokomo` fails through `unknown_artifact_error` (`src/cli/instructions.rs:208-217`) whose refusal lists the known ids.
    - The scenario's `requesting the kokomo instructions through the Givn CLI fails without a knowledge-mode route` step asserts `unknown artifact 'kokomo'`; bind the edited phrase in `tests/steps/knowledge_ideation_isolation_steps.rs` (`:348-365` keeps the `knowledge` request wording for the predecessor scenario and gains the `kokomo` assertion).
  - Files created/modified: `tests/steps/knowledge_ideation_isolation_steps.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-skills-instructions-and-personas`

- [x] Scenario: `Disabling the kokomo addon restores the ideation skill set`
  - Owning contract: `givn/specs/fragments/fragment.md` (capability `instruction-integrity`).
  - Design constraints:
    - `givn addons disable kokomo` (`src/cli/addons.rs:604-610`) removes the `givn-kokomo` skill and every `.givn-kokomo`-marked Kokomo copy from each target; `reconcile_addon_artifacts` (`src/skills/targets.rs:398-438`) removes `givn-kokomo` while disabled and restores `givn-ideation` on the next sync.
    - This scenario is also the retirement evidence for `givn-knowledge`: after the rename no target holds `givn-knowledge`, `givn-kokomo`, or a Kokomo discovery skill.
  - Files created/modified: `src/cli/addons.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-skills-instructions-and-personas`

- [x] Scenario: `A knowledge-mode persona reference resolves a shared persona record`
  - Owning contract: `givn/specs/verify-change/usecase.md` (capability `check-specification-health`).
  - Design constraints:
    - `src/cli/lint/hygiene.rs:137` resolves personas through `crate::kokomo::persona_ids`; the gate itself is unchanged.
    - The scenario's precondition is the generic step `givn addon "kokomo" is "true"` (`tests/steps/mod.rs:1136`), and `a shared knowledge persona record "PER-001" exists` is already bound at `tests/steps/knowledge_vault_steps.rs:165`.
  - Files created/modified: `src/cli/lint/hygiene.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-skills-instructions-and-personas`

- [x] Scenario: `A knowledge-mode persona reference ignores an ideation persona file`
  - Owning contract: `givn/specs/verify-change/usecase.md` (capability `check-specification-health`).
  - Design constraints:
    - Same `crate::kokomo::persona_ids` resolver; with the `kokomo` addon on, `givn/personas/<id>.md` is not consulted and the `[PERS ]` finding still fires.
  - Files created/modified: none beyond the previous task.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-skills-instructions-and-personas`

- [x] Scenario: `A knowledge-mode visual review resolves a shared persona disposition`
  - Owning contract: `givn/specs/verify-change/usecase.md` (capability `visual-review-gate`).
  - Design constraints:
    - `src/visual/review.rs:465-468` resolves personas through `crate::kokomo::persona_ids`.
    - The scenario's precondition is the renamed phrase `the project has a valid knowledge vault with the kokomo addon enabled`, bound at `tests/steps/knowledge_vault_steps.rs:116` (body runs `givn addons enable kokomo`).
  - Files created/modified: `src/visual/review.rs`, `tests/steps/knowledge_vault_steps.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-skills-instructions-and-personas`

- [x] Scenario: `A knowledge-mode visual review rejects a persona missing from the knowledge vault`
  - Owning contract: `givn/specs/verify-change/usecase.md` (capability `visual-review-gate`).
  - Design constraints:
    - Same resolver and shared vault precondition; the `knowledge/personas` and `PER-999` stderr text is unchanged.
  - Files created/modified: none beyond the previous task.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-skills-instructions-and-personas`

---

## Batch 4: kokomo-coverage-gate-and-e2e

The coverage addon gate, the coverage scenarios, and the remaining `@e2e`
scenarios.

- [x] Scenario: `A knowledge selector is refused when the kokomo addon is disabled`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - `src/coverage/knowledge.rs:426-431` gates on `manifest.addons.kokomo` and bails `kokomo addon is disabled: run \`givn addons enable kokomo\` before using --knowledge selectors`; no vault access happens before the gate and the measure command is not invoked.
    - The scenario's precondition `a Givn project with script-based coverage commands` and the `a scenario coverage corpus` step are already bound; no new step is needed.
    - `src/coverage/knowledge.rs:552` unit-test fixture sets `manifest.addons.kokomo`.
  - Files created/modified: `src/coverage/knowledge.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A knowledge selector resolves a story to its linked acceptance criteria scenarios`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - The precondition phrase `a Givn project with script-based coverage commands and the kokomo addon enabled` replaces the `knowledge addon` wording at `tests/steps/scenario_coverage_steps.rs:553`; `:557` `common::set_addon(env, "kokomo", true)`.
    - The `--knowledge` flag, the `Knowledge trace:` text, and the resolution graph are unchanged.
  - Files created/modified: `tests/steps/scenario_coverage_steps.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A knowledge record resolves to its linked acceptance criteria`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the 17-row Examples table and the resolver are unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `Multiple knowledge selectors combine with OR`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; same-kind OR combination is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A knowledge selector combines with another selector kind using AND`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; different-kind AND combination is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A dry run with a knowledge selector prints the knowledge trace without running the coverage command`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; `--dry-run` ordering is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `The text report prints the knowledge trace before the selected scenarios and the touched files`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; text ordering is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `The JSON report carries the knowledge trace alongside the selected scenarios`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the JSON `knowledge` object keeps its name (see design.md carried decision).
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `The JSON report carries the knowledge trace alongside the touched files`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the `knowledge` object and `files` shape are unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A knowledge selector naming an unknown record is refused`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the unknown-record refusal is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A knowledge record without linked acceptance criteria is refused`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the empty-resolution refusal is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A knowledge selector whose resolved acceptance criteria match no scenario is refused`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the no-match refusal is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A wikilink outside the relation fields does not add an acceptance criterion to a knowledge selector`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the relation-only projection is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `Aliased and section-anchored relation wikilinks resolve to the linked acceptance criteria`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; `vaultdb-core` link normalization is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `A subdomain resolves through the knowledge graph to the acceptance criteria of its bounded context, epic, and story`
  - Owning contract: `givn/specs/measure-scenario-coverage/usecase.md` (capability `measure-scenario-coverage`).
  - Design constraints:
    - Shared renamed precondition binding; the multi-hop chain is unchanged.
  - Files created/modified: none beyond the shared binding.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

---

## E2E Smoke Tests

- [x] Bring up the local environment (design.md's Local Runnability section):
      there is no multi-service stack, server, container, or digital twin. Run
      `./run-tests.sh --non-e2e` once to confirm the built product and the
      component runner start cleanly.
      ```
      $ GIVN_FEATURES=givn/changes/rename-knowledge-addon-to-kokomo/specs cargo test --locked --test features_runner -- --tags 'not @e2e'
      [Summary]
      7 features
      83 scenarios (83 passed)
      521 steps (521 passed)
      ```
- [x] Set up e2e test infrastructure and step definitions. No new e2e step file
      exists: `e2e/tests/steps/knowledge_vault_e2e_steps.rs` and
      `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs` are already
      registered in `e2e/tests/steps/mod.rs`. Configure and prove strict mode
      for the e2e runner (`e2e/tests/e2e_runner.rs`, `.fail_on_skipped()` at
      `:47`, non-zero exit at `:68-70`), confirm `verify.e2e_command` is
      `./run-tests.sh --e2e`, and confirm the runner reaches the built binary
      (`GIVN_BIN`) before writing any scenario step.
- [x] Scenario: `A valid knowledge vault reports a clean check` (`@e2e`,
      `check-knowledge-base`)
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `check-knowledge-base`).
  - Design constraints:
    - `e2e/tests/steps/knowledge_vault_e2e_steps.rs:102` becomes `#[given("a kokomo-enabled project with a valid knowledge vault")]` with body `["addons", "enable", "kokomo"]`; the vault fixture (`:10-100`) keeps every `knowledge/…` path.
    - Real interface is the CLI through `GIVN_BIN`; the scenario asserts exit 0 and stdout containing `knowledge base valid`.
    - Run with `GIVN_FEATURES=givn/changes/rename-knowledge-addon-to-kokomo/specs GIVN_CUCUMBER_TAGS='@e2e and @check-knowledge-base' ./run-tests.sh --e2e`.
  - Files created/modified: `e2e/tests/steps/knowledge_vault_e2e_steps.rs`.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

- [x] Scenario: `Discovery status reports step progress and next story from the knowledge vault`
      (`@e2e`, `derive-discovery-flow`)
  - Owning contract: `givn/specs/govern-knowledge-base/usecase.md` (capability `derive-discovery-flow`).
  - Design constraints:
    - Shares the renamed e2e vault precondition; the scenario runs `givn kokomo status` through `GIVN_BIN` and asserts exit 0 plus stdout containing `process-modelling`, `feature-story`, `ST-001`, and `FB-001`.
    - The `@e2e` corpus run needs the same `GIVN_FEATURES` path; use `GIVN_CUCUMBER_TAGS='@e2e and @derive-discovery-flow'`.
  - Files created/modified: none beyond the shared precondition.
  - [x] Implement the scenario and its tests … Must pass.
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
  - [x] COMMIT: 9175ea71eb2f8dbe1f33168b03536e486a96f4ef -- Batch: `kokomo-coverage-gate-and-e2e`

---

## Closeout: merged step definitions

- [x] Every phrase bound by this change is bound in the permanent test tree:
      `tests/steps/knowledge_vault_steps.rs`,
      `tests/steps/knowledge_ideation_isolation_steps.rs`,
      `tests/steps/scenario_coverage_steps.rs`,
      `e2e/tests/steps/knowledge_vault_e2e_steps.rs`. No delta step copy
      exists, so nothing is left to merge. Run `givn archive --change
      rename-knowledge-addon-to-kokomo` only after the archive gate confirms the
      same condition.
- [x] Run the full retained corpus once: `./run-tests.sh --non-e2e` and
      `./run-tests.sh --e2e` both exit 0 with zero failed or skipped scenarios.
