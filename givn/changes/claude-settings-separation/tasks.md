# Tasks: claude-settings-separation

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
      not-implemented stub (see design.md). Confirm non-zero exit.
      ```
      $ GIVN_FEATURES=givn/changes/claude-settings-separation/specs \
        cargo test --locked --test features_runner -- \
        --name "Local-only rules register Claude Code hooks in the local settings file"
      Feature: Rules policy
        Scenario: Local-only rules register Claude Code hooks in the local settings file
         ✔  Given a project root with givn/ initialised
         ✔  And a givn/config.yaml with rules "local-only"
         ✔  And givn skills targets in givn/config.yaml equal "claude"
         ✔  When the user runs `givn skills sync`
         ✔  Then the command exits 0
         ✘  And the local Claude settings file registers the attribution and development reporter hooks
            Step failed:
            Defined: givn/changes/claude-settings-separation/specs/fragments/rules-policy.feature:21:5
            Matched: tests/steps/local_only_rules_steps.rs:168:1
            Step panicked. Captured output: not yet implemented: strict-mode probe
      [Summary]
      1 feature
      1 scenario (1 failed)
      6 steps (5 passed, 1 failed)
      error: test failed, to rerun pass `--test features_runner`
      exit status: 1

      The probe was replaced by the real assertion and the same scenario passed:
      [Summary]
      1 feature
      1 scenario (1 passed)
      7 steps (7 passed)
      exit status: 0
      ```
      Exit was non-zero: `.fail_on_skipped()` in `tests/features_runner.rs`
      already enforces strict mode; no flag change was needed. The probe was
      removed.

---

## Tasks

## Domain Constraints

> Record the owning `usecase.md` and the design constraints the implementer
> needs. Guarantees, rules, confirmed Persona constraints, and ideation
> decisions stay in their owning documents and are not copied verbatim.

| Scenario / capability | Owning `usecase.md` | Design constraints |
|---|---|---|
| Versioned rules register Claude Code hooks in the shared settings file (`rules-policy`) | `givn/specs/fragments/fragment.md` (support fragment, capability `rules-policy`) | `claude_settings_rel_path(RulesPolicy::Versioned)` = `.claude/settings.json`; `merge_claude_settings(project_root, policy)` reads/merges/writes only that file; `sync` loads `RulesPolicy` once and passes it through `sync_agent_integrations`/`sync_target_integrations`; `managed_registration_file(Claude, policy)` returns the same path; `RULE_ENTRIES` keeps only `.claude/settings.local.json`. |
| Local-only rules register Claude Code hooks in the local settings file (`rules-policy`) | `givn/specs/fragments/fragment.md` (support fragment, capability `rules-policy`) | `claude_settings_rel_path(RulesPolicy::LocalOnly)` = `.claude/settings.local.json`; the versioned merge path never creates or modifies `.claude/settings.json`; `load_rules_policy` already resolves absent `rules:` to local-only. |
| Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations (`@e2e`, `rules-policy`) | `givn/specs/fragments/fragment.md` (support fragment, capability `rules-policy`) | Real interface is the CLI: the standalone `e2e` package runs the built `GIVN_BIN` with `givn skills sync`; new e2e steps live in `e2e/tests/steps/rules_policy_e2e_steps.rs`; terminal transcript step writes under the change's `evidence/visual/<scenario-slug>/transcript.txt`. |

- [x] Set up step definitions (one file per capability) and configure the
      runner in strict mode. Proof-of-strictness above must be filled in first.
      Capability Then bindings live in `tests/steps/local_only_rules_steps.rs`
      and share `tests/steps/claude_settings_support.rs`, registered in
      `tests/steps/mod.rs`.
      Existing runners already enforce strict mode:
      - component: `./run-tests.sh --non-e2e` runs `tests/features_runner.rs`
        (`cucumber-rs`, `.fail_on_skipped()` at `:63`, nonzero exit when
        `failed > 0 || skipped > 0` at `:79-82`); capability steps in
        `tests/steps/local_only_rules_steps.rs`, shared support module
        `tests/steps/claude_settings_support.rs`;
      - e2e: `./run-tests.sh --e2e` runs the standalone `e2e` package
        (`e2e/tests/e2e_runner.rs`, `.fail_on_skipped()` at `:58`, nonzero exit
        when `failed > 0 || skipped > 0 || total() == 0` at `:72-76`); e2e steps
        in `e2e/tests/steps/rules_policy_e2e_steps.rs`;
      - not-implemented stub: `todo!()` / `unimplemented!()`; never an empty
        step body.
      `verify.command` is `./run-tests.sh --non-e2e`; `verify.e2e_command` is
      `./run-tests.sh --e2e` (already configured in `givn/commands.yaml`).

## Batch 1: claude-settings-policy (non-@e2e)

- [x] Scenario: `Versioned rules register Claude Code hooks in the shared settings file`
  - Owning contract: `givn/specs/fragments/fragment.md` (capability `rules-policy`).
  - Design constraints:
    - In `src/skills/targets.rs` add `pub fn claude_settings_rel_path(policy: RulesPolicy) -> &'static str`: `RulesPolicy::Versioned => ".claude/settings.json"`, `RulesPolicy::LocalOnly => ".claude/settings.local.json"`.
    - Change `managed_registration_file(target: AgentTarget, policy: RulesPolicy) -> Option<&'static str>`: `AgentTarget::Claude => Some(claude_settings_rel_path(policy))`, all other targets `None`.
    - Change `managed_generated_paths(project_root)` to load `RulesPolicy` via `crate::config::overlay::load_rules_policy(project_root)?` and pass it to `managed_registration_file`, so versioned includes `.claude/settings.json` and local-only includes `.claude/settings.local.json`.
    - Change `target_merges` to `fn(&Path, RulesPolicy) -> Result<()>`; `merge_claude_settings(project_root, policy)` uses `project_root.join(claude_settings_rel_path(policy))` and never touches the other file; `merge_maki_plugin`/`merge_maki_init` accept `_policy: RulesPolicy`.
    - In `sync` load `let policy = crate::config::overlay::load_rules_policy(project_root)?;` once before `sync_agent_integrations` and reuse it for the existing `write_ignores`/`reconcile_tracked_rules` calls; pass it through `sync_agent_integrations` and `sync_target_integrations`.
    - `src/skills/rules.rs`: leave `RULE_ENTRIES` unchanged (`.claude/settings.local.json` stays, `.claude/settings.json` is not added).
    - Add shared helper module `tests/steps/claude_settings_support.rs` (registered in `tests/steps/mod.rs`) with `pub(crate) fn assert_claude_settings_hooks(root: &Path, relative: &str)` verifying: JSON object; `hooks.PreToolUse` has a matcher `"Bash"` entry whose handler is `{type:"command", command:"${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-attribution.sh"}`; the reporter command `${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-timeline.sh` is registered with `type:"command"` for exactly the nine events `PreToolUse, PostToolUse, PostToolUseFailure, PermissionRequest, Notification, SubagentStart, SubagentStop, Stop, SessionEnd`. Existing `tests/steps/agent_activity_reporting_steps.rs::assert_claude_reporter_registration` delegates to it with `.claude/settings.local.json`.
    - Add to `tests/steps/local_only_rules_steps.rs`: `#[then("the shared Claude settings file registers the attribution and development reporter hooks")]` calling the helper with `.claude/settings.json`; and `#[then("the local Claude settings file registers the attribution and development reporter hooks")]` calling it with `.claude/settings.local.json` (used by the local-only scenario).
    - Add classic tests in `src/skills/targets.rs`: extend the existing `managed_generated_paths` test for `skills.targets: [claude]` under local-only vs versioned; add merge tests for user-entry preservation and byte-unchanged unselected file, idempotent re-merge, and malformed JSON/non-object/array-shape refusals.
    - Update `tests/steps/run_upgrade_steps.rs:474-484` `is_managed_allowlist_path` to accept `.claude/settings.json` beside `.claude/settings.local.json`.
    - Do not modify `tests/steps/llm_attribution_e2e_steps.rs:416` or `tests/steps/agent_activity_reporting_steps.rs:299,482` (their fixtures stay local-only).
  - Files created/modified: `src/skills/targets.rs`, `tests/steps/claude_settings_support.rs` (new), `tests/steps/mod.rs`, `tests/steps/local_only_rules_steps.rs`, `tests/steps/agent_activity_reporting_steps.rs`, `tests/steps/run_upgrade_steps.rs`.
  - [x] Implement the scenario and its tests in the order design.md and this
        task describe. Files created/modified: see above.
        Run the relevant scenarios. Must pass.
        ```
        $ GIVN_FEATURES=givn/changes/claude-settings-separation/specs \
          cargo test --locked --test features_runner -- \
          --name "Versioned rules register Claude Code hooks in the shared settings file"
        Feature: Rules policy
          Scenario: Versioned rules register Claude Code hooks in the shared settings file
           ✔  Given a project root with givn/ initialised
           ✔  And a givn/config.yaml with rules "versioned"
           ✔  And givn skills targets in givn/config.yaml equal "claude"
           ✔  When the user runs `givn skills sync`
           ✔  Then the command exits 0
           ✔  And the shared Claude settings file registers the attribution and development reporter hooks
           ✔  And the file ".claude/settings.local.json" does not exist
        [Summary]
        1 feature
        1 scenario (1 passed)
        7 steps (7 passed)
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
        Extracted `tests/steps/claude_settings_support.rs::assert_claude_settings_hooks`
        (plus the reporter event/command constants); both new Then steps and
        `agent_activity_reporting_steps.rs::assert_claude_reporter_registration`
        delegate to it. Re-ran both scenarios and the permanent
        `Every supported harness receives a development reporter` outline:
        4 scenarios (4 passed), 16 steps (16 passed).
        `cargo clippy --locked --workspace --all-targets -- -D warnings` and
        `cargo fmt --all -- --check` clean.
        ```
  - [x] COMMIT: 3cc63aa6a6a82f944e1b1f6cea0703bda8d454b9 -- Batch: `claude-settings-policy`

- [x] Scenario: `Local-only rules register Claude Code hooks in the local settings file`
  - Owning contract: `givn/specs/fragments/fragment.md` (capability `rules-policy`).
  - Design constraints:
    - Same batch implementation: `claude_settings_rel_path(RulesPolicy::LocalOnly)` = `.claude/settings.local.json`; `merge_claude_settings` writes only the selected file; `managed_registration_file` and `managed_generated_paths` include `.claude/settings.local.json` under local-only.
    - The new `#[then]` step for the local file is bound in `tests/steps/local_only_rules_steps.rs` and asserts the same attribution + nine-event reporter registration in `.claude/settings.local.json`.
    - `.claude/settings.json` must not be created by `givn skills sync` under local-only; `write_ignores` keeps `.claude/settings.local.json` in the rules ignore fence (unchanged `RULE_ENTRIES`).
  - Files created/modified: `tests/steps/local_only_rules_steps.rs` (second Then binding), shared implementation from the first scenario task.
  - [x] Implement the scenario and its tests in the order design.md and this
        task describe. Files created/modified: see above.
        Run the relevant scenarios. Must pass.
        ```
        $ GIVN_FEATURES=givn/changes/claude-settings-separation/specs \
          cargo test --locked --test features_runner -- \
          --name "Local-only rules register Claude Code hooks in the local settings file"
        Feature: Rules policy
          Scenario: Local-only rules register Claude Code hooks in the local settings file
           ✔  Given a project root with givn/ initialised
           ✔  And a givn/config.yaml with rules "local-only"
           ✔  And givn skills targets in givn/config.yaml equal "claude"
           ✔  When the user runs `givn skills sync`
           ✔  Then the command exits 0
           ✔  And the local Claude settings file registers the attribution and development reporter hooks
           ✔  And the file ".claude/settings.json" does not exist
        [Summary]
        1 feature
        1 scenario (1 passed)
        7 steps (7 passed)
        ```
  - [x] REFACTOR: clean up, no behaviour change. Re-run, must still pass.
        ```
        Same shared helper as the versioned scenario; the second Then binding is
        one delegation to `assert_claude_settings_hooks` with
        `.claude/settings.local.json`. Re-ran and passed (1 scenario, 7 steps).
        ```
  - [x] COMMIT: 3cc63aa6a6a82f944e1b1f6cea0703bda8d454b9 -- Batch: `claude-settings-policy`

---

## E2E Smoke Tests

- [x] Bring up the local environment (design.md's Local Runnability
      section): there is no multi-service stack, server, container, or digital
      twin. Run `./run-tests.sh --non-e2e` once to confirm the built product
      and component runner start cleanly.
      ```
      $ ./run-tests.sh --non-e2e
      cargo fmt --all -- --check -> clean (both trees)
      cargo clippy --locked --all-targets -- -D warnings -> clean (both trees)
      cargo nextest run --test features_runner -> started cleanly
      Summary [1650.010s] 1586 tests run: 1586 passed, 135 skipped
      ```
- [x] Set up e2e test infrastructure and step definitions (one file per
      capability, separate location). Create
      `e2e/tests/steps/rules_policy_e2e_steps.rs` and register it in
      `e2e/tests/steps/mod.rs`, with the `a givn/config.yaml with rules
      "([^"]+)"` Given and the `the shared Claude settings file registers the
      attribution and development reporter hooks` Then (local JSON assertion
      helper). Configure and prove strict mode for the e2e runner
      (`e2e/tests/e2e_runner.rs`, `.fail_on_skipped()` at `:58`, nonzero exit
      at `:72-76`; `verify.e2e_command` is `./run-tests.sh --e2e`). Confirm the
      runner reaches the built product via `GIVN_BIN`.
      ```
      $ GIVN_FEATURES=givn/changes/claude-settings-separation/specs \
        GIVN_CUCUMBER_TAGS='@e2e and @rules-policy' ./run-tests.sh --e2e
      Feature: Rules policy
        Scenario: Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations
         ✔  Given a project root with givn/ initialised
         ✔  And a givn/config.yaml with rules "versioned"
         ✔  And givn skills targets in givn/config.yaml equal "claude"
         ✔  When the consumer runs `givn skills sync`
         ✔  Then the command exits 0
         ✘  And the shared Claude settings file registers the attribution and development reporter hooks
            Step failed:
            Defined: givn/changes/claude-settings-separation/specs/fragments/rules-policy.feature:31:5
            Matched: tests/steps/rules_policy_e2e_steps.rs:54:1
            Step panicked. Captured output: not yet implemented: strict-mode probe: e2e rules-policy assertion
      [Summary]
      1 feature
      1 scenario (1 failed)
      6 steps (5 passed, 1 failed)
      error: test failed, to rerun pass `--test e2e_runner`
      exit status: 1

      The runner reached the built product via GIVN_BIN (the Given/When/Then
      steps before the probe ran the real `givn skills sync`). The probe was
      replaced by the real assertion and the same scenario passed.
      ```
- [x] @e2e Scenario: `Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations`
  - Owning contract: `givn/specs/fragments/fragment.md` (capability `rules-policy`).
  - Design constraints:
    - Reuse existing e2e steps: `a project root with givn/ initialised` (`e2e/tests/steps/mod.rs:254`), `givn skills targets in givn/config.yaml equal "claude"` (`e2e/tests/steps/init_agent_target_selection_steps.rs:92`), `the consumer runs `givn skills sync`` (`:104`), `the command exits 0` (`e2e/tests/steps/mod.rs:451`), `the file ".claude/settings.local.json" does not exist` (`:569`), `the terminal transcript is captured for this scenario` (`e2e/tests/steps/workflow_enforcement_e2e_steps.rs:26`).
    - New steps in `e2e/tests/steps/rules_policy_e2e_steps.rs`: `Given a givn/config.yaml with rules "versioned"` (rewrite/drop the uncommented `rules:` line in `givn/config.yaml` and append `rules: versioned`) and `Then the shared Claude settings file registers the attribution and development reporter hooks` (parse `.claude/settings.json` with `serde_json` and assert the attribution entry plus the exact nine-event reporter registration, same assertions as `tests/steps/claude_settings_support.rs`).
    - Update `e2e/tests/steps/run_upgrade_steps.rs:214-224` `is_managed_allowlist_path` to accept `.claude/settings.json` beside `.claude/settings.local.json`.
    - Update `e2e/tests/steps/llm_attribution_installation_e2e_steps.rs`: its fixture sets `rules: versioned` at line 50, so replace `.claude/settings.local.json` with `.claude/settings.json` in the removal list (`:65-78`) and the managed-upgrade revision expectation (`:181-193`).
    - Repository self-dogfood: remove `.claude/settings.local.json` from the Git index (`git rm --cached .claude/settings.local.json`), add `.claude/settings.local.json` to the root `.gitignore` outside the managed `# givn:begin:history` fence, and run `givn skills sync` with the rebuilt binary so the tracked `.claude/settings.json` carries the attribution and development reporter hooks.
    - Docs updated in this batch: `docs/arc42/07-deployment-view.md` (`.claude/` footprint row and policy note), `docs/arc42/08-crosscutting-concepts.md` §8.7, `docs/arc42/09-architecture-decisions.md` ADR-013 amendment row, `docs/arc42/adr/ADR-013-agent-integration.md` amendment paragraph and consequence, `docs/arc42/11-risks-and-technical-debt.md` R-189, `docs/reference.md` `.claude/` target row and rules-policy paragraph.
  - Files created/modified: `e2e/tests/steps/rules_policy_e2e_steps.rs` (new), `e2e/tests/steps/mod.rs`, `e2e/tests/steps/run_upgrade_steps.rs`, `e2e/tests/steps/llm_attribution_installation_e2e_steps.rs`, `.gitignore`, removed index entry `.claude/settings.local.json`, synced `.claude/settings.json`, docs files above.
  - [x] Implement the scenario and its tests in the order design.md and this
        task describe. E2E asserts the real external interface, never an
        internal stub. Files: see above.
        Run the relevant scenarios. Must pass.
        ```
        $ GIVN_FEATURES=givn/changes/claude-settings-separation/specs GIVN_CUCUMBER_TAGS='@e2e and @rules-policy' ./run-tests.sh --e2e
        Feature: Rules policy
          Scenario: Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations
           ✔  Given a project root with givn/ initialised
           ✔  And a givn/config.yaml with rules "versioned"
           ✔  And givn skills targets in givn/config.yaml equal "claude"
           ✔  When the consumer runs `givn skills sync`
           ✔  Then the command exits 0
           ✔  And the shared Claude settings file registers the attribution and development reporter hooks
           ✔  And the file ".claude/settings.local.json" does not exist
           ✔  And the terminal transcript is captured for this scenario
        [Summary]
        1 feature
        1 scenario (1 passed)
        8 steps (8 passed)
        ```
  - [x] REFACTOR: clean up. Re-run, must still pass.
        ```
        Re-ran the scoped scenario and both affected regression tag sets:
        - GIVN_FEATURES=givn/changes/claude-settings-separation/specs GIVN_CUCUMBER_TAGS='@e2e and @rules-policy' ./run-tests.sh --e2e
          1 scenario (1 passed), 8 steps (8 passed)
        - GIVN_CUCUMBER_TAGS='@e2e and @enable-commit-attribution' ./run-tests.sh --e2e
          3 scenarios (3 passed), 20 steps (20 passed)
        - GIVN_CUCUMBER_TAGS='@e2e and @apply-a-managed-upgrade' ./run-tests.sh --e2e
          5 scenarios (5 passed), 32 steps (32 passed)
        ./run-tests.sh --non-e2e: 1586 tests run: 1586 passed, 135 skipped
        givn lint: 77 file(s) checked - clean
        givn lint --change claude-settings-separation: 1 file(s) checked - clean
        ```
  - [x] COMMIT: 1b8366aa804c0e1e9ccad73bf69a5178eff4dbcd -- Batch: `claude-settings-e2e`

---

**Done when:** every box checked with a batch commit, both
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full suite.
