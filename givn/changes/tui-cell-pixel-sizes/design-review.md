# Design Review: tui-cell-pixel-sizes

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the delta cover exactly the proposal's solution, with nothing extra or missing? | Closed: the delta covers the TUI `{cells,pixels}` token schema and refusals, cell-keyed canonical paths, pixel-based review and rebuild validation, guidance/template wording, and positive/negative TUI screenshot scenarios. Web tokens, unrelated SVG output, and historical archives stay out of scope. |
| 2 | Tech choices | Are `CellSize` and `PixelSize` with a string canonical key the right fit, with no simpler alternative? | Closed: both types carry the two distinct dimensions and parse/display logic; the path key remains a validated `WxH` string because the canonical path does not know the interface until tokens resolve it. No new dependency or schema version is needed. |
| 3 | Missing scenarios | Are observable behaviours implied by the proposal absent from the spec? | Closed after adding malformed TUI token entries, valid TUI token lint, guidance assertions, real-pixel review pass, cell-count-pixel review refusal, and both TUI rebuild outcomes. Web token and first-change scenarios remain permanent coverage. |
| 4 | Testability | Can every scenario fail in RED with concrete assertions, and are strict mode and single-scenario command named? | Closed: every Then asserts exit status, stdout/stderr content, token bytes, or a concrete pixel-dimension finding. `design.md` names cucumber-rs `.fail_on_skipped()`, non-empty step bodies, and the single-scenario command. |
| 5 | Two-test-level runner coverage | Does the runner execute the retained component corpus and the delta? | Closed: `./run-tests.sh --non-e2e` executes `givn/specs/**` and the delta through `tests/features_runner.rs`; `./run-tests.sh --e2e` executes the standalone `e2e` package. Both stay unchanged. |
| 6 | E2E fidelity | Are interaction scope, CLI interface, driver, and primary-assertion rules applied without redefinition? | Closed: all relevant interfaces are CLI processes. The delta adds no new `@e2e` scenario title and does not alter an interaction action; existing `@e2e` scenarios keep their real stdout/exit-code assertions. |
| 7 | Interaction Coverage | Does every inventory entry touched by the change have a matrix row? | Closed: `design.md` lists rows for visual-tokens, screen-descriptions, visual-reference-step, visual-design-contract, visual-review-gate, screen-reference-promotion, and verify-rebuild-visuals with existing `@e2e` titles and CLI driving mechanisms. |
| 8 | Risk | What is the most likely implementation failure, and what mitigates it? | A code path may still compare `cells` to PNG pixels, or fixtures may still generate cell-count PNGs. Mitigation: remove the shared size type, resolve pixels through `VisualTokens`, use cell-to-pixel fixture mapping, and add mismatch scenarios that assert both expected pixels/cells and actual pixels. |
| 9 | Use-case and Persona context | Are use-case identity, capability ownership, typed relationships, and Persona coverage consistent? | Closed: existing use cases and capabilities own the behavior; no new use case or relationship is invented. `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner` remain review lenses; no Persona is promoted or invented. |
| 10 | Decision ledger | Does every proposal `D<n>` resolve or carry an owner? | Closed: the proposal records no open question IDs (`None`); `design.md` records implementation decisions D1-D7 and no carried item. |
| 11 | Component interfaces and Components | Does every touched consumer use case map to a Component interface and one implementing Component? | Closed: `VisualTokens`, `ScreenDescriptions`, `VisualReferenceSteps`, `VisualReviewGate`, `RebuildVisuals`, `ScreenReferencePromotion`, and `EffectiveGuidance` each map to one implementing Component with no speculative split. |
| 12 | Decision timing | Is any foundational question answered by usage or speculative abstraction built? | Closed: the canonical path key and validation behavior are settled from the user's expected behavior and existing code; no carried decision or future-use method is planned. |
| 13 | Ise rebuild decision | Does the change maintain `source:` and respect configured rebuild guidance? | Closed: `source:` already covers `src/**` and `tests/**`; touched assets, docs, and specs are retained or outside replaceable roots. `guidance.default_rebuild` is `false`, so the change records no rebuild decision, axes, or clean/check evidence. |
| 14 | Visual design contract | Is a rendered screen introduced or visibly changed? | Closed: `design.md` records `Visual change: none` with reason "token schema, validation, guidance, and specification only; no rendered screen changes". The durable visual structure exists. |
| 15 | Deferrals | Is any mandatory check deferred without an operator decision? | Closed: no deferral is recorded or planned. |
| 16 | Persona review | Is Persona relevance recorded without an artificial `PERSONAS:` entry? | Closed: the change alters CLI guidance and validation; the three named Personas inform review. Because `Visual change: none` is recorded, no artificial `PERSONAS:` entry is invented. |
| 17 | Interface classification | Does the opposite interface classification challenge hold? | Closed: Givn declares `cli` and `web`; this change touches no browser-rendered screen, so no browser driver plan is required and no HTTP substitution is introduced. |
| 18 | ADR qualification | Does the token and capture-size refinement belong in an ADR? | Closed: the assessment records architectural commitment (durable token and capture contract), real alternatives (shared size versus paired cells/pixels), durable consequence (consumer TUI tokens and screenshots must update), and existing-decision search. Route `AMEND_ADR` to `docs/arc42/adr/ADR-010-manifest-overlay.md`. |
| 19 | Architecture documentation (arc42) | Does the 12-row assessment hold, and are affected chapters updated? | Closed: all 12 rows have an explicit Yes/No and a reason; opened chapters 02, 05, 06, 08, 09, 11 and glossary carry matching cell/pixel content; no ASCII art is introduced. |
| 20 | Ubiquitous language | Is the glossary current and used consistently? | Closed: `docs/glossary.md` defines `Cell size`, `Pixel size`, and the updated `Screen capture size`; specs, design, guidance, and code use the same vocabulary. |
| 21 | Structural model | Does the change alter boundaries or relationships? | Closed: no aggregate, bounded context, or external relationship changes; `docs/domain-model.md` stays unchanged rather than receiving a no-op edit. |

## Outcome

All plan-review branches are walked and resolved. No user question remains:
the expected behavior fixes canonical TUI paths to cell grids and resolves
pixels from tokens. The design is complete; no delta scenario is left with an
unresolved step definition after implementation.

DESIGN-REVIEW: PASS
