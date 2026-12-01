# Design review: add-default-rebuild-setting

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Findings

### F1: The preservation fixture must declare the new key (resolved)

- Branch: Missing scenarios.
- Evidence: the permanent `An upgrade preserves an edited Ise configuration` now runs with a project-edited `givn/ise.yaml` that declares `guidance:` but not `default_rebuild`. With `Decides D2`, the backfill inserts the missing line, so the permanent scenario would assert `no diff` and `project-owned` against a file the upgrade now edits.
- Resolution: the delta modifies that scenario so its Given names a configuration declaring guidance and default rebuild. The byte-equality assertion then distinguishes preservation from insertion, and the new `@givn.added` scenario covers the insertion.

### F2: Existing backfill unit tests assert the old `None` result (resolved in tasks)

- Branch: Testability.
- Evidence: `src/config/ise.rs` unit tests assert that `backfill_guidance` returns `None` when `guidance:` is present. Under `Decides D2` that case now returns `Some` with the inserted line, so those tests must be rewritten to assert the insertion and a second call returning `None`.
- Resolution: recorded as an explicit step in the `ise-guidance-key` batch; the tasks name the unit-test rewrite so it is not mistaken for a regression.

### F3: Nested-insertion boundary cases (resolved in the design)

- Branch: Risk.
- Evidence: insertion into a nested block can corrupt a block-style document if the locator guesses. `Decides D2` restricts insertion to a parseable document whose `guidance:` block is block-style and exposes an indented `scope:`, `access:`, `outcome:`, or `fresh_subagent:` line; every other shape returns `None` and is reported project-owned. A flow-style block, a `null` value, an empty block, and an unparsable document therefore stay untouched, and R-175 records the limit.
- Resolution: no design change needed; the tasks require a unit test for each of those four shapes.

### F4: Scope against the proposal (no issue found)

- Branch: Scope.
- Evidence: the proposal asks for one value stating that a change rebuilds only when explicitly triggered, its served guidance, and its upgrade backfill. The delta covers the loader and refusal, the scaffold, the served `ise` and `design` sections, the upgrade insertion, and the scaffold assertion. `steps` is excluded by `Decides D3`, matching the proposal's default.

### F5: Tech choices (no issue found)

- Branch: Tech choices.
- Evidence: a boolean read through the existing `IseGuidanceDocument` resolver needs no new dependency, and the denied-fields parse already owns the unknown-key refusal. The insertion reuses `IseConfig::from_content` as the "does this document parse" gate instead of a second parser.

### F6: Missing scenarios (no issue found beyond F1)

- Branch: Missing scenarios.
- Evidence: the served-guidance scenarios cover both `false` and `true`, including the negative assertion that `false` does not claim a default rebuild. The configuration scenarios cover the omitted key, the `true` value, and the non-boolean refusal. The upgrade covers insertion and preservation.

### F7: Testability (no issue found)

- Branch: Testability.
- Evidence: every Then asserts an exit status, a named refusal, byte equality, a specific served sentence, or the absence of the opposite sentence. Strict mode, the pending-step discipline, and the single-scenario command are named in the design.

### F8: Two-test-level runner coverage (no issue found)

- Branch: Two-test-level runner coverage.
- Evidence: `./run-tests.sh --non-e2e` runs the component corpus and the delta specs; `./run-tests.sh --e2e` runs the declared `e2e` package. No `source:` root is replaced.

### F9: E2E fidelity and interaction coverage (no issue found)

- Branch: E2E fidelity, Interaction Coverage.
- Evidence: no `@e2e` tag is added or removed; the five touched capabilities keep their canonical smoke scenarios, and the design's Interaction Coverage Matrix has one row per inventory entry with a real CLI subprocess as the driving mechanism.

### F10: Decision ledger (no issue found)

- Branch: Decision ledger.
- Evidence: `D1` is answered by the user's selection. `D2` and `D3` are carried with default, trigger, switch cost, and owner in the proposal, and `Decides D2` and `Decides D3` restate them with the realization. No scenario depends on a different answer.

### F11: Ise rebuild decision (no issue found)

- Branch: Ise rebuild decision.
- Evidence: the change rebuilds nothing and records no `Ise rebuild decision` and no axis, stated in the design. Recording one would be the finding.

### F12: Component interfaces and Components (no issue found)

- Branch: Component interfaces and Components.
- Evidence: three interfaces with one implementing Component each; `backfill_guidance` stays a pure helper behind `IseConfigBackfill`; no consumer imports an implementation type.

### F13: Decision timing (no issue found)

- Branch: Decision timing.
- Evidence: both carried questions name a default, a trigger, a switch cost, and an owner; no speculative abstraction is added.

### F14: ADR qualification and architecture documentation (no issue found)

- Branch: ADR qualification, Architecture documentation.
- Evidence: `arc42.md` records the qualification once and routes `AMEND_ADR ADR-010`; row 3 is marked Yes because the nested insertion falsifies the append-only sentence in the context row. Chapters 02, 03, 05, 06, 08, 09, 11, and the glossary were opened and carry the new key, the nested insertion, and its limits. No ASCII art.

### F15: Ubiquitous language and structural model (no issue found)

- Branch: Ubiquitous language, Structural model.
- Evidence: `Ise guidance` in `docs/glossary.md` now names `default_rebuild`; the term stays distinct from `Ise rebuild decision`. The value sits inside the existing `Project configuration` aggregate, so `docs/domain-model.md` needs no structural edit.

### F16: Persona coverage and interface classification (no issue found)

- Branch: Persona review, Interface classification, Visual design contract.
- Evidence: `Interface: terminal` with the three confirmed Personas; the change renders CLI text only, so no browser driver applies.

## Branch summary

| Branch | Result |
|---|---|
| Scope | no issue found |
| Tech choices | no issue found |
| Missing scenarios | F1 resolved |
| Testability | F2 recorded in tasks |
| Two-test-level runner coverage | no issue found |
| E2E fidelity | no issue found |
| Interaction Coverage | no issue found |
| Risk | F3 resolved by the design |
| Use-case and Persona context | no issue found |
| Decision ledger | no issue found |
| Component interfaces and Components | no issue found |
| Decision timing | no issue found |
| Ise rebuild decision | no issue found |
| Visual design contract | no issue found |
| Deferrals | none |
| Persona review | no issue found |
| Interface classification | no issue found |
| ADR qualification | no issue found |
| Architecture documentation (arc42) | no issue found |
| Ubiquitous language | no issue found |
| Structural model | no issue found |

DESIGN-REVIEW: PASS
