# Design Review: status-visual-approval

Review kind: self-review
Author: orchestrator
Reviewer context: orchestrator

## Design review log

| # | Branch | Question | Outcome |
|---|---|---|---|
| 1 | Scope | Do the proposal and delta scenarios cover exactly the effective-policy status report, with nothing extra? | Closed: added missing status-view scenarios |
| 2 | Tech choices | Does reusing the existing reader and one status file fit without a simpler alternative? | Closed: no change |
| 3 | Missing scenarios | Are list, single-active, and archived status views covered? | Closed: three scenarios added |
| 4 | Testability | Are strict mode, single-scenario command, and concrete assertions named? | Closed: no change |
| 5 | Two-test-level runner coverage | Does the runner execute the retained component corpus and the delta? | Closed: no change |
| 6 | E2E fidelity | Is the existing status `@e2e` action the right evidence without duplicate E2E? | Closed: no change |
| 7 | Interaction Coverage | Does the touched inventory entry have a matrix row? | Closed: no change |
| 8 | Risk | What is the most likely implementation failure? | Closed: all status branches covered by scenarios |
| 9 | Use-case and Persona context | Does the use-case contract and confirmed Persona match the change? | Closed: no change |
| 10 | Decision ledger | Does every proposal `D<n>` resolve? | Closed: none open |
| 11 | Component interfaces and Components | Is the deleted Component subsection valid under KISS precedence? | Closed: no change |
| 12 | Decision timing | Is any foundational question carried? | Closed: no change |
| 13 | Ise rebuild decision | Does the non-rebuild decision and source boundary hold? | Closed: no change |
| 14 | Visual design contract | Does `Visual change: none` hold against opposite classification? | Closed: no change |
| 15 | Deferrals | Was any mandatory check deferred? | Closed: none |
| 16 | Persona review | Is the Persona lens recorded for the CLI text? | Closed: no change |
| 17 | Interface classification | Is a browser driver actually unnecessary? | Closed: no change |
| 18 | ADR qualification | Does the recorded route hold? | Closed: no change |
| 19 | Architecture documentation (arc42) | Are all 12 rows complete and the affected chapter current? | Closed: no change |
| 20 | Ubiquitous language | Does the glossary hold every term the design uses? | Closed: no change |
| 21 | Structural model | Does the change alter structure or an explanatory view? | Closed: no change |

## Resolved by codebase exploration

| Branch | Finding |
|---|---|
| Scope | `proposal.md` asks for the effective `visual-approval` policy in `givn status`: text plus JSON, project policy for project-wide views, frozen policy for a named change, no mutation. The delta adds only status output scenarios; no policy, approval, review, or archive behavior changes. |
| Tech choices | `src/cli/status.rs` already resolves the effective `user-interfaces` declaration for project and change views and has both text and JSON branches. `VisualApprovalPolicy::load` and `VisualApprovalPolicy::effective_for_change` already own parsing, default, and lock precedence, so reusing them is smaller than adding another reader. No Component interface is warranted: one CLI file and one external dependency (project files) with simple rules. |
| Missing scenarios | The first draft covered only no-change project status and a named active change. Code inspection found separate status branches for multiple active changes (`list`), single-active auto-detail, and archived changes. Added `Status reports the effective visual approval policy in the active change list`, `Status reports the effective visual approval policy for a single active change`, and `Status reports the effective visual approval policy for an archived change`; each reuses existing step bindings. |
| Testability | `tests/features_runner.rs` calls `.fail_on_skipped()`, so undefined or pending steps fail. Every new scenario asserts concrete exit status and the exact `Visual approval: ...` line or JSON field. The design names the single-scenario command. No new step body is needed. |
| Two-test-level runner coverage | `verify.command` is `./run-tests.sh --non-e2e` and executes the retained `givn/specs/**` corpus plus the delta. `verify.e2e_command` remains `./run-tests.sh --e2e`. The delta adds no `@e2e` scenario; archive still runs both levels on the merged corpus. |
| E2E fidelity | The touched inventory entry is `inspect-change-state` / `report-change-status`, whose permanent `@e2e` scenario is `Detail mode — active change with all required done (text)`. The delta scenarios are output variants of the same status action (policy value, text/JSON, project/change view), so no new `@e2e` scenario or inventory entry is added. |
| Interaction Coverage | The matrix row names the inventory action, the unchanged `@e2e` scenario, the CLI interface, and `GIVN_BIN` driving `givn status --change done`. No other inventory action changes. |
| Risk | Highest likelihood: one status branch (archived early return, list JSON, or single-active auto-detail JSON) misses the new field while the main branch passes. Mitigation: the delta now asserts text and JSON across no-change, list, single-active, named-change, and archived branches. |
| Use-case and Persona context | `inspect-change-state` owns `report-change-status`; the delta stays under `givn/changes/status-visual-approval/specs/inspect-change-state/`. The use case has one-verb `## Goal`, primary `Developer`, `Includes: fragment: support`, `Extends: none`, no scope-rejection trigger, and confirmed Persona `developer--primary-user`. The proposal and design name that Persona as a review lens; no Persona biography enters Gherkin. |
| Decision ledger | The proposal records no `D<n>` question. The design records D1 through D5, all answered; D1-D3 cover the policy source, output surfaces, and read-only behavior; D4-D5 cover the test/documentation scope. Nothing is carried or unresolved. |
| Component interfaces and Components | The design deletes the subsection under KISS precedence: one file, one external dependency, no complex business rules. `VisualApprovalPolicy` already exists and is not changed. |
| Decision timing | No carried question exists; no scenario depends on an unanswered decision. |
| Ise rebuild decision | `givn/ise.yaml` resolves `guidance.default_rebuild: false`; the change does not rebuild and records no rebuild decision or axis, as required. `src/cli/status.rs` is already inside `source: src/**`; the change adds or moves no path there. `tests/**` remains replaceable and no `keep:` or `e2e:` entry is removed or overlapped. |
| Visual design contract | `Visual change: none` with reason "no rendered screen changes" holds. The output is CLI text and JSON, not an HTML/CSS/JavaScript screen, so no browser driver or rendered reference applies. |
| Deferrals | None. |
| Persona review | The confirmed Persona `developer--primary-user` is named with relevance and evidence; no artificial `PERSONAS:` entry is recorded because the change has no rendered screen. |
| Interface classification | The interface is the CLI. The opposite classification does not hold: the command prints text or JSON to stdout and renders no browser surface. |
| ADR qualification | `arc42.md` records the qualification once: no lasting architectural commitment, a real but local alternative (report in status versus inspect two config files), and no durable consequence. Existing-decision search found no status-output ADR; route is `CANONICAL_ARTIFACT` to the `docs/reference.md` `givn status` row with rationale in `design.md`. |
| Architecture documentation (arc42) | The full 12-row table carries an explicit Yes/No and a reason per row. Chapter 06 was opened; §6.5 states the effective policy report, frozen lock for named changes, and project default, matching D1-D2. No ASCII art or pseudo-diagram was found. No "No" chapter owns a missing fact, and no ADR downside needs chapter 11. |
| Ubiquitous language | No new term: `Visual approval policy`, `Config lock`, `User interface`, and `effective` status reporting already exist in `docs/glossary.md`. The design uses those terms consistently. |
| Structural model | `docs/domain-model.md` already maps the change and config-lock boundaries; this change only extends the status projection and alters no context, aggregate, external system, or relationship. |

## Open questions

| # | Question |
|---|---|
| none | No question remained unresolved after codebase exploration. |

## Use-Case And Persona Context

| Check | Finding | Question status |
|---|---|---|
| Use-case contract and capability ownership | `inspect-change-state` owns `report-change-status`; the delta extends that capability | Closed |
| Typed Includes / Extends relationships | `Includes: fragment: support`; `Extends: none`; unchanged | Closed |
| Confirmed Persona coverage | `developer--primary-user`; named as the CLI text review lens | Closed |
| Actor and Persona distinction | Gherkin actor is the developer; no Persona biography enters a scenario | Closed |

### Persona review

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Reads `givn status` to confirm the effective policy before changing configuration or starting visual approval | Delta scenarios across project, change, list, single-active, and archived status views |

## Architecture documentation (arc42) check

| Chapter marked Yes | Chapter file | Content matches design.md? | Finding |
|---|---|---|---|
| 06 runtime-view | `docs/arc42/06-runtime-view.md` | Yes: §6.5 states that status reports effective user interfaces and visual approval, with the frozen policy for a named change and `optional` project default | None |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason; no "No" without a reason and no omitted row.
- [x] Every chapter marked Yes was opened once and matches design.md, not placeholder or stale text.
- [x] The design contains no architecture fact that requires a chapter marked "No"; an omission is a finding.
- [x] Every qualified ADR candidate in design.md has a corresponding MADR entry in chapter 09; non-qualifying decisions name exactly one canonical target.
- [x] Every actionable, unresolved MADR downside has a counterpart entry in chapter 11 (not applicable: no new ADR).
- [x] Every ADR candidate uses the concise qualification recorded once in the change assessment and names its route-specific target; `Must be shared` is supporting evidence only.
- [x] The first change that introduces arc42 established all twelve chapters; this change checks only its affected chapters.

ARC42 CONFORMANCE: CLEAN

## Design updates

| Artifact | Change summary |
|---|---|
| `design.md` | D4, traceability, test strategy, and external-boundary cases now name list, single-active, and archived status views added during review |
| `specs/inspect-change-state/report-change-status.feature` | Added list text/JSON, single-active text/JSON, and archived change scenarios |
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
- [x] `givn lint --change status-visual-approval` exits 0 or 2 (no parse errors).
- [x] Architecture documentation (arc42) check completed above.

DESIGN-REVIEW: PASS
