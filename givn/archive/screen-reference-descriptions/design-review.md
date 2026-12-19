# Design Review: screen-reference-descriptions

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the plan cover the requested short descriptions without changing renderer, paths, or approval behavior? | Closed: no change |
| 2 | Tech choices | Is extending `ScreenDescriptions` the simplest fit? | Closed: no change |
| 3 | Missing scenarios | Are the refusal and guidance rules covered, and does the valid path remain covered? | Closed: no change |
| 4 | Testability | Can both new scenarios fail before the implementation with concrete assertions? | Closed: no change |
| 5 | Two-test-level runner coverage | Do the regular and e2e runners cover retained and delta scenarios? | Closed: no change |
| 6 | E2E fidelity | Does the existing `@e2e` scenario remain the real CLI action, with variants kept regular? | Closed: no change |
| 7 | Interaction Coverage | Does the touched inventory entry have one matching matrix row? | Closed: no change |
| 8 | Risk | What is the likely failure mode? | Closed: fixture and legacy-archive boundaries recorded |
| 9 | Use-case and Persona context | Does the existing use-case contract and confirmed Personas support the change? | Closed: no change |
| 10 | Decision ledger | Does every proposal `D<n>` resolve? | Closed: none open |
| 11 | Component interfaces and Components | Is the deleted Component subsection valid? | Closed: no change |
| 12 | Decision timing | Is any foundational question carried? | Closed: no change |
| 13 | Ise rebuild decision | Is the non-rebuild decision valid and source boundary unchanged? | Closed: no change |
| 14 | Visual design contract | Does `Visual change: none` hold? | Closed: no change |
| 15 | Deferrals | Was any mandatory check deferred? | Closed: none |
| 16 | Persona review | Are the relevant Persona lenses recorded? | Closed: no change |
| 17 | Interface classification | Is the CLI classification correct? | Closed: no change |
| 18 | ADR qualification | Does the canonical-artifact route hold? | Closed: no change |
| 19 | Architecture documentation (arc42) | Are all 12 rows complete and affected chapters current? | Closed: no change |
| 20 | Ubiquitous language | Does the glossary hold the terms used by the design? | Closed: no change |
| 21 | Structural model | Does the change alter the structural model? | Closed: no change |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | The proposal asks for a short description of each embedded screen image, for example a setup screen. The plan changes only screen-description parsing, lint refusal, guidance, documentation, fixtures, and Givn's own screen description; path grammar, PNG validation, approval, diff, and archive behavior stay unchanged. |
| Tech choices | `src/visual/screens.rs` already parses the `References` section and validates each canonical link. Extending that parser with a description flag reuses the single validation path and needs no new module or dependency. |
| Missing scenarios | The delta adds `A screen reference without a visible description is refused` and `Design guidance requires a short description for each screen reference`. The valid described case remains covered by the existing `@e2e` scenario after the shared fixture emits described reference lines. |
| Testability | `tests/features_runner.rs` calls `.fail_on_skipped()`. The refusal scenario asserts a non-zero lint exit with the reference path and `description` in stderr; the guidance scenario asserts `short visible description` and `same line` in served design guidance. Both fail against the base tree. |
| Two-test-level runner coverage | `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is `./run-tests.sh --e2e`; both run the shared feature corpus and the delta when selected. |
| E2E fidelity | The touched inventory action is `screen-descriptions`: validate the screen description and embedded references. Its permanent `@e2e` scenario invokes the real `givn lint` CLI; the delta's refusal and guidance checks are variants of the same validation/guidance action and add no new `@e2e` scenario. |
| Interaction Coverage | The design matrix maps the one touched inventory entry to the existing `@e2e` scenario `Consumer validates the screen description and embedded references`, with `GIVN_BIN` invoking `givn lint`; no other inventory entry changes. |
| Risk | Highest likelihood: a fixture builder or the repository's own Screen description is left with a bare image line, breaking valid fixtures or `givn lint`. Mitigation: both regular and e2e support helpers emit descriptions, the dev-report screen description is updated, and the no-description case has a dedicated negative scenario. Historical archives are not rewritten. |
| Use-case and Persona context | `describe-screens` owns `screen-descriptions`; the delta stays under `givn/changes/screen-reference-descriptions/specs/describe-screens/`. Its goal is one outcome, the Developer is the primary actor, `Includes: none`, `Extends: none`, and confirmed Personas are `developer--primary-user`, `external-contributor--open-source-consumer`, and `givn-maintainer--owner`. |
| Decision ledger | The proposal has no `D<n>` question. The design records D1-D5 as answered technical decisions and no carried decision. |
| Component interfaces and Components | The design deletes the subsection: one existing validation module and no new Component interface or adapter, which KISS precedence permits. |
| Decision timing | No carried question exists; no scenario depends on an open decision. |
| Ise rebuild decision | `givn/ise.yaml` resolves `guidance.default_rebuild: false`; the change does not rebuild and records no rebuild decision or axis. `src/visual/screens.rs` remains within `source: src/**`; no path is added or moved and no `keep:` or `e2e:` entry is removed or overlapped. |
| Visual design contract | `Visual change: none` with reason "screen-description validation, guidance, and documentation only; no rendered screen changes" holds. No HTML, CSS, or JavaScript screen is introduced or changed. |
| Deferrals | None. |
| Persona review | The three confirmed Personas are recorded with relevance and evidence; no artificial `PERSONAS:` entry is added because there is no rendered screen. |
| Interface classification | The interface is the CLI (`givn lint` and `givn instructions design`); no browser surface exists. |
| ADR qualification | `arc42.md` records the qualification once: no lasting architectural commitment, a real local alternative (enforce visible descriptions versus leave author discretion), and no migration or boundary change. Existing-decision search found no reference-description ADR; route `CANONICAL_ARTIFACT` to `docs/arc42/02-architecture-constraints.md` TC-57 with rationale in `design.md`. |
| Architecture documentation (arc42) | The 12-row table has an explicit Yes/No and reason per row. Chapters 02, 06, and 08 and the glossary were opened; each matches the design's visible-description rule and the example. No ASCII art or pseudo-diagram appears. No "No" chapter owns a missing fact and no ADR downside requires chapter 11. |
| Ubiquitous language | `Screen description`, `Screen reference`, `Screen state`, and `References` already exist in `docs/glossary.md`; the definition of `Screen description` is updated to include the required visible descriptions, and no new term is invented. |
| Structural model | `docs/domain-model.md` maps the visual contract boundary; this validation rule adds no context, aggregate, external system, or relationship, so the model stays unchanged. |

## Open questions

| # | Question |
|---|---|
| none | No question remained unresolved after codebase exploration. |

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `describe-screens` owns `screen-descriptions`; the delta extends that capability | Closed |
| Typed Includes / Extends relationships | `Includes: none`; `Extends: none`; unchanged | Closed |
| Confirmed Persona coverage | `developer--primary-user`, `external-contributor--open-source-consumer`, `givn-maintainer--owner`; lens table recorded | Closed |
| Actor and Persona distinction | Gherkin actor is the developer; no Persona biography enters a scenario | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Writes and reads screen descriptions; lint names a reference that lacks visible description text | Delta refusal and guidance scenarios |
| `external-contributor--open-source-consumer` | Reads the Markdown and can tell which screen state an image shows | Visible-description rule and updated examples |
| `givn-maintainer--owner` | Maintains parser, guidance, and durable constraint text | D1-D3 and arc42 updates |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 02 architecture-constraints | `docs/arc42/02-architecture-constraints.md` | Yes: TC-57 states the visible-description rule and refusal | None |
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: the `givn lint` row names reference descriptions | None |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: the screen-description paragraph states the same-line visible-description rule and example | None |
| 12 glossary | `docs/glossary.md` | Yes: the `Screen description` definition names visible descriptions of depicted states | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches design.md, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No".
- [x] Every qualified ADR candidate in design.md has a corresponding MADR entry in chapter 09; non-qualifying decisions name exactly one canonical target.
- [x] Every actionable, unresolved MADR downside has a counterpart entry in chapter 11 (not applicable: no new ADR).
- [x] Every ADR candidate uses the concise qualification recorded once in the change assessment and names its route-specific target; `Must be shared` is supporting evidence only.
- [x] The first change that introduces arc42 established all twelve chapters; this change checks only its affected chapters.

ARC42 CONFORMANCE: CLEAN

## Design updates

| Artifact | Change summary |
|---|---|
| `design.md` | Initial reviewed plan; no changes after review |
| `specs/describe-screens/screen-descriptions.feature` | Initial delta scenarios; no additional scenario needed after exploration |
| `proposal.md` | No change; scope matches the review |

## Small technical adjustments after sign-off

A small technical detail that leaves observable behavior, external contracts,
and Component interfaces unchanged is recorded in `design.md` and checked by the
final review. A substantive plan change requires this review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change screen-reference-descriptions` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

DESIGN-REVIEW: PASS
