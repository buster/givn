# Review: tui-cell-pixel-sizes

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Revision and preflight

- Pre-archive HEAD reviewed: `33b35edf62378d0b1b9d8ead183dcbc724169bc5` (implementation commits `44e7cb7f5eeec64b708182f4a461c252dfb00617` and `cb05999cd341fad0ad33e7daf68c8dbb049e06d8`).
- `givn check tasks --change tui-cell-pixel-sizes` passed: non_e2e 13/13, e2e not applicable for this delta (no new `@e2e` scenario), zero failed or skipped.
- Targeted permanent scenarios for the touched capabilities passed: 135 scenarios, 1043 steps.
- The pre-archive full permanent corpus still contains the old TUI PNG scenario replaced by this delta; archive merges the delta and runs the merged non-e2e and e2e suites before proof.
- `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`; the change records no `Rebuild decision`, runs no `givn ise clean`/`givn ise check --since`, and claims no rebuild evidence.
- Coverage is measured by the archive against the committed candidate; this review classifies changed regions statically and the archive receipt is authoritative.

## Implementation Evidence Check

**Step definition scan** — changed/new step files: `tests/steps/visual_contract_support.rs`, `tests/steps/visual_tokens_steps.rs`, `tests/steps/verify_rebuild_visuals_steps.rs`, `e2e/tests/steps/visual_contract_support.rs`. `grep -nE '\{\}|^\s*(pass|return)\s*;?\s*$'` matched only format strings and existing early returns; 0 empty or no-op step bodies were added.

**Commit cross-check**

| Scenario | Commit | Evidence |
|---|---|---|
| A malformed TUI screen capture size is refused with a named finding | `44e7cb7f5eeec64b708182f4a461c252dfb00617` | TUI object validation in `src/visual/tokens.rs`, token-defect fixtures and delta outline |
| A tui token set declares each cell grid with its PNG pixel size | `44e7cb7f5eeec64b708182f4a461c252dfb00617` | `VisualTokens` schema/parsing and shared token fixture update |
| A terminal screen reference PNG must match the terminal size | `44e7cb7f5eeec64b708182f4a461c252dfb00617` | `CellSize`/`PixelSize` and review pixel resolution/message |
| A terminal screenshot with the declared pixel size passes review | `44e7cb7f5eeec64b708182f4a461c252dfb00617` | Review resolution plus 800x480/1200x800 fixture PNG writer |
| A TUI rebuild accepts fresh evidence at the declared pixel size | `44e7cb7f5eeec64b708182f4a461c252dfb00617` | Rebuild token resolution and TUI rebuild fixture steps |
| A TUI rebuild refuses fresh evidence at the cell grid pixel count | `44e7cb7f5eeec64b708182f4a461c252dfb00617` | Rebuild mismatch message and explicit 80x24-pixel evidence step |
| Visual guidance distinguishes terminal cells from PNG pixels | `cb05999cd341fad0ad33e7daf68c8dbb049e06d8` | `assets/instructions/design.md`, `specs.md`, `steps.md`, `review.md` guidance updates |
| The ejected design template shows only the declared visual contract form | `cb05999cd341fad0ad33e7daf68c8dbb049e06d8` | `assets/templates/design.md`, docs and arc42 updates |

**Promised-architecture cross-check**

| Component (from design.md) | Exists in tree? | Path |
|---|---|---|
| `VisualTokens` | yes | `src/visual/tokens.rs` |
| `ScreenDescriptions` | yes | `src/visual/screens.rs` |
| `VisualReferenceSteps` | yes | `src/visual/reference_steps.rs` |
| `VisualReviewGate` | yes | `src/visual/review.rs` |
| `RebuildVisuals` | yes | `src/visual/rebuild.rs` |
| `ScreenReferencePromotion` | yes | `src/visual/archive.rs` |
| `EffectiveGuidance` | yes | `src/cli/instructions.rs` with shared cascade/render helpers |

**Strict-mode proof** — present in `tasks.md` setup task: temporary undefined-step feature exited 1 with `Step doesn't match any function`; `tests/features_runner.rs` keeps `.fail_on_skipped()`, and the e2e package uses the same cucumber-rs strict configuration. Probe directory removed.

**Downgraded e2e scenario scan**

| @e2e Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| Consumer validates the design system token set | yes: CLI `givn lint` exit status and clean stderr through `GIVN_BIN` | n/a: CLI interface | no |
| Consumer validates the screen description and embedded references | yes: CLI `givn lint` output through `GIVN_BIN` | n/a: CLI interface | no |
| Consumer records a visual reference step and validates its canonical path | yes: CLI `givn check design` output through `GIVN_BIN` | n/a: CLI interface | no |
| Author requests the visual design contract guidance | yes: CLI `givn instructions design` stdout through `GIVN_BIN` | n/a: CLI interface | no |
| A declared visual change with complete screen references passes review | yes: CLI `givn check review` output through `GIVN_BIN` | n/a: CLI interface | no |
| Consumer archives a visual change and the approved references are promoted | yes: CLI `givn archive` output and canonical files through `GIVN_BIN` | n/a: CLI interface | no |
| Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | yes: CLI `givn check review` output and visual-diff through `GIVN_BIN` | n/a: CLI interface | no |

**E2E test-level check** — the delta adds or modifies no `@e2e` scenario; existing `@e2e` scenarios remain the acceptance authority and keep their real CLI assertions. Capability counts for touched capabilities remain unchanged; the delta-scoped e2e level is `not_applicable`.

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` (`not @e2e and not @givn.removed`) | `./run-tests.sh --e2e` (e2e package, `@e2e` selected) | 13 passed, 0 failed, 0 skipped | not applicable for delta (0 new e2e); existing full e2e run at archive | yes |

**Duplicate-implementation check**

| Capability | File(s) verify.e2e_command invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| all touched CLI capabilities | `e2e/tests/e2e_runner.rs` and `e2e/tests/steps/**` driven through `GIVN_BIN` | no | n/a |

**Local environment check** — `cargo run --locked --quiet -- instructions` exited 0 with 9 lines stdout and empty stderr. The product is a single CLI binary; no service, database, container, or digital twin exists.

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | describe-screens, create-change, verify-change, archive-change, rebuild-in-working-tree deltas and use-case copies | yes |
| Capability ownership and typed relationships preserved | existing capabilities extended; no new use case or relation invented | yes |
| Confirmed Persona-relevant outcomes preserved | developer, agent, and maintainer guidance/validation surfaces remain consistent | yes |
| Actors remain distinct from Persona biographies | no actor added | yes |
| Migration ledger and coverage evidence complete, if applicable | existing project tokens are web-only; no migration run | yes |

PERSONAS: developer--primary-user, agent--technical-role, givn-maintainer--owner

## Design.md conformance check

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| CellSize and PixelSize replace shared size | two structs with parse/Display; canonical path stores validated key string | `src/visual/paths.rs` implements both; shared type removed | yes | n/a | n/a |
| TUI token schema | tui objects with exactly `cells` and `pixels`; web pixel strings | `src/visual/tokens.rs` validates and parses both shapes with named refusals | yes | n/a | n/a |
| Canonical path key | cell grid for tui, viewport pixels for web; tokens resolve pixels | reference steps, screens, archive use declared keys; review/rebuild resolve pixels | yes | n/a | n/a |
| Pixel validation and messages | compare PNG IHDR with resolved pixels; TUI message names expected pixels, cells, got | `review.rs` and `rebuild.rs` implement the messages | yes | n/a | n/a |
| Guidance and docs | instructions, templates, reference, glossary, arc42 describe cells/pixels and 800x480 | assets and docs updated; guidance scenarios pass | yes | n/a | n/a |
| Fixtures | TUI tokens objects and cell-to-pixel PNG writers | shared tests and e2e support updated | yes | n/a | n/a |
| No rebuild | no `Rebuild decision` recorded | no rebuild commands or evidence | yes | n/a | n/a |

**Interaction coverage verification**

| Inventory entry | Matrix row exists? | @e2e scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| describe-screens / visual-tokens | yes | Consumer validates the design system token set | CLI process through `GIVN_BIN` | e2e step runs `givn lint` | yes |
| describe-screens / screen-descriptions | yes | Consumer validates the screen description and embedded references | CLI process through `GIVN_BIN` | e2e step runs `givn lint` | yes |
| create-change / visual-reference-step | yes | Consumer records a visual reference step and validates its canonical path | CLI process through `GIVN_BIN` | e2e step runs `givn check design` | yes |
| create-change / visual-design-contract | yes | Author requests the visual design contract guidance | CLI process through `GIVN_BIN` | e2e step runs `givn instructions design` | yes |
| verify-change / visual-review-gate | yes | A declared visual change with complete screen references passes review | CLI process through `GIVN_BIN` | e2e step runs `givn check review` | yes |
| archive-change / screen-reference-promotion | yes | Consumer archives a visual change and the approved references are promoted | CLI process through `GIVN_BIN` | e2e step runs `givn archive` | yes |
| rebuild-in-working-tree / verify-rebuild-visuals | yes | Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared | CLI process through `GIVN_BIN` | e2e step runs `givn check review` | yes |

## Visual Review

`design.md` records `Visual change: none` with reason "token schema, validation, guidance, and specification only; no rendered screen changes". No screen, state, or canonical reference changes and no rendered interface is introduced. `visual-approval` is optional and no approval receipt is required.

VISUAL-REVIEW: NOT APPLICABLE

## Retirements

N/A — this change retires no capability.

## Arc42 implementation conformance

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| 02 constraints: TUI cell/pixel token pair and pixel validation | `docs/arc42/02-architecture-constraints.md` TC-57 | Yes | D1-D5 | schema and guidance tasks | tokens.rs, review.rs, rebuild.rs, TC-57 text | match |
| 05 building blocks: CellSize/PixelSize capture resolution | `docs/arc42/05-building-block-view.md` | Yes | D1, D4 | schema task | visual module description and dependency note | match |
| 06 runtime: TUI token shape and review/rebuild pixel checks | `docs/arc42/06-runtime-view.md` | Yes | D2-D5 | schema and guidance tasks | section 6.23 paragraphs and review table | match |
| 08 crosscutting: tokens/cells/pixels and review dimensions | `docs/arc42/08-crosscutting-concepts.md` | Yes | D1-D5 | schema task | visual contract section updated | match |
| 09 ADR: ADR-010 TUI cell/pixel amendment | `docs/arc42/adr/ADR-010-manifest-overlay.md`, register | Yes | AMEND_ADR | design/arc42 commit | amendment and register summary | match |
| 11 risks: stale TUI tokens and artificial PNG migration | `docs/arc42/11-risks-and-technical-debt.md` R-146/R-147/R-148 | Yes | risk assessment | guidance commit | risk row updated | match |
| 12 glossary: Cell size, Pixel size, Screen capture size | `docs/glossary.md` | Yes | vocabulary | guidance commit | glossary entries updated | match |
| 01, 03, 04, 07, 10 | remaining chapters | No, each with reason in `arc42.md` | no change | n/a | no goal, context, strategy, deployment, or quality change | match |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every Arc42 fact or architecture decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the built file, command, test, or observable result.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable Arc42 chapter and the change-level assessment.
- [x] No mismatch remains.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language conformance

`docs/glossary.md` defines `Cell size`, `Pixel size`, and the updated `Screen capture size`; specs, design, guidance, and code use these terms consistently. No structural relationship changes, so `docs/domain-model.md` stays unchanged rather than receiving a no-op edit.

## Coverage

**Coverage result:** No measured archive receipt exists yet; the archive measures the committed candidate with `measure-coverage.sh` and `merge-coverages.sh`. Static inspection classifies the changed regions below; the archive coverage receipt is authoritative.

## Coverage gap classification

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| `src/visual/paths.rs` CellSize/PixelSize parsing and canonical key | changed | covered | TUI token, review, rebuild, and path scenarios exercise parse/display and refusal paths |
| `src/visual/tokens.rs` TUI object validation, required cells, declared sizes, pixel lookup | changed | covered | malformed TUI outline, valid TUI lint, guidance, and review/rebuild scenarios cover validation and lookup |
| `src/visual/review.rs` pixel resolution and mismatch formatting | changed | covered | real-pixel pass, 80x24-pixel refusal, web mismatch, and missing-mapping paths |
| `src/visual/rebuild.rs` declared pixel resolution and mismatch formatting | changed | covered | TUI rebuild pass/refusal and existing web rebuild scenarios |
| `src/visual/reference_steps.rs`, `screens.rs`, `archive.rs` canonical key usage | changed | covered | retained and delta reference-step, screen, promotion scenarios |
| assets instructions/templates and docs | changed | not executable | guidance scenario, template scenario, and arc42 comparison cover content |

No dead code remains; no missing test coverage or external-input validation gap remains; no gap is excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "tui-cell-pixel-sizes",
  "status": "passed",
  "head": "33b35edf62378d0b1b9d8ead183dcbc724169bc5",
  "result": {"total": 13, "passed": 13, "failed": 0, "skipped": 0},
  "test_levels": {
    "non_e2e": {"status": "passed", "total": 13, "passed": 13, "failed": 0, "skipped": 0},
    "e2e": {"status": "not_applicable", "total": 0, "passed": 0, "failed": 0, "skipped": 0}
  }
}
```

**Receipt status:** passed (13 non_e2e scenarios; e2e not applicable for the delta; existing full e2e suite runs at archive).

## Overlap dispositions

For every non-contradiction shape-match finding involving this change's delta, one row. Same-capability pairs are variants; cross-capability pairs are boundaries.

| Scenario A | Scenario B | Decision |
|---|---|---|
| A TUI rebuild accepts fresh evidence at the declared pixel size | A terminal screenshot with the declared pixel size passes review | boundary |
| A TUI rebuild refuses fresh evidence at the cell grid pixel count | A terminal screen reference PNG must match the terminal size | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Archive accepts a declared visual change with a passing verdict and no approval receipt | A terminal screenshot with the declared pixel size passes review | boundary |
| Archive accepts a declared visual change with a required approved receipt | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Archive accepts a declared visual change with a required approved receipt | A terminal screenshot with the declared pixel size passes review | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Archive resume accepts a declared visual change with a required approved receipt | A terminal screenshot with the declared pixel size passes review | boundary |
| Archive accepts a backend-only declared change without promotion | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Archive accepts a backend-only declared change without promotion | A terminal screenshot with the declared pixel size passes review | boundary |
| A declared web change is accepted while docs/design is retained in keep | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A declared web change is accepted while docs/design is retained in keep | A terminal screenshot with the declared pixel size passes review | boundary |
| A declared tui change naming a mismatched interface is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A declared tui change naming a mismatched interface is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A trailing comma in a Screens line is accepted | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A trailing comma in a Screens line is accepted | A terminal screenshot with the declared pixel size passes review | boundary |
| A backend-only declared change records Visual change none with a reason | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A backend-only declared change records Visual change none with a reason | A terminal screenshot with the declared pixel size passes review | boundary |
| A fresh declared web change establishes the visual contract structure | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A fresh declared web change establishes the visual contract structure | A terminal screenshot with the declared pixel size passes review | boundary |
| A declared project refuses a legacy Visual Design Contract field | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A declared project refuses a legacy Visual Design Contract field | A terminal screen reference PNG must match the terminal size | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Change-scoped lint refuses a legacy field in a declared project | A terminal screen reference PNG must match the terminal size | boundary |
| A declared project refuses the legacy Interface terminal form | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A declared project refuses the legacy Interface terminal form | A terminal screen reference PNG must match the terminal size | boundary |
| An undeclared project is refused by the design check | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| An undeclared project is refused by the design check | A terminal screen reference PNG must match the terminal size | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Project lint refuses an undeclared project even when a change carries a frozen declaration | A terminal screen reference PNG must match the terminal size | boundary |
| Consumer records a visual reference step and validates its canonical path | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Consumer records a visual reference step and validates its canonical path | A terminal screenshot with the declared pixel size passes review | boundary |
| A visual reference step with a malformed path is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A visual reference step with a malformed path is refused | A terminal screen reference PNG must match the terminal size | boundary |
| An affected screen state without a visual reference step is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| An affected screen state without a visual reference step is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A visual reference step naming a screen state absent from the design is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A visual reference step naming a screen state absent from the design is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A TUI visual reference step names the canonical PNG path | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A TUI visual reference step names the canonical PNG path | A terminal screenshot with the declared pixel size passes review | boundary |
| A TUI visual reference step naming an SVG path is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A TUI visual reference step naming an SVG path is refused | A terminal screen reference PNG must match the terminal size | boundary |
| The none declaration keeps the project exempt | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| The none declaration keeps the project exempt | A terminal screenshot with the declared pixel size passes review | boundary |
| The cli declaration keeps the transcript contract | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| The cli declaration keeps the transcript contract | A terminal screenshot with the declared pixel size passes review | boundary |
| A cli declaration passes check design with a cli contract | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A cli declaration passes check design with a cli contract | A terminal screenshot with the declared pixel size passes review | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A hybrid cli change passes check design with the cli transcript contract | A terminal screenshot with the declared pixel size passes review | boundary |
| A cli declaration without a visual contract passes review | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A cli declaration without a visual contract passes review | A terminal screenshot with the declared pixel size passes review | boundary |
| A cli change recording Visual change none passes review | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A cli change recording Visual change none passes review | A terminal screenshot with the declared pixel size passes review | boundary |
| A hybrid cli change uses the transcript contract | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A hybrid cli change uses the transcript contract | A terminal screenshot with the declared pixel size passes review | boundary |
| Consumer validates the screen description and embedded references | A tui token set declares each cell grid with its PNG pixel size | boundary |
| A screen description missing a required section is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A screen description missing a required section is refused | A terminal screen reference PNG must match the terminal size | boundary |
| A TUI screen reference uses a PNG image | A tui token set declares each cell grid with its PNG pixel size | boundary |
| A screen reference using the SVG extension is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A screen reference using the SVG extension is refused | A terminal screen reference PNG must match the terminal size | boundary |
| Consumer validates the design system token set | A tui token set declares each cell grid with its PNG pixel size | variant |
| A malformed token value is refused with a named finding | A malformed TUI screen capture size is refused with a named finding | variant |
| A web token set must declare the default browser viewports | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A web token set must declare the default browser viewports | A terminal screen reference PNG must match the terminal size | boundary |
| A declared none project requires no token file | A tui token set declares each cell grid with its PNG pixel size | variant |
| A declared cli project requires no token file | A tui token set declares each cell grid with its PNG pixel size | variant |
| givn addons disable when already disabled is idempotent | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| givn addons disable when already disabled is idempotent | A terminal screenshot with the declared pixel size passes review | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Valid kebab-case change id is accepted by every command that accepts --change | A terminal screenshot with the declared pixel size passes review | boundary |
| The check passes on a complete README | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| The check passes on a complete README | A terminal screenshot with the declared pixel size passes review | boundary |
| Updated impact decision passes the review | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Updated impact decision passes the review | A terminal screenshot with the declared pixel size passes review | boundary |
| A disabled addon needs no impact decision | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A disabled addon needs no impact decision | A terminal screenshot with the declared pixel size passes review | boundary |
| A recorded impact decision passes the review | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A recorded impact decision passes the review | A terminal screenshot with the declared pixel size passes review | boundary |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A TUI rebuild accepts fresh evidence at the declared pixel size | variant |
| A recorded Rebuild finding outcome classifies a differing rebuild reference | A terminal screenshot with the declared pixel size passes review | boundary |
| An approved adopted rebuild passes review when approval is required | A TUI rebuild accepts fresh evidence at the declared pixel size | variant |
| An approved adopted rebuild passes review when approval is required | A terminal screenshot with the declared pixel size passes review | boundary |
| Integrity hook fails on placeholder commit hash | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Integrity hook fails on placeholder commit hash | A terminal screen reference PNG must match the terminal size | boundary |
| Integrity hook fails on missing step-definition file | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Integrity hook fails on missing step-definition file | A terminal screen reference PNG must match the terminal size | boundary |
| Integrity hook fails on empty step-definition file | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Integrity hook fails on empty step-definition file | A terminal screen reference PNG must match the terminal size | boundary |
| Integrity hook passes when arc42 is disabled | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Integrity hook passes when arc42 is disabled | A terminal screenshot with the declared pixel size passes review | boundary |
| Integrity hook fails on unedited arc42 chapter | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Integrity hook fails on unedited arc42 chapter | A terminal screen reference PNG must match the terminal size | boundary |
| Integrity hook passes on edited arc42 chapter | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Integrity hook passes on edited arc42 chapter | A terminal screenshot with the declared pixel size passes review | boundary |
| Archive refuses a change without a signed design-review | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Archive refuses a change without a signed design-review | A terminal screen reference PNG must match the terminal size | boundary |
| A recorded self-review is accepted | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A recorded self-review is accepted | A terminal screenshot with the declared pixel size passes review | boundary |
| An independent review by a different context is accepted | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| An independent review by a different context is accepted | A terminal screenshot with the declared pixel size passes review | boundary |
| A self-review cannot satisfy a recorded independent request | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A self-review cannot satisfy a recorded independent request | A terminal screen reference PNG must match the terminal size | boundary |
| Review rejects add-on configuration drift | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Review rejects add-on configuration drift | A terminal screen reference PNG must match the terminal size | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Review accepts a delta whose projected interaction inventory is consistent | A terminal screenshot with the declared pixel size passes review | boundary |
| Check design refuses an enforced change without a rebuild decision | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Check design refuses an enforced change without a rebuild decision | A terminal screen reference PNG must match the terminal size | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Check review accepts a fresh-context rebuild with a matching subagent record | A terminal screenshot with the declared pixel size passes review | boundary |
| Check design refuses a target outside the project | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Check design refuses a target outside the project | A terminal screen reference PNG must match the terminal size | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Check review accepts a fresh-context rebuild with a matching session record | A terminal screenshot with the declared pixel size passes review | boundary |
| Check review accepts a whole-system clean for a component rebuild | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Check review accepts a whole-system clean for a component rebuild | A terminal screenshot with the declared pixel size passes review | boundary |
| Check review accepts a truncated command label with structured evidence | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Check review accepts a truncated command label with structured evidence | A terminal screenshot with the declared pixel size passes review | boundary |
| Independent review accepts a reviewer context matching the author | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Independent review accepts a reviewer context matching the author | A terminal screenshot with the declared pixel size passes review | boundary |
| Design review and final review may record different reviewer contexts | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Design review and final review may record different reviewer contexts | A terminal screenshot with the declared pixel size passes review | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Recorded self-review accepts a reviewer context that differs from the author | A terminal screenshot with the declared pixel size passes review | boundary |
| A spaced and mixed-case self-review spelling is accepted | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A spaced and mixed-case self-review spelling is accepted | A terminal screenshot with the declared pixel size passes review | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Verify-e2e hook resolves the change directory from a relative features path inside givn/changes | A terminal screenshot with the declared pixel size passes review | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| Review blocks when a long scenario in the delta has no split-or-keep entry | A terminal screen reference PNG must match the terminal size | boundary |
| Review passes when a shape match exists only between permanent scenarios | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Review passes when a shape match exists only between permanent scenarios | A terminal screenshot with the declared pixel size passes review | boundary |
| A modified delta matching its merge target in the same capability is allowed | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A modified delta matching its merge target in the same capability is allowed | A terminal screenshot with the declared pixel size passes review | boundary |
| A removed delta referencing its target by title is allowed | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A removed delta referencing its target by title is allowed | A terminal screenshot with the declared pixel size passes review | boundary |
| The default scope excludes the archive tree | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| The default scope excludes the archive tree | A terminal screenshot with the declared pixel size passes review | boundary |
| givn check with known artifact proceeds to run hooks | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| givn check with known artifact proceeds to run hooks | A terminal screenshot with the declared pixel size passes review | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A mid-change edit cannot enable a required policy for an existing change | A terminal screenshot with the declared pixel size passes review | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Rerunning a change with the same screenshot paths keeps the approval receipt valid | A terminal screenshot with the declared pixel size passes review | boundary |
| Non-approved inputs do not invalidate the approval receipt | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| Non-approved inputs do not invalidate the approval receipt | A terminal screenshot with the declared pixel size passes review | boundary |
| A legacy project cannot record a visual approval decision | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A legacy project cannot record a visual approval decision | A terminal screen reference PNG must match the terminal size | boundary |
| A declared visual change with complete screen references passes review | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A declared visual change with complete screen references passes review | A terminal screenshot with the declared pixel size passes review | variant |
| A declared visual change with missing screen reference evidence is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A declared visual change with missing screen reference evidence is refused | A terminal screen reference PNG must match the terminal size | variant |
| A backend-only declared change passes review without visual evidence | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A backend-only declared change passes review without visual evidence | A terminal screenshot with the declared pixel size passes review | variant |
| A web reference using the SVG extension is refused | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A web reference using the SVG extension is refused | A terminal screen reference PNG must match the terminal size | variant |
| A required approval policy refuses review with only an agent PASS | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A required approval policy refuses review with only an agent PASS | A terminal screen reference PNG must match the terminal size | variant |
| A declared visual change with an approved receipt passes review when required | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A declared visual change with an approved receipt passes review when required | A terminal screenshot with the declared pixel size passes review | variant |
| A project without the visual approval policy key requires no approval receipt | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A project without the visual approval policy key requires no approval receipt | A terminal screenshot with the declared pixel size passes review | variant |
| An explicit optional approval policy requires no approval receipt | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| An explicit optional approval policy requires no approval receipt | A terminal screenshot with the declared pixel size passes review | variant |
| A backend-only declared change requires no approval receipt under a required policy | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A backend-only declared change requires no approval receipt under a required policy | A terminal screenshot with the declared pixel size passes review | variant |
| A declared none project passes review under a required approval policy | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A declared none project passes review under a required approval policy | A terminal screenshot with the declared pixel size passes review | variant |
| A declared cli change passes review under a required approval policy | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A declared cli change passes review under a required approval policy | A terminal screenshot with the declared pixel size passes review | variant |
| An undeclared project is refused by the review gate | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| An undeclared project is refused by the review gate | A terminal screen reference PNG must match the terminal size | variant |
| A legacy project is refused by review under a required approval policy | A TUI rebuild refuses fresh evidence at the cell grid pixel count | boundary |
| A legacy project is refused by review under a required approval policy | A terminal screen reference PNG must match the terminal size | variant |

### Contradiction-flagged shape advisories

| Scenario A | Scenario B | Decision |
|---|---|---|
| A CLI product forwards the product's exit code | A TUI rebuild accepts fresh evidence at the declared pixel size | boundary |
| A CLI product forwards the product's exit code | A terminal screenshot with the declared pixel size passes review | boundary |

## Split-or-keep

| Scenario | Decision | Reason |
|---|---|---|
| The ejected design template shows only the declared visual contract form | keep | One template surface verifies declared contract form and TUI cell/pixel example; splitting would fragment one output check. |
| Visual guidance distinguishes terminal cells from PNG pixels | keep | One guidance rule across four served instructions verifies the same cell/pixel wording and example; splitting would duplicate that invariant. |

## README impact decision

README-IMPACT: none

README describes the visual contract and upgrade workflow but does not state token schema or screen-capture dimensions. The detailed cell/pixel contract is documented in `docs/reference.md`, served instructions, and templates; README sections need no edit.

## Sign-off

- [x] Implementation evidence check clean: no empty step bodies, all 8 scenario revisions carry implementation or regression tests, all promised Components exist, strict mode is proven, no downgraded `@e2e` scenarios, and no parallel E2E implementation exists.
- [x] Scenario execution evidence recorded per scope in the change verification receipt (`non_e2e` 13/13; e2e not applicable for delta; archive runs existing full suite).
- [x] Every coverage region is classified and resolved or justified; no dead code remains; archive re-measures the merged candidate.
- [x] No `@wip` tags remain in the delta spec.
- [x] The delta spec contains no implementation-layer detail.
- [x] Local run command starts the CLI cleanly; no external stack or digital twin exists.
- [x] The exact file(s) `verify.e2e_command` invokes were identified and searched for parallel implementations; `e2e/` is the only implementation.
- [x] `non_e2e` excludes `@e2e` and `e2e` selects only `@e2e`; both receive the same `GIVN_FEATURES` path and report zero failures/skips where required.
- [x] Implementation matches `design.md`; no substantive deviation exists.
- [x] Interaction coverage verified: every touched inventory entry maps to a design row, existing `@e2e` scenario, and real CLI driving mechanism.
- [x] `design.md` internal primitives list accurately matches the implemented types and functions.
- [x] arc42 slug mapping verified: every affected chapter in `arc42.md` maps to a real `docs/arc42/<slug>.md` file.
- [x] No finding is excused outside the three coverage buckets.

REVIEW: PASS
