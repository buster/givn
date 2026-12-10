# arc42 Documentation Update: relax-review-context-check

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | The change relaxes one completed-review validation rule; purpose, capabilities, quality goals, and stakeholders are unchanged. | |
| 2 | 02 architecture-constraints | Yes | TC-44 is the durable statement of the review context record and its gate rule. | TC-44 now requires the record whenever a review names a kind, states that the gate compares review kinds and never recorded context values, and keeps the no-inference rule. |
| 3 | 03 context-and-scope | No | No external system, interface, or user-facing surface is added or removed. | |
| 4 | 04 solution-strategy | No | No technical strategy changes; one existing module drops two value comparisons. | |
| 5 | 05 building-block-view | No | No building block, module, or Component interface is added, removed, or repartitioned. | |
| 6 | 06 runtime-view | No | The gate order and its call flows stay the same; two comparisons leave the existing check. | |
| 7 | 07 deployment-view | No | Nothing about packaging, distribution, or deployment topology changes. | |
| 8 | 08 crosscutting-concepts | Yes | §8.26b is the durable description of the review context record. | The independent row requires `Review kind: independent` plus a recorded `Reviewer context` on both records with no value comparison; the prose names the recorded replacement fresh context and the kind-only comparison. |
| 9 | 09 architecture-decisions | No | No decision qualifies for an ADR: the existing-decision search found no review-context record, and reversal is a local code and guidance edit with no migration. | |
| 10 | 10 quality-requirements | No | No quality scenario is added or changed. | |
| 11 | 11 risks-and-technical-debt | No | The change adds no ADR and no actionable unresolved downside requiring a chapter 11 entry. | |
| 12 | 12 glossary | No | No new domain term: `Review kind`, `Author`, and `Reviewer context` already exist in the served instructions and chapter 8. | |

## Notes

One qualification check, recorded once:

```text
Architectural commitment: none — the gate rule stays a lifecycle validation rule owned by TC-44, §8.26b, and src/review_context.rs.
Real alternatives: keep the reviewer-context value comparisons, or record the context and stop comparing values.
Durable consequence: none — reversal is a two-line comparison plus a guidance edit, with no migration or external contract.
```

```text
Existing-decision search: chapter 09 register and docs/arc42/adr/ have no review-context, review-kind, or independent-review record.
ADR action: CANONICAL_ARTIFACT
ADR target: docs/arc42/02-architecture-constraints.md TC-44 and docs/arc42/08-crosscutting-concepts.md §8.26b, with the rationale in design.md
```

The guidance assets (`assets/instructions/review.md`,
`assets/instructions/design-review.md`) are served instructions, not arc42
content; the change updates them in the same batch.

---

## Status

STATUS: DONE
