# Design review: strengthen-fresh-context-rebuild-guidance

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Findings

### F1: The fragment document lists the obligations and must gain the new one (resolved)

- Branch: Missing scenarios, Ubiquitous language.
- Evidence: `givn/specs/fragments/fragment.md` states that the `ise` instruction carries the obligations the addon promises and names six of them. Extending the served instruction with the execution rule without updating that prose leaves the fragment document a partial definition.
- Resolution: `design.md` now records the fragment document update, and the delta adds one `instruction-integrity` scenario for the execution obligation. The six existing obligation names stay unchanged, so the scenarios that assert them keep passing.

### F2: The handover rule has no testable wording boundary without exact text (resolved)

- Branch: Testability.
- Evidence: the scenarios assert that the guidance names the recipients and the exclusions. A vague instruction such as `pass the Specification` would satisfy neither assertion, because the scenarios name the change id, the Specification paths, the test commands, the instruction reference, the deleted code, the previous-implementation notes, and the producing conversation.
- Resolution: `design.md` carries the full replacement constant and the exact step text, so the implementer cannot shorten the list.

### F3: `assets/instructions/steps.md` must stay unchanged (no issue found)

- Branch: Scope, Decision ledger.
- Evidence: `Decides D3` keeps one owner. The `steps` instruction receives the runtime paragraph through `configured_guidance_section`, and the design names no asset edit there. An extra wording in `steps` would violate the one-owner rule in `instruction-integrity`.

### F4: Renumbering the working-tree sequence (no issue found)

- Branch: Risk.
- Evidence: no spec asserts the sequence by step number or by the phrase `3. **Rebuild from the Specification.**` (`grep` over `givn/specs/` returns no match). `docs/ise.md` quotes the procedure in prose, not by number. The renumbering is therefore safe and stays consistent.

### F5: Vocabulary gate (no issue found)

- Branch: Testability, Interface classification.
- Evidence: `givn-workflow-enforcement` fails any guidance asset containing `subagent` outside `review.md`. The design puts `fresh context` in every asset and allows `subagent` only in the runtime constant. The delta adds a `prose-consolidation` scenario that asserts the served `ise` guidance names no subagent.

### F6: Advisory semantics stay honest (no issue found)

- Branch: Scope.
- Evidence: `Rebuild execution` is design prose, not a parsed field. No `givn check` reads it, the design states that explicitly, and the review and design-review obligations are review findings, not gates. The proposal's out-of-scope list matches.

### F7: Reviewed guidance commands (no issue found)

- Branch: Tech choices.
- Evidence: `assets/instructions/design-review.md` and `review.md` are read through `givn instructions design-review` and `givn instructions review`. Both already carry the `ise` conditional block, so the new bullets live under the same condition instead of becoming unconditional text for projects without the addon.

### F8: Scope against the proposal (no issue found)

- Branch: Scope.
- Evidence: the proposal asks for the step, the recorded value, the design-review and review findings, the first task, and the served handover and fallback. Every item maps to one design row and one or more scenarios. No extra behaviour is introduced.

### F9: Testability and strict mode (no issue found)

- Branch: Testability.
- Evidence: every Then asserts a named phrase in served text or a named finding rule. The design names the strict mechanism, the pending-step discipline, the single-scenario command, and the runner commands.

### F10: Two-test-level runner coverage and E2E (no issue found)

- Branch: Two-test-level runner coverage, E2E fidelity, Interaction Coverage.
- Evidence: both levels are declared and unchanged. No `@e2e` tag is added or removed, the Interaction Coverage Matrix has one row per inventory entry, and every row names a real CLI subprocess.

### F11: Decision ledger (no issue found)

- Branch: Decision ledger.
- Evidence: `D1`, `D2`, and `D3` are carried with defaults in the proposal and realized as `Decides D1` to `Decides D3`. No scenario depends on a different answer.

### F12: Ise rebuild decision (no issue found)

- Branch: Ise rebuild decision.
- Evidence: the change rebuilds nothing and records no `Ise rebuild decision`, stated in the design. Recording one would be the finding.

### F13: Component interfaces (no issue found)

- Branch: Component interfaces and Components.
- Evidence: two interfaces, one implementing Component each, no new surface, no consumer importing an implementation type.

### F14: ADR qualification and arc42 (no issue found)

- Branch: ADR qualification, Architecture documentation.
- Evidence: `arc42.md` routes `NO_ADR` with the canonical home and records all three qualification answers. Rows 06, 08, 11, and 12 are marked Yes and were opened; R-176 records the self-reported limitation. No ASCII art.

### F15: Persona and structural model (no issue found)

- Branch: Persona review, Structural model.
- Evidence: `Interface: terminal` with the three confirmed Personas. `docs/domain-model.md` needs no structural edit: `Rebuild execution` is a recorded value inside the existing `Change` aggregate.

## Branch summary

| Branch | Result |
|---|---|
| Scope | no issue found |
| Tech choices | no issue found |
| Missing scenarios | F1 resolved |
| Testability | F2 resolved |
| Two-test-level runner coverage | no issue found |
| E2E fidelity | no issue found |
| Interaction Coverage | no issue found |
| Risk | F4 no issue found |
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
| Ubiquitous language | F1 resolved |
| Structural model | no issue found |

DESIGN-REVIEW: PASS
