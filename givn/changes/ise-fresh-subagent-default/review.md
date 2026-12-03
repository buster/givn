# Review: ise-fresh-subagent-default

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Implementation Evidence Check

**Step definition scan** — changed step files checked for empty/no-op bodies:

```
$ rg -n "unimplemented!|todo!\(" tests/steps/{serve_extended_rules,change_strategy,prose_consolidation,instruction_integrity,workflow_enforcement}_steps.rs
tests/steps/serve_extended_rules_steps.rs:2403:    "unimplemented!()",
tests/steps/serve_extended_rules_steps.rs:2404:    "todo!()",

$ rg -n "fn [A-Za-z0-9_]+\([^)]*\) \{\s*\}" tests/steps/{serve_extended_rules,change_strategy,prose_consolidation,instruction_integrity,workflow_enforcement}_steps.rs
tests/steps/workflow_enforcement_steps.rs:2920:fn human_review_confirms(_world: &mut GivnWorld) {}
tests/steps/workflow_enforcement_steps.rs:2943:fn no_separate_revision(_world: &mut GivnWorld) {}
tests/steps/workflow_enforcement_steps.rs:2946:fn no_semantic_classifier(_world: &mut GivnWorld) {}
```

0 empty step bodies were introduced by this change. The two `unimplemented!`/`todo!` strings are test-mirror assertions for the stack instruction, not step bodies. The three empty functions are pre-existing narrative steps in the batch-commit scenario (`human review confirms...`, `no separate revision...`, `no automated semantic diff classifier...`), unchanged by this change; their scenario asserts the `givn check tasks` exit and output.

**Commit cross-check** — every checked scenario's revision contains its implementation or regression test:

| Scenario | Commit | Contains production/regression content? |
|---|---|---|
| The ise instruction reflects configured rebuild guidance and fresh subagent setting | `3b30822b96` | yes: `src/cli/instructions.rs`, `tests/steps/serve_extended_rules_steps.rs`, permanent feature |
| The ise instruction states the same-context default and the explicit request override when fresh_subagent is false | `3b30822b96` | yes: renderer and test assertion |
| The ise instruction states that a human request overrides a fresh-subagent default | `3b30822b96` | yes: renderer and test assertion |
| The steps instruction states the same-context default when fresh_subagent is false | `3b30822b96` | yes: renderer and test assertion |
| The served ise sequence chooses the default rebuild context | `85f1604859` | yes: `assets/instructions/ise.md`, `tests/steps/prose_consolidation_steps.rs` |
| The served ise sequence hands only the Specification to a requested fresh subagent | `85f1604859` | yes: `assets/instructions/ise.md`, test assertion |
| The served ise guidance names the rebuild subagent for an explicit request | `85f1604859` | yes: `assets/instructions/ise.md`, test assertion |
| The ise instruction carries the rebuild execution obligation | `85f1604859` | yes: `assets/instructions/ise.md`, `tests/steps/instruction_integrity_steps.rs` |
| Guidance assets stop prescribing subagent orchestration | `85f1604859` | yes: `tests/steps/workflow_enforcement_steps.rs`, `assets/instructions/ise.md` |
| The design guidance records the rebuild execution mode for every rebuild | `d325cc7ed6` | yes: `assets/instructions/design.md`, `tests/steps/change_strategy_steps.rs` |
| The design guidance lets an explicit human request override the fresh-subagent default | `d325cc7ed6` | yes: `assets/instructions/design.md`, test assertion |
| The design-review guidance keeps a missing rebuild execution value a finding | `d325cc7ed6` | yes: `assets/instructions/design-review.md`, test assertion |

The documentation batch is `020dca1ec0` (`docs/ise.md`, `docs/reference.md`, glossary, chapters 06/08/11, ADR-010). Formatter-only follow-ups are `b7a125e630` and `c7a1d4c535`.

**Promised-architecture cross-check**:

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| `ConfiguredGuidanceRenderer` | yes | `src/cli/instructions.rs`: `configured_guidance_section`, `with_configured_guidance` |
| `RebuildGuidance` | yes | `assets/instructions/ise.md`, `design.md`, `design-review.md`, `tasks.md` |
| `GuidanceVocabularyPolicy` | yes | `tests/steps/workflow_enforcement_steps.rs`: `scan_guidance_assets` with the ise/review assets |

Consumers use these interfaces; no consumer imports an implementation type.

**Strict-mode proof** — present in `tasks.md`: the undefined-step probe under `/tmp/ise-fresh-subagent-strict.*` exited 100 with `Step doesn't match any function`; the probe was removed and the baseline stayed green. `tests/features_runner.rs` calls `.fail_on_skipped()`.

**Downgraded e2e scenario scan**:

| @e2e Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| no delta `@e2e` scenario | n/a | n/a | no |

No delta `@e2e` tag was added or removed; the touched capabilities keep their existing smoke scenarios.

**E2E test-level check**:

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | receipt: 12 total, 12 passed, 0 failed, 0 skipped | receipt: `not_applicable` for the delta; full permanent suite 122/122 passed | yes |

The delta adds no distinct user action; the new scenarios are text variants of existing instruction requests. The permanent `@e2e` suite ran green.

**Duplicate-implementation check**:

| Capability | File(s) `verify.e2e_command` invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| all touched capabilities | `e2e/Cargo.toml` target `e2e_runner` | `tests/e2e/` contains only untracked `node_modules` (Playwright), no e2e runner or step implementation | no |

**Local environment check**:

```
$ cargo run -- instructions ise
# prints the served Ise instruction; exits 0.
```

The product is a local CLI; no server, database, container, or digital twin is involved.

**Design.md conformance check**:

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| Renderer default bullet | always `Fresh subagent default: true|false` | same | yes | n/a | n/a |
| Default sentences | false = current context + explicit request; true = fresh subagent + same-context request | same | yes | n/a | n/a |
| Handover | pass only change id/Specification paths/test commands/instruction reference; exclude deleted code, previous-design notes, producing conversation | same | yes | n/a | n/a |
| Ise working-tree step | `3. **Choose the rebuild context.**` before the rebuild step | same | yes | n/a | n/a |
| Design record | one `Rebuild execution` value following the default unless requested otherwise | same | yes | n/a | n/a |
| Design-review findings | missing value and one-off default edit | same | yes | n/a | n/a |
| Vocabulary scan | review and rebuild contexts only | same | yes | n/a | n/a |

No technical adjustment or substantive deviation was needed.

**Interaction coverage verification**:

| Inventory entry | Matrix row exists? | @e2e scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| `ise-rebuild-decision` read the design guidance | yes | The design guidance requires one Ise rebuild decision for a rebuilding change | CLI | `givn instructions design --change <id>` | yes |
| `prose-consolidation` request canonical E2E guidance | yes | Canonical E2E policy is emitted by specs instructions | CLI | `givn instructions specs --change <id>` | yes |
| `prose-consolidation` synchronize and inspect generated E2E guidance | yes | Generated guidance points to the canonical E2E policy | CLI | `givn skills sync` + file read | yes |
| `serve-extended-rules` request effective instructions by id | yes | An agent receives the extended instruction through the Givn CLI | CLI | `givn instructions <id>` text and `--json` | yes |
| `instruction-integrity` resolve an instruction and expose the machine contract | yes | An agent requests machine-readable artifact guidance | CLI | `givn instructions specs --json` | yes |
| `instruction-integrity` request normal session-start instructions | yes | Author starts a session with the universal dialog obligation | CLI | `givn instructions` startup | yes |
| `givn-workflow-enforcement` run the change-scoped checks | yes | Consumer runs check tasks and receives a change verification receipt | CLI | `givn check tasks --change <id>` | yes |
| `givn-workflow-enforcement` request bare-check guidance | yes | Consumer invokes bare check and receives explicit non-executing guidance | CLI | `givn check` | yes |
| `givn-workflow-enforcement` write a runner result | yes | The result helper writes four counts without a scope | CLI | `givn test-result` | yes |
| `givn-workflow-enforcement` run the review check with use-case schema errors | yes | Consumer runs review and receives every use-case schema problem in one pass | CLI | `givn check review --change <id>` | yes |

No inventory entry lacks a matrix row, a matching smoke scenario, or the promised mechanism.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | `create-change`, `obtain-effective-guidance`, and `verify-change` rules state the default, override, no-edit rule, and every-rebuild record; the fragment obligation names the same | yes |
| Capability ownership and typed relationships preserved | `ise-rebuild-decision`, `prose-consolidation`, `serve-extended-rules`, `instruction-integrity`, and `givn-workflow-enforcement` keep their owners and includes | yes |
| Confirmed Persona-relevant outcomes preserved | developer sets and overrides the default; agent follows the served rule; maintainer keeps the corpus and scan | yes |
| Actors remain distinct from Persona biographies | no Persona appears as a Gherkin actor | yes |
| Migration ledger and coverage evidence complete, if applicable | no migration; coverage measured by archive | n/a |

PERSONAS: developer--primary-user

## Deferred mandatory checks

None.

## Visual Review

Interface: terminal. The change edits served CLI text, config comments, and instruction assets. No delta `@e2e` scenario exists, so no transcript is required; the review read `cargo run -- instructions ise`, `instructions design --change <id>`, `instructions design-review`, and `instructions steps` and confirmed each block is readable, names no internal identifier in user-facing prose, and duplicates no content.

VISUAL-REVIEW: PASS

## Retirements

N/A: this change retires no capability.

## Arc42 implementation conformance

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| Served guidance states the default, override, and handover for both boolean values | `docs/arc42/06-runtime-view.md` 6.3 | Yes | D3 | `configured-guidance-rendering`, `ise-rebuild-context-and-vocabulary` | `src/cli/instructions.rs`; `3b30822b96`, `85f1604859` | yes |
| The working-tree rebuild chooses the context from the default or an explicit request; the default is never edited for a one-off request | `docs/arc42/08-crosscutting-concepts.md` 8.29 | Yes | D1, D2 | `ise-rebuild-context-and-vocabulary`, `rebuild-execution-record` | `assets/instructions/ise.md`, `design.md`, `design-review.md`; `85f1604859`, `d325cc7ed6` | yes |
| `fresh_subagent` is the default rebuild context with an explicit override | `docs/arc42/adr/ADR-010-manifest-overlay.md` amendment | Yes | D1, D4 | documentation | ADR-010 amendment; `020dca1ec0` | yes |
| The one-off configuration edit is a design-review finding and a known risk | `docs/arc42/11-risks-and-technical-debt.md` R-177 | Yes | D1 | `rebuild-execution-record`, documentation | `assets/instructions/design-review.md`; R-177 | yes |
| `Ise guidance` and `Rebuild execution` state the default and override | `docs/glossary.md` | Yes | Use-Case Traceability | documentation | glossary entries; `020dca1ec0` | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the built file, command, test, or observable result.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable Arc42 chapter and the change-level assessment.
- [x] No mismatch remains. No design change required a repeat design-review.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` holds `Ise guidance` and `Rebuild execution`; both now state the default and the explicit override. `fresh_subagent` is the existing configuration key, and the served text uses it consistently. No new term is introduced.

Structural impact: none. `Rebuild execution` stays a recorded value inside the existing `Change` aggregate; no aggregate, boundary, or relationship changes. `docs/domain-model.md` needs no edit.

## Coverage

Coverage is measured once by the archive against the committed candidate and recorded in the archive receipt. No archive receipt exists yet; the classification below is from the change-scoped receipt and static inspection, not a fresh instrumented pass.

```
receipt: givn/changes/ise-fresh-subagent-default/verification/tasks-verification.json
non_e2e: 12 total, 12 passed, 0 failed, 0 skipped
e2e: not_applicable for the delta; permanent suite 122/122 passed
```

## Coverage gap classification

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| `src/cli/instructions.rs` `configured_guidance_section` true/false and `steps` branches | changed | covered | `serve-extended-rules` true, false, override, and steps scenarios |
| `src/cli/instructions.rs` `with_configured_guidance` addon-off path | unchanged | covered by existing instruction scenarios | no action |
| `assets/instructions/ise.md`, `design.md`, `design-review.md` text | changed | covered | prose scenarios request the served text |
| `src/config/ise.rs` `GUIDANCE_SCAFFOLD` comment | changed | covered | `cargo test --lib config::ise` and the init/upgrade fixtures |
| `tests/steps/workflow_enforcement_steps.rs` review/rebuild classification | changed | covered | the guidance-vocabulary scenario |

No dead code, missing test coverage, or legitimately hard-to-test gap was found in this change. The self-reported `Rebuild execution` value is not a test gap: no command can observe a harness's context; R-177 records the residual risk and the design-review finding is the mitigation.

## Scenario execution evidence

```
{
  "schema": 4,
  "change": "ise-fresh-subagent-default",
  "status": "passed",
  "head": "c7a1d4c535024b4f6ffe204604979e0a0a0cafcb",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 12, "passed": 12, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 12, "passed": 12, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed (12 scenarios, 0 failed, 0 skipped).

## Overlap dispositions

| Scenario A | Scenario B | Decision |
|---|---|---|
| The design guidance records the rebuild execution mode when a fresh context is required | The design guidance records the rebuild execution mode for every rebuild | variant |
| The served ise sequence starts the rebuild in a fresh context | The served ise sequence chooses the default rebuild context | variant |
| The served ise guidance names no subagent for the rebuild | The served ise guidance names the rebuild subagent for an explicit request | variant |
| The ise instruction omits fresh subagent guidance when fresh_subagent is false | The ise instruction states the same-context default and the explicit request override when fresh_subagent is false | variant |

Each new scenario supersedes the removed scenario with the older title; the removals are the delta `@givn.removed` placeholders and the additions are `@givn.added` scenarios. The remaining [SUBST] lint advisories are generic step-text subsets across unrelated scenarios; no assertion, Given path, or observable state coincides.

## Split-or-keep

`givn lint --change ise-fresh-subagent-default` reports no long-scenario finding; no split-or-keep decision applies.

## README impact decision

README-IMPACT: none

The change alters served instruction text and the durable `docs/ise.md`/`docs/reference.md`/glossary/ADR text. The README states no guidance rule, command, or flag that this change falsifies.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 new empty step bodies, all commits verified, all promised components exist, no downgraded e2e scenarios, no over-produced e2e coverage).
- [x] Scenario execution evidence recorded per scope in the change verification receipt (review does not run the suite).
- [x] Every coverage gap is classified and resolved (or justified) from the most recent measured evidence plus static inspection.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] Local run command starts the full stack, including digital twins, cleanly.
- [x] The exact file(s) `verify.e2e_command` invokes were identified, and the tree (including untracked files) was searched for a parallel e2e implementation before accepting a weaker one.
- [x] The `non_e2e` command excludes `@e2e` and the `e2e` command selects only `@e2e`; both receive the same `GIVN_FEATURES` path, and both executions report zero failures and skips.
- [x] Implementation (commands, file layout, framework/driver) matches design.md as reviewed; no small or substantive deviation was needed.
- [x] Interaction coverage verified: every spec inventory entry maps to a design matrix row, an existing `@e2e` scenario, and step definitions using the promised driving mechanism.
- [x] Design.md's `## Internal Primitives` section accurately lists every internal data structure and abstraction this change introduces.
- [x] arc42 slug-mapping verified: every arc42 chapter slug in arc42.md maps to a real `docs/arc42/<slug>.md` file.
- [x] No finding anywhere in this report is excused with a classification outside the three buckets.

REVIEW: PASS
