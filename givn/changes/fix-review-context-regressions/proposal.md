# Proposal: fix-review-context-regressions

## Release note

The completed-review check again accepts the documented review-record syntax and kind vocabulary and refuses empty markers, both proposal-versus-final kind mismatches, and an independent final review without an independent design review, while it still accepts recorded reviewer-context values without comparing them.

## Use-Case Context

- Use-case ID: verify-change
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role — the existing confirmed Personas of the affected use case; no new Persona.

## Review Context

- Review kind: self-review
- Reason: The change restores one validation gate's previous parsing and kind-consistency behavior and keeps one previously confirmed relaxation. It introduces no new public contract, persistent data, security boundary, concurrency, or destructive operation.

## Problem / Opportunity

The completed-review check no longer behaves like the gate it replaced. The rewrite that stopped comparing reviewer-context values also changed unrelated behavior:

- `Review kind` values are matched case-sensitively and `self review` (the accepted spaced spelling) is refused.
- An empty `Author:` or `Reviewer context:` marker, including a whitespace-only marker, a decorated empty marker, or an empty duplicate, satisfies the required-field check.
- A proposal that records `Review kind: self-review` accepts a final review that records `Review kind: independent`.
- An independent final review with a legacy proposal (no recorded kind) accepts a design review that records `self-review` or no kind.
- Unreadable review, proposal, and design-review records are reported as I/O errors instead of following the previous absent-record behavior.
- Invalid kinds and missing markers use different refusal text and omit the file path the previous gateway named.

Only the four reviewer-context comparisons were requested to disappear: the independent reviewer-versus-author comparison, the self-review reviewer-versus-author comparison, and the two design-review-versus-final-review comparisons for the independent and self-review kinds. The remaining behavior is a regression.

## Proposed Solution

- **Restore the previous record parser.** Read `Review kind`, `Author`, and `Reviewer context` from the last actual marker line, accept the previous case-insensitive vocabulary including `self review`, strip fenced examples, treat empty values as absent, and keep the previous read-error behavior.
- **Restore kind consistency in both directions.** Refuse a proposal that requests `self-review` when the final review records `independent`, and refuse a proposal that requests `independent` when the final review records `self-review`.
- **Restore the design-review kind rules.** An independent final review requires an independent design review whenever a design review record exists, including when the proposal records no kind. A self-review final review refuses an independent design review. A design review without a kind keeps the previous result.
- **Restore the required markers and refusals.** A final review that names a kind requires `Author:` and `Reviewer context:`. The design-review check requires `Reviewer context:` when a present design review names a kind and the gate reaches that check; a legacy final review without a kind keeps the previous early result. Refusal text and paths return to the previous form.
- **Keep the confirmed relaxation.** No recorded reviewer-context value is compared with the author or with another record.
- **Keep legacy behavior.** When neither the proposal nor the final review records a kind, the gate keeps its previous result.

## Capability Routing

`givn spec route` reports no signal: the top candidates tie. The change restores rules of the existing completed-review capability; it introduces no new capability.

| Proposed capability | Decision | Rationale |
|---|---|---|
| givn-workflow-enforcement | `EXTEND givn-workflow-enforcement` | The review-record rules already live in `givn/specs/verify-change/givn-workflow-enforcement.feature` (use case `verify-change`). The change restores that capability's previous behavior and keeps one recorded relaxation. |

## Out of Scope

- **Reviewer-context comparisons.** The four comparisons removed by `relax-review-context-check` stay removed.
- **Ise, AGENTS, benchmark, and unrelated uncommitted work.** None of them is edited.
- **New record fields or configuration.** The record shape and marker syntax stay as they were.
- **Commits, push, and archive.** The proposal originally authorized implementation and verification only. The operator later authorized commits, push, archive, and CI fixes; the boundary above is otherwise unchanged.

## Open Questions

None. The boundary is fixed: restore the previous gate except the four reviewer-context comparisons.
