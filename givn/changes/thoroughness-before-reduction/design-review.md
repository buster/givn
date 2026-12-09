# Design review: thoroughness-before-reduction

Review kind: independent
Author: orchestrator
Reviewer context: independent-reviewer (fresh context)

One review context performs this design review and the final review. No
operator question was needed: every finding was answerable from the codebase
and the operator's recorded answers to proposal D1, D2, and D3.

## Findings

### F1: The retained modular-boundaries scenario had no planned home (resolved)

- Branch: Testability, Scope, Missing scenarios.
- Evidence: `tests/steps/serve_extended_rules_steps.rs:1432` asserts the
  markers `cohesive responsibility modules`, `narrow Component interfaces`,
  `external adapters separate`, `compose them in one explicit root`, and
  `dependency direction`; `narrow_module_api_is_acceptable` at line 1451
  asserts the narrow-module sentence. `assets/instructions/architecture-principles.md`
  carried neither sentence, and the design only appended the effort sentence.
  The delta serves `architecture-principles` for that scenario, so the
  modified scenario would fail GREEN.
- Resolution: `design.md` now moves the `dev-principles` modular-boundaries
  paragraph to `architecture-principles` as
  `## Modular boundaries from the first implementation`. The delta keeps its
  two Thens. The dropped `does not demand hypothetical providers or plugin
  registries` assertion moves to the new steps folded-rules scenario, which
  owns that rule after the retirement.

### F2: The Interaction Coverage Matrix omitted twelve inventory entries (resolved)

- Branch: Interaction Coverage, Missing scenarios, Use-case context.
- Evidence: the routed capabilities carry 19 inventory entries across
  `initialize-project`, `obtain-effective-guidance`, `create-change`,
  `fragments`, and `upgrade-a-project`; the design listed 7 rows. The omitted
  entries included the interactive init selection, addon disable and listing,
  the step-guidance id, the session-start guidance, both `prose-consolidation`
  entries, and all five `apply-a-managed-upgrade` entries.
- Resolution: the matrix now lists all 19 entries with the existing `@e2e`
  scenario, real interface, and driving mechanism. No new scenario, tag, or
  inventory entry is added. The section states that `prose-consolidation` and
  `apply-a-managed-upgrade` keep their existing scenarios because this change
  adds no delta for them.

### F3: The word-budget arithmetic used lexical words, not the scenario's tokens (resolved)

- Branch: Testability, Risk.
- Evidence: `tests/steps/default_all_addons_steps.rs:803` counts
  `split_whitespace` on the block slice, which includes the opening
  `<!-- givn:begin:communication-policy -->` marker. The planned body is 294
  tokens (297 minus 20 plus 17, including the list marker), so the block is
  297, not 293.
- Resolution: `design.md` D7 and the word-budget boundary row now record 297
  tokens against the 300-token scenario, with a 3-token margin.

### F4: The review instruction already has item 5 (resolved)

- Branch: Testability.
- Evidence: `assets/instructions/review.md` numbers the implementation
  evidence check 0 through 9; item 5 is the `@e2e` Then review.
- Resolution: `design.md` now adds item 10, `Effort shortcuts and removable
  output`, not a colliding item 5.

### F5: The design counted three semantic replacements; the delta has four (resolved)

- Branch: Missing scenarios, Risk.
- Evidence: `enable-optional-addons.feature` marks three scenarios
  `@givn.modified`, including
  `The communication block binds documentation to named artifacts`;
  `serve-extended-rules.feature` marks one. The design listed three.
- Resolution: `design.md` lists four replacements and states that the
  permanent communication body is updated in the same batch.

### F6: The runner sentence claimed one non-e2e run covers the corpus and the delta (resolved)

- Branch: Two-test-level runner coverage, Testability.
- Evidence: `run-tests.sh:51` selects one `GIVN_FEATURES` path.
  `givn check tasks` sets it to the change's `specs` at
  `src/cli/check.rs:718`; a bare `./run-tests.sh --non-e2e` runs
  `givn/specs`.
- Resolution: `design.md` states the separate runs: the retained corpus by
  default, the delta under `givn check tasks`.

### F7: The report binding edit was incomplete (resolved)

- Branch: Testability.
- Evidence: the delta has
  `the report names the domain-modeling and givn-challenge skills` and
  `the report does not name the dev-principles skill`;
  `tests/steps/default_all_addons_steps.rs:674` binds the old positive phrase.
  The design only said to replace it with the negative phrase.
- Resolution: `design.md` splits the binding: a positive assertion for the
  two remaining skills and a negative assertion for dev-principles.

### F8: The manifest list was misnamed (resolved)

- Branch: Scope, Tech choices.
- Evidence: the manifest constant is `Addons::BUILT_IN` at
  `src/config/manifest.rs:311`. `BUILT_IN_KEYS` is an e2e test constant at
  `e2e/tests/steps/run_upgrade_steps.rs:529`.
- Resolution: `design.md` names `Addons::BUILT_IN` in D2 and the legacy-key
  boundary row.

### F9: The InstructionCatalogue implementation named only its tables (resolved)

- Branch: Component interfaces and Components.
- Evidence: `run_artifact` at `src/cli/instructions.rs:52` performs the
  retirement refusal and the cascade; the two tables alone do not implement
  the interface.
- Resolution: the component table now names `run_artifact` and both id
  tables.

### F10: The rebuild decision named only init and sync consumers (resolved)

- Branch: Ise rebuild decision, Component interfaces.
- Evidence: `src/cli/agents_block.rs` is deleted and rebuilt, but it also
  serves the `communication-policy` block through
  `src/skills/targets.rs:362` and the README badge through
  `src/cli/coverage_gate.rs:74`. D4 named only `project_hint`.
- Resolution: D4 now names those consumers and requires the rebuild to
  preserve `apply`, `apply_after_title`, and `remove`, with the block and the
  badge as the output contract.

### F11: Four line references were stale (resolved)

- Branch: Tech choices.
- Evidence: `apply_after_title` is at `agents_block.rs:30`, not 27;
  `### Simplify` is at `challenge.md:26`, not 27;
  `first_production_implementation` is at
  `serve_extended_rules_steps.rs:1418`, not 1419; the challenge binding starts
  at `default_all_addons_steps.rs:538`, not 539.
- Resolution: corrected in `design.md`.

### F12: The instruction-reference claim was imprecise (resolved)

- Branch: Testability.
- Evidence: `tests/common/instruction_references.rs:287` reads
  `assets/instructions/*.md` for the shipped id set, but
  `served_instruction_sources` resolves directions through the built binary.
  Deleting the asset alone does not create a dangling direction; the
  `challenge` direction and the policy entry are separate defects.
- Resolution: `design.md` now states the asset set, the binary resolution, and
  the three edits together.

### F13: The addon matrix row named the wrong command (resolved)

- Branch: E2E fidelity.
- Evidence: the listed `@e2e` scenario is
  `Consumer enables the outline addon and it is listed as enabled`; the row
  said `givn addons enable communication_policy`.
- Resolution: the row now runs `givn addons enable outline`.

### F14: The refresh scenario passes immediately (resolved)

- Branch: Testability.
- Evidence: `src/cli/project_hint.rs:48` already uses `agents_block::apply`,
  and `upsert_block` replaces an existing block in place. The new refresh
  scenario asserts behavior the code already has.
- Resolution: `design.md` records the scenario as an immediate-pass regression
  guard, not a RED-first requirement. The first-insertion and quote scenarios
  still fail RED.

### F15: The custom dev-principles report did not assert the replacement target (resolved)

- Branch: Testability, Risk.
- Evidence: the delta's custom-skill scenario asserted `manual transition` and
  the path name but not the replacement. D6 maps `givn-dev-principles` to
  `givn-steps`, so a lookup that still printed `givn-start` would pass.
- Resolution: the delta now asserts `stdout contains "givn-steps"`.
  `design.md` records the assertion in the step plan and the traceability row.

### F16: The design's own added-scenario count was wrong (resolved)

- Branch: Scope, Missing scenarios.
- Evidence: the delta carries eleven `@givn.added` scenarios, not four.
- Resolution: `design.md` now says eleven.

### F17: Testability mechanics (no issue found)

- Branch: Testability.
- Evidence: strict mode is `.fail_on_skipped()` in
  `tests/features_runner.rs:58` and `:163`; the stub is
  `unimplemented!("TODO")` replaced before GREEN; the single-scenario command
  is `GIVN_FEATURES=... cargo test --locked --test features_runner -- --exact
  '<path>::<title>'`, which matches the exact-unit path at
  `tests/features_runner.rs:43-50`. Every Then asserts a named file, marker,
  or served text.

### F18: Two-test-level runner coverage (no issue found)

- Branch: Two-test-level runner coverage.
- Evidence: `./run-tests.sh --non-e2e` runs the retained `givn/specs/**`
  component corpus by default; `./run-tests.sh --e2e` runs the declared
  `e2e/` package; `givn check tasks` runs the change's `specs/**`. The delta
  binds every phrase in the permanent per-capability files under
  `tests/steps/`. No source root is replaced beyond the D4 rebuild, whose
  coupled step definitions stay in `tests/steps/`.

### F19: E2E fidelity (no issue found)

- Branch: E2E fidelity.
- Evidence: the change adds no user action, so no new `@e2e` scenario is
  correct. Every existing `@e2e` scenario drives the real CLI and reads the
  written files. No browser driver applies. The init `@e2e` fixture writes
  human-authored instructions with a heading; its scenario does not assert
  the old contiguous byte sequence, so the new first-insertion position does
  not break it. The resync `@e2e` fixture keeps an existing block, and that
  path replaces in place.

### F20: Risk (no issue found)

- Branch: Risk.
- Evidence: the highest risks were the retained modular-boundaries scenario
  and the 3-token word margin, both now recorded and testable. A second risk
  is the D4 rebuild deleting `src/cli/agents_block.rs`; D5 keeps
  `apply_after_title` and `upsert_after_title` byte-compatible for the
  coverage badge, and the communication block keeps `apply`. The coverage
  replay exercises both call sites.

### F21: Use-case and Persona context (no issue found)

- Branch: Use-case and Persona context.
- Evidence: the change preserves the owning use cases `initialize-project`,
  `obtain-effective-guidance`, `create-change`, `fragments`, and
  `upgrade-a-project`; capability ownership and typed relationships are
  unchanged. The init and obtain-effective-guidance rules now state the
  placement and retirement behavior. The confirmed Personas are
  `developer--primary-user`, `agent--technical-role`, and
  `givn-maintainer--owner`; no Persona is invented or promoted, and no
  biography is used as a Gherkin actor.

### F22: Decision ledger and decision timing (no issue found)

- Branch: Decision ledger, Decision timing.
- Evidence: proposal D1, D2, and D3 are answered and resolved by design D1,
  D2, and D3. Design D4 through D7 are implementation choices, not carried
  questions. The proposal has no seed path, so no seed reference applies. No
  scenario depends on a carried answer, and no speculative abstraction is
  built.

### F23: Component interfaces (no issue found)

- Branch: Component interfaces and Components.
- Evidence: `ManagedStartupBlock`, `InstructionCatalogue`, and
  `GeneratedSkillSet` each have one consumer use case, one consumer surface,
  and one implementing Component. The block writer is one responsibility;
  its other call sites are existing consumers whose surface D5 preserves. The
  change adds no external adapter and no method for a future use case.

### F24: Ise rebuild decision (no issue found)

- Branch: Ise rebuild decision.
- Evidence: `ise` is effective and `default_rebuild: true`. D4 records one
  Ise rebuild decision with `Rebuild scope: component`, `Rebuild access:
  working-tree`, and `Rebuild outcome: adopt`, plus the consumers, no
  persisted state, and the rebuild boundary. The enforced record says
  `Rebuild decision: rebuild`, targets `src/cli/agents_block.rs` and
  `src/cli/project_hint.rs`, and records `Rebuild execution: same context`
  after F29. Both targets match `source: src/**`; the
  `keep:` and `e2e:` entries do not match them. The inspected paths are
  `src/cli/agents_block.rs`, `src/cli/project_hint.rs`,
  `src/cli/instructions.rs`, `src/skills/render.rs`,
  `src/skills/targets.rs`, and `tests/steps/`; `givn/ise.yaml` covers the
  source paths under `source: src/**` and `source: tests/**`. No skip marker
  is required.

### F25: Visual contract, interface classification, and Persona review (no issue found)

- Branch: Visual design contract, Interface classification, Persona review.
- Evidence: the design records `Interface: terminal`, viewports not
  applicable, and the three confirmed Personas with relevance and evidence.
  The visible surface is served CLI text, generated `AGENTS.md` blocks, and
  generated skill files. No browser screen exists, so the Web UI
  classification does not hold.

### F26: ADR qualification and arc42 documentation (no issue found)

- Branch: ADR qualification, Architecture documentation (arc42).
- Evidence: `arc42.md` has all 12 rows with an explicit Yes or No and a
  reason. Chapters 05, 06, and 08 carry the placement, runtime, and retirement
  facts and are not scaffold text. No chapter contains ASCII box-drawing or
  pseudo-diagrams. Both ADR candidates route to canonical artifacts
  (`initialize-a-project.feature` and `serve-extended-rules.feature`), so no
  MADR is required and chapter 11 needs no new downside. No chapter marked No
  carries an omitted architecture fact.

### F27: Ubiquitous language and structural model (no issue found)

- Branch: Ubiquitous language, Structural model.
- Evidence: `docs/glossary.md` holds the domain terms the design uses:
  `Component`, `Component interface`, `Design`, `Review`, `Change`, and
  `Capability`. `Instruction`, `Skill`, `Stack instruction`, and `Managed
  block` are technical terms in `docs/internals-glossary.md`, not new domain
  nouns. `docs/domain-model.md` models use-case structure; the change alters
  no bounded context, aggregate, external system, or relationship, so no
  model edit is required.

### F29: The fresh-context rebuild claim had no development-record reference (resolved)

- Branch: Ise rebuild decision, Testability.
- Evidence: the enforced record claimed `Rebuild execution: fresh context`, but
  `givn/history/events.jsonl` holds no change-scoped `kind: session` or
  `kind: subagent` entry for `thoroughness-before-reduction`. `givn check
  review` refuses a fresh-context claim without a matching `Rebuild session:`
  or `Rebuild subagent:` reference, and no such reference exists.
- Resolution: `design.md` and `tasks.md` record `Rebuild execution: same
  context` with the reason. No source, test, or Specification file changed;
  the rebuild targets and their evidence are unchanged.

### F28: Deferrals (no issue found)

- Branch: Deferrals.
- Evidence: none. The operator answered proposal D1, D2, and D3; this review
  asks no new operator question and defers no mandatory check.

## Branch summary

| Branch | Result |
|---|---|
| Scope | F1, F8, F16 resolved |
| Tech choices | F8, F11 resolved |
| Missing scenarios | F1, F2, F5, F16 resolved |
| Testability | F1, F3, F4, F6, F7, F12, F14, F15 resolved; F17 no issue found |
| Two-test-level runner coverage | F6 resolved; F18 no issue found |
| E2E fidelity | F13 resolved; F19 no issue found |
| Interaction Coverage | F2 resolved |
| Risk | F3, F5, F15 resolved; F20 no issue found |
| Use-case and Persona context | F2, F21 no issue found |
| Decision ledger | F22 no issue found |
| Component interfaces and Components | F9, F10, F23 no issue found |
| Decision timing | F22 no issue found |
| Ise rebuild decision | F10, F24, F29 resolved |
| Visual design contract | F25 no issue found |
| Deferrals | F28 no issue found |
| Persona review | F25 no issue found |
| Interface classification | F25 no issue found |
| ADR qualification | F26 no issue found |
| Architecture documentation (arc42) | F26 no issue found |
| Ubiquitous language | F27 no issue found |
| Structural model | F27 no issue found |

DESIGN-REVIEW: PASS
