# Design: claude-settings-separation

## Overview

Extend the existing `rules:` tool-integration policy to select which Claude
Code settings file receives Givn's merged hook registrations. Under
`rules: versioned`, `givn skills sync` (and therefore `givn init` and
`givn upgrade`, which call `sync`) merges the attribution hook and the nine
development reporter hooks into `.claude/settings.json` and neither creates
nor modifies `.claude/settings.local.json`. Under `rules: local-only` (the
default), the same merge targets `.claude/settings.local.json` and neither
creates nor modifies `.claude/settings.json`.

The policy-to-path mapping lives once in `skills::targets` and is threaded
through the integration sync, the Claude settings merge, the
`managed_generated_paths` upgrade allowlist, and the `givn init` report line.

```mermaid
flowchart LR
    P[RulesPolicy from givn/config.yaml] --> V{versioned?}
    V -- yes --> S[".claude/settings.json"]
    V -- no --> L[".claude/settings.local.json"]
    S --> M["merge_claude_settings(project_root, policy)"]
    L --> M
    S --> R["managed_registration_file(target, policy)"]
    L --> R
    R --> A["managed_generated_paths(project_root)"]
```

## Visual Design Contract

- Visual change: none
- Visual change reason: no rendered screen changes; the change selects the Claude Code settings file and changes one CLI report path (no HTML/CSS/JS surface is introduced or modified).

## Use-Case Traceability

> Owning use-case ID: fragments (`rules-policy` support capability)
> Ideation source: none
> Confirmed Persona IDs: none (CLI configuration behavior, no rendered interface)

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Capability `rules-policy`, routed `EXTEND rules-policy` (`givn/specs/fragments/fragment.md`) | One policy-aware path helper (`claude_settings_rel_path`) drives every consumer | Delta `specs/fragments/rules-policy.feature` |
| Guarantee: `rules: versioned` keeps generated agent files as repository content | Merge and managed registration allowlist target `.claude/settings.json` under `versioned`; managed upgrade stages it | Scenario "Versioned rules register Claude Code hooks in the shared settings file"; @e2e "Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations" |
| Guarantee: `rules: local-only` (default) keeps generated files out of the repository | Merge targets `.claude/settings.local.json`; `.claude/settings.json` is not created or modified; `.claude/settings.local.json` stays in `RULE_ENTRIES` | Scenario "Local-only rules register Claude Code hooks in the local settings file"; permanent scenarios "A fresh project resolves the rules policy to local-only", "An unrecognized rules value warns and continues as local-only" |
| Guarantee: user-owned merged-file content is preserved (ADR-013; fragment narrative) | `merge_claude_settings` reads the selected file, keeps unrelated keys and user hook entries, re-applies Givn entries idempotently, and never touches the other file | Classic merge tests in `src/skills/targets.rs` (see Technology Decisions) |
| Interaction inventory: `rules-policy` / synchronize Claude Code guidance (`givn/specs/fragments/fragment.md` §Interactions) | Built `givn` binary invoked with `skills sync` from the standalone `e2e` package | @e2e scenario title above |
| Persona impact: none confirmed | CLI text output (`givn init` attribution integration line) names the policy-selected path; no rendered interface, so no Persona review gate applies | `Visual change: none`; terminal transcript step in the @e2e scenario |

## Technology Decisions

No new language, runtime, library, dependency, or Cargo feature. The change
stays inside the existing Rust crate (`Cargo.toml`, edition 2024 in this
checkout), uses the existing `serde_json` for the settings file
(`src/skills/targets.rs:1265-1309`), and reuses the existing
`config::overlay::load_rules_policy` reader (`src/config/overlay.rs:347-366`).

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain and crate dependencies | unchanged from this checkout's `rust-toolchain.toml` and `Cargo.lock` | no new version-bearing choice; no dependency added |
| cucumber-rs runners | locked in `Cargo.lock` (component runner) and `e2e/Cargo.lock` (e2e package); unchanged | existing runners, no version change |

Decisions:

- **Policy is loaded once and passed as a value.** `skills::targets::sync`
  loads `RulesPolicy` once before `sync_agent_integrations` (it currently
  loads it later at `src/skills/targets.rs:313` for ignore reconciliation) and
  passes it to `sync_agent_integrations` -> `sync_target_integrations`.
  `managed_generated_paths` and `cli::init` load it through
  `load_rules_policy` because they are direct callers without a manifest in
  hand.
- **`target_merges` becomes `fn(&Path, RulesPolicy) -> Result<()>`.** The
  table at `src/skills/targets.rs:854-860` stays the single dispatch for merge
  functions; `merge_claude_settings(project_root, policy)` uses the policy,
  and `merge_maki_plugin` / `merge_maki_init` accept `_policy: RulesPolicy`
  and ignore it. No boxed trait object or per-sync allocation is introduced.
- **`RULE_ENTRIES` is unchanged** (`src/skills/rules.rs:279-295`): it keeps
  `.claude/settings.local.json` and does not gain `.claude/settings.json`.
  Under `local-only`, `.claude/settings.json` is user-owned shared settings
  that Givn never writes or ignores. Under `versioned`, `givn check rules`
  returns early on policy (`src/cli/check.rs:21-24`) and `.claude/settings.json`
  is a staged managed path, not an ignore entry.
- **Managed-upgrade staging needs no new code.** `commit_managed_upgrade`
  (`src/cli/migration.rs:710-719`) already extends the staged allowlist with
  `managed_generated_paths` only when `!policy.is_local_only()`, so making
  `managed_generated_paths` policy-aware stages `.claude/settings.json` under
  `versioned` and never stages `.claude/settings.local.json` under either
  policy (the local-only branch skips managed paths entirely).
- **`givn init` reports the active target.** `src/cli/init.rs:246-248` formats
  the Claude attribution integration line with `claude_settings_rel_path`. A
  fresh init writes `rules: local-only` first (`src/cli/init.rs:140,595-603`),
  so fresh init prints `.claude/settings.local.json`; re-running init on an
  existing `versioned` project (config preserved) prints
  `.claude/settings.json`.
- **Classic unit tests in `src/skills/targets.rs`** protect only paths that
  non-e2e Cucumber cannot reasonably exercise:
  - `managed_generated_paths` policy selection (existing test at
    `src/skills/targets.rs:1605-1627` extended): config with
    `skills.targets: [claude]`, `rules: local-only` contains
    `.claude/settings.local.json` and not `.claude/settings.json`; rewritten
    `rules: versioned` contains `.claude/settings.json` and not
    `.claude/settings.local.json`.
  - `merge_claude_settings` preservation and fault paths: selected file keeps
    an unrelated top-level key and a user hook entry; the unselected file is
    byte-unchanged when it exists; re-merging does not duplicate the
    attribution entry or any reporter event entry; malformed JSON, non-object
    root, non-object `hooks`, and non-array event entries return an error.
    These are persisted-state and defensive-guard paths with no scenario in
    the frozen delta specs; the e2e scenario covers the observable file
    selection through the real CLI.

## Decisions

- **Proposal open questions: none.** No `D<n>` exists to resolve or carry.
- **Ise rebuild decision: not recorded.** This change does not rebuild
  (`guidance.default_rebuild` is false), so no rebuild axes are declared.
- **Ise `source:` maintenance: no change.** New and modified files stay inside
  the existing `src/**` and `tests/**` source entries and the `e2e:` entry in
  `givn/ise.yaml`; no new replaceable root is added, moved, or revealed.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| rules-policy (component) | `tests/steps/local_only_rules_steps.rs` | permanent home (no delta step copy) |
| rules-policy (@e2e) | `e2e/tests/steps/rules_policy_e2e_steps.rs` | permanent home (new, no delta step copy) |

Shared support module (not a Gherkin step file): new
`tests/steps/claude_settings_support.rs`, registered in `tests/steps/mod.rs`,
holding `pub(crate) fn assert_claude_settings_hooks(root: &Path, relative: &str)`
plus the reporter event/command constants. `tests/steps/agent_activity_reporting_steps.rs::assert_claude_reporter_registration`
delegates to it for its local-only fixture.

Test runner command (from `verify.command` in `givn/commands.yaml`):

```
./run-tests.sh --non-e2e
```

E2E runner command (from `verify.e2e_command` in `givn/commands.yaml`):

```
./run-tests.sh --e2e
```

Single-scenario run command (component, delta corpus):

```
GIVN_FEATURES=givn/changes/claude-settings-separation/specs cargo test --test features_runner -- --name "<scenario title>"
```

Single-scenario run command (@e2e, delta corpus):

```
GIVN_FEATURES=givn/changes/claude-settings-separation/specs GIVN_CUCUMBER_TAGS='@e2e and @rules-policy' ./run-tests.sh --e2e
```

### Step binding plan

Component scenarios (`tests/steps/`):

- Reused: `Given a project root with givn/ initialised` (`tests/steps/mod.rs:341`);
  `Given a givn/config.yaml with rules "..."` (`tests/steps/local_only_rules_steps.rs:38`);
  `Given givn skills targets in givn/config.yaml equal "claude"` (`tests/steps/init_agent_target_selection_steps.rs:96`);
  `When the user runs `givn skills sync`` (`tests/steps/mod.rs:631`);
  `Then the command exits 0` (`tests/steps/mod.rs:685`);
  `Then the file "..." does not exist` (`tests/steps/mod.rs:1109`).
- New in `tests/steps/local_only_rules_steps.rs`:
  `#[then("the shared Claude settings file registers the attribution and development reporter hooks")]`
  -> `assert_claude_settings_hooks(&env.root(), ".claude/settings.json")`;
  `#[then("the local Claude settings file registers the attribution and development reporter hooks")]`
  -> `assert_claude_settings_hooks(&env.root(), ".claude/settings.local.json")`.
  The helper parses the file as JSON, asserts the `PreToolUse` matcher `Bash`
  entry with command `${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-attribution.sh`,
  and asserts the reporter command `${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-timeline.sh`
  is registered with `type: "command"` for exactly the nine events
  `PreToolUse, PostToolUse, PostToolUseFailure, PermissionRequest, Notification,
  SubagentStart, SubagentStop, Stop, SessionEnd` (same assertion the existing
  helper at `tests/steps/agent_activity_reporting_steps.rs:263-336` makes).

E2E scenario (`e2e/tests/steps/`):

- Reused: `Given a project root with givn/ initialised` (`e2e/tests/steps/mod.rs:254`);
  `Given givn skills targets in givn/config.yaml equal "claude"` (`e2e/tests/steps/init_agent_target_selection_steps.rs:92`);
  `When the consumer runs `givn skills sync`` (`e2e/tests/steps/init_agent_target_selection_steps.rs:104`);
  `Then the command exits 0` (`e2e/tests/steps/mod.rs:451`);
  `Then the file ".claude/settings.local.json" does not exist` (`e2e/tests/steps/mod.rs:569`);
  `Then the terminal transcript is captured for this scenario` (`e2e/tests/steps/workflow_enforcement_e2e_steps.rs:26`).
- New in `e2e/tests/steps/rules_policy_e2e_steps.rs` (registered in
  `e2e/tests/steps/mod.rs`):
  `#[given(regex = r#"^a givn/config.yaml with rules "([^"]+)"$"#)]` (same
  rewrite as the component step: replace/drop the uncommented `rules:` line and
  append `rules: <value>`);
  `#[then("the shared Claude settings file registers the attribution and development reporter hooks")]`
  with a local copy of the JSON assertion helper (the standalone `e2e` package
  links no product or test crate, so it cannot import
  `tests/steps/claude_settings_support.rs`).

### Existing tests and fixtures updated

- `tests/steps/run_upgrade_steps.rs:474-484` and
  `e2e/tests/steps/run_upgrade_steps.rs:214-224`: add
  `".claude/settings.json"` to `is_managed_allowlist_path` beside
  `".claude/settings.local.json"`, so versioned and local-only upgrades are
  both accepted.
- `e2e/tests/steps/llm_attribution_installation_e2e_steps.rs`: the fixture
  switches the project to `rules: versioned` at line 50, so its removal list
  (`:65-78`) and the managed-upgrade revision expectation (`:181-193`) change
  from `.claude/settings.local.json` to `.claude/settings.json`.
- Unchanged (their fixtures use fresh init, whose config writes
  `rules: local-only`): `tests/steps/llm_attribution_e2e_steps.rs:416`,
  `tests/steps/agent_activity_reporting_steps.rs:299,482`, and
  `e2e/tests/steps/agent_activity_reporting_e2e_steps.rs` (`make_init_root`
  fixtures).
- `src/skills/rules.rs`: `RULE_ENTRIES` and `is_rule_path` stay as they are
  (`.claude/settings.local.json` only).

### Repository self-dogfood (part of the implementation)

This repository declares `rules: versioned`. The implementation batch removes
`.claude/settings.local.json` from the Git index (`git rm --cached
.claude/settings.local.json`, preserving no tracked copy), adds
`.claude/settings.local.json` to the root `.gitignore` outside the managed
`# givn:begin:history` fence, and runs the rebuilt binary's `givn skills sync`
so the tracked `.claude/settings.json` carries the attribution and development
reporter hooks. The other tracked `.claude/` files stay untouched.

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `claude_settings_rel_path` | `pub fn(RulesPolicy) -> &'static str` in `src/skills/targets.rs` | `Versioned` -> `.claude/settings.json`; `LocalOnly` -> `.claude/settings.local.json` |
| `managed_registration_file` | `fn(AgentTarget, RulesPolicy) -> Option<&'static str>` (modified, `src/skills/targets.rs:844-849`) | `Some(claude_settings_rel_path(policy))` for `Claude`; `None` otherwise |
| `managed_generated_paths` | `pub fn(&Path) -> Result<Vec<PathBuf>>` (modified, `src/skills/targets.rs:693-756`) | Loads policy and pushes the policy-selected Claude registration path |
| `TargetMerge` | `fn(&Path, RulesPolicy) -> Result<()>` (modified `target_merges`, `src/skills/targets.rs:854-860`) | Passes policy to `merge_claude_settings`; Maki merges ignore it |
| `merge_claude_settings` | `fn(&Path, RulesPolicy) -> Result<()>` (modified, `src/skills/targets.rs:1265-1309`) | Reads/merges/writes only `project_root.join(claude_settings_rel_path(policy))` |
| `assert_claude_settings_hooks` | `pub(crate) fn(&Path, &str)` in `tests/steps/claude_settings_support.rs` | Parses the settings JSON and asserts the attribution entry and exact nine-event reporter registration |

## Strict Mode (mandatory)

- Component runner (`tests/features_runner.rs`): cucumber-rs with
  `.fail_on_skipped()` (`:63`); the process exits 1 when `failed > 0 ||
  skipped > 0` (`:79-82`); undefined, ambiguous, and pending steps fail their
  scenario; it writes the four-count `GIVN_RESULT_FILE` JSON.
- E2E runner (`e2e/tests/e2e_runner.rs`): `.fail_on_skipped()` (`:58`); exits
  1 when `failed > 0 || skipped > 0 || total() == 0` (`:72-76`); undefined
  steps fail their scenario and the result file is written before every exit.
- Not-implemented stub for Rust: `unimplemented!()` or `todo!()`; step bodies
  are never empty.
- Mechanical empty-body check before each batch commit:
  `grep -rnE 'fn [a-zA-Z0-9_]+\([^)]*\)\s*\{\s*\}' tests/steps e2e/tests/steps`
  plus review of every new step body; any `{}` / bare `return` body rejects
  the batch.

## External contracts and test doubles (mandatory)

The only external boundary is the Claude Code settings JSON file Claude Code
reads from the project.

| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |
|---|---|---|---|---|
| Claude Code project settings JSON (`.claude/settings.json` under `versioned`, `.claude/settings.local.json` under `local-only`) | Claude Code settings hook schema (command hooks): `hooks` object keyed by event name; each value an array of matcher groups `{ "matcher": "<pattern>", "hooks": [ { "type": "command", "command": "<cmd>", "async"?: bool, "timeout"?: number } ] }`. The change writes the same shape already implemented by `merge_claude_settings` and `merge_claude_timeline_hook` (`src/skills/targets.rs:1015-1056,1265-1309`); no field is added or changed | Read selected file as a JSON object; create/get `hooks`; add `PreToolUse` entry `{matcher:"Bash", hooks:[{type:"command", command:"${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-attribution.sh"}]}` when absent; for the nine `CLAUDE_TIMELINE_HOOKS` events create/update `{matcher:"*", hooks:[{type:"command", command:"${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-timeline.sh", async?, timeout?}]}`; write pretty JSON plus newline | Givn hook registrations are the managed entries; all other top-level keys and hook entries belong to the user and are preserved; the unselected settings file is not touched | Step assertions parse the written file with `serde_json` and check the exact attribution entry and exact nine-event reporter set with `type == "command"`; classic tests reject malformed JSON, non-object root, non-object `hooks`, and non-array event entries. No live Claude Code process is involved; the file shape is the shared contract |

Adversarial cases named for this boundary:

| Case | Handling | Covering test |
|---|---|---|
| Wrong shape: malformed JSON, root not an object, `hooks` not an object, event entries not an array | `merge_claude_settings` / `merge_claude_timeline_hook` return an error before writing | Classic test `merge_claude_settings_rejects_malformed_settings` in `src/skills/targets.rs` |
| Alternative coverage / user entries | Selected file keeps unrelated keys and user hooks; unselected file with user content stays byte-identical | Classic test `merge_claude_settings_preserves_user_entries_and_the_other_file` |
| Replay | Running the merge twice produces no duplicate attribution or reporter entries | Classic test `merge_claude_settings_is_idempotent` |
| Precedence / default | Absent `rules:` resolves `local-only`; unrecognized value warns and continues `local-only` | Existing `load_rules_policy` tests and permanent scenarios `A fresh project resolves the rules policy to local-only`, `An unrecognized rules value warns and continues as local-only` |
| Selection boundary | Only `AgentTarget::Claude` has a registration file; the other file is never created | Delta scenarios and `managed_generated_paths` unit test |

## Local Runnability & Digital Twins (mandatory)

- **Local run command:** no multi-service stack exists; the product is the
  CLI binary. Start it with `cargo run -- instructions` (matching
  `run.command` in `givn/commands.yaml`). One-command local verification:
  `./run-tests.sh` (or `./run-tests.sh --non-e2e` / `./run-tests.sh --e2e`).
- **Isolated network:** not applicable and required: every scenario runs in a
  `tempfile::TempDir` project root with the locally built binary; no network
  access, server, port, database, or container is used.
- **Digital twins per external dependency:**

| External dependency | Digital twin (fake/stub/emulator) | Runs where |
|---|---|---|
| none | none: the only external boundary is a local JSON settings file written in the temporary project root | not applicable |

- No scenario depends on a live third-party service.
- **Anticipated interface obstacles and their fix:**
  - The e2e package must drive the built binary, not a library: `./run-tests.sh
    --e2e` builds `givn` and exports `GIVN_BIN` (and `GIVN_READY_FIXTURE`);
    the new e2e steps only call `crate::harness::run_givn`.
  - The terminal transcript step resolves its directory from `GIVN_FEATURES`
    (`e2e/tests/harness/terminal_evidence.rs`); the delta run must pass
    `GIVN_FEATURES=givn/changes/claude-settings-separation/specs` (as
    `run-tests.sh` does when `GIVN_FEATURES` is set) so the transcript lands
    under the change's `evidence/visual/<scenario-slug>/transcript.txt`.
  - `.claude/settings.local.json` is tracked in this repository before the
    change: remove it from the index with `git rm --cached` (keep no tracked
    copy) and add the path to root `.gitignore` outside the managed
    `# givn:begin:history` fence, because `rules: versioned` writes no rules
    fence for `write_ignores` to manage.

## E2E Smoke Test Infrastructure

- **Interface type:** CLI — a real subprocess invocation of the built `givn`
  binary (`GIVN_BIN`) by the standalone `e2e` package. No browser is involved:
  this capability renders no HTML/CSS/JS.
- **E2E runner command (-> `verify.e2e_command`):** `./run-tests.sh --e2e`;
  the e2e runner selects `@e2e` scenarios and excludes `@givn.removed`
  (`e2e/tests/e2e_runner.rs:160-178`); `GIVN_CUCUMBER_TAGS` narrows the run
  (for example `'@e2e and @rules-policy'`).
- **E2E step location:** new `e2e/tests/steps/rules_policy_e2e_steps.rs`,
  registered in `e2e/tests/steps/mod.rs`; separate from component steps in
  `tests/steps/local_only_rules_steps.rs` and from the shared support module
  `tests/steps/claude_settings_support.rs`.
- **Local test infrastructure:** no server, port, database, container, or
  browser. `./run-tests.sh --e2e` builds `givn` and exports `GIVN_BIN`; the
  harness creates a temporary project root (`make_init_root`), writes
  `givn/config.yaml` and skills targets, runs the binary, and captures the
  terminal transcript under the change's `evidence/visual/<scenario-slug>/`.
- **E2E framework choice and justification:** cucumber-rs (locked in
  `e2e/Cargo.lock`) in the standalone `givn-e2e` package. It drives the real
  CLI through `GIVN_BIN`, matches the CLI interaction surface, and links no
  product crate (preflight check at `e2e/tests/e2e_runner.rs:84-109`).
- **E2E strict-mode proof:** `.fail_on_skipped()` at
  `e2e/tests/e2e_runner.rs:58` plus the exit rule at `:72-76` (non-zero when
  `failed > 0 || skipped > 0 || total() == 0`); undefined and pending steps
  fail their scenario. Re-proved in the tasks e2e setup task with a `todo!()`
  step before the scenario is bound.

### Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `rules-policy`: synchronize Claude Code guidance (`givn/specs/fragments/fragment.md` §Interactions) | Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations | CLI | The standalone e2e harness runs the built `GIVN_BIN` with `givn skills sync` in a temporary project with `rules: versioned` and `skills.targets: [claude]`, asserts exit 0, parses `.claude/settings.json` for the attribution entry and exact nine event reporter registrations, asserts `.claude/settings.local.json` does not exist, and captures the terminal transcript |

- **Real-interface assertion rule:** the scenario's primary assertions are the
  CLI exit status, the captured terminal transcript, and the settings file the
  CLI wrote; no assertion is made through an internal library call.
- **Real-interface driving rule:** the CLI is driven as a real subprocess
  through `GIVN_BIN`; no HTTP client or browser driver is applicable because
  the capability renders no browser UI.
- **E2E test level:** one distinct user action (`givn skills sync`) has the one
  @e2e scenario above; the two non-@e2e scenarios cover the policy variants.

## Architecture Impact

Existing modules changed; no new production module:

- `src/skills/targets.rs`: add `pub fn claude_settings_rel_path`; change
  `managed_registration_file`, `target_merges`, `merge_claude_settings`,
  `sync_agent_integrations`, `sync_target_integrations`, `sync`,
  `managed_generated_paths`, and add the classic unit tests.
- `src/cli/init.rs:240-261`: print the policy-selected Claude settings path in
  the attribution integration line.
- `src/skills/rules.rs`: no code change (`RULE_ENTRIES` keeps
  `.claude/settings.local.json`; no `.claude/settings.json` entry).
- `src/config/overlay.rs`: existing `RulesPolicy`/`load_rules_policy` reused,
  no change.
- Test tree: `tests/steps/local_only_rules_steps.rs`,
  `tests/steps/claude_settings_support.rs` (new), `tests/steps/mod.rs`,
  `tests/steps/agent_activity_reporting_steps.rs`,
  `tests/steps/run_upgrade_steps.rs`,
  `e2e/tests/steps/rules_policy_e2e_steps.rs` (new),
  `e2e/tests/steps/mod.rs`, `e2e/tests/steps/run_upgrade_steps.rs`,
  `e2e/tests/steps/llm_attribution_installation_e2e_steps.rs`.
- Repository self-dogfood: `.gitignore`, removal of
  `.claude/settings.local.json` from the Git index, synced
  `.claude/settings.json`.
- Docs: `docs/arc42/07-deployment-view.md`,
  `docs/arc42/08-crosscutting-concepts.md`,
  `docs/arc42/09-architecture-decisions.md`,
  `docs/arc42/adr/ADR-013-agent-integration.md`,
  `docs/arc42/11-risks-and-technical-debt.md`, `docs/reference.md`.

**Component interfaces and Components:** none declared. KISS precedence
applies: the change has one external dependency (the local Claude settings
file) and no complex business rules; the new helpers are internal to the
existing `skills::targets` module, add no consumer use case or Component
interface, and every caller uses the existing module API.

## Data Model Changes

None. No struct, schema, or database change. The Claude settings JSON shape is
unchanged; `managed_generated_paths` returns a policy-dependent path set.

## Coverage process boundaries (coverage addon enabled)

Measured: production source under `src/`.
Excluded: `tests/`, `e2e/`, generated assets, fixtures, and test doubles.
Changed after result: forbidden; move the file or fix the measurement instead.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` component test process | `./measure-coverage.sh` -> `cargo llvm-cov [nextest] --test features_runner` with `GIVN_FEATURES` | instrumented test binary linking `src/` | `target/llvm-cov-target` profraw set (per level after `cargo llvm-cov clean --profraw-only`) | `cargo llvm-cov report --cobertura --output-path coverage/non-e2e-cobertura.xml`, then `./merge-coverages.sh` | Component scenarios "Versioned rules register..." / "Local-only rules register..." execute `claude_settings_rel_path`, `managed_registration_file`, and `merge_claude_settings` in `src/skills/targets.rs` |
| `givn` product binary launched by the e2e package | `./measure-coverage.sh` -> `./run-tests.sh --e2e` with `GIVN_BIN=target/llvm-cov-target/debug/givn` and `LLVM_PROFILE_FILE=.../givn-%p-%m.profraw` | instrumented `givn` binary built by `cargo llvm-cov run --no-report --locked --bin givn -- --version` | same profile dir with per-process `%p-%m` names | `cargo llvm-cov report --cobertura --output-path coverage/e2e-cobertura.xml`, then `./merge-coverages.sh` | The @e2e scenario's `givn skills sync` executes the same production path through the built binary |

## Open Technical Questions

None.
