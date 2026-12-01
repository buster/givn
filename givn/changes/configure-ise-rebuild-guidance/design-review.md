# Design review: configure-ise-rebuild-guidance

Review kind: self-review
Author: agent--technical-role
Reviewer context: self-review in the authoring context

## Findings

### F1: The permanent upgrade scenario conflicts with the backfill (resolved)

- Branch: Missing scenarios.
- Evidence: `tests/steps/run_upgrade_steps.rs:1692-1697` defines `EDITED_ISE_CONFIG` as `keep`/`e2e`/`source` only. The permanent scenario `An upgrade preserves an edited Ise configuration` (`givn/specs/upgrade-a-project/apply-a-managed-upgrade.feature:219-226`) asserts no diff for `givn/ise.yaml`, byte equality, and the `project-owned` report. With the new backfill, a project-edited file without `guidance:` is appended to and staged, so the permanent scenario would fail for the wrong reason.
- Resolution: added `@givn.modified Scenario: An upgrade preserves an edited Ise configuration` with a Given that names a project-edited Ise configuration that already declares `guidance:`. The preservation guarantee now applies to a file that already holds the section, and the new `@givn.added` scenario covers the backfill of a file that lacks it. The fixture gains a `guidance:` block, so the byte-equality assertion still distinguishes a rewrite from a preservation.

### F2: Addon-enable preservation scenarios are unaffected (no issue found)

- Branch: Missing scenarios.
- Evidence: `givn addons enable ise` never calls the backfill; `src/cli/addons.rs::scaffold_ise_config` writes only when the file is absent. `PROJECT_ISE_CONFIG` in `tests/steps/enable_optional_addons_ise_steps.rs:132-135` therefore needs no `guidance:` block, and the three preservation scenarios keep their assertions.

### F3: Appended section versus the served-instruction integrity obligations (no issue found)

- Branch: Testability, Risk.
- Evidence: `givn/specs/fragments/instruction-integrity.feature:349-354` asserts that the served `ise` instruction names six obligations and uses the established vocabulary. It asserts no heading set, no length, and no trailing content. Appending `## Configured Ise guidance` keeps every obligation and every vocabulary term, so the existing integrity scenarios still pass. The mitigation for a stricter future check is that the section is appended, never inserted, so every existing obligation stays at its current position.

### F4: Scope against the proposal (no issue found)

- Branch: Scope.
- Evidence: proposal `Proposed Solution` lists three areas, and the delta covers exactly those: the optional `guidance:` section (`ise-config`), the served guidance and fresh-subagent condition (`serve-extended-guidance` scenarios under `serve-extended-rules` and `ise-rebuild-decision`), and the idempotent backfill plus the enriched scaffold (`apply-a-managed-upgrade` and `enable-optional-addons`). `clean-room`, `discard`, gates, and the addon default are excluded by both documents.

### F5: Tech choices (no issue found)

- Branch: Tech choices.
- Evidence: `src/config/ise.rs` already depends on `serde_yaml_ng` through `from_content`, so resolving `guidance` from `serde_yaml_ng::Value` adds no dependency. A text append reuses the existing `scan_top_level_keys`, which already owns duplicate and unknown key detection. The simpler alternative, a whole-file rewrite, would drop project comments and is rejected in `D2`.

### F6: Testability (no issue found)

- Branch: Testability.
- Evidence: every Then-step asserts a concrete observable value: exit status, the named refusal text, byte equality, the named guidance value, the presence or absence of the fresh-subagent paragraph, and the report wording. The design names the strict-mode mechanism (`fail_on_skipped` in both runners), the pending-step discipline (`@wip` until bindings exist), and the single-scenario command.

### F7: Two-test-level runner coverage (no issue found)

- Branch: Two-test-level runner coverage.
- Evidence: `./run-tests.sh --non-e2e` runs `features_runner` over `givn/specs/**` and the change's delta specs; `./run-tests.sh --e2e` runs the declared `e2e` package. The change replaces no `source:` root, and both levels stay declared in `givn/commands.yaml`.

### F8: E2E fidelity and interaction coverage (no issue found)

- Branch: E2E fidelity, Interaction Coverage.
- Evidence: no `@e2e` tag is added or removed. All five touched capabilities keep their existing normalized inventory entry and their one `@e2e` scenario, and every entry has a row in the design's Interaction Coverage Matrix with a real CLI subprocess as the driving mechanism. The new scenarios are input variants of the same actions.

### F9: Decision ledger (no issue found)

- Branch: Decision ledger.
- Evidence: `D1` and `D2` are answered in the proposal and restated as `Decides D1` and `Decides D2`. `D3` is carried with default Option 1, the trigger (a project whose `givn/ise.yaml` is malformed while `addons.ise` is effective), switch cost (one helper branch in `src/cli/instructions.rs`), and owner (this design). No scenario depends on a different answer, because the `ise-config` scenarios assert `givn lint` refusals rather than instruction fallback.

### F10: Ise rebuild decision (no issue found)

- Branch: Ise rebuild decision.
- Evidence: the change replaces no `source:` root and performs no rebuild, so it records no `Ise rebuild decision` and no rebuild axis, and the design states that explicitly. Recording an axis here would be the finding.

### F11: Component interfaces and Components (no issue found)

- Branch: Component interfaces and Components.
- Evidence: three Component interfaces with one implementing Component each. `IseConfigurationLoader` keeps one responsibility (parse and validate `givn/ise.yaml`). `InstructionGuidanceRenderer` keeps one responsibility (render the configured section for the served instruction). `IseConfigBackfill` keeps one responsibility (transform an existing document into a backfilled one). `backfill_guidance` is a pure text helper behind `IseConfigBackfill`, not a second Component. No consumer imports an implementation type: `cli::instructions` and `cli::migration` call public functions.

### F12: Decision timing (no issue found)

- Branch: Decision timing.
- Evidence: the only carried question, `D3`, records its default, trigger, switch cost, and owner, and no scenario depends on its answer. No speculative abstraction is introduced: the single-variant `IseGuidanceAccess` and `IseGuidanceOutcome` enums hold exactly the supported values, and `clean-room` and `discard` are refused rather than modelled ahead of implementation.

### F13: ADR qualification and architecture documentation (no issue found)

- Branch: ADR qualification, Architecture documentation.
- Evidence: `arc42.md` records all three qualification answers, the existing-decision search, and the route `AMEND_ADR ADR-010`, and no new ADR file exists. Every row of the 12-row table carries an explicit Yes or No with a reason. The chapters marked Yes were opened: 02 gains TC-54, 03 corrects the `givn/ise.yaml` interface direction to in/out, 05 extends the three responsibilities, 06 adds the guidance append and the backfill, 08 adds the `guidance:` schema and corrects the no-write sentence, 09 records the ADR-010 amendment, 11 adds R-175, and `docs/glossary.md` adds `Ise guidance`. No chapter contains ASCII art. No design fact requires a chapter marked No.

### F14: Ubiquitous language and structural model (no issue found)

- Branch: Ubiquitous language, Structural model.
- Evidence: `docs/glossary.md:32` holds `Ise guidance` with genus and differentia, a contrast pair against `Ise rebuild decision`, a concrete sentence, the spec wording, the code symbol `IseGuidance`, and anti-terms. `docs/domain-model.md` needs no structural edit: the value stays inside the existing `Project configuration` aggregate and adds no aggregate, boundary, or relationship. The structural impact is therefore assessed and recorded as none.

### F15: Persona coverage and interface classification (no issue found)

- Branch: Persona review, Interface classification, Visual design contract.
- Evidence: the design records `Interface: terminal` and names the three confirmed Personas. A terminal interface needs a transcript, not screenshots, and the existing `@e2e` scenarios already capture transcripts. The opposite classification does not hold: the change renders no HTML, CSS, or JavaScript.

### F16: Risk (recorded, mitigated)

- Branch: Risk.
- Evidence: the most likely implementation failure is a backfill that normalizes more than the final newline run, which would reformat project-owned comments and defeat the byte-preservation guarantee. Mitigation: `backfill_guidance` trims only the trailing newline run, the delta scenario asserts that the edited `keep`, `e2e`, and `source` bytes survive, and the design names `R-175` for the flow-style limit.

## Branch summary

| Branch | Result |
|---|---|
| Scope | no issue found |
| Tech choices | no issue found |
| Missing scenarios | F1 resolved; F2 no issue found |
| Testability | no issue found |
| Two-test-level runner coverage | no issue found |
| E2E fidelity | no issue found |
| Interaction Coverage | no issue found |
| Risk | F16 recorded and mitigated |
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
