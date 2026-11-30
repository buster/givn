# Design Review: surface-unfinished-transition

Review kind: self-review
Author: opencode
Reviewer context: opencode

## Grilling log

Operator questions: none. Every candidate question was answerable from the proposal, the served specs policy, or the codebase, so the findings below were repaired directly instead of being put to the operator. `D1` remains the only proposal question and it is resolved in the design ledger.

### Scope — PASS after F1

The delta covers exactly the proposal's two surfaces: the upgrade report and the instructions advisory. The absence, marker-only, repeated-upgrade, and machine-readable boundaries are each specified. The runner-contract line stays a one-time part of the upgrade section, as proposed; no static script analysis is smuggled in. Docs updates (`docs/reference.md`, `docs/migrations/README.md`) are maintenance of the existing contract, not new scope.

### Tech choices — PASS

One pure helper in `src/config/manifest.rs`, one print path in `src/cli/upgrade.rs`, one advisory parameter in `src/cli/instructions.rs`. No new dependency, module, command, configuration key, or data format. A simpler alternative, parsing the YAML in each caller, duplicates the same logic and is rejected. The helper filters `Addons::BUILT_IN`, so the loader's list stays the single source.

### Missing scenarios — F3 fixed

The design first showed the advisory only with the no-active and single-change reports, mirroring the README advisory. That contradicts the proposal's "without a change context": the multiple-changes report is also a no-change-context report. The design now prints the advisory in all three text reports, and the instructions outline carries 0 and 2 active-change examples so the two report branches are both exercised.

### Testability — F4 fixed

Every Then asserts a concrete text fragment or the absence of the section, and the CLI fixtures produce them. A RED run fails on unbound steps because both runners call `.fail_on_skipped()`; the design now also names `todo!()`/`unimplemented!()` as the temporary stub pattern and forbids empty step bodies. The single-scenario command is `GIVN_FEATURES=givn/changes/surface-unfinished-transition/specs cargo test --test features_runner -- --name "<title>"`.

### Two-test-level runner coverage — PASS

`./run-tests.sh --non-e2e` executes the retained `givn/specs/**` component corpus plus the delta; `./run-tests.sh --e2e` runs only `@e2e` from the standalone package. The change replaces no `source:` root and rewrites no step definitions, so no coupled fakes or fixtures are rebuilt.

### E2E fidelity — PASS

The new interaction is a real CLI action, driven by starting the compiled `givn instructions` binary in a temporary project root. The primary assertion is on the binary's stdout. No HTTP or in-process substitute is planned, and no browser interface exists (the opposite classification fails: nothing renders HTML, CSS, or JavaScript).

### Interaction Coverage — F1 fixed

The first design listed only the new row. The matrix now carries one row for every inventory entry in `upgrade-a-project` §Interactions: managed upgrade, retired engine command, retired history rewrite command, maintenance archive, and the new instructions request. Each row names the real CLI interface and its driving mechanism.

### Risk — F6 fixed

The two plausible failures are a missing advisory on the multiple-changes path or a pre-refresh config read, and divergence from the loader's built-in list. The design now records both risks and their mitigations: one shared helper, the section printed after the refresh on both completion paths, and a unit test for a false-valued key.

### Use-case and Persona context — PASS

The owning use case is `upgrade-a-project`, capability `apply-a-managed-upgrade`; its goal, success guarantee, and rules already require reporting pending manual transition work, so the change extends the existing contract rather than inventing one. The inventory row for the new interaction is recorded in the use-case document. Actors stay distinct from Personas; no Persona biography appears in Gherkin. Persona reviews are recorded below.

### Decision ledger — PASS

`D1` resolves as `Decides D1: warn and continue` in the design. `D2` (presence, not value), `D3` (text-only, all text reports), and `D4` (runner line only with the upgrade section) are design decisions, not carried questions. No carried question exists, so no default, trigger, switch cost, or owner is owed.

### Component interfaces and Components — PASS

The change declares no new Component interface. It extends two existing CLI units with report text and adds one pure helper; no consumer imports a new implementation, no external adapter exists, and the single responsibility of each unit is unchanged. The mandatory table is therefore omitted per the design instruction.

### Ise rebuild decision — PASS

The design states explicitly that the change does not rebuild, records no Ise rebuild decision, and records no rebuild axis.

### Visual design contract — PASS

`Interface: terminal`, with the rationale that the user-visible surface is CLI text and nothing renders in a browser. Viewports and design system are marked not applicable, the evidence kind is one transcript per delta `@e2e` scenario at the prescribed path, and motion is not applicable. The terminal contract names confirmed Personas in the use case and the review.

### Interface classification — PASS

Tested the opposite: a screen rendered in a browser would need a browser driver. Nothing here renders HTML, CSS, or JavaScript; the commands print plain text. The classification holds.

### ADR qualification — PASS

`arc42.md` records no ADR: warn-and-continue fixes no lasting component, ownership, deployment, or compatibility boundary; refusal versus warning is a bounded operator choice; reversal touches two report call sites. The cheaper home is `design.md` (D1) and the capability spec, both named. No defect qualification worksheet is repeated.

### Architecture documentation — PASS

The full 12-row assessment is present with an explicit Yes/No and a reason on every row. Only chapter 8 is marked Yes; `docs/arc42/08-crosscutting-concepts.md` §8.10 now states the built-in-key report, the instructions advisory, and the marker rule, matching `design.md`. No ASCII or pseudo-diagram was introduced. The design contains no architecture fact that a "No" row owns.

### Ubiquitous language — PASS

No new domain term is introduced. `built-in-core key` and `runner contract` are descriptive CLI wording; `docs/glossary.md` stays unchanged. The internals glossary already defines `Managed upgrade` and `Managed upgrade path`, which the change reuses consistently.

### Structural model — F5 fixed

The design originally omitted the assessment. It now records that no bounded context, aggregate, external system, or relationship changes, so `docs/domain-model.md` needs no edit.

### Deferrals — PASS

No mandatory check is deferred. The 0.9.20 binary's runner contract is named in the report and the migration guide, not deferred to a later change.

## Persona reviews

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Runs `givn upgrade` and reads `givn instructions`; decides when to remove the built-in keys. | The delta's upgrade and instructions scenarios assert the text this Persona reads; the transcript records the real command output. |
| `givn-maintainer--owner` | Owns the migration contract and the decision that the transition stays manual. | `D1` records warn-and-continue; the upgrade section names the runner contract and points at the canonical testrunner instruction. |

## Findings and repairs

| ID | Branch | Finding | Repair |
|---|---|---|---|
| F1 | Interaction Coverage | Matrix omitted the four existing inventory entries. | Added one row per entry with interface and driving mechanism. |
| F2 | Coverage | The mandatory coverage process-boundary section was missing although coverage is enabled. | Added the three-process table and the measured/excluded declaration. |
| F3 | Missing scenarios | Advisory omitted the multiple-active-changes report, contradicting "without a change context". | Design now covers all three text reports; the instructions outline adds the 2-active-change example. |
| F4 | Testability | Stub pattern was unnamed. | Named `todo!()`/`unimplemented!()` and forbade empty bodies. |
| F5 | Structural model | No explicit structural-impact assessment. | Added the no-change statement for `docs/domain-model.md`. |
| F6 | Risk | No recorded failure mode or mitigation. | Added the two failure modes and mitigations. |

## Verdict

DESIGN-REVIEW: PASS
