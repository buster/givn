Review kind: self-review
Author: maki (deepseek/deepseek-flash)
Reviewer context: maki (deepseek/deepseek-flash), same context

# Design review: fix-readonly-dirty-check

## Ranked questions

No questions. The plan's scope, technical choice, and evidence are settled by the proposal and design; the branches below record the interrogation.

## Branch findings

### Scope

No issue found. The proposal asks for a read-only clean-state witness. The spec adds one component scenario, the design changes one shared Git helper, and the unit test protects the same behavior. No sandbox wrapper, recovery automation, Fossil change, or archive staging change is included.

### Tech choices

No issue found. `GIT_OPTIONAL_LOCKS=0` in `run_git` suppresses the optional index lock for `git status`. `git diff` still writes the index with optional locks disabled, so `changed_since` runs against a temporary copy of the resolved index; that preserves the diff's stat-refresh semantics without touching the real index. A per-command flag would leave status with the same side effect. Required locks remain available.

### Missing scenarios

No issue found. The proposal's observable outcome is the byte-identical index after a dry run. The new scenario asserts success, the existing report values, and the unchanged index. Existing refusal and dirty-path scenarios remain unchanged. The archive, check-tasks, and upgrade paths share the same helper and are covered by the existing suites plus the unit test.

### Testability

No issue found. The unit test records the index, changes only a tracked file's modification time, runs `dirty_entries` and `changed_since`, and compares the index bytes. It fails without the temporary-index change and passes with it because `changed_since` runs `git diff`, the proven write path; it also asserts a content edit is still reported. The component scenario passes before the fix in the installed Git because `git status` does not take the optional lock for this fixture; it remains a protection for the clean-command witness. The component scenario binds `the developer records the Git index and touches "<path>"` and `the Git index is unchanged` in `tests/steps/clean_replaceable_source_steps.rs`; the Then step compares concrete bytes. Strict mode is `.fail_on_skipped()` in `tests/features_runner.rs:58`. The single-scenario command is recorded in design.md.

### Two-test-level runner coverage

No issue found. `verify.command` is `./run-tests.sh --non-e2e`, which executes the delta through `tests/features_runner.rs`; `verify.e2e_command` remains `./run-tests.sh --e2e`. The change does not replace a source root, and the delta adds no `@e2e` scenario. The archive still runs both levels over the merged corpus.

### E2E fidelity

No issue found. The capability already has its `@e2e` smoke test: `Developer cleans the whole replaceable source from the working tree`. The new scenario is a component-level variant of the same dry-run action and is not tagged `@e2e`, so it does not create a second inventory entry or a duplicate E2E action.

### Interaction coverage

No issue found. The owning use case's inventory has one `clean-replaceable-source` entry. The design now carries the Interaction Coverage Matrix row for it; the new component scenario is recorded as variant evidence, not as a replacement E2E.

### Risk

No issue found. The most likely failure is a mistaken belief that `GIT_OPTIONAL_LOCKS=0` also blocks required writes. Mitigation: the full non-e2e and e2e suites exercise archive staging, managed upgrade staging, and the local-only rules transition; the design states the boundary explicitly.

### Use-case and Persona context

No issue found. The owning use case is `rebuild-in-working-tree`, capability `clean-replaceable-source`. Its goal, flow, guarantees, typed relationships, and Persona references are preserved. The rule and example added for the read-only witness do not change the actor model. The confirmed Personas are developer--primary-user, agent--technical-role, and givn-maintainer--owner; the design records their relevance and evidence.

### Decision ledger

No issue found. The proposal records no open question, so the design's Decisions section correctly has no `D<n>` entry. The implementation choices are recorded in the design without inventing a decision question.

### Component interfaces and Components

No issue found. KISS precedence applies: one internal helper with one external dependency (`git`) and no complex business rules. The change declares no Component interface, no adapter, and no composition root change; the subsection is correctly deleted.

### Decision timing

No issue found. The lock behavior is a foundational implementation choice because the scenario depends on it, and it is answered now. No carried decision exists, and no speculative abstraction was introduced.

### Ise rebuild decision

No issue found. The change does not rebuild source; it records no rebuild axis and no rebuild-context value. The persisted state and consumers are unchanged.

### Visual design contract

No issue found. `Interface: none` is correct: the change renders no screen and changes no existing report text. The opposite classification does not hold because no browser-rendered or terminal-rendered screen is introduced. `Interface: none` is exempt from the Persona verdict gate.

### ADR qualification

No issue found. The lock choice has no lasting component, contract, dependency, deployment, or migration boundary. Its canonical home is `design.md` plus section 8.18 of the crosscutting concepts. No ADR candidate exists, so no MADR entry is required.

### Architecture documentation

No issue found. `arc42.md` walks all 12 chapters with explicit Yes/No and reasons. Only chapter 8 is marked Yes, and `docs/arc42/08-crosscutting-concepts.md` section 8.18 now states the read-only witness and the retained required locks. The opened chapter contains no ASCII art diagram.

### Ubiquitous language

No issue found. The change uses the established terms clean-state witness, working tree, and version-control backend. "Index" is a technical Git term, documented for users in `docs/reference.md`; the domain glossary is correctly unchanged.

### Structural model

No issue found. No boundary, aggregate, or relationship changes. `docs/domain-model.md` is unchanged.

## Design updates applied

No design changes were required by this review. The Interaction Coverage Matrix was added before sign-off.

DESIGN-REVIEW: PASS
