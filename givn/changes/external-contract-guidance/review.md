# Review: external-contract-guidance

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Implementation Evidence Check (do this first)

**Step definition scan** — changed step definition files checked for empty/no-op bodies:

```
$ python3 - <<'PY'
import re
from pathlib import Path
for f in ['tests/steps/instruction_integrity_steps.rs']:
    text = Path(f).read_text()
    pat = re.compile(r'fn\s+\w+\s*\([^)]*\)\s*(?:->[^\{]+\s*)?\{\s*\}')
    print(f, len(pat.findall(text)))
PY
tests/steps/instruction_integrity_steps.rs 0
```

0 empty step bodies across the 1 changed step-definition file. The new step
bodies call `assert_external_contract_guidance_contains`, which asserts concrete
served-guidance markers; the CLI-backed loader runs `givn instructions` through
the built binary.

**Commit cross-check** — every checked-off scenario task in `tasks.md` has a matching commit:

| Scenario | Commit | Touches production output or regression tests? |
|---|---|---|
| Design guidance requires authoritative external contracts and schema-enforcing test doubles | `c0765b6eb818` | yes: `assets/instructions/design.md`, `tests/steps/instruction_integrity_steps.rs`, delta feature |
| Design-review guidance requires a schema-faithful test double | `c0765b6eb818` | yes: `assets/instructions/design-review.md`, step assertions |
| Challenge guidance treats a permissive external-service double as a bug class | `c0765b6eb818` | yes: `assets/instructions/challenge.md`, step assertions |
| Review guidance requires external contract conformance | `c0765b6eb818` | yes: `assets/instructions/review.md`, step assertions |
| The design template carries the external contracts table | `c0765b6eb818` | yes: `assets/templates/design.md`, delta scenario |

Change artifacts were recorded in `2876558bf17f`. The scenario batch commit is
`c0765b6eb8187593b84d3848277896d17fdc493a`.

**Promised-architecture cross-check** — every component `design.md` promised exists:

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| none declared (Component subsection deleted under KISS precedence) | n/a | no production Component or Component interface is introduced |
| test helpers (`served_instruction_requested_for_external_contracts`, `external_contract_guidance`, `assert_external_contract_guidance_contains`) | yes | `tests/steps/instruction_integrity_steps.rs:4477-4520` |

**Strict-mode proof** — confirmed in `tasks.md` setup task and rerun during implementation:

```
$ GIVN_FEATURES="$tmp" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --tags 'not @e2e and not @givn.removed'
Feature: Strict probe
  Scenario: Undefined step probe
   ✘  Given a phrase no step definition binds
      Step failed:
      Defined: tmp/tmp.VVBvNc5QaL/probe.feature:3:5
      Step doesn't match any function
[Summary]
1 feature
1 scenario (1 failed)
1 step (1 failed)
exit status: 1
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
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | receipt: 5 total, 5 passed, 0 failed, 0 skipped (delta) | receipt: not applicable for the delta; full permanent e2e suite is 140/140 passed separately | yes |

**Duplicate-implementation check** — `verify.e2e_command` reads the declared `e2e/` package and searches the tree for a parallel implementation:

| Capability | File(s) `verify.e2e_command` invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| `instruction-integrity` | `e2e/Cargo.toml` target `e2e_runner`; `e2e/tests/e2e_runner.rs` and `e2e/tests/steps/` | no parallel e2e implementation | n/a |

**Local environment check** — local run command starts the local CLI cleanly:

```
$ cargo run --quiet -- instructions design --change external-contract-guidance
# Instruction: design

Write the technical design (the HOW layer). Implementation detail belongs here.
...
exit: 0
```

The product is a local CLI; no server, database, container, or digital twin is involved. Test fixtures create temporary project roots.

## External contract conformance (mandatory)

No issue found: this change has no external service or protocol boundary. It
edits embedded instruction and template assets and adds test assertions; the
product under test is the local `givn` CLI, and its test fixtures are temporary
local project roots. The change adds guidance about external contracts without
introducing an external adapter or test double of its own.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | `obtain-effective-guidance` keeps its serving contract; the new rules are built-in text in its four asset owners and the design template, with no project action or synchronization added | yes |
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
| D1: existing instruction owners | four assets and one template edited, no new instruction id, addon, gate, or config key | four assets and the template edited; no Rust source or config change | yes | n/a | n/a |
| D2: technology-agnostic rules | contract sources and shape rules without provider-specific details | rules name contract sources, selections, payloads, enum values, unions, and interfaces without provider types | yes | n/a | n/a |
| D3: real CLI and ejection assertions | scenarios call `givn instructions` and `givn eject design:template` | `served_instruction_requested_for_external_contracts` runs the built CLI; template scenario runs the eject command | yes | n/a | n/a |
| D4: design-template table | five-column external contracts table | `assets/templates/design.md` carries the table | yes | n/a | n/a |
| No Ise rebuild decision | default_rebuild false; no rebuild axes | no rebuild decision, axis, or evidence recorded | yes | n/a | n/a |

No substantive deviation was implemented.

## Interaction coverage verification

| Inventory entry | Matrix row exists? | `@e2e` scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| `instruction-integrity` resolve an instruction and expose the machine contract | yes | An agent requests machine-readable artifact guidance | CLI | `tests/steps/instruction_integrity_steps.rs` runs `givn instructions specs --json` through the built binary | yes |
| `instruction-integrity` request normal session-start instructions | yes | Author starts a session with the universal dialog obligation | CLI | `tests/steps/instruction_integrity_steps.rs` runs `givn instructions` through the built binary | yes |

The five new content assertions are regular variants of shipped instruction
content, not new user actions; they add no inventory entry and no `@e2e` tag.

## Visual Review

- Interface: `cli` (declared project; `- Interface: cli` contract in `design.md`).
- No delta `@e2e` scenario exists, so the CLI transcript contract requires no
  `evidence/visual/<slug>/transcript.txt` file; the existing
  `instruction-integrity` smoke scenarios remain in place.
- The visible surface is served CLI instruction text and ejected templates. I
  read the served `design`, `design-review`, `challenge`, and `review`
  instructions and the ejected design template; the new text is readable, uses
  domain terms, and names no internal identifier. No rendered screen exists.
- Opposite classification: Web UI does not hold because the product renders no
  HTML, CSS, JavaScript, or page; it prints text from the CLI.
- Persona lens: `agent--technical-role`, `developer--primary-user`, and
  `givn-maintainer--owner` were applied as review lenses; the guidance serves
  the authoring agent and the review boundary serves the developer and
  maintainer.
- Frozen `visual-approval` policy is `optional`; no approval receipt is
  required.

VISUAL-REVIEW: PASS

## Retirements

N/A: this change retires no capability.

## Arc42 implementation conformance

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| All 12 chapters: no architecture fact changes; instruction and template assets and tests only | `arc42.md` all No with reasons | No | D1-D4 | external-contract-guidance | `assets/instructions/*.md`, `assets/templates/design.md`, `tests/steps/instruction_integrity_steps.rs`; `c0765b6e` | yes |
| ADR route `CANONICAL_ARTIFACT` for text ownership; existing ADR-010/048/077 unchanged | `arc42.md` Notes and qualification block | No new ADR | D1 | n/a | no ADR file changed; existing registers untouched | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content (no chapter is marked Yes).
- [x] Every Arc42 fact or decision relevant to this change is represented in `design.md` and mapped to tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the changed assets, files, and revisions.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable Arc42 chapter and the change-level assessment (none discovered).
- [x] No mismatch remains. No design change required a repeat design-review.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

The change uses the existing vocabulary of instructions, templates, external
boundaries, contracts, and test doubles. No term changes its meaning and no new
durable term is introduced, so `docs/glossary.md` needs no edit. The instruction
text consistently says contract source, fixture, test double, selection,
payload, and enum value.

Structural impact: none. The change adds no bounded context, aggregate,
external system, or relationship, so `docs/domain-model.md` needs no edit and
receives none. `docs/arc42/12-glossary.md` remains a pointer to
`docs/glossary.md`.

## Coverage

The archive receipt measures the merged candidate with `./measure-coverage.sh`
and `./merge-coverages.sh`. The change-scoped verification receipt records the
five delta scenarios passing; the full permanent `non_e2e` and `e2e` suites
ran green separately. Classification below is from the receipt and static
inspection.

## Coverage gap classification

| Location | Change | Classification | Evidence |
|---|---|---|---|
| `assets/instructions/*.md` (4 files) | changed | not executable source; content covered | Five delta scenarios assert every new rule sentence through the served CLI; existing instruction-integrity and prose-consolidation scenarios remain green |
| `assets/templates/design.md` | changed | not executable source; content covered | Delta scenario asserts the ejected template table through `givn eject design:template` |
| `tests/steps/instruction_integrity_steps.rs` | changed test-only | covered | Five delta scenarios pass in the verification receipt |
| `src/**` production source | unchanged | existing coverage | No production source line changed; archive carries the merged report |

No dead code, no missing test coverage, and no legitimately hard-to-test gap is
introduced.

## Scenario execution evidence

The changed-scenario verification receipt is
`givn/changes/external-contract-guidance/verification/tasks-verification.json`
with the regular result at
`givn/changes/external-contract-guidance/verification/regular-result.json`.
The delta has five regular scenarios and no `@e2e` scenarios; all five passed
with zero failed and zero skipped.

```json
{
  "schema": 4,
  "change": "external-contract-guidance",
  "status": "passed",
  "head": "4691500e3b7290b0acce2567bd661adc6f903fa0",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 5, "passed": 5, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 5, "passed": 5, "failed": 0, "skipped": 0 },
    "e2e": { "status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed (5 scenarios, 0 failed, 0 skipped; e2e not applicable
for the delta). The full permanent `non_e2e` suite passed 1495/1495 and the
full permanent `e2e` suite passed 140/140 separately.

## Overlap dispositions

`givn lint --change external-contract-guidance --json` reports three advisory
findings. Each distinct pair is a boundary: the visual-contract template
assertions and the external-contracts table assertion protect different
template sections and different contract requirements, and the third finding
pairs unrelated scenarios.

| Scenario A | Scenario B | Decision |
|---|---|---|
| The design template carries the visual contract section | The design template carries the external contracts table | boundary |
| The design template carries the external contracts table | The design template carries the state, breakpoint, and accessibility lines | boundary |
| Review passes when a long scenario has a split-or-keep entry | The design template carries the external contracts table | boundary |

## Split-or-keep

No delta scenario exceeds the long-scenario threshold; no split-or-keep
decision applies.

## README impact decision

README-IMPACT: none

The change alters served instruction text and an ejected template; the README
states no command, flag, configuration key, or workflow fact this change
falsifies.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies, all commits verified, no promised production components missing, no downgraded e2e scenarios, no over-produced e2e coverage).
- [x] Scenario execution evidence recorded per scope in the change verification receipt (review does not run the suite).
- [x] Every coverage gap is classified and resolved (or justified) from the most recent measured evidence plus static inspection.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] External adapters and their test doubles match the documented provider contract; a permissive double does not count as contract evidence (no external boundary exists in this change).
- [x] Local run command starts the full stack, including digital twins, cleanly.
- [x] The exact file(s) `verify.e2e_command` invokes were identified, and the tree (including untracked files) was searched for a parallel e2e implementation before accepting a weaker one.
- [x] The `non_e2e` command excludes `@e2e` and the `e2e` command selects only `@e2e`; both receive the same `GIVN_FEATURES` path, and both applicable executions report zero failures and skips.
- [x] Implementation (commands, file layout, framework/driver) matches design.md as reviewed.
- [x] Interaction coverage verified: every spec inventory entry maps to a design matrix row, an existing `@e2e` scenario, and step definitions using the promised driving mechanism.
- [x] Design.md's `## Internal Primitives` section accurately lists every internal data structure and abstraction this change introduces.
- [x] arc42 slug-mapping verified: every arc42 chapter slug in arc42.md maps to a real `docs/arc42/<slug>.md` file.
- [x] No finding anywhere in this report is excused with a classification outside the three buckets.

REVIEW: PASS
