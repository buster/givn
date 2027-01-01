# Design Review: claude-settings-separation

Review kind: self-review
Author: agent
Reviewer context: agent

## Design review log

No plan-review question required user input: every branch below was walked
against the change artifacts and the existing codebase, and every finding is
recorded in the branch table and the exploration table. The proposal declares
no open questions, so no per-question decision block is needed.

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Does the delta spec contain exactly the proposal's behavior, with unambiguous completion? | closed — no issue found |
| 2 | Tech choices | Is the existing Rust module the right fit, or is a simpler plan possible? | closed — no issue found |
| 3 | Missing scenarios | Are any proposal-implied observable behaviors missing from the spec? | closed — no issue found |
| 4 | External contracts and test doubles | Is the Claude settings boundary schema-faithful with malformed-shape coverage? | closed — no issue found |
| 5 | Testability | Can every scenario fail in RED without production code; are strict mode, stub, and single-scenario commands named? | closed — no issue found |
| 6 | Test-suite shape | Are outlines, background, tables, shared steps, and strict failure available; are classic tests justified? | closed — no issue found |
| 7 | Two-test-level runner coverage | Do both runner commands execute the retained component corpus and the delta? | closed — no issue found |
| 8 | E2E fidelity | Is the canonical specs policy applied without redefinition? | closed — no issue found |
| 9 | Interaction Coverage | Does every inventory entry have a matrix row and a matching `@e2e` scenario? | closed — no issue found |
| 10 | Risk | What is the most likely implementation failure and its mitigation? | closed — mitigation recorded |
| 11 | Use-case and Persona context | Is capability ownership, typed relationship, and Persona coverage honest? | closed — no issue found |
| 12 | Decision ledger | Does every proposal question `D<n>` resolve or carry a named owner? | closed — no `D<n>` exists |
| 13 | Component interfaces and Components | Is a Component interface required, or does KISS precedence apply? | closed — no issue found |
| 14 | Decision timing | Any foundational question left to usage, or any carried question missing default/trigger/cost/owner? | closed — no issue found |
| 15 | Ise rebuild decision | Does the change rebuild, and is `source:` current? | closed — no rebuild, no `source:` change |
| 16 | Visual design contract | Is the declared contract form valid and is the interface classification sound? | closed — no issue found |
| 17 | Deferrals | Is any mandatory check deferred? | closed — none deferred |
| 18 | Persona review | Is a Persona required or relevant? | closed — `Visual change: none`, no Persona gate |
| 19 | Interface classification | Could the opposite (browser) classification hold? | closed — no browser surface |
| 20 | ADR qualification | Does the decision qualify and what is the existing-decision route? | closed — `AMEND_ADR` to ADR-013 |
| 21 | Architecture documentation (arc42) | Does `arc42.md` record all 12 rows and do the Yes chapters match `design.md`? | closed — no issue found |
| 22 | Ubiquitous language | Is any new term introduced or reused inconsistently? | closed — no new term |
| 23 | Structural model | Does `docs/domain-model.md` need a structural change? | closed — no issue found |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | The delta `specs/fragments/rules-policy.feature` has two `@givn.added` non-@e2e scenarios (versioned shared file, local-only local file) and one `@givn.added @e2e` scenario; the proposal's init/upgrade behavior is the same `sync` path (`src/cli/init.rs:194`, `src/cli/migration.rs` calls `sync`), and the proposal's out-of-scope list excludes automatic migration, so no scenario is missing. |
| Tech choices | The existing `skills::targets` module already owns `managed_registration_file` (`src/skills/targets.rs:844`), `target_merges` (`:854`), `merge_claude_settings` (`:1265`), and `managed_generated_paths` (`:693`); `config::overlay::load_rules_policy` (`src/config/overlay.rs:347`) already resolves the policy. Adding one `claude_settings_rel_path` helper is the smallest change that keeps all consumers on one mapping. |
| Missing scenarios | Precedence and default already have permanent scenarios in `givn/specs/fragments/rules-policy.feature`; malformed settings JSON and user-entry preservation cannot be stated as a user-visible CLI guarantee beyond the existing merge behavior and are covered by the classic tests named in `design.md`. The e2e scenario covers the one distinct user action through the CLI. |
| External contracts and test doubles | The external boundary is the Claude Code settings JSON file. The existing merge code fixes the shape (`hooks` object, matcher groups, `type: "command"` handlers, the attribution command and the nine `CLAUDE_TIMELINE_HOOKS` events at `src/skills/targets.rs:936-996`); the change adds no field and no new protocol. `design.md` names malformed JSON, non-object root, non-object `hooks`, non-array event entries, user-entry preservation, replay idempotence, and the default precedence as adversarial cases, with the classic tests and permanent scenarios that reject or preserve them. |
| Testability | New step phrases are unbound in both runners, so both new component scenarios and the e2e scenario fail in RED before production code. Then steps assert concrete JSON entries and file absence (component and e2e), not just exit status. Strict mode is `.fail_on_skipped()` plus the nonzero exit rules in `tests/features_runner.rs:63,79-82` and `e2e/tests/e2e_runner.rs:58,72-76`; the stub is `todo!()`/`unimplemented!()`; single-scenario commands are named in `design.md` under Step Definitions. |
| Test-suite shape | `tests/features_runner.rs` and the e2e runner use cucumber-rs (outlines, Background, data tables, shared step modules; strict undefined/ambiguous/pending failure); `tests/steps/mod.rs` is the shared module and `tests/steps/local_only_rules_steps.rs` is the capability file. The two new steps share `tests/steps/claude_settings_support.rs`; the e2e package is standalone and documented as needing its own small assertion copy. Classic tests target only `managed_generated_paths` and merge fault/preservation paths that the frozen delta specs' real interface cannot reach. |
| Two-test-level runner coverage | `./run-tests.sh --non-e2e` runs `features_runner` against `GIVN_FEATURES` (retained `givn/specs` or the change delta) and `./run-tests.sh --e2e` runs the standalone `e2e` package against the same path; no `source:` root is replaced and both levels are retained. |
| E2E fidelity | `givn instructions specs --change claude-settings-separation` policy is applied unchanged: one `@e2e` scenario for the one distinct action `givn skills sync`, CLI driven through the real built binary (`GIVN_BIN`), primary assertion on CLI exit and the settings file the CLI wrote plus the captured transcript. No HTTP/browser path is introduced. |
| Interaction Coverage | `givn/specs/fragments/fragment.md` §Interactions contains the one `rules-policy` row `synchronize Claude Code guidance` whose E2E title is exactly the delta `@e2e` scenario title; `design.md` has a matching matrix row with the CLI driving mechanism. |
| Risk | The most likely failure is missing one of the existing fixtures that assume `.claude/settings.local.json` under a versioned fixture (`e2e/tests/steps/llm_attribution_installation_e2e_steps.rs:50,73,188`) or forgetting the upgrade allowlist entries in `tests/steps/run_upgrade_steps.rs:480` and `e2e/tests/steps/run_upgrade_steps.rs:220`. Mitigation: `design.md` lists every affected test/fixture and makes `claude_settings_rel_path` the single path source. |
| Use-case and Persona context | The capability is routed `EXTEND rules-policy` in `proposal.md` and owned by the support fragment `givn/specs/fragments/fragment.md` (a fragment, not a use case with independent actor goals); relationships are include-only as the fragment diagram states. No Persona is confirmed (`proposal.md`: none), and the change has no rendered interface; actors are developers/consumers, distinct from Personas. |
| Decision ledger | `proposal.md` records "Open Questions: None", so there is no `D<n>` to resolve or carry; `design.md` records that fact, records no `Ise rebuild decision` (the change does not rebuild), and records no `source:` change (`src/**`, `tests/**`, and `e2e:` already cover the touched paths in `givn/ise.yaml`). |
| Component interfaces and Components | KISS precedence applies: one external dependency (the local settings file) and no complex business rules; the new helpers are internal to the existing `skills::targets` module and no consumer imports a new implementation. No Component interface is declared, so no split trigger is required. |
| Decision timing | No decision is carried or deferred; the policy mapping is foundational for both scenarios and decided now in `design.md`; no speculative abstraction or registry is introduced. |
| Ise rebuild decision | `guidance.default_rebuild` is false and the change records no rebuild decision and no rebuild axes; `givn/ise.yaml` `source:` already covers `src/**` and `tests/**`; the new e2e step file sits under the existing `e2e:` entry, and `docs/`/`.claude/` stay outside `source:`. |
| Visual design contract | `design.md` records `Visual change: none` with a non-empty reason; the durable visual structure exists in this checkout (`docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/development-report.md`, and reference steps in `givn/specs/inspect-development-history/*.feature`), so the declared form validates. The change is not an ISE rebuild. |
| Interface classification | No HTML, CSS, or JavaScript is rendered: the observable output is CLI text and a JSON settings file, so the Web UI classification does not hold and no browser driver is required. |
| ADR qualification | `arc42.md` records the concise qualification once: architectural commitment (ownership/merge boundary for the Claude settings file shared by sync, init, upgrade, and rules), real alternatives (status quo local file, always shared file, policy-selected target), durable consequence (coordinated reversal across sync/init/upgrade allowlist and ignore entries), existing-decision search finding ADR-013's ownership of generated integration destinations, and route `AMEND_ADR` to `docs/arc42/adr/ADR-013-agent-integration.md`. The amendment is applied in the ADR; no new ADR is created. |
| Architecture documentation (arc42) | `arc42.md` walks all 12 rows with explicit Yes/No and reasons; chapters 7, 8, 9 and 11 are updated to match `design.md` and are not byte-identical scaffolds; R-189 in chapter 11 carries the amended decision's actionable unresolved downside. |
| Ubiquitous language | No new domain term is introduced; "tool-integration policy" / `rules:` already exists in `docs/internals-glossary.md:47`, and the file names are operational paths documented in `docs/reference.md` and arc42 chapter 7. |
| Structural model | `docs/domain-model.md` models bounded contexts and aggregates, not file paths or internal helpers; no boundary or relationship changes, so no structural edit is made. |

## Open questions

None.

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `rules-policy` is an existing support-fragment capability in `givn/specs/fragments/fragment.md`; proposal route is `EXTEND rules-policy`; the delta feature is at `specs/fragments/rules-policy.feature` | resolved by exploration |
| Typed Includes / Extends relationships | The fragment is included by use cases; no new use case or Extends target is introduced | resolved by exploration |
| Confirmed Persona coverage | `proposal.md` records `Confirmed Personas: none`; no rendered interface exists, so no Persona review gate applies | resolved by exploration |
| Actor and Persona distinction | Gherkin actors are the developer/consumer running `givn skills sync`; no Persona biography is used as an actor | resolved by exploration |

### Persona review

`Visual change: none` — no rendered screen is introduced or changed; the CLI
text output (the `givn init` report line naming the selected settings path) is
not a declared visual contract, so no `PERSONAS:` entry is recorded.

| Persona | Relevance | Evidence |
|---|---|---|
| none confirmed | No rendered interface; CLI configuration behavior only | `proposal.md` Use-Case Context; `design.md` Visual Design Contract |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 07 deployment-view | `docs/arc42/07-deployment-view.md` | Yes: `.claude/` footprint row and note name `.claude/settings.json` under `versioned` and `.claude/settings.local.json` under `local-only` | none |
| 08 crosscutting-concepts | `docs/arc42/08-crosscutting-concepts.md` | Yes: §8.7 names the policy-selected settings merge target, untouched other file, and versioned-only staging | none |
| 09 architecture-decisions | `docs/arc42/09-architecture-decisions.md`, `docs/arc42/adr/ADR-013-agent-integration.md` | Yes: ADR-013 amendment row and ADR current-amendment text match the design | none |
| 11 risks-and-technical-debt | `docs/arc42/11-risks-and-technical-debt.md` | Yes: R-189 records the stale local-settings downside and manual remediation | none |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no
      "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches design.md, not
      placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked
      "No"; an omission is a finding.
- [x] Every qualified ADR candidate in design.md has a corresponding MADR entry
      in chapter 09; non-qualifying decisions name exactly one canonical target.
- [x] Every actionable, unresolved MADR downside has a counterpart entry in
      chapter 11 (risks-and-technical-debt).
- [x] Every ADR candidate uses the concise qualification recorded once in the
      change assessment and names its route-specific target; `Must be shared`
      is supporting evidence only. The ADR and this review do not repeat the
      assessment as another qualification worksheet.
- [x] The first change that introduces arc42 established all twelve chapters;
      this change checks only its affected chapters.

## Design updates

No design changes were required by this review; the plan stands as written in
`design.md`.

| Artifact | Change summary |
|---|---|
| none | no design or spec update needed |

## Small technical adjustments after sign-off

None yet. During implementation, a small technical detail adjustment (a changed
step-definition file path, a renamed internal helper, an equivalent command
flag) is recorded directly in `design.md` and checked by the final review; a
substantive plan change requires design-review again.

## Sign-off

- [x] Every branch of the design tree has been walked.
- [x] Every proposal question ID (`D<n>`) resolves in the design's `## Decisions` ledger or is carried with a named owner.
- [x] All questions are resolved.
- [x] `design.md` reflects any decisions reached during design review.
- [x] `specs/**/*.feature` updated if any missing scenarios were identified.
- [x] `givn lint --change claude-settings-separation` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above (or marked
      N/A because the addon is not enabled) — never left blank.

**DESIGN-REVIEW: PASS**
