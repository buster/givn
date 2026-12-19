# Design Review: png-only-screen-references

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the delta cover exactly the proposal's solution, with nothing extra or missing? | Closed: the delta changes the PNG-only reference rule, TUI reference steps and promotion, guidance and template wording, SVG refusals, and the terminal PNG dimension check. Unrelated timeline SVG, historical archives, and consumer repositories stay out of scope. |
| 2 | Tech choices | Is removing the extension type and SVG parser the right fit, with no simpler alternative? | Closed: PNG is the only accepted format, so an enum with one variant and a format switch would be dead structure. Removing `ReferenceExtension`, the SVG parser, and the extension-conflict branch leaves one path; no dependency change is needed because `quick-xml` remains for Cobertura. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed after adding TUI PNG lint, TUI SVG reference-step refusal, TUI PNG dimension validation, and guidance/template assertions that `.png` is present and `<ext>`/`.svg` are absent. The SVG path refusal is covered in lint, reference-step validation, and review. |
| 4 | Testability | Can every scenario fail in RED with concrete assertions, and are strict mode and single-scenario command named? | Closed: every Then asserts exit status, stdout, stderr, a canonical file name, or a PNG header result. `design.md` names cucumber-rs `.fail_on_skipped()`, the non-empty step-body discipline, and the single-scenario cargo command. |
| 5 | Two-test-level runner coverage | Does the runner execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` executes `givn/specs/**` and the delta through `tests/features_runner.rs`; `./run-tests.sh --e2e` executes the standalone `e2e` package. Both are unchanged. |
| 6 | E2E fidelity | Are the interaction scope, CLI interface, driver, and primary-assertion rules applied without redefinition? | Closed: all relevant interfaces are CLI processes driven through `GIVN_BIN` or the compiled binary. No browser or lower-level substitute is introduced; existing `@e2e` scenario titles and inventory entries are unchanged. |
| 7 | Interaction Coverage | Does every inventory entry touched by the change have a matrix row? | Closed: `design.md` lists rows for screen-descriptions, visual-reference-step, visual-design-contract, prose-consolidation, visual-review-gate, screen-reference-promotion, visual-contract-migration, and verify-rebuild-visuals, each naming its existing `@e2e` title and CLI driving mechanism. |
| 8 | Risk | What is the most likely implementation failure, and what mitigates it? | The fixture helpers may still emit `.svg` for TUI or one code path may derive an extension from the interface. Mitigation: remove the extension enum and parser, make all paths use the literal `.png`, update both `tests/` and `e2e/` fixture helpers, and add guidance assertions that fail on `<ext>` or `.svg`. |
| 9 | Use-case and Persona context | Are use-case identity, capability ownership, typed relationships, and Persona coverage consistent? | Closed: the existing use cases and capabilities own the behavior; no new use case or relation is invented. `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner` are the relevant review lenses; no Persona is promoted or invented. |
| 10 | Decision ledger | Does every proposal `D<n>` resolve or carry an owner? | Closed: the proposal records no open question IDs (`None`). The design's Decisions section records the implementation choices and no carried item. |
| 11 | Component interfaces and Components | Does every touched consumer use case map to a Component interface and one implementing Component? | Closed after adding the `EffectiveGuidance` row: `ScreenDescriptions`, `VisualReferenceSteps`, `VisualReviewGate`, `ScreenReferencePromotion`, `RebuildVisuals`, `EffectiveGuidance`, and `VisualMigrationChange` map to one implementing Component each with no speculative split. |
| 12 | Decision timing | Is any foundational question answered by usage or speculative abstraction built? | Closed: all questions are settled from the user's PNG-only direction and existing code; no carried decision, no placeholder abstraction, and no future-use method is planned. |
| 13 | Ise rebuild decision | Does the change maintain `source:` and respect the configured rebuild guidance? | Closed: `source:` already covers `src/**` and `tests/**`; touched assets, docs, and specs are retained or outside replaceable roots, with no overlap or removed entry. `guidance.default_rebuild` is `false`, so the change records no rebuild decision, no axes, and no clean/check evidence. |
| 14 | Visual design contract | Is a rendered screen introduced or visibly changed? | Closed: `design.md` records `Visual change: none` with reason "guidance, specification, and validation only; no rendered screen changes". The durable visual structure exists, and no screen or canonical reference changes. |
| 15 | Deferrals | Is any mandatory check deferred without an operator decision? | Closed: no deferral is recorded or planned. |
| 16 | Persona review | Is Persona relevance recorded without an artificial `PERSONAS:` entry? | Closed: the change alters CLI guidance and validation, so the three named Personas inform review; because `Visual change: none` is recorded, no artificial `PERSONAS:` entry is invented. |
| 17 | Interface classification | Does the opposite interface classification challenge hold? | Closed: Givn declares `cli` and `web`; this change touches no browser-rendered screen, so no browser driver plan is required and no HTTP substitution is introduced. |
| 18 | ADR qualification | Does the durable PNG-only contract belong in an ADR? | Closed: the assessment records architectural commitment (durable screen-reference format), real alternatives (PNG/SVG optional or web-PNG/TUI-SVG), durable consequence (SVG-holding projects must re-record), and existing-decision search. Route `AMEND_ADR` to `docs/arc42/adr/ADR-010-manifest-overlay.md`, which now records the PNG-only amendment. |
| 19 | Architecture documentation (arc42) | Does the 12-row assessment hold, and are affected chapters updated? | Closed: all 12 rows have an explicit Yes/No and reason. Opened chapters 02, 05, 06, 08, 09, 11 and glossary contain matching PNG-only statements; no ASCII art is introduced; no unrecorded architecture fact appears. |
| 20 | Ubiquitous language | Is the glossary current and used consistently? | Closed: `docs/glossary.md` defines `Screen reference` as the canonical rendered PNG image; `Screen reference`, `Screen capture size`, and `Visual evidence` stay distinct throughout the artifacts. |
| 21 | Structural model | Does the change alter boundaries or relationships? | Closed: no aggregate, bounded context, or external relationship changes; `docs/domain-model.md` stays unchanged rather than receiving a no-op edit. |

## Outcome

All plan-review branches are walked and resolved. No user question remains:
the user fixed PNG-only guidance and the absence of an SVG option, and every
other question is answered from the repository. The design is updated for the
`EffectiveGuidance` Component row; no delta scenario is added with unresolved
step definitions after implementation.

DESIGN-REVIEW: PASS
