# Review: embed-test-quality-rules

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Implementation Evidence Check (do this first)

**Step definition scan** — changed step definition files checked for empty/no-op bodies:

```
$ python3 - <<'PY'
import re
from pathlib import Path
for f in ['tests/steps/instruction_integrity_steps.rs',
          'tests/steps/template_conditional_rendering_steps.rs']:
    text = Path(f).read_text()
    pat = re.compile(r'fn\s+\w+\s*\([^)]*\)\s*(?:->[^\{]+\s*)?\{\s*\}')
    print(f, len(pat.findall(text)))
PY
tests/steps/instruction_integrity_steps.rs 0
tests/steps/template_conditional_rendering_steps.rs 0
```

0 empty step bodies across the 2 changed step-definition files. The new step bodies call `assert_test_suite_guidance_contains`, which asserts concrete guidance markers; `template_conditional_rendering_steps.rs` keeps its existing assertion and narrows it to the addon heading.

**Commit cross-check** — every checked-off task in `tasks.md` has a matching commit:

| Scenario or task | Commit | Touches production output or regression tests? |
|---|---|---|
| Specs guidance keeps scenarios domain-level and reuses step phrases | `a9fc279c73` | yes: `assets/instructions/specs.md`, `tests/steps/instruction_integrity_steps.rs`, delta feature |
| Design guidance requires a capable runner and a minimal classic unit-test surface | `a9fc279c73` | yes: `assets/instructions/design.md`, `tests/steps/instruction_integrity_steps.rs` |
| Design-review guidance rejects an under-capable test suite | `a9fc279c73` | yes: `assets/instructions/design-review.md`, `tests/steps/instruction_integrity_steps.rs` |
| Tasks and step guidance require shared literal bindings and outline data variants | `a9fc279c73` | yes: `assets/instructions/tasks.md`, `steps.md`, `steps-python.md`, step assertions |
| Review guidance requires proven runner capabilities and justified classic unit tests | `a9fc279c73` | yes: `assets/instructions/review.md`, `tests/steps/instruction_integrity_steps.rs` |
| Documentation batch: glossary and changelog evidence | `602f66029b` | docs only: `docs/glossary.md`, `CHANGELOG.md` |

Change artifacts were recorded in `b2823cf118`; tests were checked off in `c53825a506`; the documentation task was checked off in `3155420e29`; the verification receipt was recorded in `d924770207`.

**Promised-architecture cross-check** — every component `design.md` promised exists:

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| none declared (Component subsection deleted under KISS precedence) | n/a | no production Component or Component interface is introduced |
| test helpers (`shipped_guidance_requested`, `test_suite_guidance`, `assert_test_suite_guidance_contains`) | yes | `tests/steps/instruction_integrity_steps.rs:4169-4207` |

**Strict-mode proof** — confirmed in `tasks.md` setup task and rerun during implementation:

```
GIVN_FEATURES="$tmp" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
Feature: Strict probe
  Scenario: Undefined step probe
   ✘  Given a phrase no step definition binds
      Step failed:
      Step doesn't match any function
[Summary]
1 feature
1 scenario (1 failed)
1 step (1 failed)
exit status: 101
```

The probe lived outside the repository and was removed; `tests/features_runner.rs` calls `.fail_on_skipped()`.

**Downgraded e2e scenario scan** — no delta `@e2e` scenario exists; the capability keeps its existing smoke scenarios unchanged:

| `@e2e` Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| no delta `@e2e` scenario | n/a | n/a | no |

**E2E test-level check** — capability scope and the two literal commands:

| Capability | `@e2e` scenario count | Distinct actions? | Over-produced? |
|---|---|---|---|
| `instruction-integrity` | 2 existing smoke scenarios (`An agent requests machine-readable artifact guidance`, `Author starts a session with the universal dialog obligation`) | yes: machine-contract request and session-start request | no |

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | receipt: 5 total, 5 passed, 0 failed, 0 skipped | receipt: `not_applicable` for the delta; full permanent e2e suite 140/140 passed separately | yes |

**Duplicate-implementation check** — `verify.e2e_command` reads the declared `e2e/` package and searches the tree for a parallel implementation:

| Capability | File(s) `verify.e2e_command` invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| `instruction-integrity` | `e2e/Cargo.toml` target `e2e_runner`; `e2e/tests/e2e_runner.rs` and `e2e/tests/steps/` | no parallel e2e implementation; `git status` showed only the generated `visual-diff.md` for this change | n/a |

**Local environment check** — local run command starts the local CLI cleanly:

```
$ cargo run --quiet -- instructions specs --change embed-test-quality-rules
# Instruction: specs

Write Gherkin `.feature` files that serve as the executable specification for
this change. ...
exit: 0
```

The product is a local CLI; no server, database, container, or digital twin is involved. Test fixtures create temporary project roots.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | `obtain-effective-guidance` keeps its serving contract; the new rules are built-in text in its seven asset owners, with no project action or synchronization added | yes |
| Capability ownership and typed relationships preserved | `instruction-integrity` remains in the support fragment included by `obtain-effective-guidance` and `create-change`; the delta lives under `specs/fragments/` | yes |
| Confirmed Persona-relevant outcomes preserved | the authoring agent follows the rules, the developer receives them by default and reviews the boundary, the maintainer checks the corpus assertions | yes |
| Actors remain distinct from Persona biographies | Gherkin uses the maintainer/reader roles; no Persona biography enters a scenario | yes |
| Migration ledger and coverage evidence complete, if applicable | no migration; coverage is measured by archive against the committed candidate | n/a |

PERSONAS: agent--technical-role

## Deferred mandatory checks

None.

## Design.md conformance check

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| D1: existing instruction owners | seven assets edited, no addon, gate, or config key | seven assets edited; no Rust source or config change | yes | n/a | n/a |
| D2: shared step module additive | shared module beside one capability-specific step file | text added to design, tasks, steps, steps-python with the additive wording | yes | n/a | n/a |
| D3: direct canonical asset assertions | tests read `assets/instructions/<id>.md` | `shipped_guidance_requested` reads and normalizes the assets | yes | n/a | n/a |
| D4: glossary and changelog evidence | add two glossary terms and the `[Unreleased]` changelog bullet | `docs/glossary.md` and `CHANGELOG.md` updated in `602f6602` | yes | n/a | n/a |
| Test helper adjustment | narrow the review outline-omission assertion to the addon heading | `served_review_instruction_omits_outline` checks `## Advisory outline evidence` | yes | recorded in `design.md` Architecture Impact and Step Definitions; noted in `design-review.md` | no (test-only, behavior unchanged) |
| No Ise rebuild decision | default_rebuild false; no rebuild axes | no rebuild decision, axis, or evidence recorded | yes | n/a | n/a |

No substantive deviation was implemented.

## Interaction coverage verification

| Inventory entry | Matrix row exists? | `@e2e` scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| `instruction-integrity` resolve an instruction and expose the machine contract | yes | An agent requests machine-readable artifact guidance | CLI | `tests/steps/instruction_integrity_steps.rs` runs `givn instructions specs --json` through the built binary | yes |
| `instruction-integrity` request normal session-start instructions | yes | Author starts a session with the universal dialog obligation | CLI | `tests/steps/instruction_integrity_steps.rs` runs `givn instructions` through the built binary | yes |

The five new content assertions are regular variants of shipped instruction content, not new user actions; they add no inventory entry and no `@e2e` tag.

## Visual Review

- Interface: `cli` (declared project; `- Interface: cli` contract in `design.md`).
- No delta `@e2e` scenario exists, so the CLI transcript contract requires no `evidence/visual/<slug>/transcript.txt` file; the existing `instruction-integrity` smoke scenarios remain in place.
- The visible surface is served CLI instruction text. I read the served `specs` output and the edited assets; the new text is readable, uses domain terms, and names no internal identifier. No rendered screen exists.
- Opposite classification: Web UI does not hold because the product renders no HTML, CSS, JavaScript, or page; it prints text from the CLI.
- Persona lens: `agent--technical-role`, `developer--primary-user`, and `givn-maintainer--owner` were applied as review lenses; the guidance serves the authoring agent and the review boundary serves the developer and maintainer.
- Frozen `visual-approval` policy is `optional`; no approval receipt is required.

VISUAL-REVIEW: PASS

## Retirements

N/A: this change retires no capability.

## Arc42 implementation conformance

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| All 12 chapters: no architecture fact changes; instruction assets and tests only | `arc42.md` all No with reasons | No | D1-D4 | test-suite-guidance, documentation | `assets/instructions/*.md`, `tests/steps/instruction_integrity_steps.rs`, `docs/glossary.md`, `CHANGELOG.md`; `a9fc279c`, `602f6602` | yes |
| ADR route `CANONICAL_ARTIFACT` for text ownership; existing ADR-010/048/077 unchanged | `arc42.md` Notes and qualification block | No new ADR | D1 | n/a | no ADR file changed; existing registers untouched | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content (no chapter is marked Yes).
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the changed assets, files, and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable Arc42 chapter and the change-level assessment (none discovered).
- [x] No mismatch remains. No design change required a repeat design-review.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` now defines `Classic unit test` and `Shared step module`, and the existing `Step definition` entry names the shared step module. The seven instruction assets, design, delta scenarios, tasks, and review use those terms consistently; `classic test` in the guidance refers to the glossary's `Classic unit test`. No competing definition exists.

Structural impact: none. The change adds no bounded context, aggregate, external system, or relationship, so `docs/domain-model.md` needs no edit and receives none. `docs/arc42/12-glossary.md` remains a pointer to `docs/glossary.md`.

## Coverage

No archive receipt exists yet; `givn archive` measures the merged candidate with `./measure-coverage.sh` and `./merge-coverages.sh` before publishing. The change-scoped verification receipt is `non_e2e` 5/5 passed; the change adds no production Rust source lines, only embedded Markdown instruction assets and test assertions. The full permanent `e2e` suite ran 140/140 green separately. Classification below is from the receipt and static inspection.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `assets/instructions/*.md` (7 files) | changed | not executable source; content covered | Five delta scenarios assert every new rule sentence; existing instruction-integrity and prose-consolidation scenarios remain green |
| `tests/steps/instruction_integrity_steps.rs` | changed test-only | covered | Five delta scenarios pass in the verification receipt |
| `tests/steps/template_conditional_rendering_steps.rs` | changed test-only | covered | Existing `Outline guidance follows an enabled addon` scenario passes both enabled and disabled branches |
| `docs/glossary.md`, `CHANGELOG.md` | changed docs | non-executable | Reviewed in the diff; no coverage gap |
| `src/**` production source | unchanged | existing coverage | No production source line changed; archive carries the merged report |

No dead code, no missing test coverage, and no legitimately hard-to-test gap is introduced.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "embed-test-quality-rules",
  "status": "passed",
  "head": "3155420e293d47b36befd1a037aa0dcfaaf12515",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 5, "passed": 5, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 5, "passed": 5, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed (5 scenarios, 0 failed, 0 skipped; e2e not applicable for the delta).

## Overlap dispositions

`givn lint --change embed-test-quality-rules --json` returned `[]`; no shape-match or overlap finding was reported, so no disposition row applies.

## Split-or-keep

`givn lint --change embed-test-quality-rules` reports no long-scenario finding; no split-or-keep decision applies.

## README impact decision

README-IMPACT: none

The change alters served instruction text, glossary terms, and the changelog; the README states no command, flag, configuration key, or workflow fact this change falsifies.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies, all commits verified, no promised production components missing, no downgraded e2e scenarios, no over-produced e2e coverage).
- [x] Scenario execution evidence recorded per scope in the change verification receipt (review does not run the suite).
- [x] Every coverage gap is classified and resolved (or justified) from the most recent measured evidence plus static inspection.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] Local run command starts the full stack, including digital twins, cleanly.
- [x] The exact file(s) `verify.e2e_command` invokes were identified, and the tree (including untracked files) was searched for a parallel e2e implementation before accepting a weaker one.
- [x] The `non_e2e` command excludes `@e2e` and the `e2e` command selects only `@e2e`; both receive the same `GIVN_FEATURES` path, and both applicable executions report zero failures and skips.
- [x] Implementation (commands, file layout, framework/driver) matches design.md as reviewed; the test-helper adjustment is recorded in design.md and design-review.md.
- [x] Interaction coverage verified: every spec inventory entry maps to a design matrix row, an existing `@e2e` scenario, and step definitions using the promised driving mechanism.
- [x] Design.md's `## Internal Primitives` section accurately lists every internal data structure and abstraction this change introduces.
- [x] arc42 slug-mapping verified: every arc42 chapter slug in arc42.md maps to a real `docs/arc42/<slug>.md` file.
- [x] No finding anywhere in this report is excused with a classification outside the three buckets.

REVIEW: PASS
