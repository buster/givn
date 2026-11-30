# Design Review: simplify-e2e-runner-command

Review kind: self-review
Author: givn-maintainer
Reviewer context: givn-maintainer

## Plan review

| Branch | Finding | Resolution |
|---|---|---|
| Scope | No issue. The plan removes only the dead `--package` input and updates every live reference. | No plan change. |
| Tech choices | No issue. Keeping POSIX shell and deleting the branch is simpler than adding a compatibility alias or a package selector. | No plan change. |
| Missing scenarios | No issue. `Behavior change: none`; no product behavior or delta scenario is implied. | No plan change. |
| Testability | No issue. Retention is the full `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` corpus; no delta scenario exists. Strict mode is unchanged. | No plan change. |
| Two-test-tier runner coverage | No issue. Both tiers remain configured and runnable. | No plan change. |
| E2E fidelity | No issue. No E2E action, screen, or interface is added. | No plan change. |
| Interaction Coverage | No issue. No product interaction is touched. | No plan change. |
| Risk | The most likely failure is a stale live reference that teaches the rejected form. | The implementation batch runs `rg -n -- '--package e2e'` and updates every non-historical match. |
| Use-case and Persona context | No issue. Repository tooling has no product use case or Persona. | No plan change. |
| Decision ledger | No issue. The proposal records no `D<n>` questions. | No plan change. |
| Component interfaces and Components | No issue. No Component interface is introduced; the runner is a repository adapter. | No plan change. |
| Decision timing | No issue. No open or carried question. | No plan change. |
| Ise rebuild decision | No issue. This change does not rebuild source. | No plan change. |
| Visual design contract | No issue. No screen is introduced or changed. | No plan change. |
| Deferrals | None. | No plan change. |
| Persona review | No issue. No user-visible product output. | No plan change. |
| Interface classification | No issue. `Interface: none`; no browser-rendered screen. | No plan change. |
| ADR qualification | No new ADR qualifies. ADR-079's standalone package decision stands and gains a dated command-form amendment. | No new ADR. |
| Architecture documentation (arc42) | All 12 rows assessed. Chapters 02, 06, and 08 are affected and updated; chapter 09 records the existing ADR amendment. | `arc42.md` and the three chapters updated. |
| Ubiquitous language | No new term. Existing E2E, runner, and package terms cover the change. | No glossary change. |
| Structural model | No boundary or relationship changes. | No domain-model change. |

## Plan updates

No substantive plan change. The design already names the full live-reference
inventory and the validation commands.

DESIGN-REVIEW: PASS
