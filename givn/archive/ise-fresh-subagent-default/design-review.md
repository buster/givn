# Design review: ise-fresh-subagent-default

Review kind: self-review
Author: agent--technical-role
Reviewer context: agent--technical-role

## Findings

### F1: The Interaction Coverage Matrix skipped the touched `givn-workflow-enforcement` inventory (resolved)

- Branch: Missing scenarios, Interaction Coverage.
- Evidence: `givn/specs/verify-change/usecase.md` lists four `givn-workflow-enforcement` inventory entries. The design's matrix listed one unrelated row and omitted the four. `./givn instructions design-review` requires every inventory entry of a touched capability to appear in the matrix.
- Resolution: `design.md` now lists all entries for `ise-rebuild-decision`, both `prose-consolidation` entries, `serve-extended-rules`, both `instruction-integrity` entries, and the four `givn-workflow-enforcement` entries. The guidance-vocabulary scan is recorded as a repository maintenance check with no user action and no inventory entry.

### F2: The single-scenario command bypassed the runner's exact-unit protocol (resolved)

- Branch: Testability.
- Evidence: `tests/features_runner.rs` selects one unit only when the arguments include `--exact` and a non-flag unit name; `cargo nextest run -- '<filter>'` is a filter, not the exact-unit path the runner documents. The design must name the exact invocation the implementer will use for RED/GREEN.
- Resolution: `design.md` now names `GIVN_FEATURES=... cargo test --locked --test features_runner -- --exact '<path>::<title>'`.

### F3: Four semantic replacements need a stated merge plan (resolved)

- Branch: Missing scenarios, Risk.
- Evidence: Two `prose-consolidation` scenarios, the `serve-extended-rules` false-omission scenario, and the `ise-rebuild-decision` fresh-context-only scenario change their titles. `@givn.removed` requires the old title at archive, while the permanent suite must run the new assertions before archive.
- Resolution: `design.md` records `@givn.removed` plus `@givn.added` for those four, and states that the permanent feature keeps the old title with the new body until archive removes and replaces it. The remaining modified scenarios keep one title in both files.

### F4: The configured section ordering could drop the existing `Default rebuild` line (resolved)

- Branch: Scope, Testability.
- Evidence: the current `configured_guidance_section` emits the three axes, an optional fresh-subagent bullet, then the `Default rebuild` line. Replacing the optional bullet without preserving that order could drop the default-rebuild line or move it after the handover.
- Resolution: `design.md` states that for `design` and `ise` the `Default rebuild` line follows the `Fresh subagent default` bullet and the existing default-rebuild sentences stay unchanged; `steps` carries neither.

### F5: The served guidance must not require editing the configuration (no issue found)

- Branch: Scope, Risk.
- Evidence: every served default sentence states that an explicit request overrides the default and never changes `givn/ise.yaml`; design review reports an edit made for a one-off request as a finding. The user's reported failure mode is covered by a text rule, a record rule, and a review finding.

### F6: Vocabulary scan boundary (no issue found)

- Branch: Testability, Ubiquitous language.
- Evidence: only `assets/instructions/ise.md` gains rebuild-subagent prose; `assets/instructions/design.md` and `design-review.md` use `fresh context` without the word `subagent`. `assets/instructions/review.md` keeps review-subagent vocabulary. The workflow-enforcement scan distinguishes review and rebuild contexts and fails a third file.

### F7: Use-case and Persona context (no issue found)

- Branch: Use-case and Persona context.
- Evidence: the affected use-case rules now state the default, override, no-edit, and every-rebuild record; the confirmed Personas are `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner`. No Persona is invented or promoted, and no biography is used as a Gherkin actor.

### F8: Decision ledger (no issue found)

- Branch: Decision ledger, Decision timing.
- Evidence: proposal `D1` (record `Rebuild execution` for every rebuild) and `D2` (name the rebuild subagent) are answered and realized as design `Decides D1` and `Decides D2`. Design `D3` and `D4` are direct implementation choices, not carried questions. No scenario depends on a carried answer.

### F9: Component interfaces (no issue found)

- Branch: Component interfaces and Components.
- Evidence: `ConfiguredGuidanceRenderer`, `RebuildGuidance`, and `GuidanceVocabularyPolicy` each keep one named responsibility and one consumer surface. No consumer imports an implementation type; no new external service or adapter is introduced.

### F10: Ise rebuild decision (no issue found)

- Branch: Ise rebuild decision.
- Evidence: this change performs no rebuild, records no `Ise rebuild decision`, and records no rebuild axis. The design states that explicitly; recording one would be the finding.

### F11: Testability, strict mode, and two test levels (no issue found)

- Branch: Testability, Two-test-level runner coverage, E2E fidelity.
- Evidence: every Then asserts named served text or scan output. Strict mode is `.fail_on_skipped()`, the stub is `unimplemented!("TODO")`, and the design names the exact single-scenario command. `./run-tests.sh --non-e2e` covers the permanent corpus and the delta; `./run-tests.sh --e2e` covers the existing `@e2e` package. No new `@e2e` tag is added or removed.

### F12: Visual contract and interface classification (no issue found)

- Branch: Visual design contract, Interface classification, Persona review.
- Evidence: the visible surface is served CLI text, so the design records `Interface: terminal` with the three confirmed Personas. No browser screen is involved, and the design explains why the Web UI classification does not hold.

### F13: ADR and architecture documentation (no issue found)

- Branch: ADR qualification, Architecture documentation.
- Evidence: `arc42.md` walks all 12 rows and routes `AMEND ADR-010`, the existing owner of the `givn/ise.yaml` guidance schema. ADR-010 now records the default, override, no-edit, and every-rebuild semantics. Chapters 06, 08, 11, and the glossary are updated; no other chapter is marked Yes.

### F14: Structural model and ubiquitous language (no issue found)

- Branch: Structural model, Ubiquitous language.
- Evidence: `Rebuild execution` stays a recorded value inside the existing `Change` aggregate; no boundary or relationship changes, so `docs/domain-model.md` needs no edit. `docs/glossary.md` already holds `Ise guidance` and `Rebuild execution`, and both entries now state the default and override rule.

### F15: Deferrals (no issue found)

- Branch: Deferrals.
- Evidence: none. The operator answered the two proposal questions; no mandatory check is deferred.

## Branch summary

| Branch | Result |
|---|---|
| Scope | F4 resolved |
| Tech choices | no issue found |
| Missing scenarios | F1, F3 resolved |
| Testability | F2, F4 resolved |
| Two-test-level runner coverage | no issue found |
| E2E fidelity | no issue found |
| Interaction Coverage | F1 resolved |
| Risk | F3 resolved |
| Use-case and Persona context | F7 no issue found |
| Decision ledger | F8 no issue found |
| Component interfaces and Components | F9 no issue found |
| Decision timing | F8 no issue found |
| Ise rebuild decision | F10 no issue found |
| Visual design contract | F12 no issue found |
| Deferrals | F15 no issue found |
| Persona review | F12 no issue found |
| Interface classification | F12 no issue found |
| ADR qualification | F13 no issue found |
| Architecture documentation (arc42) | F13 no issue found |
| Ubiquitous language | F14 no issue found |
| Structural model | F14 no issue found |

DESIGN-REVIEW: PASS
