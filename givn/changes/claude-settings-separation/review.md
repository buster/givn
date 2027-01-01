# Review: claude-settings-separation

Review kind: self-review
Author: agent
Reviewer context: agent

README-IMPACT: none

## Revision and preflight

- HEAD at review: `c482476d` (tasks.md legend fix; documentation only).
- Verification receipt: `givn/changes/claude-settings-separation/verification/tasks-verification.json`
  status `passed`, `head` `588b21d0`. It records `non_e2e` 2/2 passed and
  `e2e` 1/1 passed, zero failed and zero skipped, with one shared
  `features_path` (`givn/changes/claude-settings-separation/specs`) and one
  `features_digest` across both test levels. `givn status` reports the receipt
  valid with only documentation changed since the tested revision.
- Commands: `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e` (`givn/commands.yaml`).
  `run-tests.sh:62` sets the regular tag filter `not @e2e and not
  @givn.removed`; `run_e2e` (`run-tests.sh:123-132`) runs the standalone e2e
  package with the `@e2e` selection. Both branches receive the same
  `GIVN_FEATURES` directory (`run-tests.sh:95,124`).
- Strict mode: component runner `.fail_on_skipped()` (`tests/features_runner.rs:58`)
  and nonzero exit when `failed > 0 || skipped > 0` (`:78`); e2e runner
  `.fail_on_skipped()` (`e2e/tests/e2e_runner.rs:47`) and nonzero exit when
  `failed > 0 || skipped > 0 || total() == 0` (`:68`). The design and tasks
  cite earlier line offsets (`:63/:79-82`, `:58/:72-76`); the mechanism is the
  same, only the line citation drifted.
- `givn check review --change claude-settings-separation` reports the run
  declaration passed, lint clean (`1 file(s) checked`), net delta 3 added, 0
  modified, 0 removed, overlap dispositions passed, and scenario commits
  passed (3 scenarios). `givn lint --change claude-settings-separation` is
  clean and no `@wip` remains in the delta.
- No archive coverage receipt exists yet. The archive gate runs
  `./measure-coverage.sh` and `./merge-coverages.sh` against the committed
  candidate; this review classifies coverage from static inspection and claims
  no percentages.

## Implementation Evidence Check

**Step definition scan.** Scan command and result:

```
$ grep -rnE 'fn [a-zA-Z0-9_]+\([^)]*\)\s*\{\s*\}' tests/steps e2e/tests/steps
```

0 empty step bodies across the change's step files
(`tests/steps/claude_settings_support.rs`,
`tests/steps/local_only_rules_steps.rs` new bindings,
`e2e/tests/steps/rules_policy_e2e_steps.rs`). The repository-wide scan matches
only pre-existing no-op `Given`/`Then` steps in files unchanged by this change
(`tests/steps/preserve_docstrings_on_archive_steps.rs:801,931`,
`tests/steps/run_command_steps.rs:205`,
`tests/steps/workflow_enforcement_steps.rs:2992,3015,3018`,
`tests/steps/llm_attribution_e2e_steps.rs:365` `cfg(not(unix))`) plus fixture
string literals. No `todo!()` or `unimplemented!()` exists in the change's
step files; the strict-mode probes recorded in `tasks.md` were removed before
the batch commit. The new steps assert parsed JSON content
(`assert_claude_settings_hooks` checks the attribution `PreToolUse`/`Bash`
handler and the exact nine-event reporter registration), not just exit status.

**Commit cross-check.** Every checked scenario points at a batch commit that
contains implementation or test code, and the shared revision names its batch:

| Scenario | Commit hash | Touches production code? |
|---|---|---|
| Versioned rules register Claude Code hooks in the shared settings file | `3cc63aa6` (`Batch: claude-settings-policy`) | yes: `src/skills/targets.rs` (+282), `src/cli/init.rs` (+11), `tests/steps/claude_settings_support.rs` (new), `tests/steps/local_only_rules_steps.rs`, `tests/steps/run_upgrade_steps.rs`, `tests/steps/agent_activity_reporting_steps.rs`, `tests/steps/mod.rs`, the arc42 chapters, ADR-013, and `docs/reference.md` |
| Local-only rules register Claude Code hooks in the local settings file | `3cc63aa6` (`Batch: claude-settings-policy`) | yes: same batch commit |
| Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations (`@e2e`) | `1b8366aa` (`Batch: claude-settings-e2e`) | yes: `e2e/tests/steps/rules_policy_e2e_steps.rs` (new, +142), `e2e/tests/steps/mod.rs`, upgrade/attribution fixture updates, `.claude/settings.json`, `.gitignore`, the captured transcript, and the delta `@wip` removal (not a tag-only commit) |

`givn check review` reports `✓ scenario commits passed (3 scenario(s))`.

**Promised-architecture cross-check.** `design.md` declares no Component
interfaces and no Components (KISS precedence: one local external dependency
and no complex business rules). Every internal primitive it promises exists:

| Primitive (from design.md) | Exists in tree? | Path |
|---|---|---|
| `claude_settings_rel_path` | yes | `src/skills/targets.rs:847` |
| `managed_registration_file` | yes | `src/skills/targets.rs:858` |
| `managed_generated_paths` | yes | `src/skills/targets.rs:695` |
| `TargetMerge` / `target_merges` | yes | `src/skills/targets.rs:867-875` |
| `merge_claude_settings` | yes | `src/skills/targets.rs:1291` |
| `assert_claude_settings_hooks` | yes | `tests/steps/claude_settings_support.rs:35` |
| Step definitions table files | yes, non-empty | `tests/steps/local_only_rules_steps.rs`, `e2e/tests/steps/rules_policy_e2e_steps.rs` |

The only consumers of the new helper are `src/skills/targets.rs` itself and
`src/cli/init.rs:247`; `givn/changes/claude-settings-separation/design.md` has
no Component interface to violate. No dead code or dead interface member was
introduced; `cargo clippy --locked --all-targets -- -D warnings` ran clean in
the batch refactor evidence recorded in `tasks.md`.

**Strict-mode proof.** Recorded in `tasks.md` ("Strict-mode proof" for the
component runner, and the e2e setup task): the component probe failed with
`not yet implemented: strict-mode probe` at exit 1 and then passed with 7
steps after binding; the e2e probe failed with `not yet implemented:
strict-mode probe: e2e rules-policy assertion` at exit 1 and then passed with
8 steps. Both `tasks.md` probes confirm the runners reject unimplemented steps.

**Downgraded e2e scenario scan.**

| `@e2e` Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations | yes: exit 0, stdout transcript captured, `.claude/settings.json` parsed for the attribution `PreToolUse`/`Bash` command and the exact nine-event reporter registrations, and `.claude/settings.local.json` absent | not a browser UI: CLI subprocess (`GIVN_BIN`) is the real interface; opposite Web UI classification does not hold because no HTML/CSS/JS page is rendered | no |

**E2E test-level check.**

| Capability | `@e2e` scenario count | Distinct actions? | Over-produced? |
|---|---|---|---|
| `rules-policy` | 1 | yes: one normalized action `givn skills sync`; the versioned/local-only variants are regular scenarios | no |

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | passed 2/2 (0 failed, 0 skipped) | passed 1/1 (0 failed, 0 skipped) | yes |

Both levels read the same `features_path`
(`givn/changes/claude-settings-separation/specs`) with the same
`features_digest` (`edebee5a36afa28240d223b3c3544f605e00459de9bff56dbc2cabab90992001`)
in `tasks-verification.json`; the e2e receipt names the built product
`target/debug/givn` (`product_sha256 57724914...`).

**Duplicate-implementation check.**

| Capability | File(s) `verify.e2e_command` invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| `rules-policy` | `./run-tests.sh --e2e` -> standalone `e2e` package (`cargo test --manifest-path e2e/Cargo.toml --test e2e_runner`), step tree `e2e/tests/steps/**`, including new `e2e/tests/steps/rules_policy_e2e_steps.rs` | no: grep for the new step phrase finds only the component binding `tests/steps/local_only_rules_steps.rs:163` and the e2e binding `e2e/tests/steps/rules_policy_e2e_steps.rs:54`; `git status` shows no untracked step implementation (only the generated `visual-diff.md` committed with this review) | n/a |

**Local environment check.** No multi-service stack, server, container, or
digital twin exists; `run.command` is `cargo run -- instructions` and the
`givn check review` run declaration check passed. The tasks.md local runnability
evidence records `./run-tests.sh --non-e2e` starting cleanly (nextest 1586 run:
1586 passed, 135 skipped).

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | Support fragment `givn/specs/fragments/fragment.md` (capability `rules-policy`); the delta adds the one `## Interactions` row and keeps the fragment's guarantees unchanged | yes |
| Capability ownership and typed relationships preserved | Proposal routes `EXTEND rules-policy`; `rules-policy` is owned by `givn/specs/fragments/`; the fragment is include-only, no new use case or Extends target | yes |
| Confirmed Persona-relevant outcomes preserved | No Persona is confirmed (`proposal.md`); the change has no rendered interface (`Visual change: none`) | yes |
| Actors remain distinct from Persona biographies | Gherkin actor is the consumer running `givn skills sync`; no Persona biography is used as an actor | yes |
| Migration ledger and coverage evidence complete, if applicable | Not an Ise rebuild; no migration ledger. Coverage has no archive receipt yet (see Coverage) | n/a |

PERSONAS: none — no Persona is confirmed in proposal.md and the change has no
rendered interface (`Visual change: none`).

## Deferred mandatory checks

None — no mandatory check is deferred.

## Design.md conformance check

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| Policy loaded once and passed as a value | `sync` loads `RulesPolicy` once before `sync_agent_integrations` and reuses it | `src/skills/targets.rs:272-275` loads once before `sync_agent_integrations`; the later ignore reconciliation reuses the same value | yes | n/a | no |
| `target_merges` takes `RulesPolicy` | `fn(&Path, RulesPolicy) -> Result<()>` table; Maki merges ignore it | `TargetMerge` type at `src/skills/targets.rs:867`; `merge_maki_plugin`/`merge_maki_init` accept `_policy` | yes | n/a | no |
| `RULE_ENTRIES` unchanged | `.claude/settings.local.json` only, no `.claude/settings.json` | `src/skills/rules.rs` is untouched by both batch commits | yes | n/a | no |
| Managed-upgrade staging via `managed_generated_paths` | Policy-aware allowlist already flows through `commit_managed_upgrade` | `managed_generated_paths` loads `load_rules_policy` and passes it to `managed_registration_file`; both `run_upgrade_steps.rs` allowlists accept `.claude/settings.json` | yes | n/a | no |
| `givn init` reports the active target | `init.rs` formats the Claude attribution line with `claude_settings_rel_path` | `src/cli/init.rs:247-252` uses `claude_settings_rel_path(load_rules_policy(...)?)` | yes | n/a | no |
| Classic unit tests for non-scenario paths | `managed_generated_paths` policy selection, merge preservation/other-file, replay, malformed-shape refusals | `src/skills/targets.rs:1656-1870` contains `claude_settings_rel_path_follows_the_rules_policy`, `managed_generated_paths_follow_the_rules_policy`, `merge_claude_settings_preserves_user_entries_and_the_other_file`, `merge_claude_settings_is_idempotent`, and `merge_claude_settings_rejects_malformed_settings` | yes (the helper mapping test pins the single policy-to-path mapping; the persisted-state and refusal tests cover paths with no delta scenario) | n/a | no |
| Step definitions and e2e files | `tests/steps/local_only_rules_steps.rs`, `e2e/tests/steps/rules_policy_e2e_steps.rs`, shared `tests/steps/claude_settings_support.rs` | all exist, registered in the two `mod.rs` files, and match the design layout | yes | n/a | no |
| Strict-mode citations | `features_runner.rs:63,79-82`; `e2e_runner.rs:58,72-76` | current files: `features_runner.rs:58,78`; `e2e_runner.rs:47,68` | mechanism matches; line offsets drifted | not a behavior change | no |

## Interaction coverage verification

The owning fragment contract `givn/changes/claude-settings-separation/specs/fragments/fragment.md`
(merged into `givn/specs/fragments/fragment.md` at archive) declares one
`## Interactions` row for `rules-policy`; `design.md`'s Interaction Coverage
Matrix has one row and no extras.

| Inventory entry | Matrix row exists? | `@e2e` scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| `rules-policy`: synchronize Claude Code guidance (`givn/changes/claude-settings-separation/specs/fragments/fragment.md` §Interactions) | yes | Consumer synchronizes Claude Code guidance and the shared settings file carries the hook registrations | CLI: built `GIVN_BIN` invoked with `givn skills sync` by the standalone e2e harness | `e2e/tests/steps/mod.rs` spawns `GIVN_BIN`; `rules_policy_e2e_steps.rs:42-56` writes `rules: versioned`, runs the consumer sync, and parses `.claude/settings.json`; the terminal transcript is captured | yes |

## Visual Review

N/A. `design.md` declares `Visual change: none` with a reason (no rendered
screen; one CLI report path changes), and the design declares no visual
interface. The opposite classification (Web UI) does not hold: the observable
output is CLI text and a JSON settings file, no HTML/CSS/JS page is rendered.
The project-level `user-interfaces: [cli, web]` frozen declaration has no
visual contract for this change, so no screen evidence, Visual approval
receipt, or `VISUAL-REVIEW:` verdict applies.

## Retirements

N/A — the delta retires no capability (no `@givn.retired` tag).

## Arc42 implementation conformance

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| 07 deployment-view: `.claude/` footprint row names policy-selected settings file | `docs/arc42/07-deployment-view.md:51,55-58` | Yes | Overview and Architecture Impact | batch 1 constraint and docs task | `docs/arc42/07-deployment-view.md` diff in `3cc63aa6` names `.claude/settings.json` under `versioned` and `.claude/settings.local.json` under `local-only` | yes |
| 08 crosscutting-concepts §8.7: policy-selected merge target and versioned-only staging | `docs/arc42/08-crosscutting-concepts.md:166-173` | Yes | Overview and Interaction Coverage | batch 1 constraint and docs task | paragraph added in `3cc63aa6` matches `claude_settings_rel_path` and `managed_generated_paths` | yes |
| 09 architecture-decisions: ADR-013 amendment | `docs/arc42/09-architecture-decisions.md:20`, `docs/arc42/adr/ADR-013-agent-integration.md:97-120` | Yes | Overview and Technology Decisions | batch 1 docs task | `3cc63aa6` adds the amendment paragraph and consequence to ADR-013 and updates the chapter 09 register row | yes |
| 11 risks-and-technical-debt: R-189 stale local settings | `docs/arc42/11-risks-and-technical-debt.md:49` | Yes | Technology Decisions and proposal out-of-scope migration | batch 1 docs task | `3cc63aa6` adds R-189 with manual remediation | yes |
| 12 glossary: no new domain term | `docs/arc42/12-glossary.md`, `docs/internals-glossary.md:47` | No (reason recorded) | Use-Case Traceability and architectural notes | n/a | `docs/glossary.md` and `docs/internals-glossary.md` carry the existing tool-integration policy and no new domain term | yes |
| 01-06, 10 | `docs/arc42/01-introduction-and-goals.md` through `10-quality-requirements.md` | No (each with a reason in `arc42.md`) | n/a | n/a | No chapter content changed; no new module, command, external interface, quality goal, or runtime sequence was introduced | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every Arc42 fact or architecture decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the built file, command, test, or observable result.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable Arc42 chapter and the change-level assessment.
- [x] No mismatch remains.

ARC42 CONFORMANCE: CLEAN

**Result:** CLEAN.

## Ubiquitous language conformance

`docs/glossary.md` is the domain vocabulary authority and holds no new term for
this change; the technical terms (`rules:` tool-integration policy, `.claude/`
integration paths) already live in `docs/internals-glossary.md:47` and
`docs/reference.md`. Specs, design, and code use the same nouns:
`RulesPolicy::Versioned` / `LocalOnly`, `claude_settings_rel_path`,
`managed_registration_file`, `managed_generated_paths`, and the file paths
`.claude/settings.json` and `.claude/settings.local.json`. The sweep for old
values found no stale unqualified statement: every remaining mention of
`.claude/settings.local.json` names the `local-only` policy or the stale-entry
risk R-189.

Structural impact: none. `docs/domain-model.md` models bounded contexts,
aggregates, external systems, and relationships; no boundary or relationship
changes, so no diagram or boundaries/relationships table maintenance is needed.

## External contract conformance

The only external boundary is the Claude Code project settings JSON file. Its
shape is documented in `design.md` (hooks object, matcher groups,
`type: "command"` handlers) and is unchanged by this change:
`merge_claude_settings` (`src/skills/targets.rs:1291`) reads, merges, and
writes only the file selected by `claude_settings_rel_path`, preserving
unrelated keys and user hook entries and refusing malformed JSON, non-object
roots, non-object `hooks`, and non-array event entries. The e2e step
(`e2e/tests/steps/rules_policy_e2e_steps.rs:63`) and the shared component
helper (`tests/steps/claude_settings_support.rs:35`) assert the real file shape
written by the built binary; there is no permissive fake boundary. No issue
found.

## Coverage

No measured coverage receipt exists yet for this change: the archive gate runs
`./measure-coverage.sh` and `./merge-coverages.sh` against the committed
candidate and its Cobertura report is authoritative. No line or branch
percentage is claimed here. `docs/reference.md` and the change docs are the
only documentation touched; the README badge stays at the prior baseline until
archive regenerates it.

## Coverage gap classification

Every changed production path was checked statically against the delta
scenarios and classic tests:

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| `src/skills/targets.rs` `claude_settings_rel_path` (both policy arms) | changed | covered, no gap | both arms asserted through the compiled `givn` binary by the two component scenarios and the `@e2e` scenario; also pinned by `claude_settings_rel_path_follows_the_rules_policy` |
| `src/skills/targets.rs` `managed_registration_file` policy argument and `None` arm | changed | covered, no gap | `AgentTarget::Claude` arm exercised by the scenarios and `managed_generated_paths_follow_the_rules_policy`; the other-target `None` arm is unchanged and exercised by existing target tests |
| `src/skills/targets.rs` `sync`, `sync_agent_integrations`, `sync_target_integrations` policy threading | changed | covered, no gap | the `givn skills sync` component and `@e2e` scenarios run the full path; the permanent suite exercises the other targets |
| `src/skills/targets.rs` `merge_claude_settings` selected path, preservation, replay, and malformed-shape refusals | changed | covered, no gap | snapshot/behaviour asserted by `merge_claude_settings_preserves_user_entries_and_the_other_file`, `merge_claude_settings_is_idempotent`, and `merge_claude_settings_rejects_malformed_settings` (persisted-state and defensive guards with no delta scenario) |
| `src/skills/targets.rs` `merge_maki_plugin`, `merge_maki_init` `_policy` parameter | changed signature | covered, no gap | bodies unchanged; existing Maki scenarios exercise both |
| `src/skills/targets.rs` `managed_generated_paths` policy load and staging path | changed | covered, no gap | `managed_generated_paths_follow_the_rules_policy` plus the permanent managed-upgrade scenarios (`@apply-a-managed-upgrade` passed in the batch refactor log) |
| `src/cli/init.rs` attribution integration line | changed | covered, no gap | `givn init` scenarios in the permanent corpus run the Claude attribution report line |
| `tests/steps/claude_settings_support.rs`, `tests/steps/local_only_rules_steps.rs`, `e2e/tests/steps/rules_policy_e2e_steps.rs` | new/modified | not executable production source | test code; every step body asserts real JSON content |
| Branch instrumentation | not yet measured | no receipt yet | the archive measures the committed candidate; no instrumentation was removed by this change |

No uncovered production region remains; no dead code was introduced, and no
gap is excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "claude-settings-separation",
  "status": "passed",
  "head": "588b21d00f4443ca996ac5344e934e07cfae5a49",
  "features_path": "givn/changes/claude-settings-separation/specs",
  "features_digest": "edebee5a36afa28240d223b3c3544f605e00459de9bff56dbc2cabab90992001",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 2, "passed": 2, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 2, "passed": 2, "failed": 0, "skipped": 0 },
    "e2e": { "status": "passed", "total": 1, "passed": 1, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed at `588b21d0` for 3 scenario executions (2 non_e2e,
1 e2e) with zero failed or skipped scenarios; the later commits record the
receipt and the tasks legend documentation fix and change no behavior inputs.

## Overlap dispositions

No shape-match finding involves this change's delta (`givn check review`
reports `✓ overlap dispositions passed`; net delta 3 added, 0 modified, 0
removed). The lint `[SUBST]` subset advisories are not shape-match findings.

| Scenario A | Scenario B | Decision |
|---|---|---|

## Split-or-keep

No delta scenario exceeds the long-scenario threshold (the lint report has no
long-scenario finding), so no split-or-keep decision applies.

## Removed and added scenario pairs

Net delta: 3 added, 0 modified, 0 removed. There are no removed-and-added pairs
to classify.

## Advisory outline evidence

`givn outline report` analyzed python+rust: 135 files, 511 units, 37 hints. It
covers the changed Rust units `src/skills/targets.rs` (`TargetMerge`,
`AgentTarget`, `AgentIntegration`, and `ClaudeTimelineHook` are
`WITHIN-LIMITS`; the module carries only the pre-existing module-length hint)
and `src/cli/init.rs` (pre-existing method-length hint); it omits tests,
e2e, embedded assets, and documentation, which were assessed directly from
source.

Reconstructed changed units: `claude_settings_rel_path` maps
`RulesPolicy::Versioned` to `.claude/settings.json` and `RulesPolicy::LocalOnly`
to `.claude/settings.local.json`; `managed_registration_file` returns that path
only for `AgentTarget::Claude`; `managed_generated_paths` loads the effective
policy and includes the selected registration path; `target_merges` dispatches
each target's merge with the policy; `merge_claude_settings` reads, merges, and
writes only `project_root.join(claude_settings_rel_path(policy))`; `cli::init`
prints the policy-selected path in the attribution integration line. The names
state the domain operations, responsibilities are cohesive, dependencies point
from `cli` into `skills::targets`, and no readability finding remains.

## README impact decision

README-IMPACT: none

`README.md` names no `.claude/` settings path or `rules:` behavior; its
capability and documentation rows stay accurate. `docs/reference.md` carries
the user-facing update.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies in the changed step files, all 3 scenario commits verified against production or test code, all promised primitives exist, no downgraded e2e scenario, no parallel e2e implementation, no over-produced e2e coverage).
- [x] Scenario execution evidence recorded per scope in the change verification receipt (review does not run the suite).
- [x] Every coverage gap is classified and resolved (or justified) from static inspection; no measured receipt exists yet and the archive measurement is authoritative.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] Local run command (`cargo run -- instructions`) and the run declaration pass; there is no multi-service stack or digital twin.
- [x] The exact file(s) `verify.e2e_command` invokes were identified (`e2e/tests/e2e_runner.rs` and `e2e/tests/steps/**`), and the tree including untracked files was searched for a parallel e2e implementation.
- [x] The `non_e2e` command excludes `@e2e` and the `e2e` command selects only `@e2e`; both receive the same `GIVN_FEATURES` path and both receipts report zero failures and skips.
- [x] Implementation (commands, file layout, framework/driver) matches design.md; no substantive deviation.
- [x] Interaction coverage verified: every inventory entry maps to a design matrix row, an existing `@e2e` scenario, and the promised CLI driving mechanism.
- [x] Design.md's `## Internal Primitives` section accurately lists every internal primitive introduced.
- [x] arc42 slug-mapping verified: every arc42 chapter slug in `arc42.md` maps to a real `docs/arc42/<slug>.md` file.
- [x] No finding anywhere in this report is excused with a classification outside the three buckets.

REVIEW: PASS
