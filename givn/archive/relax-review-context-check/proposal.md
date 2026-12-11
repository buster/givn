# Proposal: relax-review-context-check

## Release note

The completed-review check and archive no longer compare recorded reviewer-context values, so a review passes when that context matches the author or differs between the design review and the final review, while inconsistent review kinds are still refused.

## Use-Case Context

- Use-case ID: verify-change
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role, givn-maintainer--owner — the existing confirmed Personas in the affected use case; no new Persona.

## Review Context

- Review kind: self-review
- Reason: The change relaxes one validation rule in the existing completed-review check for one capability. It introduces no public contract, persistent data, security, concurrency, architecture boundary, destructive operation, or second capability; the operator requested self-review.

## Problem / Opportunity

The completed-review check reads the requested `Review kind` from the proposal and the `Review kind`, `Author`, and `Reviewer context` from the design review and the final review. It currently compares the recorded reviewer context twice: it must differ from the author for an independent review, and it must be identical between the design review and the final review.

Those comparisons assume the recorded value identifies a review session. It does not. The value is a platform identifier or a hand-written label: a fresh reviewer on the same platform can report the same identifier as the author, and two records of one review practice can name the context differently when the first session cannot be resumed. A self-review can also name a different platform identifier from the author.

The result is a false refusal of valid work. The reviewer must change the record to a label the check accepts, abandon the independent review, or stop. The check also gives false assurance: copying the author's label or inventing a different one satisfies it without proving a fresh context. Independent review becomes harder to complete than self-review, which discourages the stronger review.

## Proposed Solution

- **Validate review-kind consistency.** The completed-review check and archive still refuse when the proposal requests an independent review and the final review records a self-review, or when the design review and the final review record different kinds. An independent final review still requires an independent design review when a design review record is present. A malformed kind is still refused with the accepted vocabulary. Records without a kind keep their current result.
- **Keep the review record complete.** A review record that names a kind still requires `Author` and `Reviewer context`, and an independent review still requires the design review to record its reviewer context. Missing values keep their current refusal.
- **Stop comparing reviewer-context values.** An independent review is accepted when its recorded reviewer context equals the author's, and when the design review and final review record different reviewer contexts. A self-review is accepted with a reviewer context that differs from the author. The recorded values remain evidence; they are not treated as proof of session separation.
- **Keep the fresh-context direction.** The review and design-review guidance keeps directing one fresh context for a major change, covering both the design review and the final review and reused when possible. When the context cannot be reused, the replacement fresh context is recorded and the check accepts it. The reviewer stays distinct from the author and does not receive the author's conversation history. The guidance stops presenting the recorded reviewer identifier as a value the check compares.
- **Make the change observable.** The previously refused cases now exit successfully from the completed-review check and from archive. The refusals that compare reviewer-context values (matching the author, differing from the author, or naming different contexts for one review) no longer appear. Refusals for inconsistent or malformed review kinds remain.

## Capability Routing

`givn spec route` reports no signal: the top candidates tie. The change extends the existing completed-review capability; it introduces no new capability.

| Proposed capability | Decision | Rationale |
|---|---|---|
| givn-workflow-enforcement | `EXTEND givn-workflow-enforcement` | The review-kind and reviewer-context rules already live in `givn/specs/verify-change/givn-workflow-enforcement.feature` (use case `verify-change`); the change alters those rules and their guidance assertions. No new use case is needed. |

## Out of Scope

- **Independence requirements.** The major-change triggers and the rule that an independent review is requested at proposal time do not change.
- **Session authentication.** No check verifies that the reviewer was a fresh session, did not receive the author's conversation, or was a different person. A recorded identifier cannot prove that.
- **New record or configuration.** No new field, command, flag, configuration key, or record format is introduced.
- **Other gates.** Review verdicts, verification receipts, design-review sign-off, archive prerequisites, and every other check remain unchanged.
- **Archived changes.** Reviews already archived are not re-evaluated.

## Open Questions

None. The request fixes the boundary: review-kind consistency and the required review record stay; the two reviewer-context comparisons go.
