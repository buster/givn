# Review: png-only-screen-references

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Revision and preflight

- Pre-archive HEAD reviewed: `52a67b5856b6361da41c76fa64e3b49ec76e7c1e` (tasks artifact commit; implementation commits `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` and `32a38a461a07f88f17f840996b2fd4a07c7d316f`).
- `givn check tasks --change png-only-screen-references` passed: non_e2e 26/26, e2e 2/2, zero failed or skipped.
- The pre-archive full permanent non-e2e corpus still contains the old TUI SVG scenarios that the delta marks `@givn.modified` / `@givn.removed`; the archive merge replaces them with the PNG-only delta bodies, and the archive gate runs the merged suite before proof. The delta-scoped receipt covers every changed scenario.
- The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`; the change records no `Rebuild decision`, runs no `givn ise clean`/`givn ise check --since`, and claims no rebuild evidence.
- Coverage is measured by the archive against the committed candidate; this review classifies changed regions statically and the archive receipt is authoritative.

## Implementation Evidence Check

**Step definition scan** — changed step files: `tests/steps/visual_contract_support.rs`, `tests/steps/visual_review_gate_steps.rs`, `tests/steps/screen_reference_promotion_steps.rs`, `tests/steps/visual_tokens_steps.rs`, `tests/steps/visual_contract_migration_steps.rs`, and `e2e/tests/steps/visual_contract_support.rs`. `grep -nE '\{\}|^\s*(pass|return)\s*;?\s*$'` matched only string interpolation/format literals and existing early-return branches; 0 empty/no-op step bodies were added.

**Commit cross-check**

| Scenario | Commit hash | Touches production code? |
|---|---|---|
| A screen description may not embed another screen's reference | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/paths.rs`, `src/visual/screens.rs` |
| A TUI screen reference uses a PNG image | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/paths.rs`, TUI fixtures |
| A screen reference using the SVG extension is refused | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/paths.rs`, `src/visual/screens.rs` |
| A visual reference step with a malformed path is refused | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/paths.rs`, `src/visual/reference_steps.rs` |
| A TUI visual reference step names the canonical PNG path | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/reference_steps.rs`, TUI fixtures |
| A TUI visual reference step naming an SVG path is refused | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/paths.rs`, `src/visual/reference_steps.rs` |
| A terminal screen reference PNG must match the terminal size | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/review.rs`, `src/visual/image.rs` |
| A web reference using the SVG extension is refused | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/review.rs`, `src/visual/paths.rs` |
| Archive promotes a TUI screen reference | `ad9e23e59ecc59e8c5540d2c2e14c7f4e5a12ed4` | yes: `src/visual/archive.rs`, `src/visual/rebuild.rs` |
| Design and step guidance names the canonical path and evidence location | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/instructions/design.md`, `steps.md` |
| Declared project design guidance shows only the declared visual contract form | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/instructions/design.md` |
| Declared project step and review guidance shows only the declared layout | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/instructions/steps.md`, `review.md` |
| Declared project specs guidance shows only the declared evidence layout | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/instructions/specs.md` |
| The ejected design template shows only the declared visual contract form | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/templates/design.md` |
| The ejected review template shows only the declared evidence layout | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/templates/review.md` |
| Canonical policy requires evidence for every declared UI state | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/instructions/specs.md` |
| Author requests the visual design contract guidance | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/instructions/design.md`, e2e fixture support |
| Canonical E2E policy is emitted by specs instructions | `32a38a461a07f88f17f840996b2fd4a07c7d316f` | yes: `assets/instructions/specs.md`, e2e fixture support |

**Promised-architecture cross-check**

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| `ScreenDescriptions` | yes | `src/visual/screens.rs` |
| `VisualReferenceSteps` | yes | `src/visual/reference_steps.rs` |
| `VisualReviewGate` | yes | `src/visual/review.rs` |
| `ScreenReferencePromotion` | yes | `src/visual/archive.rs` |
| `RebuildVisuals` | yes | `src/visual/rebuild.rs` |
| `EffectiveGuidance` | yes | `src/cli/instructions.rs` with cascade/render helpers |
| `VisualMigrationChange` | yes | `src/visual/migration.rs` (unchanged) |

**Strict-mode proof** — present in `tasks.md` setup task: temporary undefined-step feature exited 1 with `Step doesn't match any function`; `tests/features_runner.rs` keeps `.fail_on_skipped()`, and the e2e package uses the same cucumber-rs strict configuration. The probe directory was removed.

**Downgraded e2e scenario scan**

| @e2e Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| Author requests the visual design contract guidance | yes: stdout of `givn instructions design` through `GIVN_BIN` | n/a: CLI interface | no |
| Canonical E2E policy is emitted by specs instructions | yes: stdout of `givn instructions specs` through `GIVN_BIN` | n/a: CLI interface | no |

**E2E test-level check**

| Capability | @e2e scenario count | Distinct actions? | Over-produced? |
|---|---|---|---|
| `screen-descriptions` | 1 | yes | no |
| `visual-reference-step` | 1 | yes | no |
| `visual-design-contract` | 2 | yes | no |
| `prose-consolidation` | 2 | yes | no |
| `visual-review-gate` | 1 | yes | no |
| `screen-reference-promotion` | 1 | yes | no |
| `visual-contract-migration` | 1 | yes | no |
| `verify-rebuild-visuals` | 1 | yes | no |

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` (`not @e2e and not @givn.removed`) | `./run-tests.sh --e2e` (e2e package, `@e2e` selected) | 26 passed, 0 failed, 0 skipped | 2 passed, 0 failed, 0 skipped | yes |

**Duplicate-implementation check**

| Capability | File(s) verify.e2e_command invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| all touched CLI capabilities | `e2e/tests/e2e_runner.rs` and `e2e/tests/steps/**` driven through `GIVN_BIN` | no | n/a |

**Local environment check** — `cargo run --locked --quiet -- instructions` exited 0 and printed the CLI guidance (9 lines stdout, empty stderr). The product is a single CLI binary; no service, database, container, or digital twin exists.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | describe-screens, create-change, verify-change, archive-change, migrate-visual-contract deltas and use-case copies | yes |
| Capability ownership and typed relationships preserved | existing capabilities extended; no new use case or relationship invented | yes |
| Confirmed Persona-relevant outcomes preserved | developer, agent, and maintainer guidance/validation surfaces remain consistent | yes |
| Actors remain distinct from Persona biographies | no actor added | yes |
| Migration ledger and coverage evidence complete, if applicable | migration use case wording updated; no migration run | yes |

PERSONAS: developer--primary-user, agent--technical-role, givn-maintainer--owner

## Design.md conformance check

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| PNG-only reference path | `CanonicalReference` accepts lowercase `.png`; `ReferenceExtension` removed | `src/visual/paths.rs` has no extension enum; parser requires `.png` | yes | n/a | n/a |
| PNG-only image reader | `ImageHeader::parse_png` only; SVG parser removed | `src/visual/image.rs` parses PNG only; review/rebuild call it | yes | n/a | n/a |
| Validation and promotion paths | review, reference-step, archive, rebuild build `.png` paths | code updated in all four modules and tests | yes | n/a | n/a |
| Guidance and templates | replace `<ext>` with `.png`; PNG-only wording | assets instructions/templates and docs updated | yes | n/a | n/a |
| Test fixtures | TUI fixtures use PNG in tests and e2e helpers | both support modules and step tables updated | yes | n/a | n/a |
| No rebuild | no `Rebuild decision` recorded | no rebuild commands or evidence | yes | n/a | n/a |
| EffectiveGuidance component | row added during design review | instructions/eject surfaces consume changed assets | yes | recorded in design.md | no |

**Interaction coverage verification**

| Inventory entry | Matrix row exists? | @e2e scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| describe-screens / screen-descriptions | yes | Consumer validates the screen description and embedded references | CLI process through `GIVN_BIN` | e2e step file runs `givn lint` | yes |
| create-change / visual-reference-step | yes | Consumer records a visual reference step and validates its canonical path | CLI process through `GIVN_BIN` | e2e step file runs `givn check design` | yes |
| create-change / visual-design-contract request | yes | Author requests the visual design contract guidance | CLI process through `GIVN_BIN` | e2e step file runs `givn instructions design` | yes |
| create-change / visual-design-contract synchronized guidance | yes | Synchronized guidance defines the contract approval and capture mechanics | CLI process through `GIVN_BIN` | e2e step file runs `givn skills sync` and instructions | yes |
| create-change / prose-consolidation request | yes | Canonical E2E policy is emitted by specs instructions | CLI process through `GIVN_BIN` | e2e step file runs `givn instructions specs` | yes |
| create-change / prose-consolidation synchronize | yes | Generated guidance points to the canonical E2E policy | CLI process through `GIVN_BIN` | e2e step file runs `givn skills sync` | yes |
| verify-change / visual-review-gate run | yes | A declared visual change with complete screen references passes review | CLI process through `GIVN_BIN` | e2e step file runs `givn check review` | yes |
| verify-change / visual-review-gate guidance | yes | Review guidance requires the visual verdict and persona lenses | CLI process through `GIVN_BIN` | e2e step file runs `givn instructions review` | yes |
| archive-change / screen-reference-promotion | yes | Consumer archives a visual change and the approved references are promoted | CLI process through `GIVN_BIN` | e2e step file runs `givn archive` | yes |
| migrate-visual-contract / visual-contract-migration | yes | Consumer completes a prepared visual migration change and canonical references are promoted | CLI process through `GIVN_BIN` | e2e step file runs the normal archive flow | yes |
| rebuild-in-working-tree / verify-rebuild-visuals | yes | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | CLI process through `GIVN_BIN` | e2e step file runs `givn check review` | yes |

## Visual Review

`design.md` records `Visual change: none` with reason "guidance, specification, and validation only; no rendered screen changes". The durable visual structure exists; no screen, state, or canonical reference changes and no rendered interface is introduced. No screenshot table or Persona visual review applies; `visual-approval` is optional and no approval receipt is required.

VISUAL-REVIEW: NOT APPLICABLE

## Retirements

N/A — this change retires no capability.

## Arc42 implementation conformance

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| 02 architecture-constraints: PNG-only references and SVG refusal | `docs/arc42/02-architecture-constraints.md` TC-57 | Yes | PNG-only contract and guidance | guidance and code tasks | paths/screens/review/archive/rebuild code and assets | match |
| 05 building-block-view: PNG header reader, no SVG parser | `docs/arc42/05-building-block-view.md` | Yes | image validation decision | core code task | `src/visual/image.rs` parse_png only | match |
| 06 runtime-view: review PNG headers; guidance PNG-only | `docs/arc42/06-runtime-view.md` | Yes | validation and guidance decisions | guidance tasks | review.rs and instruction assets | match |
| 08 crosscutting-concepts: PNG-only screen references | `docs/arc42/08-crosscutting-concepts.md` | Yes | contract and review decisions | guidance and code tasks | `docs/arc42/08` updated; code matches | match |
| 09 architecture-decisions: ADR-010 PNG-only amendment | `docs/arc42/adr/ADR-010-manifest-overlay.md`, register | Yes | AMEND_ADR decision | design/arc42 commit | ADR-010 amendment and register summary | match |
| 11 risks: SVG-reference migration risk | `docs/arc42/11-risks-and-technical-debt.md` R-146/R-147/R-148 | Yes | risk assessment | docs commit | risk row updated | match |
| 12 glossary: Screen reference names PNG image | `docs/glossary.md` | Yes | glossary wording | docs commit | glossary entry updated | match |
| 01, 03, 04, 07, 10 | remaining chapters | No, each with reason in `arc42.md` | no change | n/a | no goal, context, strategy, deployment, or quality change | match |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every Arc42 fact or architecture decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the built file, command, test, or observable result.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable Arc42 chapter and the change-level assessment.
- [x] No mismatch remains.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` defines `Screen reference` as the canonical rendered PNG image; `Screen capture size`, `Visual evidence`, and `Visual Design Contract` keep their existing meanings. The change introduces no new domain term, and the implementation, specs, and guidance use the same vocabulary. `docs/domain-model.md` has no structural boundary or relationship change, so it stays unchanged rather than receiving a no-op edit.

## Coverage

**Coverage result:** No measured archive receipt exists yet; the archive measures the committed candidate with `measure-coverage.sh` and `merge-coverages.sh`. Static inspection classifies the changed regions below from the delta and retained scenarios; the archive coverage receipt is authoritative.

## Coverage gap classification

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| `src/visual/paths.rs` canonical parsing and hint | changed | covered | delta malformed-path, TUI PNG, SVG refusal scenarios exercise both accept and refuse paths |
| `src/visual/image.rs` PNG header reader | changed | covered | existing PNG defect outline and new terminal PNG dimension scenario exercise signature, IHDR, and dimension branches |
| `src/visual/review.rs` evidence validation | changed | covered | terminal PNG mismatch, web SVG refusal, and existing pass/refusal outlines exercise validation paths; removed SVG branch is dead-code deletion |
| `src/visual/reference_steps.rs` target validation | changed | covered | TUI PNG reference step, malformed path outline, duplicate and missing-step scenarios cover target selection |
| `src/visual/archive.rs` promotion paths | changed | covered | TUI promotion scenario and existing promotion/removal/refusal scenarios cover `.png` targets |
| `src/visual/rebuild.rs` PNG evidence checks | changed | covered | retained rebuild visuals scenarios cover fresh/missing/invalid/matching comparisons |
| `src/visual/screens.rs` malformed reference refusal | changed | covered | screen-description malformed and SVG-extension refusal scenarios cover the messages |
| assets instructions/templates and docs | changed | not executable | guidance and template scenarios assert `.png` and absence of `<ext>`/`.svg`; docs reviewed in the arc42 table |

No dead code remains; no missing test coverage or external-input validation gap remains; no gap is excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "png-only-screen-references",
  "status": "passed",
  "head": "52a67b5856b6361da41c76fa64e3b49ec76e7c1e",
  "result": {"total": 26, "passed": 26, "failed": 0, "skipped": 0},
  "test_levels": {
    "non_e2e": {"status": "passed", "total": 26, "passed": 26, "failed": 0, "skipped": 0},
    "e2e": {"status": "passed", "total": 2, "passed": 2, "failed": 0, "skipped": 0}
  }
}
```

**Receipt status:** passed (26 non_e2e and 2 e2e scenarios, zero failed or skipped).

## Overlap dispositions

For every non-contradiction shape-match finding involving this change's delta, one row. Same-capability pairs are variants; cross-capability pairs are boundaries. The one contradiction-flagged shape advisory is a boundary and is not a merge candidate.

| Scenario A | Scenario B | Decision |
|---|---|---|
| A visual reference step with a malformed path is refused | A TUI visual reference step naming an SVG path is refused | variant |
| A visual reference step with a malformed path is refused | A screen reference using the SVG extension is refused | boundary |
| A visual reference step with a malformed path is refused | A web reference using the SVG extension is refused | boundary |
| A TUI visual reference step naming an SVG path is refused | A screen reference using the SVG extension is refused | boundary |
| A TUI visual reference step naming an SVG path is refused | A web reference using the SVG extension is refused | boundary |
| A screen description may not embed another screen's reference | A terminal screen reference PNG must match the terminal size | boundary |
| A screen reference using the SVG extension is refused | A web reference using the SVG extension is refused | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A TUI visual reference step names the canonical PNG path | boundary |
| Archive accepts a declared visual change with a required approved receipt | A TUI visual reference step names the canonical PNG path | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A TUI visual reference step names the canonical PNG path | boundary |
| Archive promotes a new canonical screen reference | Archive promotes a TUI screen reference | variant |
| Archive refuses a removed reference that is not a canonical path | A screen description may not embed another screen's reference | boundary |
| Archive refuses a removed reference that is not a canonical path | A terminal screen reference PNG must match the terminal size | boundary |
| Archive refuses a removed reference that does not exist | A screen description may not embed another screen's reference | boundary |
| Archive refuses a removed reference that does not exist | A terminal screen reference PNG must match the terminal size | boundary |
| Archive accepts a backend-only declared change without promotion | A TUI visual reference step names the canonical PNG path | boundary |
| Archive refuses a promotion whose reference is not embedded | A screen description may not embed another screen's reference | boundary |
| Archive refuses a promotion whose reference is not embedded | A terminal screen reference PNG must match the terminal size | boundary |
| Archive refuses a promoted screen reference with missing evidence | A screen description may not embed another screen's reference | boundary |
| Archive refuses a promoted screen reference with missing evidence | A terminal screen reference PNG must match the terminal size | boundary |
| The outline report is unavailable when the experiment is disabled | A screen description may not embed another screen's reference | boundary |
| The outline report is unavailable when the experiment is disabled | A terminal screen reference PNG must match the terminal size | boundary |
| The default rebuild setting activates enforcement while ise is effective | A screen description may not embed another screen's reference | boundary |
| The default rebuild setting activates enforcement while ise is effective | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web change is refused while docs/design is not retained in keep | A screen description may not embed another screen's reference | boundary |
| A declared web change is refused while docs/design is not retained in keep | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web change is accepted while docs/design is retained in keep | A TUI visual reference step names the canonical PNG path | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A screen description may not embed another screen's reference | boundary |
| A declared web change is refused while givn/ise.yaml is absent | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A screen description may not embed another screen's reference | boundary |
| A declared web change is refused while givn/ise.yaml is unreadable | A terminal screen reference PNG must match the terminal size | boundary |
| Id with spaces is rejected | A screen description may not embed another screen's reference | boundary |
| Id with spaces is rejected | A terminal screen reference PNG must match the terminal size | boundary |
| Id with non-ASCII letters is rejected | A screen description may not embed another screen's reference | boundary |
| Id with non-ASCII letters is rejected | A terminal screen reference PNG must match the terminal size | boundary |
| Id with a dot is rejected | A screen description may not embed another screen's reference | boundary |
| Id with a dot is rejected | A terminal screen reference PNG must match the terminal size | boundary |
| Id ending with a hyphen is rejected | A screen description may not embed another screen's reference | boundary |
| Id ending with a hyphen is rejected | A terminal screen reference PNG must match the terminal size | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A screen description may not embed another screen's reference | boundary |
| Id beginning with a hyphen passed after the argument separator is rejected by validation | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A screen description may not embed another screen's reference | boundary |
| A declared web or tui rebuild carries the Visual Design Contract | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web change omitting the Visual Design Contract is refused | A screen description may not embed another screen's reference | boundary |
| A declared web change omitting the Visual Design Contract is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web change declaring Interface none is refused | A screen description may not embed another screen's reference | boundary |
| A declared web change declaring Interface none is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A declared tui change naming a mismatched interface is refused | A visual reference step with a malformed path is refused | boundary |
| A declared tui change naming a mismatched interface is refused | A TUI visual reference step naming an SVG path is refused | boundary |
| A declared tui change naming a mismatched interface is refused | A screen reference using the SVG extension is refused | boundary |
| A declared tui change naming a mismatched interface is refused | A web reference using the SVG extension is refused | boundary |
| A declared visual change without a Screens line is refused | A screen description may not embed another screen's reference | boundary |
| A declared visual change without a Screens line is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web change without an Interface line is refused | A screen description may not embed another screen's reference | boundary |
| A declared web change without an Interface line is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web change with an unknown Interface value is refused | A screen description may not embed another screen's reference | boundary |
| A declared web change with an unknown Interface value is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A malformed Screens line is refused | A screen description may not embed another screen's reference | boundary |
| A malformed Screens line is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A trailing comma in a Screens line is accepted | A TUI visual reference step names the canonical PNG path | boundary |
| A backend-only declared change records Visual change none with a reason | A TUI visual reference step names the canonical PNG path | boundary |
| Visual change none without a reason is refused | A screen description may not embed another screen's reference | boundary |
| Visual change none without a reason is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A fresh declared web change establishes the visual contract structure | A TUI visual reference step names the canonical PNG path | boundary |
| An ISE rebuild never records Visual change none | A screen description may not embed another screen's reference | boundary |
| An ISE rebuild never records Visual change none | A terminal screen reference PNG must match the terminal size | boundary |
| A declared project refuses a legacy Visual Design Contract field | A visual reference step with a malformed path is refused | boundary |
| A declared project refuses a legacy Visual Design Contract field | A TUI visual reference step naming an SVG path is refused | boundary |
| A declared project refuses a legacy Visual Design Contract field | A screen reference using the SVG extension is refused | boundary |
| A declared project refuses a legacy Visual Design Contract field | A web reference using the SVG extension is refused | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A visual reference step with a malformed path is refused | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A TUI visual reference step naming an SVG path is refused | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A screen reference using the SVG extension is refused | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A web reference using the SVG extension is refused | boundary |
| A declared project refuses the legacy Interface terminal form | A visual reference step with a malformed path is refused | boundary |
| A declared project refuses the legacy Interface terminal form | A TUI visual reference step naming an SVG path is refused | boundary |
| A declared project refuses the legacy Interface terminal form | A screen reference using the SVG extension is refused | boundary |
| A declared project refuses the legacy Interface terminal form | A web reference using the SVG extension is refused | boundary |
| An undeclared project is refused by the design check | A visual reference step with a malformed path is refused | boundary |
| An undeclared project is refused by the design check | A TUI visual reference step naming an SVG path is refused | boundary |
| An undeclared project is refused by the design check | A screen reference using the SVG extension is refused | boundary |
| An undeclared project is refused by the design check | A web reference using the SVG extension is refused | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A visual reference step with a malformed path is refused | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A TUI visual reference step naming an SVG path is refused | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A screen reference using the SVG extension is refused | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A web reference using the SVG extension is refused | boundary |
| Consumer records a visual reference step and validates its canonical path | A TUI visual reference step names the canonical PNG path | variant |
| Two scenarios recording the same canonical path are refused | A screen description may not embed another screen's reference | boundary |
| Two scenarios recording the same canonical path are refused | A terminal screen reference PNG must match the terminal size | boundary |
| A visual reference step outside an @e2e scenario is refused | A screen description may not embed another screen's reference | boundary |
| A visual reference step outside an @e2e scenario is refused | A terminal screen reference PNG must match the terminal size | boundary |
| An affected screen state without a visual reference step is refused | A visual reference step with a malformed path is refused | variant |
| An affected screen state without a visual reference step is refused | A TUI visual reference step naming an SVG path is refused | variant |
| An affected screen state without a visual reference step is refused | A screen reference using the SVG extension is refused | boundary |
| An affected screen state without a visual reference step is refused | A web reference using the SVG extension is refused | boundary |
| An affected screen without a screen description is refused | A screen description may not embed another screen's reference | boundary |
| An affected screen without a screen description is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A TUI visual reference step names the canonical SVG path | A TUI visual reference step names the canonical PNG path | variant |
| Visual change none requires a visual reference step in the durable structure | A screen description may not embed another screen's reference | boundary |
| Visual change none requires a visual reference step in the durable structure | A terminal screen reference PNG must match the terminal size | boundary |
| A visual reference step naming a screen state absent from the design is refused | A visual reference step with a malformed path is refused | variant |
| A visual reference step naming a screen state absent from the design is refused | A TUI visual reference step naming an SVG path is refused | variant |
| A visual reference step naming a screen state absent from the design is refused | A screen reference using the SVG extension is refused | boundary |
| A visual reference step naming a screen state absent from the design is refused | A web reference using the SVG extension is refused | boundary |
| A fresh declared UI change without a visual reference step is refused | A screen description may not embed another screen's reference | boundary |
| A fresh declared UI change without a visual reference step is refused | A terminal screen reference PNG must match the terminal size | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A screen description may not embed another screen's reference | boundary |
| Consumer declares user interfaces and the visual contract gates become active | A terminal screen reference PNG must match the terminal size | boundary |
| A hybrid interface list activates both contracts | A screen description may not embed another screen's reference | boundary |
| A hybrid interface list activates both contracts | A terminal screen reference PNG must match the terminal size | boundary |
| The none declaration keeps the project exempt | A TUI visual reference step names the canonical PNG path | boundary |
| The cli declaration keeps the transcript contract | A TUI visual reference step names the canonical PNG path | boundary |
| A cli declaration passes check design with a cli contract | A TUI visual reference step names the canonical PNG path | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A TUI visual reference step names the canonical PNG path | boundary |
| A cli declaration without a visual contract passes review | A TUI visual reference step names the canonical PNG path | boundary |
| A cli change recording Visual change none passes review | A TUI visual reference step names the canonical PNG path | boundary |
| A cli change with an invalid contract is refused | A screen description may not embed another screen's reference | boundary |
| A cli change with an invalid contract is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A cli change without its transcript is refused | A screen description may not embed another screen's reference | boundary |
| A cli change without its transcript is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A cli change still requires the visual verdict | A screen description may not embed another screen's reference | boundary |
| A cli change still requires the visual verdict | A terminal screen reference PNG must match the terminal size | boundary |
| A cli change requires a confirmed Persona | A screen description may not embed another screen's reference | boundary |
| A cli change requires a confirmed Persona | A terminal screen reference PNG must match the terminal size | boundary |
| A hybrid cli change uses the transcript contract | A TUI visual reference step names the canonical PNG path | boundary |
| Consumer validates the screen description and embedded references | A TUI screen reference uses a PNG image | variant |
| A screen description missing a required section is refused | A visual reference step with a malformed path is refused | boundary |
| A screen description missing a required section is refused | A TUI visual reference step naming an SVG path is refused | boundary |
| A screen description missing a required section is refused | A screen reference using the SVG extension is refused | variant |
| A screen description missing a required section is refused | A web reference using the SVG extension is refused | boundary |
| A screen description with no embedded reference is refused | A screen description may not embed another screen's reference | variant |
| A screen description with no embedded reference is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A dead link in a screen description is refused | A screen description may not embed another screen's reference | variant |
| A dead link in a screen description is refused | A terminal screen reference PNG must match the terminal size | boundary |
| An unembedded canonical reference file is refused as an orphan | A screen description may not embed another screen's reference | variant |
| An unembedded canonical reference file is refused as an orphan | A terminal screen reference PNG must match the terminal size | boundary |
| A screen reference with a malformed file name is refused | A screen description may not embed another screen's reference | variant |
| A screen reference with a malformed file name is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web or tui project requires at least one screen description | A screen description may not embed another screen's reference | variant |
| A declared web or tui project requires at least one screen description | A terminal screen reference PNG must match the terminal size | boundary |
| A screen reference using an undeclared screen capture size is refused | A screen description may not embed another screen's reference | variant |
| A screen reference using an undeclared screen capture size is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A screen description with an unterminated reference link is refused | A screen description may not embed another screen's reference | variant |
| A screen description with an unterminated reference link is refused | A terminal screen reference PNG must match the terminal size | boundary |
| An extra file under docs/design is refused | A screen description may not embed another screen's reference | variant |
| An extra file under docs/design is refused | A terminal screen reference PNG must match the terminal size | boundary |
| Consumer validates the design system token set | A TUI screen reference uses a PNG image | boundary |
| A declared web or tui project requires a token file | A screen description may not embed another screen's reference | boundary |
| A declared web or tui project requires a token file | A terminal screen reference PNG must match the terminal size | boundary |
| A declared web or tui project requires a design system document | A screen description may not embed another screen's reference | boundary |
| A declared web or tui project requires a design system document | A terminal screen reference PNG must match the terminal size | boundary |
| A web token set must declare the default browser viewports | A visual reference step with a malformed path is refused | boundary |
| A web token set must declare the default browser viewports | A TUI visual reference step naming an SVG path is refused | boundary |
| A web token set must declare the default browser viewports | A screen reference using the SVG extension is refused | boundary |
| A web token set must declare the default browser viewports | A web reference using the SVG extension is refused | boundary |
| A tui token set must declare the default terminal sizes | A screen description may not embed another screen's reference | boundary |
| A tui token set must declare the default terminal sizes | A terminal screen reference PNG must match the terminal size | boundary |
| A declared none project requires no token file | A TUI screen reference uses a PNG image | boundary |
| A declared cli project requires no token file | A TUI screen reference uses a PNG image | boundary |
| A malformed permanent feature reports its path and fails the audit | A screen description may not embed another screen's reference | boundary |
| A malformed permanent feature reports its path and fails the audit | A terminal screen reference PNG must match the terminal size | boundary |
| Routing requires exactly one input | A screen description may not embed another screen's reference | boundary |
| Routing requires exactly one input | A terminal screen reference PNG must match the terminal size | boundary |
| givn addons disable when already disabled is idempotent | A TUI visual reference step names the canonical PNG path | boundary |
| givn addons enable errors when givn/ is not initialised | A screen description may not embed another screen's reference | boundary |
| givn addons enable errors when givn/ is not initialised | A terminal screen reference PNG must match the terminal size | boundary |
| givn addons disable errors when givn/ is not initialised | A screen description may not embed another screen's reference | boundary |
| givn addons disable errors when givn/ is not initialised | A terminal screen reference PNG must match the terminal size | boundary |
| Detail mode — unknown change errors | A screen description may not embed another screen's reference | boundary |
| Detail mode — unknown change errors | A terminal screen reference PNG must match the terminal size | boundary |
| Uninitialized project errors | A screen description may not embed another screen's reference | boundary |
| Uninitialized project errors | A terminal screen reference PNG must match the terminal size | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A TUI visual reference step names the canonical PNG path | boundary |
| Path traversal id is rejected by status | A screen description may not embed another screen's reference | boundary |
| Path traversal id is rejected by status | A terminal screen reference PNG must match the terminal size | boundary |
| Path traversal id is rejected by archive | A screen description may not embed another screen's reference | boundary |
| Path traversal id is rejected by archive | A terminal screen reference PNG must match the terminal size | boundary |
| Path traversal id is rejected by check | A screen description may not embed another screen's reference | boundary |
| Path traversal id is rejected by check | A terminal screen reference PNG must match the terminal size | boundary |
| Path traversal id is rejected by lint | A screen description may not embed another screen's reference | boundary |
| Path traversal id is rejected by lint | A terminal screen reference PNG must match the terminal size | boundary |
| Path traversal id is rejected by instructions | A screen description may not embed another screen's reference | boundary |
| Path traversal id is rejected by instructions | A terminal screen reference PNG must match the terminal size | boundary |
| The check passes on a complete README | A TUI visual reference step names the canonical PNG path | boundary |
| Missing impact decision refuses the review | A screen description may not embed another screen's reference | boundary |
| Missing impact decision refuses the review | A terminal screen reference PNG must match the terminal size | boundary |
| Updated impact decision passes the review | A TUI visual reference step names the canonical PNG path | boundary |
| A disabled addon needs no impact decision | A TUI visual reference step names the canonical PNG path | boundary |
| A recorded impact decision passes the review | A TUI visual reference step names the canonical PNG path | boundary |
| The command help omits Ise while the project disables the addon | A screen description may not embed another screen's reference | boundary |
| The command help omits Ise while the project disables the addon | A terminal screen reference PNG must match the terminal size | boundary |
| A retained screen description changed during the rebuild is reported | A screen description may not embed another screen's reference | boundary |
| A retained screen description changed during the rebuild is reported | A terminal screen reference PNG must match the terminal size | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A screen description may not embed another screen's reference | boundary |
| A retained canonical screen reference missing during the rebuild is reported | A terminal screen reference PNG must match the terminal size | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A screen description may not embed another screen's reference | boundary |
| A pure rebuild with Behavior change none still requires every canonical reference | A terminal screen reference PNG must match the terminal size | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A screen description may not embed another screen's reference | boundary |
| An extra fresh rebuild reference with no canonical target is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A screen description may not embed another screen's reference | boundary |
| A fresh rebuild reference with invalid dimensions is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A screen description may not embed another screen's reference | boundary |
| A differing rebuild reference requires a Rebuild finding outcome | A terminal screen reference PNG must match the terminal size | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A TUI visual reference step names the canonical PNG path | boundary |
| A rebuild with no fresh evidence is refused | A screen description may not embed another screen's reference | boundary |
| A rebuild with no fresh evidence is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A rebuild with an empty fresh evidence file is refused | A screen description may not embed another screen's reference | boundary |
| A rebuild with an empty fresh evidence file is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A rebuild with invalid image evidence is refused | A screen description may not embed another screen's reference | boundary |
| A rebuild with invalid image evidence is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A rebuild with a malformed extra evidence file is refused | A screen description may not embed another screen's reference | boundary |
| A rebuild with a malformed extra evidence file is refused | A terminal screen reference PNG must match the terminal size | boundary |
| An extra rebuild reference step with no canonical target is refused | A screen description may not embed another screen's reference | boundary |
| An extra rebuild reference step with no canonical target is refused | A terminal screen reference PNG must match the terminal size | boundary |
| An unrecognized Rebuild finding outcome is refused | A screen description may not embed another screen's reference | boundary |
| An unrecognized Rebuild finding outcome is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A screen description may not embed another screen's reference | boundary |
| A required approval policy refuses an adopted rebuild review without a receipt | A terminal screen reference PNG must match the terminal size | boundary |
| An approved adopted rebuild passes review when approval is required | A TUI visual reference step names the canonical PNG path | boundary |
| Integrity hook fails on placeholder commit hash | A visual reference step with a malformed path is refused | boundary |
| Integrity hook fails on placeholder commit hash | A TUI visual reference step naming an SVG path is refused | boundary |
| Integrity hook fails on placeholder commit hash | A screen reference using the SVG extension is refused | boundary |
| Integrity hook fails on placeholder commit hash | A web reference using the SVG extension is refused | boundary |
| Integrity hook fails on missing step-definition file | A visual reference step with a malformed path is refused | boundary |
| Integrity hook fails on missing step-definition file | A TUI visual reference step naming an SVG path is refused | boundary |
| Integrity hook fails on missing step-definition file | A screen reference using the SVG extension is refused | boundary |
| Integrity hook fails on missing step-definition file | A web reference using the SVG extension is refused | boundary |
| Integrity hook fails on empty step-definition file | A visual reference step with a malformed path is refused | boundary |
| Integrity hook fails on empty step-definition file | A TUI visual reference step naming an SVG path is refused | boundary |
| Integrity hook fails on empty step-definition file | A screen reference using the SVG extension is refused | boundary |
| Integrity hook fails on empty step-definition file | A web reference using the SVG extension is refused | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A screen description may not embed another screen's reference | boundary |
| Integrity hook fails on Step Definitions section that is not a table | A terminal screen reference PNG must match the terminal size | boundary |
| Integrity hook passes when arc42 is disabled | A TUI visual reference step names the canonical PNG path | boundary |
| Integrity hook fails on unedited arc42 chapter | A visual reference step with a malformed path is refused | boundary |
| Integrity hook fails on unedited arc42 chapter | A TUI visual reference step naming an SVG path is refused | boundary |
| Integrity hook fails on unedited arc42 chapter | A screen reference using the SVG extension is refused | boundary |
| Integrity hook fails on unedited arc42 chapter | A web reference using the SVG extension is refused | boundary |
| Integrity hook passes on edited arc42 chapter | A TUI visual reference step names the canonical PNG path | boundary |
| Review refuses a change whose delta fails the lint gate | A screen description may not embed another screen's reference | boundary |
| Review refuses a change whose delta fails the lint gate | A terminal screen reference PNG must match the terminal size | boundary |
| Archive refuses a change without a signed design-review | A visual reference step with a malformed path is refused | boundary |
| Archive refuses a change without a signed design-review | A TUI visual reference step naming an SVG path is refused | boundary |
| Archive refuses a change without a signed design-review | A screen reference using the SVG extension is refused | boundary |
| Archive refuses a change without a signed design-review | A web reference using the SVG extension is refused | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A screen description may not embed another screen's reference | boundary |
| Archive blocked when delta spec has non-removed @wip scenario | A terminal screen reference PNG must match the terminal size | boundary |
| Check tasks blocked when delta spec has @wip | A screen description may not embed another screen's reference | boundary |
| Check tasks blocked when delta spec has @wip | A terminal screen reference PNG must match the terminal size | boundary |
| A recorded self-review is accepted | A TUI visual reference step names the canonical PNG path | boundary |
| An independent review by a different context is accepted | A TUI visual reference step names the canonical PNG path | boundary |
| A self-review cannot satisfy a recorded independent request | A visual reference step with a malformed path is refused | boundary |
| A self-review cannot satisfy a recorded independent request | A TUI visual reference step naming an SVG path is refused | boundary |
| A self-review cannot satisfy a recorded independent request | A screen reference using the SVG extension is refused | boundary |
| A self-review cannot satisfy a recorded independent request | A web reference using the SVG extension is refused | boundary |
| Review rejects add-on configuration drift | A visual reference step with a malformed path is refused | boundary |
| Review rejects add-on configuration drift | A TUI visual reference step naming an SVG path is refused | boundary |
| Review rejects add-on configuration drift | A screen reference using the SVG extension is refused | boundary |
| Review rejects add-on configuration drift | A web reference using the SVG extension is refused | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A TUI visual reference step names the canonical PNG path | boundary |
| Check design refuses an enforced change without a rebuild decision | A visual reference step with a malformed path is refused | boundary |
| Check design refuses an enforced change without a rebuild decision | A TUI visual reference step naming an SVG path is refused | boundary |
| Check design refuses an enforced change without a rebuild decision | A screen reference using the SVG extension is refused | boundary |
| Check design refuses an enforced change without a rebuild decision | A web reference using the SVG extension is refused | boundary |
| Check design refuses a rebuild without a rebuild execution value | A screen description may not embed another screen's reference | boundary |
| Check design refuses a rebuild without a rebuild execution value | A terminal screen reference PNG must match the terminal size | boundary |
| Check design refuses a skip with an empty reason | A screen description may not embed another screen's reference | boundary |
| Check design refuses a skip with an empty reason | A terminal screen reference PNG must match the terminal size | boundary |
| Check design refuses a skip when the replaceable source is empty | A screen description may not embed another screen's reference | boundary |
| Check design refuses a skip when the replaceable source is empty | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses targeted evidence without a matching command | A screen description may not embed another screen's reference | boundary |
| Check review refuses targeted evidence without a matching command | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a session record from another change | A screen description may not embed another screen's reference | boundary |
| Check review refuses a session record from another change | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a subagent record from another change | A screen description may not embed another screen's reference | boundary |
| Check review refuses a subagent record from another change | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a name-only session record | A screen description may not embed another screen's reference | boundary |
| Check review refuses a name-only session record | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses check evidence with different declared targets | A screen description may not embed another screen's reference | boundary |
| Check review refuses check evidence with different declared targets | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A screen description may not embed another screen's reference | boundary |
| Check review refuses check evidence with empty declared targets against a non-empty clean | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a rebuild without clean evidence | A screen description may not embed another screen's reference | boundary |
| Check review refuses a rebuild without clean evidence | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a rebuild without check evidence | A screen description may not embed another screen's reference | boundary |
| Check review refuses a rebuild without check evidence | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a skip without the reviewed confirmation | A screen description may not embed another screen's reference | boundary |
| Check review refuses a skip without the reviewed confirmation | A terminal screen reference PNG must match the terminal size | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A screen description may not embed another screen's reference | boundary |
| Check review requires fresh-context proof when fresh_subagent is true | A terminal screen reference PNG must match the terminal size | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A TUI visual reference step names the canonical PNG path | boundary |
| Check design refuses a repeated decision line | A screen description may not embed another screen's reference | boundary |
| Check design refuses a repeated decision line | A terminal screen reference PNG must match the terminal size | boundary |
| Check design refuses a target outside the project | A visual reference step with a malformed path is refused | boundary |
| Check design refuses a target outside the project | A TUI visual reference step naming an SVG path is refused | boundary |
| Check design refuses a target outside the project | A screen reference using the SVG extension is refused | boundary |
| Check design refuses a target outside the project | A web reference using the SVG extension is refused | boundary |
| Check review refuses a change without the enforced decision | A screen description may not embed another screen's reference | boundary |
| Check review refuses a change without the enforced decision | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a skip confirmed only in review | A screen description may not embed another screen's reference | boundary |
| Check review refuses a skip confirmed only in review | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a skip confirmed only in design-review | A screen description may not embed another screen's reference | boundary |
| Check review refuses a skip confirmed only in design-review | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a mismatched skip reason | A screen description may not embed another screen's reference | boundary |
| Check review refuses a mismatched skip reason | A terminal screen reference PNG must match the terminal size | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A TUI visual reference step names the canonical PNG path | boundary |
| Check review refuses a dry-run clean | A screen description may not embed another screen's reference | boundary |
| Check review refuses a dry-run clean | A terminal screen reference PNG must match the terminal size | boundary |
| Check review accepts a whole-system clean for a component rebuild | A TUI visual reference step names the canonical PNG path | boundary |
| Check review refuses a check before the clean | A screen description may not embed another screen's reference | boundary |
| Check review refuses a check before the clean | A terminal screen reference PNG must match the terminal size | boundary |
| Check design refuses a rebuild without targets | A screen description may not embed another screen's reference | boundary |
| Check design refuses a rebuild without targets | A terminal screen reference PNG must match the terminal size | boundary |
| Check design refuses repeated target and execution lines | A screen description may not embed another screen's reference | boundary |
| Check design refuses repeated target and execution lines | A terminal screen reference PNG must match the terminal size | boundary |
| Check review accepts a truncated command label with structured evidence | A TUI visual reference step names the canonical PNG path | boundary |
| Check review refuses a clean with no removed files | A screen description may not embed another screen's reference | boundary |
| Check review refuses a clean with no removed files | A terminal screen reference PNG must match the terminal size | boundary |
| Check design refuses repeated skip reason lines | A screen description may not embed another screen's reference | boundary |
| Check design refuses repeated skip reason lines | A terminal screen reference PNG must match the terminal size | boundary |
| Check review refuses a failed check command | A screen description may not embed another screen's reference | boundary |
| Check review refuses a failed check command | A terminal screen reference PNG must match the terminal size | boundary |
| Independent review accepts a reviewer context matching the author | A TUI visual reference step names the canonical PNG path | boundary |
| Design review and final review may record different reviewer contexts | A TUI visual reference step names the canonical PNG path | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A TUI visual reference step names the canonical PNG path | boundary |
| A design review recording self-review while the final review records independent is refused | A screen description may not embed another screen's reference | boundary |
| A design review recording self-review while the final review records independent is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A design review recording independent while the final review records self-review is refused | A screen description may not embed another screen's reference | boundary |
| A design review recording independent while the final review records self-review is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A self-review proposal refuses an independent final review | A screen description may not embed another screen's reference | boundary |
| A self-review proposal refuses an independent final review | A terminal screen reference PNG must match the terminal size | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A screen description may not embed another screen's reference | boundary |
| A legacy proposal refuses an independent final review with a self-review design review | A terminal screen reference PNG must match the terminal size | boundary |
| A spaced and mixed-case self-review spelling is accepted | A TUI visual reference step names the canonical PNG path | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A TUI visual reference step names the canonical PNG path | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A visual reference step with a malformed path is refused | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A TUI visual reference step naming an SVG path is refused | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A screen reference using the SVG extension is refused | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A web reference using the SVG extension is refused | boundary |
| Review passes when a shape match exists only between permanent scenarios | A TUI visual reference step names the canonical PNG path | boundary |
| A modified delta matching its merge target in the same capability is allowed | A TUI visual reference step names the canonical PNG path | boundary |
| A removed delta referencing its target by title is allowed | A TUI visual reference step names the canonical PNG path | boundary |
| The default scope excludes the archive tree | A TUI visual reference step names the canonical PNG path | boundary |
| givn check with known artifact proceeds to run hooks | A TUI visual reference step names the canonical PNG path | boundary |
| A mid-change edit cannot disable a required approval policy | A screen description may not embed another screen's reference | boundary |
| A mid-change edit cannot disable a required approval policy | A terminal screen reference PNG must match the terminal size | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A TUI visual reference step names the canonical PNG path | boundary |
| The approval policy is core configuration and works without the ISE addon | A screen description may not embed another screen's reference | boundary |
| The approval policy is core configuration and works without the ISE addon | A terminal screen reference PNG must match the terminal size | boundary |
| The visual approval policy is refused in givn/ise.yaml | A screen description may not embed another screen's reference | boundary |
| The visual approval policy is refused in givn/ise.yaml | A terminal screen reference PNG must match the terminal size | boundary |
| A backend-only declared change cannot request visual approval | A screen description may not embed another screen's reference | boundary |
| A backend-only declared change cannot request visual approval | A terminal screen reference PNG must match the terminal size | boundary |
| A legacy project cannot request visual approval | A screen description may not embed another screen's reference | boundary |
| A legacy project cannot request visual approval | A terminal screen reference PNG must match the terminal size | boundary |
| A declared non-visual project cannot request visual approval | A screen description may not embed another screen's reference | boundary |
| A declared non-visual project cannot request visual approval | A terminal screen reference PNG must match the terminal size | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A TUI visual reference step names the canonical PNG path | boundary |
| Non-approved inputs do not invalidate the approval receipt | A TUI visual reference step names the canonical PNG path | boundary |
| A legacy project cannot record a visual approval decision | A visual reference step with a malformed path is refused | boundary |
| A legacy project cannot record a visual approval decision | A TUI visual reference step naming an SVG path is refused | boundary |
| A legacy project cannot record a visual approval decision | A screen reference using the SVG extension is refused | boundary |
| A legacy project cannot record a visual approval decision | A web reference using the SVG extension is refused | boundary |
| A removed reference listed in the change must be a canonical existing reference | A screen description may not embed another screen's reference | boundary |
| A removed reference listed in the change must be a canonical existing reference | A terminal screen reference PNG must match the terminal size | boundary |
| An unlisted removed canonical reference is refused as an orphan | A screen description may not embed another screen's reference | boundary |
| An unlisted removed canonical reference is refused as an orphan | A terminal screen reference PNG must match the terminal size | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A screen description may not embed another screen's reference | boundary |
| Change-scoped lint refuses a removed reference that is still embedded | A terminal screen reference PNG must match the terminal size | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A screen description may not embed another screen's reference | boundary |
| Change-scoped lint refuses a removed reference that is not canonical | A terminal screen reference PNG must match the terminal size | boundary |
| A declared visual change with complete screen references passes review | A TUI visual reference step names the canonical PNG path | boundary |
| A declared visual change with missing screen reference evidence is refused | A visual reference step with a malformed path is refused | boundary |
| A declared visual change with missing screen reference evidence is refused | A TUI visual reference step naming an SVG path is refused | boundary |
| A declared visual change with missing screen reference evidence is refused | A screen reference using the SVG extension is refused | boundary |
| A declared visual change with missing screen reference evidence is refused | A web reference using the SVG extension is refused | variant |
| An empty screen reference evidence file is refused | A screen description may not embed another screen's reference | boundary |
| An empty screen reference evidence file is refused | A terminal screen reference PNG must match the terminal size | variant |
| Screen reference evidence with an invalid image header is refused | A screen description may not embed another screen's reference | boundary |
| Screen reference evidence with an invalid image header is refused | A terminal screen reference PNG must match the terminal size | variant |
| Screen reference evidence with mismatched dimensions is refused | A screen description may not embed another screen's reference | boundary |
| Screen reference evidence with mismatched dimensions is refused | A terminal screen reference PNG must match the terminal size | variant |
| A terminal screen reference SVG must match the terminal size | A screen description may not embed another screen's reference | boundary |
| A terminal screen reference SVG must match the terminal size | A terminal screen reference PNG must match the terminal size | variant |
| A declared project change still requires the visual verdict | A screen description may not embed another screen's reference | boundary |
| A declared project change still requires the visual verdict | A terminal screen reference PNG must match the terminal size | variant |
| An unverified visual verdict cannot pass a declared visual change | A screen description may not embed another screen's reference | boundary |
| An unverified visual verdict cannot pass a declared visual change | A terminal screen reference PNG must match the terminal size | variant |
| A declared visual change requires a confirmed Persona | A screen description may not embed another screen's reference | boundary |
| A declared visual change requires a confirmed Persona | A terminal screen reference PNG must match the terminal size | variant |
| A backend-only declared change passes review without visual evidence | A TUI visual reference step names the canonical PNG path | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A screen description may not embed another screen's reference | boundary |
| A declared visual change omitting the Visual Design Contract fails review | A terminal screen reference PNG must match the terminal size | variant |
| A declared visual change without a design document fails review | A screen description may not embed another screen's reference | boundary |
| A declared visual change without a design document fails review | A terminal screen reference PNG must match the terminal size | variant |
| A review carrying both visual verdicts is refused | A screen description may not embed another screen's reference | boundary |
| A review carrying both visual verdicts is refused | A terminal screen reference PNG must match the terminal size | variant |
| An unknown persona disposition is refused | A screen description may not embed another screen's reference | boundary |
| An unknown persona disposition is refused | A terminal screen reference PNG must match the terminal size | variant |
| A web reference using the SVG extension is refused | A screen description may not embed another screen's reference | boundary |
| A web reference using the SVG extension is refused | A terminal screen reference PNG must match the terminal size | variant |
| A removed reference that is still embedded is refused | A screen description may not embed another screen's reference | boundary |
| A removed reference that is still embedded is refused | A terminal screen reference PNG must match the terminal size | variant |
| A screen reference image with invalid PNG content is refused | A screen description may not embed another screen's reference | boundary |
| A screen reference image with invalid PNG content is refused | A terminal screen reference PNG must match the terminal size | variant |
| A terminal screen reference image with invalid SVG content is refused | A screen description may not embed another screen's reference | boundary |
| A terminal screen reference image with invalid SVG content is refused | A terminal screen reference PNG must match the terminal size | variant |
| A declared visual change without an Interface line fails review | A screen description may not embed another screen's reference | boundary |
| A declared visual change without an Interface line fails review | A terminal screen reference PNG must match the terminal size | variant |
| A duplicate reference step is refused at review | A screen description may not embed another screen's reference | boundary |
| A duplicate reference step is refused at review | A terminal screen reference PNG must match the terminal size | variant |
| A required approval policy refuses review with only an agent PASS | A visual reference step with a malformed path is refused | boundary |
| A required approval policy refuses review with only an agent PASS | A TUI visual reference step naming an SVG path is refused | boundary |
| A required approval policy refuses review with only an agent PASS | A screen reference using the SVG extension is refused | boundary |
| A required approval policy refuses review with only an agent PASS | A web reference using the SVG extension is refused | variant |
| A declared visual change with an approved receipt passes review when required | A TUI visual reference step names the canonical PNG path | boundary |
| A rejected approval receipt refuses review | A screen description may not embed another screen's reference | boundary |
| A rejected approval receipt refuses review | A terminal screen reference PNG must match the terminal size | variant |
| A stale approval receipt refuses review after a visual contract Markdown file changes | A screen description may not embed another screen's reference | boundary |
| A stale approval receipt refuses review after a visual contract Markdown file changes | A terminal screen reference PNG must match the terminal size | variant |
| An approval receipt with an unsupported digest version is refused | A screen description may not embed another screen's reference | boundary |
| An approval receipt with an unsupported digest version is refused | A terminal screen reference PNG must match the terminal size | variant |
| A malformed approval receipt refuses review | A screen description may not embed another screen's reference | boundary |
| A malformed approval receipt refuses review | A terminal screen reference PNG must match the terminal size | variant |
| An approval receipt with an unsupported or mismatched field is refused | A screen description may not embed another screen's reference | boundary |
| An approval receipt with an unsupported or mismatched field is refused | A terminal screen reference PNG must match the terminal size | variant |
| An unreadable approval receipt refuses review | A screen description may not embed another screen's reference | boundary |
| An unreadable approval receipt refuses review | A terminal screen reference PNG must match the terminal size | variant |
| A project without the visual approval policy key requires no approval receipt | A TUI visual reference step names the canonical PNG path | boundary |
| An explicit optional approval policy requires no approval receipt | A TUI visual reference step names the canonical PNG path | boundary |
| A backend-only declared change requires no approval receipt under a required policy | A TUI visual reference step names the canonical PNG path | boundary |
| A declared none project passes review under a required approval policy | A TUI visual reference step names the canonical PNG path | boundary |
| A declared cli change passes review under a required approval policy | A TUI visual reference step names the canonical PNG path | boundary |
| An undeclared project is refused by the review gate | A visual reference step with a malformed path is refused | boundary |
| An undeclared project is refused by the review gate | A TUI visual reference step naming an SVG path is refused | boundary |
| An undeclared project is refused by the review gate | A screen reference using the SVG extension is refused | boundary |
| An undeclared project is refused by the review gate | A web reference using the SVG extension is refused | variant |
| A legacy project is refused by review under a required approval policy | A visual reference step with a malformed path is refused | boundary |
| A legacy project is refused by review under a required approval policy | A TUI visual reference step naming an SVG path is refused | boundary |
| A legacy project is refused by review under a required approval policy | A screen reference using the SVG extension is refused | boundary |
| A legacy project is refused by review under a required approval policy | A web reference using the SVG extension is refused | variant |

### Contradiction-flagged shape advisories

| Scenario A | Scenario B | Decision |
|---|---|---|
| A CLI product forwards the product's exit code | A TUI visual reference step names the canonical PNG path | boundary |

## Split-or-keep

| Scenario | Decision | Reason |
|---|---|---|
| Declared project design guidance shows only the declared visual contract form | keep | One guidance surface check (`.png` paths, no `<ext>`/`.svg`, declared form) would be fragmented by splitting. |
| Declared project step and review guidance shows only the declared layout | keep | One pair of served guidance surfaces verifies the same PNG-only layout and review contract; splitting would lose the combined guidance check. |
| Design and step guidance names the canonical path and evidence location | keep | One new feature instruction pair (design and steps) asserts the canonical and evidence `.png` paths; splitting would duplicate the same rule. |

## Removed and added scenario pairs

| Removed scenario | New scenario | Relation |
|---|---|---|
| A TUI visual reference step names the canonical SVG path | A TUI visual reference step names the canonical PNG path | supersedes |
| A terminal screen reference SVG must match the terminal size | A terminal screen reference PNG must match the terminal size | supersedes |
| A terminal screen reference image with invalid SVG content is refused | no replacement | obsolete: SVG content is no longer parsed; invalid PNG content remains covered by the permanent web outline |

## README impact decision

README-IMPACT: none

README describes the visual contract and upgrade workflow but does not state a Screen reference format. The detailed PNG-only contract is documented in `docs/reference.md` and the served instruction assets; the README sections need no edit.

## Sign-off

- [x] Implementation evidence check clean: no empty step bodies, all 19 scenario revisions carry implementation or regression tests, all promised Components exist, strict mode is proven, no downgraded `@e2e` scenarios, and no parallel E2E implementation exists.
- [x] Scenario execution evidence recorded per scope in the change verification receipt (`non_e2e` 26/26, `e2e` 2/2, zero failed or skipped).
- [x] Every coverage region is classified and resolved or justified; no dead code remains; archive re-measures the merged candidate.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] Local run command starts the CLI cleanly; no external stack or digital twin exists.
- [x] The exact file(s) `verify.e2e_command` invokes were identified and searched for parallel implementations; the `e2e/` package is the only implementation.
- [x] `non_e2e` excludes `@e2e` and `e2e` selects only `@e2e`; both receive the same `GIVN_FEATURES` path and report zero failures/skips.
- [x] Implementation matches `design.md` (including the EffectiveGuidance row); no substantive deviation exists.
- [x] Interaction coverage verified: every touched inventory entry maps to a design row, existing `@e2e` scenario, and real CLI driving mechanism.
- [x] `design.md` internal primitives list accurately matches the implemented types and functions.
- [x] arc42 slug mapping verified: every affected chapter in `arc42.md` maps to a real `docs/arc42/<slug>.md` file.
- [x] No finding is excused outside the three coverage buckets.

REVIEW: PASS
