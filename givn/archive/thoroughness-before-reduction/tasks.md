# Tasks: thoroughness-before-reduction

Owning use cases: `givn/specs/initialize-project/usecase.md`, `givn/specs/obtain-effective-guidance/usecase.md`, and `givn/specs/fragments/fragment.md` (included by `create-change`).

All 15 scenarios are non-`@e2e`. No `@e2e` scenario is added or removed. The change records `Rebuild decision: rebuild`; the rebuild targets `src/cli/agents_block.rs` and `src/cli/project_hint.rs`, so Batch 1 starts with the fresh rebuild context.

Batch 3 is one commit because three existing checks force the edits together:

- `tests/common/instruction_references.rs` resolves every `givn instructions <id>` direction found in served assets, so retiring the id, deleting `assets/instructions/dev-principles.md`, and rewriting the `assets/instructions/challenge.md` direction must land in the same commit.
- `every generated skill directs to exactly one served instruction id` in `tests/steps/instruction_integrity_steps.rs` resolves the generated skill's direction through the binary, so deleting the skill template and removing the name from `default_skill_names()` must land with the instruction retirement.
- The permanent `enable-optional-addons` scenarios assert the old skill report and the old challenge wording, so their bodies change with the assets.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode `fail_on_skipped` in the filtered suite path at `tests/features_runner.rs:58` and the single-scenario path at `tests/features_runner.rs:163`.
  - Single-scenario command: `GIVN_FEATURES=givn/changes/thoroughness-before-reduction/specs cargo test --locked --test features_runner -- --exact '<capability>.feature::<title>'`.
  - `verify.command` and `verify.e2e_command` in `givn/commands.yaml` stay unchanged.
  - Write one probe step with `unimplemented!("TODO")` or an unbound phrase, run the runner, confirm a non-zero exit, then remove the probe and confirm zero.

  **Strict-mode proof.** Probe feature at `/tmp/givn-strict-probe/probe.feature` with the unbound phrase `Given a phrase that no step definition binds`. Command: `GIVN_FEATURES=/tmp/givn-strict-probe/probe.feature cargo test --locked --test features_runner -- --exact 'probe.feature::strict mode probe'`. Output: `1 step failed` / `Step doesn't match any function` / `error: test failed`, exit 1. Probe removed; baseline command `GIVN_FEATURES=givn/specs/initialize-project/initialize-a-project.feature cargo test --locked --test features_runner -- --exact 'initialize-a-project.feature::givn skills targets add drops an unknown name with a hint'` reported `1 scenario (1 passed)`, exit 0. `grep` confirms `.fail_on_skipped()` at `tests/features_runner.rs:58` and `:163`.

## Batch: managed-startup-block-placement

Owning use case: `givn/specs/initialize-project/usecase.md`.

**Design constraints (shared by the batch)**
- Component `ManagedStartupBlock` (`src/cli/project_hint.rs` over `src/cli/agents_block.rs`). Consumers `givn init` and `givn skills sync` call `project_hint::apply`; do not add a second placement path.
- `src/cli/agents_block.rs:30`: add `pub fn apply_after_title_if_absent(path: &Path, name: &str, body: &str) -> Result<()>` beside `apply_after_title`. It reads the file as empty when absent, calls `upsert_after_title_if_absent`, and writes only when the content changed.
- `src/cli/agents_block.rs:96`: add `fn upsert_after_title_if_absent(content: &str, name: &str, body: &str) -> String`. Block markers present: return `upsert_block(content, name, body)`. Markers absent: return `upsert_after_title(content, name, body)`.
- Leave `apply`, `apply_after_title`, `upsert_after_title`, `first_title_end`, `remove_block`, and `split_on_block` byte-compatible. `apply_after_title` keeps moving an existing block under the title for `src/cli/coverage_gate.rs`, which must keep moving the README badge.
- `src/cli/project_hint.rs:48`: replace `crate::cli::agents_block::apply(&agents_path, BLOCK_NAME, &hint)` with `apply_after_title_if_absent`.
- `first_title_end` already skips a `# ` line inside a fenced code block and returns the first real heading; reuse it, add no scanner.
- `assets/agents-project-hint.md`: insert one paragraph between the two-line introduction and the first bullet: `"Perfection is achieved, not when there is nothing more to add, but when there is nothing left to take away." Think thoroughly before cutting, take no shortcuts on effort, and keep only the essential.`
- `tests/steps/initialize_a_project_steps.rs`: bind every phrase this batch adds; reuse `fixture`, `report`, and `common::run_givn`. No delta step copy.
- Remove `@wip` from each scenario this batch completes. `givn check tasks --change thoroughness-before-reduction` refuses while any `@wip` remains.

- [x] **Task: start the rebuild context**

  **Design constraints**
  - Enforced record: `Rebuild decision: rebuild`, `Rebuild targets: src/cli/agents_block.rs, src/cli/project_hint.rs`, `Rebuild execution: same context`.
  - Record the base revision, then run `givn ise clean --dry-run src/cli/agents_block.rs src/cli/project_hint.rs` and `givn ise clean src/cli/agents_block.rs src/cli/project_hint.rs`.
  - Hand over only the change id `thoroughness-before-reduction`, the Specification paths (`givn/specs/initialize-project/usecase.md` and `givn/changes/thoroughness-before-reduction/specs/initialize-project/initialize-a-project.feature`), the test commands (`./run-tests.sh --non-e2e`, `./run-tests.sh --e2e`), and the reference to `givn instructions ise`. Pass neither the deleted code, nor design notes about the previous implementation, nor this conversation.
  - Record the fresh context or subagent reference for review. If the harness cannot start a fresh context, or the development record holds no reference for it, record `Rebuild execution: same context` with the reason and continue.
  - After the batch, `givn ise check --since <base-revision> src/cli/agents_block.rs src/cli/project_hint.rs` reports a removed path for each target and no Specification drift.

  **Rebuild evidence.** Rebuild decision: rebuild. Rebuild targets: `src/cli/agents_block.rs`, `src/cli/project_hint.rs`. Rebuild execution: same context. The Batch 1 pass ran without a change-scoped fresh-context subagent or session entry in the development record; `givn check review` refuses a fresh-context claim without that reference, so the record states the context the evidence supports. The implementation pass received the change id, Specification paths, and test commands, not the deleted code. The base revision is `0b7da57648454328e00da386de04affe38831b58`; it freezes `assets/agents-project-hint.md` in the Specification before the source is removed. An earlier clean at `bf0f0ab2` was superseded because the asset edit landed after that base. `givn ise clean --dry-run` reported `Would remove: 2` / `Kept specification: 293`; `givn ise clean` reported `Removed: 2` / `Kept specification: 293`. `givn ise check --since 0b7da57648454328e00da386de04affe38831b58 src/cli/agents_block.rs src/cli/project_hint.rs` exited 0 with `Specification: match`, `Retained files (keep): match`, and `End-to-end tests (e2e): match`. The two named targets are inside the rebuild scope, so the check lists them neither as outside-scope nor as drift; the clean report carries both removals (`Removed: 2`). The only outside-scope lines are the advisory `+ givn/changes/thoroughness-before-reduction/.ise-rebuild-instance` and `- tests/steps/initialize_a_project_steps.rs`.

- [x] **Scenario: First initialization places the startup block directly below the leading heading**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/initialize-project/initialize-a-project.feature`.
  - Given: a project root without `givn/` whose `AGENTS.md` is `# Sample Project` followed by project notes. When: `givn init --agents opencode`. Then: the `<!-- givn:begin:givn-project -->` line sits immediately after the heading line, and the notes follow `<!-- givn:end:givn-project -->`.
  - Realize through `upsert_after_title` via `upsert_after_title_if_absent` with markers absent.
  - Bind the Given, When, and both Then phrases in `tests/steps/initialize_a_project_steps.rs`, running the binary through `common::run_givn`.

  - [x] COMMIT: `634fabd5f595fd64d191877133f18785032fec87` -- Batch: managed-startup-block-placement

- [x] **Scenario: First initialization places the startup block at the top without a leading heading**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/initialize-project/initialize-a-project.feature`.
  - Given: a project root without `givn/` whose `AGENTS.md` holds project notes and no `# ` line. When: `givn init --agents opencode`. Then: the begin marker starts at the top of the file and the notes follow the end marker.
  - Place through `upsert_after_title` with no heading; its trim rule keeps repeated refreshes from accumulating blank lines.
  - Bind the Given, When, and both Then phrases in `tests/steps/initialize_a_project_steps.rs`.

  - [x] COMMIT: `634fabd5f595fd64d191877133f18785032fec87` -- Batch: managed-startup-block-placement

- [x] **Scenario: Refreshing an existing startup block keeps its position and surrounding instructions**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/initialize-project/initialize-a-project.feature`.
  - Given: an initialized project whose `AGENTS.md` carries an outdated managed block after a hand-written architecture note, with a hand-written review note below the block. When: `givn skills sync`. Then: the block content is refreshed, the architecture note stays above, the review note stays below, and both notes keep their exact bytes.
  - Markers exist, so `upsert_after_title_if_absent` delegates to `upsert_block`, which replaces in place. This scenario passes immediately against the current path; keep it as the regression guard for the placement change.
  - Bind the two Givens, the When, and the four Then phrases in `tests/steps/initialize_a_project_steps.rs`.

  - [x] COMMIT: `634fabd5f595fd64d191877133f18785032fec87` -- Batch: managed-startup-block-placement

- [x] **Scenario: The managed startup block opens with the perfection quote and the three thoroughness rules**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/initialize-project/initialize-a-project.feature`.
  - Given: a project root without `givn/`. When: `givn init --agents opencode`. Then: the quote paragraph follows the two-line introduction directly and the block states the three rules.
  - Assert the exact English quote `"Perfection is achieved, not when there is nothing more to add, but when there is nothing left to take away."` and the phrases `think thoroughly before cutting`, `take no shortcuts on effort`, and `keep only the essential` from the inserted `assets/agents-project-hint.md` paragraph.
  - Bind the Given, When, and four Then phrases in `tests/steps/initialize_a_project_steps.rs`.

  - [x] COMMIT: `634fabd5f595fd64d191877133f18785032fec87` -- Batch: managed-startup-block-placement

  Batch commit: `COMMIT: 634fabd5f595fd64d191877133f18785032fec87 -- Batch: managed-startup-block-placement`

## Batch: served-implementation-guidance

Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

**Design constraints (shared by the batch)**
- Component `InstructionCatalogue` (`src/cli/instructions.rs` id tables plus the served assets). This batch changes no id table.
- `assets/instructions/steps.md`: insert `## Rule: thoroughness before reduction` after the dialog paragraph (line 9) with `Think thoroughly before cutting: finish the analysis before removing a layer, an interface, or a branch. Take no shortcuts on effort: choose the right fix, not the cheaper one. Keep only the essential: remove code, tests, and documentation nothing needs.`
- `assets/instructions/steps.md`: insert `## Rule: fix at the source` before `## Step reuse` (line 102) with `No hypothetical providers or plugin registries for imagined consumers. Remove obsolete code: no leftover aliases, re-exports, or commented-out scaffolding. Never suppress a warning or special-case an input instead of fixing the cause. Code ownership is collaborative: leave touched code better than you found it, and treat unexpected changes as another author's work.`
- `assets/instructions/architecture-principles.md`: insert `## Modular boundaries from the first implementation` before `## Decision timing` with `Build cohesive responsibility modules with narrow Component interfaces, keep external adapters separate, compose them in one explicit root, and make dependency direction explicit. A narrow module API is acceptable unless isolation or substitution needs an explicit interface.`
- `assets/instructions/architecture-principles.md`: append `Do not reject a sound solution because the refactor costs effort. After the full analysis, cut unnecessary layers and interfaces.` to `## Precedence: KISS before Component interfaces`.
- `assets/instructions/review.md`: add item 10 to `## Implementation evidence check`: `10. **Effort shortcuts and removable output.** Check for effort shortcuts: a weaker fix chosen because the right one costs more work, or a test level weakened to avoid the work. Check for code, tests, and documentation that can be removed without losing a needed requirement.`
- `tests/steps/serve_extended_rules_steps.rs:1418`: `first_production_implementation` serves `architecture-principles` instead of `dev-principles`. Add the `the author requests the architecture-principles guidance` and `the author requests the architecture-principles instruction through the Givn CLI` bindings with their content assertions, plus the four added scenarios' bindings.
- Permanent `givn/specs/obtain-effective-guidance/serve-extended-rules.feature:115`: replace the body of `Served development guidance requires modular boundaries from the start` with the delta body (request architecture-principles, drop the third Then). The dropped hypothetical-provider assertion lives only in the new steps folded-rules scenario.
- Remove `@wip` from each scenario this batch completes.

- [x] **Scenario: The steps instruction requires thoroughness before reduction**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/obtain-effective-guidance/serve-extended-rules.feature`.
  - The served output is the real binary through `givn instructions steps` in the active-change fixture, not the embedded asset. Assert exit 0 and the three rules from `## Rule: thoroughness before reduction`.
  - Reuse the existing `the author requests the steps instructions through the Givn CLI` binding and add the three Then bindings in `tests/steps/serve_extended_rules_steps.rs`.

  - [x] COMMIT: `d3b9245c9d1b059157554f8a768e8158062fd6c9` -- Batch: served-implementation-guidance

- [x] **Scenario: The steps instruction carries the folded coding rules**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/obtain-effective-guidance/serve-extended-rules.feature`.
  - Assert the four clauses of `## Rule: fix at the source`: no hypothetical providers or registries, no leftover aliases or re-exports or commented-out scaffolding, no warning suppression or special-casing instead of fixing the cause, and collaborative ownership.
  - The served output comes from `givn instructions steps` through `common::run_givn`, not from `include_str!`.
  - Bind the Given, When, and four Then phrases in `tests/steps/serve_extended_rules_steps.rs`.

  - [x] COMMIT: `d3b9245c9d1b059157554f8a768e8158062fd6c9` -- Batch: served-implementation-guidance

- [x] **Scenario: The architecture-principles instruction weighs effort after the full analysis**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/obtain-effective-guidance/serve-extended-rules.feature`.
  - Request `givn instructions architecture-principles` through the binary; assert exit 0, the refusal to reject a sound solution because the refactor costs effort, and the requirement to cut unnecessary layers and interfaces after the full analysis.
  - Add the `the author requests the architecture-principles instruction through the Givn CLI` When binding and the two Then bindings in `tests/steps/serve_extended_rules_steps.rs`.

  - [x] COMMIT: `d3b9245c9d1b059157554f8a768e8158062fd6c9` -- Batch: served-implementation-guidance

- [x] **Scenario: The review instruction checks for effort shortcuts and removable code or documentation**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/obtain-effective-guidance/serve-extended-rules.feature`.
  - Request `givn instructions review` through the binary and assert item 10: the effort-shortcut check and the removable code, tests, and documentation check.
  - Reuse `the reviewer requests the review instructions through the Givn CLI` from `tests/steps/instruction_integrity_steps.rs`; add the two Then bindings in `tests/steps/serve_extended_rules_steps.rs`.

  - [x] COMMIT: `d3b9245c9d1b059157554f8a768e8158062fd6c9` -- Batch: served-implementation-guidance

- [x] **Scenario: Served development guidance requires modular boundaries from the start**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/obtain-effective-guidance/serve-extended-rules.feature`.
  - This `@givn.modified` scenario replaces the same-titled permanent body at `givn/specs/obtain-effective-guidance/serve-extended-rules.feature:115` in this batch. The permanent When changes to `the author requests the architecture-principles guidance`.
  - `first_production_implementation` serves `architecture-principles`; assert the five modular-boundary markers and the narrow module API sentence from `## Modular boundaries from the first implementation`.
  - Update the existing Then bindings in `tests/steps/serve_extended_rules_steps.rs` and add the architecture-principles When binding.

  - [x] COMMIT: `d3b9245c9d1b059157554f8a768e8158062fd6c9` -- Batch: served-implementation-guidance

## Batch: retire-dev-principles

Owning use cases: `givn/specs/obtain-effective-guidance/usecase.md`, `givn/specs/initialize-project/usecase.md`, and `givn/specs/fragments/fragment.md`.

**Design constraints (shared by the batch)**
- Atomicity: the instruction retirement, the asset deletion, the challenge direction rewrite, the skill template deletion, and the `default_skill_names()` removal land in this one commit. Splitting them leaves `tests/common/instruction_references.rs` or `every generated skill directs to exactly one served instruction id` red.
- `src/cli/instructions.rs:14`: remove `"dev-principles"` from `POLICY_INSTRUCTION_IDS`.
- `src/cli/instructions.rs:37`: add `("dev-principles", "givn instructions steps")` to `RETIRED_INSTRUCTION_IDS`. The refusal names `dev-principles`, points to `givn instructions steps`, and runs before the cascade, so a project override cannot restore it.
- Delete `assets/instructions/dev-principles.md` and `assets/skills/givn-dev-principles/SKILL.md.tmpl`.
- `src/skills/render.rs:137`: remove `"givn-dev-principles"` from `default_skill_names()`.
- `src/skills/targets.rs:400`: `RETIRED_MANAGED_SKILLS = &["givn-explore", "givn-dev-principles"]`.
- `src/skills/targets.rs:421`: `reconcile_retired_skills` prints the replacement from `retired_skill_replacement(name)`. Add `fn retired_skill_replacement(name: &str) -> &'static str` mapping `givn-dev-principles` to `givn-steps` and every other retired name to `givn-start`.
- `src/skills/targets.rs:1255`: extend `retired_managed_skill_names_include_explore` with `givn-dev-principles` membership and the absent default-skill assertion. `src/skills/targets.rs:1263`: remove `"givn-dev-principles"` from the `all_skill_templates_are_embedded` extension list.
- `assets/instructions/challenge.md:26`: add `- Check for effort shortcuts: a weaker fix chosen because the right one costs more work.` and `- Check for code or documentation that can be removed.` to `### Simplify`.
- `assets/instructions/challenge.md:99`: replace the canonical line so it points to `givn instructions steps` and `givn instructions architecture-principles`, and delete the `### Dev` list. Keep `### Architecture` and `## Quality Lenses`.
- `assets/config.yaml.tmpl:152`: replace the comment with `The architecture-principles and challenge instructions and the givn-challenge skill are built-in core behavior. They are not addons and have no addon setting.`
- `docs/reference.md:84`: delete the `givn-dev-principles` skill row.
- `tests/steps/default_all_addons_steps.rs:538`: delete `challenge_names_canonical_principles` and `challenge_includes_condensed_principles`; add bindings for `does not direct the author to givn instructions dev-principles`, `carries no separate engineering-principles list`, `checks for effort shortcuts`, and `checks for code or documentation that can be removed`.
- `tests/steps/default_all_addons_steps.rs:673`: split the report binding. The sync scenario names `givn-domain-modeling` and `givn-challenge` and names no `givn-dev-principles`. `selected_target_receives_addon_skills` drops `givn-dev-principles` for the two unchanged target scenarios.
- `tests/steps/prose_consolidation_steps.rs`: add `a recognizable generated dev-principles skill at "<path>"` and `a custom dev-principles skill at "<path>" with content "<text>"`, next to the retired-explore block at line 923, reusing `write_project_file`. The generated fixture carries `name: givn-dev-principles` and `givn instructions dev-principles`.
- Permanent bodies change in this batch: `givn/specs/initialize-project/enable-optional-addons.feature:46` to the delta sync body and `:134` to the delta challenge outline body (drop the two old principle Thens, add the new ones).
- Remove `@wip` from each scenario this batch completes.

- [x] **Scenario: The retired dev-principles instruction is refused with a pointer to steps**

  Owning use case: `givn/specs/obtain-effective-guidance/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/obtain-effective-guidance/serve-extended-rules.feature`.
  - Run `givn instructions dev-principles` through the binary against a `Givn project` fixture; assert a non-zero exit and stderr containing both `dev-principles` and `givn instructions steps`.
  - The refusal comes from `RETIRED_INSTRUCTION_IDS` before the cascade. Bind the Given, When, and three Then phrases in `tests/steps/serve_extended_rules_steps.rs`.

  - [x] COMMIT: `aa9ef2d1823dec9bf8e4cb51bcd79cfc7ea35715` -- Batch: retire-dev-principles

- [x] **Scenario: Challenge guidance researches the subject before asking unresolved decisions**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/initialize-project/enable-optional-addons.feature`.
  - This `@givn.modified` outline replaces the same-titled permanent body at `givn/specs/initialize-project/enable-optional-addons.feature:134` in this batch. The outline keeps the six examples.
  - Add the effort-shortcut and removable-output bullets, the canonical rewrite that points to `givn instructions steps`, delete the `### Dev` list, and add no separate engineering-principles list. Keep `## Quality Lenses`, `### Architecture`, and the existing evidence and compatibility assertions.
  - Update `tests/steps/default_all_addons_steps.rs:538` and the report split at line 673. `challenge_guidance` serves the real instruction, so a stale direction fails.

  - [x] COMMIT: `aa9ef2d1823dec9bf8e4cb51bcd79cfc7ea35715` -- Batch: retire-dev-principles

- [x] **Scenario: givn skills sync includes skill and command addons when enabled**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/initialize-project/enable-optional-addons.feature`.
  - This `@givn.modified` scenario replaces the same-titled permanent body at `givn/specs/initialize-project/enable-optional-addons.feature:46` in this batch.
  - With `domain_modeling` and `arc42` enabled, `givn skills sync` reports `synced skill: givn-domain-modeling` and `synced skill: givn-challenge`, names no `givn-dev-principles`, generates no commands, and generates no grill guidance.
  - `default_skill_names()` no longer contains `givn-dev-principles`; `selected_target_receives_addon_skills` drops it for the two unchanged target scenarios so the permanent suite stays green.

  - [x] COMMIT: `aa9ef2d1823dec9bf8e4cb51bcd79cfc7ea35715` -- Batch: retire-dev-principles

- [x] **Scenario: Synchronization removes a recognizable generated dev-principles skill**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/fragments/refresh-generated-guidance.feature`.
  - Given: an initialized addon-free project selecting opencode, plus a generated fixture at `.opencode/skills/givn-dev-principles/SKILL.md` carrying `name: givn-dev-principles` and `givn instructions dev-principles`. When: `givn skills sync`. Then: the skill directory does not exist.
  - `is_generated_skill` recognizes the fixture through either direction. `reconcile_retired_skills` removes the directory and prints `removed retired skill: givn-dev-principles`.
  - Add the two Given bindings beside the retired-explore block in `tests/steps/prose_consolidation_steps.rs`, reusing `write_project_file` and `common::run_givn`.

  - [x] COMMIT: `aa9ef2d1823dec9bf8e4cb51bcd79cfc7ea35715` -- Batch: retire-dev-principles

- [x] **Scenario: Synchronization preserves a custom dev-principles skill and reports a manual transition**

  Owning use case: `givn/specs/fragments/fragment.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/fragments/refresh-generated-guidance.feature`.
  - Given: the same initialized project plus a custom file at `.opencode/skills/givn-dev-principles/SKILL.md` with content `# Custom dev principles`. When: `givn skills sync`. Then: the file keeps that content and stdout contains `manual transition`, `givn-dev-principles`, and `givn-steps`.
  - The `givn-steps` assertion fails if `retired_skill_replacement` still prints the literal `givn-start`. The removed path stays a no-op for the custom copy because `is_generated_skill` is false.
  - Bind the custom Given, the When, and the four Then phrases in `tests/steps/prose_consolidation_steps.rs`.

  - [x] COMMIT: `aa9ef2d1823dec9bf8e4cb51bcd79cfc7ea35715` -- Batch: retire-dev-principles

## Batch: communication-documentation-budget

Owning use case: `givn/specs/initialize-project/usecase.md`.

**Design constraints (shared by the batch)**
- `assets/addons/communication-policy/policy.md:27`: append `- **Omit what is unnecessary.** Do not create documentation that can be omitted without losing needed information.` to `### Documentation`.
- `assets/addons/communication-policy/policy.md:3`: delete `Presentation, wording, and documentation rules for this project.`
- `assets/addons/communication-policy/policy.md:11`: trim the Show-examples tail from `A label is not an example.`
- `assets/addons/communication-policy/policy.md:22`: trim the Point-to-artifacts tail from `; do not describe layouts in prose`.
- The three trims remove 20 whitespace tokens and the new bullet adds 17, so the managed block counts 297 whitespace tokens including its opening fence marker against the 300-token scenario. Do not raise the budget.
- Remove `@wip` from the scenario.

- [x] **Scenario: The communication block binds documentation to named artifacts**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Scenario file: `givn/changes/thoroughness-before-reduction/specs/initialize-project/enable-optional-addons.feature`.
  - This `@givn.modified` scenario replaces the same-titled permanent body at `givn/specs/initialize-project/enable-optional-addons.feature:300` in this batch, adding the documentation-omission Then.
  - Given: an initialized addon-free project. When: `givn addons enable communication_policy`. Then: tables for mappings, fallback and error strings sent to specs and `--help`, quick start free of validation rules and exit codes, the omission rule, no documentation file or README line budget, and at most 300 words.
  - Bind the new Then in `tests/steps/default_all_addons_steps.rs` beside `communication_block_word_budget` (line 803), reusing `communication_block`.

  - [x] COMMIT: `d87898a1441fd3dc90dabcf1d9fb4e8fd7f8d586` -- Batch: communication-documentation-budget

## Closeout

- [x] **Task: confirm every delta step phrase is bound in the permanent step tree**

  **Design constraints**
  - Run `givn skills sync`, `givn instructions`, `./run-tests.sh --non-e2e`, and `./run-tests.sh --e2e` with the current checkout installed.
  - Every step phrase bound by `givn/changes/thoroughness-before-reduction/specs/**` must also be bound in `tests/steps/initialize_a_project_steps.rs`, `tests/steps/default_all_addons_steps.rs`, `tests/steps/serve_extended_rules_steps.rs`, or `tests/steps/prose_consolidation_steps.rs`. `givn archive` refuses with the delta file and the missing phrases; catch the gap here.
  - Both test levels exit 0 on the full suite; the receipt records zero failed and zero skipped.

  **Closeout evidence.** `givn skills sync` (installed `$HOME/.cargo/bin/givn` built from this checkout) removed the five generated `givn-dev-principles` skills and wrote the trimmed communication block into `AGENTS.md`. The 15 delta scenarios ran through the permanent step tree: 20 scenarios passed, 162 steps passed, zero failed, zero skipped. `./run-tests.sh --non-e2e` reported 1192 passed, 119 skipped, zero failed; `./run-tests.sh --e2e` reported 125 scenarios and 826 steps passed, zero failed. `cargo clippy --locked --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check` exited 0.
