# Review: fix-ise-disabled-isolation

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Revision and preflight

- Pre-archive HEAD reviewed: `1bfee299`.
- The project's `givn/ise.yaml` resolves `fresh_subagent: false` and
  `default_rebuild: false`. The change records no `Rebuild decision`, ran no
  `givn ise clean` or `givn ise check --since`, and claims no rebuild evidence.
  The stale design draft that recorded a component rebuild was corrected in
  `24e612c1`; the review does not revive it.
- Delta suite: 6 features, 18 scenarios, 116 steps passed, zero failed.
- Library suite: 696 passed, zero failed.
- Full E2E suite: 125 scenarios, 826 steps passed, zero failed or skipped.
- The pre-archive non-e2e corpus stops at the three legacy permanent scenarios
  the delta replaces (`Check refuses...`, `Clean refuses...`, and `The new gate
  follows...`). The delta marks them `@givn.modified`/`@givn.removed`; the
  archive merge publishes the delta bodies and the archive gate runs the merged
  corpus before proof. No permanent scenario is duplicated.

## Implementation Evidence Check

**Step definition scan** — the change touches
`tests/steps/serve_extended_rules_steps.rs`, `tests/steps/default_rebuild_steps.rs`,
`tests/steps/default_all_addons_steps.rs`, `tests/steps/ise_boundary_support.rs`,
and `tests/steps/require_durable_retained_paths_steps.rs`. Every added body
performs a real fixture write or asserts concrete output; no `{}`, bare `pass`,
or bare `return` was added.

**Commit cross-check**

| Scenario | Commit | Evidence |
|---|---|---|
| A change created in an ise-off project records no ise lock key | `24e612c1e70ec26bf82c57e62efc3974d1cab301` | `src/config/lock.rs` write filter, delta feature, lock unit tests |
| A change created while ise is on records the ise lock key | `24e612c1e70ec26bf82c57e62efc3974d1cab301` | same lock writer and unit test |
| A change created before a later enable stays opted out and reports no drift | `24e612c1e70ec26bf82c57e62efc3974d1cab301` | missing-key predicate, drift filter, delta scenario |
| An ise instruction request with the addon off is refused by name | `24e612c1e70ec26bf82c57e62efc3974d1cab301` | `src/cli/instructions.rs` unknown-id path, delta scenario |
| The command help omits Ise while the project disables the addon | `24e612c1e70ec26bf82c57e62efc3974d1cab301` | `src/main.rs` command tree, delta scenario, `tests/common/instruction_references.rs` |
| The Ise command remains available while the project enables the addon | `24e612c1e70ec26bf82c57e62efc3974d1cab301` | on-project branch of the command tree |
| Check refuses while the ise addon is off | `c406f3fa4b3939751982bd07f21169a44d773649` | command-tree unit test, delta scenario |
| Clean refuses while the ise addon is off | `c406f3fa4b3939751982bd07f21169a44d773649` | command-tree unit test, delta scenario |
| An ise-off project serves no Ise-specific rule through the instruction | `558ea7ce86dc27920130d7c67df54620ad3b4cd5` | guarded `review.md` and `design-review.md` prose, delta outline |
| A project-wide off leaves the old locked Ise functions inactive | `11da243db157edfd304997832b54fa33a215d81c` | `src/ise/enforcement.rs`, `src/ise/adopt.rs`, `src/cli/check.rs`, delta outline |
| A change in an ise-off project prints no Ise success on check design | `11da243db157edfd304997832b54fa33a215d81c` | conditional success line, delta scenario |
| Review reports no Ise drift when the project disables the addon | `11da243db157edfd304997832b54fa33a215d81c` | `lock::check` drift filter, delta scenario |
| Review keeps another addon's drift while Ise is off | `11da243db157edfd304997832b54fa33a215d81c` | drift unit test, delta scenario |
| A change lock that records ise true does not revive the retained-path guard in an off project | `11da243db157edfd304997832b54fa33a215d81c` | archive guard early return, delta scenario |
| Archive reports no Ise drift when the project disables the addon | `11da243db157edfd304997832b54fa33a215d81c` | archive drift filter and off gate, delta scenario |

**Promised architecture cross-check** — the design promises no new module. The
named primitives exist: `ise_effective_for_change`, `write_for_change`,
`lock::check`, `command_tree`, `known_artifact_ids`, and
`require_design_gate`. Their consumers are `cli::check`, `cli::archive`,
`ise::adopt`, `cli::instructions`, and `src/main.rs`.

**Strict-mode proof** — a temporary undefined-step feature exited 1 with
`Step doesn't match any function`; the probe directory was removed.
`tests/features_runner.rs` keeps `.fail_on_skipped()`.

**E2E implementation read** — the change adds no `@e2e` scenario and moves no
tag. The two touched inventory entries keep their existing `@e2e` scenarios,
which drive the built CLI through `e2e/tests/steps/`. No repository-only
substitute exists.

**Design conformance** — the implementation matches D1-D7. The only corrected
design statement is D8: `default_rebuild: false` makes the change non-rebuilding,
so no rebuild decision or evidence is claimed. This is recorded in `design.md`
and `design-review.md`.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | create-change, obtain-effective-guidance, verify-change, archive-change, rebuild-in-working-tree use cases | yes |
| Capability ownership and typed relationships preserved | the four delta capabilities keep their permanent owners | yes |
| Confirmed Persona-relevant outcomes preserved | the developer, agent, and maintainer surfaces behave as proposed | yes |
| Actors remain distinct from Persona biographies | no actor added | yes |
| Migration ledger and coverage evidence complete, if applicable | no migration | yes |

PERSONAS: developer--primary-user, agent--technical-role, givn-maintainer--owner

## Ise rebuild decision

No rebuild decision is recorded. `givn/ise.yaml` resolves
`guidance.default_rebuild: false`, and the operator explicitly ruled out
`givn ise clean` and a rebuild. No `Rebuild finding` is owed because no rebuild
was declared, attempted, or claimed. The source-maintenance batch keeps the
replaceable `source:` boundary current; it does not widen or remove a `keep:`
or `e2e:` entry.

## Visual Review

`design.md` declares `Interface: none`. The change alters CLI text and served
instruction prose; it renders no screen, so no screenshot or baseline applies.

VISUAL-REVIEW: NOT APPLICABLE

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|
| 02 architecture-constraints: TC-55 records project-wide off dominance | `docs/arc42/02-architecture-constraints.md` | Yes | D1, D5, D7 | `lock.rs`, `enforcement.rs`, `check.rs`; TC-55 text | yes |
| 03 context-and-scope: the off command and instruction surface | `docs/arc42/03-context-and-scope.md` | Yes | D3, D4 | `main.rs`, `instructions.rs`; chapter text | yes |
| 06 runtime-view: off branch returns before an Ise read and prints no success | `docs/arc42/06-runtime-view.md` | Yes | D1, D7 | `require_design_gate`, `check.rs` | yes |
| 08 crosscutting: off lock omission, drift suppression, addon surface | `docs/arc42/08-crosscutting-concepts.md` | Yes | D1, D2, D5 | `lock.rs`, `instructions.rs`; chapter text | yes |
| 09 architecture-decisions: ADR-010 amendment records off dominance | `docs/arc42/adr/ADR-010-manifest-overlay.md` | Yes | D1 | ADR amendment and register summary | yes |
| 01, 04, 05, 07, 10, 11, 12 | remaining chapters | No, each with a reason | n/a | no goal, strategy, block, deployment, quality, risk, or glossary change | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale,
      contradictory, or placeholder content.
- [x] Every Arc42 fact or architecture decision relevant to this change is
      represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence
      names the built file, command, test, or observable result.
- [x] Architecture changes discovered in the completed implementation are
      reflected in the durable chapters.
- [x] No stale or unedited template content remains in an affected chapter.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` already holds `Ise`, `Opt-in addon`, `Change`, and
`Add-on configuration lock`. The change uses those terms and introduces no new
domain term. The source-maintenance wording keeps `source:` and `keep:`
consistent with `docs/ise.md` and the served instruction.

## Coverage

The archive coverage gate measures the committed candidate. The delta and
library evidence cover every changed branch: lock write, lock read, drift
filter, command-tree removal, unknown instruction, guidance guards, conditional
success line, adoption skip, archive skip, and retain-path skip.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `src/config/lock.rs` write/effective/drift | changed | covered | lock unit tests and delta scenarios |
| `src/main.rs` command tree | changed | covered | command-tree unit test and delta help/check/clean scenarios |
| `src/cli/instructions.rs` known ids | changed | covered | delta unknown-id scenario and guidance test |
| `src/ise/enforcement.rs` design gate | changed | covered | delta old-lock scenarios and check-design no-success scenario |
| `src/ise/adopt.rs` adoption skip | changed | covered | `a_project_wide_off_disables_adoption_even_with_a_true_lock` |
| `src/cli/check.rs` success line | changed | covered | delta check-design scenarios |
| `src/proof.rs` component gate | changed | covered | existing proof tests plus the off-project fixture |
| assets `review.md`, `design-review.md`, `design.md` | changed | covered | delta guidance outline and unit test |
| docs and arc42 | changed | not executable | reviewed in the table above |

No dead code or unclassified gap remains. The three legacy permanent scenarios
are replaced by the archive merge, not duplicated.

## Scenario execution evidence

```text
Delta:  6 features, 18 scenarios, 116 steps passed
Library: 696 passed, 0 failed
E2E:     56 features, 125 scenarios, 826 steps passed
```

The archive gate runs the merged non-e2e and e2e levels before proof.

## Overlap dispositions

The three legacy scenarios are declared `@givn.modified` or `@givn.removed`.
They are not duplicated: the archive merge replaces their bodies with the delta
titles. The remaining delta scenarios cover distinct add-on-off surfaces and
report no overlap finding beyond those declared replacements.

## Split-or-keep

| Scenario | Decision | Reason |
|---|---|---|
| `The command help omits Ise while the project disables the addon` | keep | One discovery action: help, `givn help`, `givn help ise`, `givn ise --help`, and completions all serve the same off surface. Splitting would fragment one observable requirement. |

No other delta scenario exceeds the 14-step threshold. No other split-or-keep
row applies.

## README impact decision

README-IMPACT: none

The README names no Ise command, lock key, or drift rule that this change
alters. The user-facing reference and `docs/README`-adjacent text are updated in
`docs/reference.md`.

## Sign-off

- [x] Implementation evidence check clean: no empty body, every scenario revision carries its implementation or regression test, and strict mode is proven.
- [x] The project-wide off dominates the lock; no Ise configuration is read for the off gate.
- [x] The command and instruction surfaces omit Ise while the project is off.
- [x] The lock writer omits the off `ise` key and drift suppresses only Ise.
- [x] The design-check success line appears only for an active gate.
- [x] The archive retained-path guard cannot be revived by a locked `ise: true`.
- [x] The three legacy scenarios are replaced by the intended merge, not duplicated.
- [x] The stale rebuild claim is corrected with the configured `default_rebuild: false`.
- [x] No `@wip` remains in the delta; no implementation detail leaks into a scenario.
- [x] The touched `@e2e` scenarios keep real CLI assertions.

REVIEW: PASS
