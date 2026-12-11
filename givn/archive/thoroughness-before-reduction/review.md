# Review: thoroughness-before-reduction

Review kind: independent
Author: orchestrator
Reviewer context: independent-reviewer (fresh context)

## Revision and preflight

- HEAD at review: `a5f5881b2cfe8c2cffbd80df55a6ce693e0f8cc6`.
- Receipt: `non_e2e` 20 total, 20 passed, 0 failed, 0 skipped; component corpus 1390 total, 1390 passed, 0 failed, 0 skipped; `e2e` not applicable for the delta.
- Tested content digest: `bbb50972b16e446f1150122fb352d811cd73fda10a3d1f617a1ff6c8ab2efca7`.
- The first preflight read was stale because `verification/component-result.json` was missing. `givn check tasks` restored it. Finding R1 then changed tested content, so the final `givn check tasks` re-proved the delta and the component corpus at `a5f5881b`. No source, test, or Specification file changed during the final rerun.
- Parser unit test: `cargo test --locked --lib spec::routing_table` passed 5 of 5.

## Findings

### R1: The routing table worked around a parser defect (resolved)

- Evidence: `assets/instructions/proposal.md:63` says to omit the recommendation column when `givn spec route` reports no signal. `proposal.md` recorded no signal but carried a `Route's recommendation` column with `none` in every row. `src/spec/routing_table.rs` required a fourth cell and read the decision from index 2, so the canonical three-column table was rejected as a table with no filled rows.
- Resolution: `parse_routing_table` now locates the `Decision` column from the table header, accepts the canonical `Proposed capability | Decision | Rationale` table, and keeps the four-column behavior. A parser test covers the three-column shape. `proposal.md` drops the column. `givn check design` and the `givn check review` capability routing check pass. The fix is `a5f5881b`.

### R2: The component corpus result was missing (resolved)

- Evidence: `verification/component-result.json` was absent while the receipt recorded a component result digest, so `givn check review` reported the receipt stale.
- Resolution: `givn check tasks` regenerated the delta result, the component result, and the receipt. The final receipt is green at `a5f5881b` with 1390 of 1390 component scenarios passed.

### R3: The interaction matrix named the wrong driving mechanisms (resolved)

- Evidence: the matrix rows for `serve-extended-rules` named `givn instructions steps` plus `givn instructions dev-principles`, and `givn instructions steps-rust`. The permanent e2e scenarios drive `givn instructions proposal` with the recorded extension and `givn instructions implement --change enforced-change`.
- Resolution: both matrix rows now name the actual e2e commands. The correction is documentation only; no tested content changed.

## Implementation Evidence Check

**Step definition scan.** 0 new empty or no-op step bodies across the six changed step files. The full scan found 19 pre-existing empty support or narrative helpers across 158 step files; none is in a changed hunk. The changed files are `tests/steps/initialize_a_project_steps.rs`, `tests/steps/serve_extended_rules_steps.rs`, `tests/steps/default_all_addons_steps.rs`, `tests/steps/prose_consolidation_steps.rs`, `tests/steps/instruction_integrity_steps.rs`, and `tests/steps/run_execution_steps.rs`.

**Commit cross-check.** All 15 checked scenarios resolve to a revision with production or regression-test content:

| Scenario | Commit | Evidence |
|---|---|---|
| First initialization places the startup block directly below the leading heading | `634fabd5f595` | `src/cli/agents_block.rs`, `src/cli/project_hint.rs`, `tests/steps/initialize_a_project_steps.rs` |
| First initialization places the startup block at the top without a leading heading | `634fabd5f595` | same placement code and step bindings |
| Refreshing an existing startup block keeps its position and surrounding instructions | `634fabd5f595` | same placement code and refresh assertions |
| The managed startup block opens with the perfection quote and the three thoroughness rules | `634fabd5f595` | quote asset `0b7da576`; regression test and placement wiring in `634fabd5` |
| The steps instruction requires thoroughness before reduction | `d3b9245c9d1b` | `assets/instructions/steps.md`, `tests/steps/serve_extended_rules_steps.rs`, permanent feature |
| The steps instruction carries the folded coding rules | `d3b9245c9d1b` | same steps asset and step bindings |
| The architecture-principles instruction weighs effort after the full analysis | `d3b9245c9d1b` | `assets/instructions/architecture-principles.md`, step bindings |
| The review instruction checks for effort shortcuts and removable code or documentation | `d3b9245c9d1b` | `assets/instructions/review.md`, step bindings |
| Served development guidance requires modular boundaries from the start | `d3b9245c9d1b` | architecture-principles asset, permanent feature, step bindings |
| The retired dev-principles instruction is refused with a pointer to steps | `aa9ef2d1823d` | `src/cli/instructions.rs` retirement table, step bindings |
| Challenge guidance researches the subject before asking unresolved decisions | `aa9ef2d1823d` | `assets/instructions/challenge.md`, `tests/steps/default_all_addons_steps.rs`, permanent feature |
| givn skills sync includes skill and command addons when enabled | `aa9ef2d1823d` | `src/skills/render.rs`, `tests/steps/default_all_addons_steps.rs`, permanent feature |
| Synchronization removes a recognizable generated dev-principles skill | `aa9ef2d1823d` | `src/skills/targets.rs`, `tests/steps/prose_consolidation_steps.rs`, delta feature |
| Synchronization preserves a custom dev-principles skill and reports a manual transition | `aa9ef2d1823d` | `src/skills/targets.rs` replacement lookup, step fixture, delta feature |
| The communication block binds documentation to named artifacts | `d87898a1441f` | `assets/addons/communication-policy/policy.md`, `tests/steps/default_all_addons_steps.rs`, permanent feature |

The review corrections `a5f5881b` (routing parser and proposal) and the design-only matrix correction are outside the 15 scenario commits. `givn check review` reports `scenario commits passed (15 scenario(s))`.

**Promised-architecture cross-check.** Every Component the design promised exists:

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| `ManagedStartupBlock` | yes | `src/cli/project_hint.rs` over `src/cli/agents_block.rs` (`apply_after_title_if_absent`, `upsert_after_title_if_absent`) |
| `InstructionCatalogue` | yes | `run_artifact` and the two id tables in `src/cli/instructions.rs`, including `RETIRED_INSTRUCTION_IDS` |
| `GeneratedSkillSet` | yes | `default_skill_names()` in `src/skills/render.rs` plus `RETIRED_MANAGED_SKILLS` and `reconcile_retired_skills` in `src/skills/targets.rs` |

Consumers use the CLI surfaces `givn init`, `givn skills sync`, `givn upgrade`, and `givn instructions <id>`. No consumer imports an implementation type outside the composition root and the implementation's own tests.

**Strict-mode proof.** Present in `tasks.md` Setup: the probe feature with the unbound phrase `Given a phrase that no step definition binds` produced `1 step failed`, `Step doesn't match any function`, and exit 1. The probe was removed and the baseline returned to green. `tests/features_runner.rs` calls `.fail_on_skipped()` in the filtered suite path at line 58 and the single-scenario path at line 163.

**Downgraded e2e scenario scan.** The delta adds no `@e2e` scenario and removes none. The permanent e2e suite ran 125 scenarios and 826 steps with zero failures and zero skips (`tasks.md` Closeout). Every existing scenario in the design's matrix drives the compiled binary through `GIVN_BIN`; no repository-only assertion substitutes for CLI output. No browser driver applies.

**E2E test-level check.**

| `verify.command` | `verify.e2e_command` | `non_e2e` evidence | `e2e` evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | receipt: 20 total, 20 passed, 0 failed, 0 skipped; component 1390 of 1390 | delta: `not_applicable`; permanent suite: 125 scenarios, 826 steps passed | yes |

`run-tests.sh:62` excludes `@e2e` and `@givn.removed` from the regular scope. `e2e/tests/e2e_runner.rs:144` selects `@e2e` and not `@givn.removed`. Both scopes read the same `GIVN_FEATURES` path from the caller. The change adds no user action, so one existing `@e2e` scenario per normalized action stays correct; the new scenarios are regular variants.

**Duplicate-implementation check.**

| Capability | File(s) `verify.e2e_command` invokes | Other implementation found? | Stronger one used instead? |
|---|---|---|---|
| all touched capabilities | `e2e/tests/e2e_runner.rs` and `e2e/tests/steps/` | none; `tests/e2e/` does not exist and no untracked e2e runner was found | not applicable |

**Local environment check.** `cargo run -- instructions` prints the startup guidance and exits 0. Two temporary project roots confirmed the visible behavior: `givn init --agents opencode` writes the managed block at the top or below the leading `# ` heading, and `givn skills sync` preserves an existing block's position and reports a custom `givn-dev-principles` copy as `manual transition ... use givn-steps instead`. The product is a local CLI; no server, database, container, or digital twin is involved.

**Design.md conformance check.**

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| D1 | New block below the leading H1, or at the top without one; an existing block stays in place | `apply_after_title_if_absent` and `upsert_after_title_if_absent`; unit tests and init scenarios | yes | n/a | n/a |
| D2 | Retire `dev-principles`; fold the four named rules into `steps`; move modular boundaries to `architecture-principles`; delete the challenge Dev list | `RETIRED_INSTRUCTION_IDS`, `assets/instructions/steps.md`, `architecture-principles.md`, `challenge.md`, `RETIRED_MANAGED_SKILLS` | yes | n/a | n/a |
| D3 | English quote in the startup block | `assets/agents-project-hint.md` | yes | n/a | n/a |
| D4 | Single-component rebuild of the placement Component with the three axes | `Rebuild scope`, `Rebuild access`, `Rebuild outcome`, both targets, same context | yes | n/a | n/a |
| D5 | One new placement helper; coverage-badge behavior unchanged | `apply_after_title` and `upsert_after_title` unchanged; `src/cli/coverage_gate.rs` call sites intact | yes | n/a | n/a |
| D6 | Per-name retired-skill replacement | `retired_skill_replacement`; the custom scenario asserts `givn-steps` | yes | n/a | n/a |
| D7 | 297 whitespace tokens against the 300-token scenario | measured 297 including the opening fence marker | yes | n/a | n/a |
| R1 | The canonical no-signal table is accepted | `parse_routing_table` reads the Decision column from the header; the three-column table is accepted and the four-column index is preserved; one parser test added | yes | recorded as review correction R1 | no: small technical adjustment |
| Out-of-scope retry repair | not in the design | `tests/steps/run_execution_steps.rs` raises the retry-probe deadline from 5s to 60s; the scenario still asserts the retry outcome, and no product behavior changed | advisory | commit message `cf161f79`; no design deviation | no |

The parser correction leaves observable behavior, external contracts, and Component interfaces unchanged for existing four-column proposal tables. The design records it. No substantive deviation remains.

**Interaction coverage verification.** The design matrix has one row per inventory entry and no extra rows. The inventory has 19 entries across the five owning use cases; the matrix has 19 rows.

| Inventory entry | Matrix row exists? | `@e2e` scenario exists? (title) | Promised driving mechanism | Actual driving mechanism | Match? |
|---|---|---|---|---|---|
| `initialize-a-project` select agent targets in the interactive terminal | yes | Consumer selects agent targets during interactive init | CLI | PTY `givn init`, mark a target, read the terminal stream and `AGENTS.md` | yes |
| `initialize-a-project` initialize with an explicit noninteractive target selection | yes | Consumer runs init non-interactively and gets opencode skills | CLI | `givn init --agents opencode` in a temporary root, read `AGENTS.md` | yes |
| `initialize-a-project` resynchronize selected targets | yes | Consumer re-syncs skills after init and the selection is honoured | CLI | `givn skills sync`, read `AGENTS.md` | yes |
| `enable-optional-addons` enable an optional addon | yes | Consumer enables the outline addon and it is listed as enabled | CLI | `givn addons enable outline`, read the `AGENTS.md` block | yes |
| `enable-optional-addons` disable an optional addon | yes | A consumer disables another addon while ise stays enabled | CLI | `givn addons disable <name>`, read the report and `AGENTS.md` | yes |
| `enable-optional-addons` list the registered addons | yes | A consumer lists addons and each declared default is reported | CLI | `givn addons list`, read the declared defaults | yes |
| `enable-optional-addons` list addons with their materialized files | yes | Consumer lists addons and sees each addon's materialized files reported | CLI | `givn addons list`, read the reported files | yes |
| `serve-extended-rules` request effective instructions by id | yes | An agent receives the extended instruction through the Givn CLI | CLI | `givn instructions proposal` with the recorded extension, read stdout | yes |
| `serve-extended-rules` request the implementation-step guidance by its own id | yes | The implement instruction is served as its own id | CLI | `givn instructions implement --change enforced-change`, read stdout | yes |
| `prose-consolidation` request canonical E2E guidance | yes | Canonical E2E policy is emitted by specs instructions | CLI | `givn instructions specs`, read the canonical E2E policy | yes |
| `prose-consolidation` synchronize and inspect generated E2E guidance | yes | Generated guidance points to the canonical E2E policy | CLI | `givn skills sync`, read the generated guidance | yes |
| `instruction-integrity` resolve an instruction and expose the machine contract | yes | An agent requests machine-readable artifact guidance | CLI | `givn instructions specs --json`, parse the response | yes |
| `instruction-integrity` request normal session-start instructions | yes | Author starts a session with the universal dialog obligation | CLI | `givn instructions`, read the startup guidance | yes |
| `refresh-generated-guidance` synchronize selected skills | yes | Synchronized guidance explains how to resolve the deterministic gates | CLI | `givn skills sync`, read `.opencode/skills/` | yes |
| `apply-a-managed-upgrade` run a managed upgrade | yes | A clean project without migration requirements receives one managed upgrade commit | CLI | `givn upgrade` in a committed fixture, read the managed revision | yes |
| `apply-a-managed-upgrade` request project-state instructions with an unfinished 1.0 transition | yes | Instructions surface an unfinished 1.0 transition | CLI | `givn instructions` in the transition fixture, read stdout | yes |
| `apply-a-managed-upgrade` invoke a retired engine command | yes | A consumer invoking a retired engine command is told it does not exist | CLI | spawn the retired engine command, read stderr | yes |
| `apply-a-managed-upgrade` invoke the retired history rewrite command | yes | A consumer invoking the retired history rewrite command is told it does not exist | CLI | spawn the retired history-rewrite command, read stderr | yes |
| `apply-a-managed-upgrade` archive a maintenance migration | yes | A completed maintenance migration can be archived without a product specification | CLI | `givn archive --change <id>`, read the receipt | yes |

No inventory entry lacks a matrix row, a matching `@e2e` scenario, or the promised CLI mechanism.

## Architecture conformance

The change keeps one named responsibility per Component. The block writer owns the fenced-block lifecycle; `project_hint` composes the hint; the instruction catalogue owns id resolution and refusal; the skill set owns generation and retirement reconciliation. Consumers use the CLI surfaces; no consumer imports an implementation type outside the composition root and the implementation's own tests. The routing parser correction is an internal check with no new adapter, dependency direction, persisted state, or Component interface. Confirmed Personas remain review lenses, and no biography appears as a Gherkin actor.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | `initialize-project/usecase.md` adds the first-insertion and in-place refresh rule; `obtain-effective-guidance/usecase.md` moves the canonical reference to `steps` and `architecture-principles`; `create-change` and `fragments` keep their guarantees | yes |
| Capability ownership and typed relationships preserved | `initialize-a-project`, `enable-optional-addons`, `serve-extended-rules`, `prose-consolidation`, `instruction-integrity`, `refresh-generated-guidance`, and `apply-a-managed-upgrade` keep their owners, includes, and extends | yes |
| Confirmed Persona-relevant outcomes preserved | developer reads the startup block at the top and the manual transition to `givn-steps`; agent follows the rules and the retired-id refusal; maintainer keeps the assets and retirement tables consistent | yes |
| Actors remain distinct from Persona biographies | no Persona appears as a Gherkin actor | yes |
| Migration ledger and coverage evidence complete, if applicable | no migration; coverage is measured by the archive | n/a |

No use-case scope rejection criterion holds: the changed use cases keep a single goal, a named primary actor, capability placement, observation-only guarantees, referenced extensions, consistent preconditions, and domain vocabulary.

PERSONAS: developer--primary-user

## Ise rebuild decision

Rebuild scope: component
Rebuild access: working-tree
Rebuild outcome: adopt
Rebuild execution: same context
Rebuild execution reason: the development record holds no change-scoped fresh-context subagent or session entry for Batch 1, so the review records the context the evidence supports.

The rebuild targets `src/cli/agents_block.rs` and `src/cli/project_hint.rs`, both under `source: src/**`. History ids 19669 and 19675 record `ise clean` with `Removed: 2` and both declared targets; history id 19676 records `ise check --since 0b7da57648454328e00da386de04affe38831b58` exiting 0 with `Specification: match` and `End-to-end tests (e2e): match`. The current check at HEAD reports the later Batches 2 through 4 keep-path edits as Specification drift. Those edits are the change's own served guidance and delta, not edits to the placement acceptance target; the rebuild-phase check matched and the full delta and component suites at `a5f5881b` verify the later edits. No acceptance target was moved for the rebuilt code.

This is a working-tree adopt. Green verification proves the replacement's tested behavior, not that the Specification alone was sufficient; the previous implementation stays accessible in history, and this review makes no clean-room claim.

`Changed outside scope` currently lists 26 paths. They are this change's other batches (`src/cli/instructions.rs`, `src/skills/*`, the step files, the generated dev-principles removals, and the change artifacts), the review's routing-parser correction `src/spec/routing_table.rs`, and the test-only retry repair `cf161f79`. None is a `spec gap`. `Rebuild finding`: none; no corrective change followed the rebuild.

## Visual Review

Interface: terminal. The design declares no viewports, no design system, and three confirmed Personas. The delta adds no `@e2e` scenario, so no transcript is required. The review read `givn instructions steps`, `givn instructions architecture-principles`, `givn instructions review`, `givn instructions challenge`, the retired-id refusal, the generated `AGENTS.md` startup block, and the temporary init/sync outputs.

| Confirmed persona | Goal | Finding | Persona review |
|---|---|---|---|
| developer--primary-user | initialize a project and read the startup block, or keep a custom dev-principles skill | none; the block opens the file or follows the leading heading, and the custom copy is preserved with `use givn-steps instead` | PASS |
| agent--technical-role | follow the served rules and the retired-id refusal | none; the refusal names `givn instructions steps`, and the new rules name the phase obligations | PASS |
| givn-maintainer--owner | maintain the assets, the replacement map, and the tests | none; the tables and scenarios agree and the 3-token word margin holds | PASS |

Baseline: the served text has real headings and named rules; the startup block has its two-line introduction, the quote, and the three rules; no internal identifier appears in user-facing prose; the refusal is the designed error state; the language is English; reduced motion does not apply to a CLI.

VISUAL-REVIEW: PASS

## Retirements

N/A: this change retires no capability. It retires the `dev-principles` instruction id and the `givn-dev-principles` generated skill; design D2, the refusal scenario, and the two sync scenarios verify that retirement.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| 05 building-block view: the placement module row names the first-insertion rule | `docs/arc42/05-building-block-view.md` | Yes | Architecture Impact, D4/D5 | Batch 1 | `634fabd5`; the `cli::agents_block` row names first insertion and in-place refresh | yes |
| 06 runtime view 6.1: first insertion below the leading heading, later refresh in place | `docs/arc42/06-runtime-view.md` | Yes | D1/D5 | Batch 1 | `634fabd5`; the paragraph names both positions and the byte-preserving refresh | yes |
| 08 crosscutting 8.7: the managed block row names the first-insertion position | `docs/arc42/08-crosscutting-concepts.md` | Yes | D1/D3 | Batch 1 | `634fabd5`; the row names the leading heading or top | yes |
| 08 crosscutting 8.28: dev-principles reconciliation, per-name transition, and retired-id refusal | `docs/arc42/08-crosscutting-concepts.md` | Yes | D2/D6 | Batch 3 | `aa9ef2d1`; the paragraph names both retired skills and their replacements | yes |
| 09 architecture decisions: no new ADR; both candidates route to canonical artifacts | `arc42.md` ADR qualification | No | D1/D2 | documentation | no new architectural commitment or durable boundary | yes |
| 11 risks: no new ADR downside | `arc42.md` impact row | No | n/a | documentation | no new unresolved ADR risk | yes |
| Chapters 01 through 04, 07, 10, and 12 | `arc42.md` impact rows | No | n/a | documentation | no affected goal, constraint, deployment, quality, or glossary fact | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; the evidence names the built file and the commit.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable chapters and the change-level assessment.
- [x] No mismatch remains; the routing parser correction is a small technical adjustment recorded in `design.md` and does not change an Arc42 fact.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` holds `Change`, `Component`, `Component interface`, and `Review`. `docs/internals-glossary.md` holds `Skill`, `Generated guidance`, and `Stack instruction`. The change uses `instruction`, `served instruction`, `instruction id`, `managed block`, `capability`, and `routing table` consistently with those entries. No new domain term is introduced, and no glossary term changed meaning.

Structural impact: none. The change keeps the same Change aggregate, delta, permanent corpus, effective guidance, and external systems. `docs/domain-model.md` needs no edit.

## Coverage

The archive measures coverage against the committed candidate. No archive receipt exists yet, and the `coverage/` XML predates this change. The classification below is from the change receipt and static inspection; the archive receipt carries the measured result.

## Coverage gap classification

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| `src/cli/agents_block.rs` `apply_after_title_if_absent` file read/write path | changed | covered | init and sync scenarios plus the unit tests |
| `src/cli/agents_block.rs` `upsert_after_title_if_absent` marker-present and marker-absent branches | changed | covered | five new unit tests and the placement/refresh scenarios |
| `src/cli/instructions.rs` `RETIRED_INSTRUCTION_IDS` entry | changed | covered | the refusal scenario and the unit-test table |
| `src/skills/render.rs` `default_skill_names` removal | changed | covered | the sync scenarios |
| `src/skills/targets.rs` `RETIRED_MANAGED_SKILLS`, `retired_skill_replacement`, and reconciliation | changed | covered | the unit test and the two dev-principles sync scenarios |
| `src/spec/routing_table.rs` header-driven decision index | changed | covered | the new three-column parser test and the `givn check review` capability routing check |
| served assets and the startup block | changed | covered | the served-text, startup-block, and communication-block scenarios |
| durable `docs/arc42` chapters | changed | not executable | documentation reviewed by the arc42 conformance table above |

No dead code, missing test coverage, or legitimately hard-to-test gap was found. The dev-principles asset and skill template are deleted because nothing consumes them; the new helper is used by `project_hint`. The measured coverage is deferred to the archive receipt by the project's archive process; this is not an uncovered region.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "thoroughness-before-reduction",
  "status": "passed",
  "head": "a5f5881b2cfe8c2cffbd80df55a6ce693e0f8cc6",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 20, "passed": 20, "failed": 0, "skipped": 0 },
  "component": {
    "features_path": "givn/specs",
    "result": { "total": 1390, "passed": 1390, "failed": 0, "skipped": 0 }
  },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 20, "passed": 20, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  },
  "finished_at_unix": 1796822252
}
```

**Receipt status:** passed. The permanent e2e suite separately ran 125 scenarios and 826 steps with zero failures and zero skips (`tasks.md` Closeout).

## Overlap dispositions

| Scenario A | Scenario B | Decision |
|---|---|---|
| Synchronization removes a recognizable generated explore skill | Synchronization removes a recognizable generated dev-principles skill | variant |

The two scenarios share a shape but exercise different retired skill names and different replacement reports. The remaining `[SUBST]` advisories are generic step-text subsets across unrelated scenarios; no assertion, Given path, or observable state coincides.

## Split-or-keep

`givn lint --change thoroughness-before-reduction` reports 4 feature files clean. No scenario exceeds the long-scenario threshold, so no split-or-keep row applies.

## README impact decision

README-IMPACT: none

The README names no retired instruction id, no skill list, and no managed-block placement rule. The changed surface is served CLI text, `AGENTS.md` blocks, and generated skills; `docs/reference.md` and `docs/arc42/08-crosscutting-concepts.md` carry the durable descriptions.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 new empty step bodies, all 15 scenario commits verified, all promised Components exist, no downgraded e2e scenarios, no over-produced e2e coverage).
- [x] Scenario execution evidence recorded per scope in the change verification receipt; review did not run the suite.
- [x] Every coverage gap is classified and resolved, or justified, from the receipt and static inspection.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] Local run command starts the full stack, including digital twins, cleanly; this CLI has no digital twin.
- [x] The exact file `verify.e2e_command` invokes was identified, and the tree was searched for a parallel e2e implementation before accepting the existing one.
- [x] The `non_e2e` command excludes `@e2e` and the `e2e` command selects only `@e2e`; both receive the same `GIVN_FEATURES` path, and both report zero failures and skips.
- [x] Implementation matches `design.md` as reviewed; the routing parser correction is a small technical adjustment recorded in `design.md`, and no substantive deviation remains.
- [x] Interaction coverage verified: every inventory entry maps to a matrix row, an existing `@e2e` scenario, and step definitions using the promised CLI mechanism.
- [x] `design.md`'s `## Internal Primitives` lists the new helper, the pure transform, and the retired-skill lookup; the routing parser correction adds no new primitive.
- [x] arc42 slug mapping verified: every affected chapter slug in `arc42.md` maps to a real `docs/arc42/<slug>.md` file.
- [x] No finding is excused with a classification outside the three coverage buckets.

REVIEW: PASS
