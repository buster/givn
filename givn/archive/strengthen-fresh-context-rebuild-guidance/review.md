# Review: strengthen-fresh-context-rebuild-guidance

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Implementation evidence check

### 0. `@e2e` tag integrity

No `@e2e` tag is added or removed. `grep -rn "@e2e" givn/changes/strengthen-fresh-context-rebuild-guidance/specs/` returns no match, and `givn check review` reports `net delta: 7 added, 0 modified, 0 removed`.

### 1. Empty or trivial step bodies

0 fabricated step bodies found across the 4 step files. The only `=> {}` occurrence in the touched files is the pre-existing duplicate-skip match arm in `serve_extended_rules_steps.rs`, unchanged here.

### 2. Scenario commit evidence

| Batch | Revision | Production or regression content |
|---|---|---|
| `rebuild-sequence-step` | `6ccfd38b` | `assets/instructions/ise.md` (new step 3 and renumbering), `src/cli/instructions.rs` (new constant), two step files |
| `rebuild-execution-record` | `e493b292` | `assets/instructions/design.md`, `design-review.md`, `review.md`, `tasks.md`, `givn/specs/fragments/fragment.md`, two step files |
| `documentation` | `09bd9625` | `docs/ise.md`, `docs/reference.md` |

Every checked scenario records `COMMIT: <hash> -- Batch: <name>`; every cited revision touches instruction assets or test code.

### 3. Declared Components exist

| Component interface | Implementing Component | Present | Consumers use only the interface |
|---|---|---|---|
| `ConfiguredGuidanceRenderer` | `configured_guidance_section`, `with_configured_guidance`, `FRESH_SUBAGENT_GUIDANCE` in `src/cli/instructions.rs` | yes | yes |
| `RebuildGuidance` | `assets/instructions/ise.md`, `design.md`, `design-review.md`, `review.md`, `tasks.md` | yes | yes |

No new call surface and no consumer imports an implementation type.

### 4. Strict-mode proof

Present in `tasks.md`: probe under `/tmp/opencode/strict-mode-probe/`, `Step doesn't match any function`, exit 100, baseline restored at `1085 passed`.

### 5. `@e2e` Then-step assertions

No delta `@e2e` scenario exists. The four touched capabilities keep their existing smoke scenarios.

### 6. Browser-UI step definitions

Not applicable: `Interface: terminal`.

### 7. `verify.e2e_command` and parallel implementations

`./run-tests.sh --e2e` runs `e2e/Cargo.toml` target `e2e_runner`. No second `@e2e` implementation exists.

### 8. `@e2e` inventory scope

No new inventory entry; the delta scenarios are text variants of already covered actions.

### 9. Two test levels and the receipt

Receipt: `non_e2e` passed, 7 total, 0 failed, 0 skipped; `e2e` not applicable for the delta. The full project `@e2e` suite ran at 122 scenarios passed.

### 10. Design match

Implementation matches `design.md`: the step text and renumbering in `ise.md`, the exact replacement constant, the conditional `Rebuild execution` paragraph in `design.md`, the two findings, the tasks rule, and the fragment obligation. No technical adjustment was needed.

### 11. Interaction coverage

| Inventory entry | Design matrix row | `@e2e` scenario | Driving mechanism present |
|---|---|---|---|
| `ise-rebuild-decision`: read the design guidance for a rebuilding change | yes | The design guidance requires one Ise rebuild decision for a rebuilding change | yes: `givn instructions design --change <id>` |
| `prose-consolidation`: request canonical E2E guidance | yes | Canonical E2E policy is emitted by specs instructions | yes: `givn instructions specs --change <id>` |
| `serve-extended-rules`: request effective instructions by id | yes | An agent receives the extended instruction through the Givn CLI | yes: `givn instructions <id>` text and `--json` |
| `instruction-integrity`: resolve an instruction and expose the machine contract | yes | An agent requests machine-readable artifact guidance | yes: `givn instructions specs --json` |

No row without an entry and no entry without a row.

### 12. Findings

None.

## Architecture conformance

`ConfiguredGuidanceRenderer` keeps one responsibility (render the configured section) and `RebuildGuidance` owns the execution rule in the instruction assets. Dependency direction is consumer to served text; no module imports another module's internals. No adapter or composition-root change.

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| The served guidance names the handover and the fallback | `06` 6.3 | Yes | `Decides D2` | `rebuild-sequence-step` | `FRESH_SUBAGENT_GUIDANCE`, `ise.md` | yes |
| A fresh-context requirement makes `Rebuild execution` operative | `08` 8.2 | Yes | `Decides D1` | `rebuild-execution-record` | `design.md`, `design-review.md`, `review.md`, `tasks.md` | yes |
| The value is not an axis and no gate reads it | `08`, `02` | Yes | `Decides D1` | both batches | no check reader added | yes |
| The claim is self-reported | `11` R-176 | Yes | `External Boundary Cases` | `rebuild-execution-record` | review finding only, no verification | yes |
| `Rebuild execution` is a glossary term | `docs/glossary.md` | Yes | Use-Case Traceability | `documentation` | glossary entry committed in `1d2c4a2` | yes |

Every row carries an explicit Yes or No with a reason. Chapters 06, 08, 11, and 12 were opened and carry current content. No ASCII art.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`Rebuild execution` is defined in `docs/glossary.md` with genus and differentia, the contrast against `Ise rebuild decision`, a concrete sentence, spec wording, `Code symbol: none`, and anti-terms. The assets, specs, design, and user docs use it consistently. The six existing `ise` obligations keep their wording.

Structural impact: none. The value is recorded inside the existing `Change` aggregate; no aggregate, boundary, or relationship changes.

## Coverage

Overall line rate 0.852; `src/cli/instructions.rs` 0.758.

| Bucket | Result |
|---|---|
| Dead code | None. The constant has three callers; the asset text is served. |
| Missing test coverage | None found. The step, the exclusions, the fallback, the record requirement, both findings, and the fragment obligation each have a scenario. |
| Legitimately hard to test | The self-reported nature of `Rebuild execution` is not a test gap: no command can observe a harness's context. The mitigation is the recorded value plus the review findings, and R-176 records it. |

The project's coverage command produces line coverage with a zero branch rate because branch instrumentation is unstable in the pinned toolchain. Pre-existing limitation; no instrumentation was removed.

## E2E coverage

CLI text surface; the opposite classification fails because nothing renders a page. No delta `@e2e` scenario is required because the change adds text behind existing instruction requests.

## Use-case and Persona conformance

`create-change` and `obtain-effective-guidance` keep their goals, rules, capability ownership, and inventories. The `create-change` rule that the decision adds no mandatory design field is amended with the single conditional exception. Scope rejection criteria do not apply.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Reads the rebuild sequence, records the execution value. | `prose-consolidation` and `ise-rebuild-decision` scenarios. |
| `agent--technical-role` | Follows the served guidance and starts the fresh context. | `serve-extended-rules` and `instruction-integrity` scenarios. |
| `givn-maintainer--owner` | Maintains the assets and the constant. | design-review and review finding scenarios. |

PERSONAS: developer--primary-user

## Visual review

Interface: terminal. The change adds one numbered step, one design paragraph, one bullet in each of design-review and review, one tasks rule, and a longer runtime paragraph. No delta `@e2e` scenario exists, so no transcript is required; the review read `cargo run -- instructions ise`, `design`, and `tasks` and confirmed each block is readable, names no internal identifier in user-facing prose, and duplicates no content.

VISUAL-REVIEW: PASS

## Deterministic gate classifications

### Overlap dispositions

| Finding pair | Classification |
|---|---|
| 116 `subject` advisories across the permanent corpus and the delta | boundary: unrelated rules sharing generic step text such as `the command exits 0` and `Given a Givn project with the ise addon enabled`; no assertion, Given path, or observable state coincides |

No `shape` finding involves this delta.

### Split-or-keep

`givn lint --change strengthen-fresh-context-rebuild-guidance` reports no long-scenario finding, so no split-or-keep decision applies.

## README impact decision

README-IMPACT: none

The change alters served instruction text and adds user documentation in `docs/ise.md` and `docs/reference.md`. The README states no guidance rule and no command or flag, so it contains no fact this change falsifies.

## Sign-off checklist

- Implementation evidence check clean: components exist, strict-mode proof present, no empty step bodies.
- Scenario evidence: `non_e2e` 7 total, 0 failed, 0 skipped; `e2e` not applicable for the delta, full project suite 122 passed.
- Every coverage gap classified; the one untestable claim is justified and risk-recorded.
- No `@wip` remains in the delta; no implementation detail in the specs.
- Canonical E2E policy read; one smoke per action retained.
- `verify.e2e_command` target read; no parallel implementation.
- Design match confirmed; no adjustment needed.
- Interaction coverage maps every entry to a matrix row, smoke scenario, and mechanism.
- Local run command `cargo run -- instructions ise` starts the CLI with no services or digital twins.
- No finding was excused outside the three buckets.

REVIEW: PASS
