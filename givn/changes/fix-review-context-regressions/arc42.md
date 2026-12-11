# arc42 Documentation Update: fix-review-context-regressions

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | No goal, stakeholder, or quality attribute changes. | |
| 2 | 02 architecture-constraints | No | TC-44 still states the kind comparison and the absence of context-value comparison. | |
| 3 | 03 context-and-scope | No | No external system, interface, context, or user-facing surface change. | |
| 4 | 04 solution-strategy | No | The existing single-module validation strategy is unchanged. | |
| 5 | 05 building-block-view | No | No building block, module, or component is added or split. | |
| 6 | 06 runtime-view | No | The change stays inside the existing completed-review flow. | |
| 7 | 07 deployment-view | No | No deployment or packaging change. | |
| 8 | 08 crosscutting-concepts | No | §8.26b still says the gate compares kinds and never context values; the restored kind and marker rules fit that description. | |
| 9 | 09 architecture-decisions | No | No architectural commitment or real alternative; no ADR. | |
| 10 | 10 quality-requirements | No | No new quality scenario or threshold. | |
| 11 | 11 risks-and-technical-debt | No | No new risk or technical debt; the change restores previous gate behavior. | |
| 12 | 12 glossary | No | No new domain term. | |

## Notes

The change is a behavior correction inside `src/review_context.rs`. The
existing crosscutting description already states the kind-only comparison, so no
chapter is edited. No ADR candidate exists.

```text
Architectural commitment: none
Real alternatives: none
Durable consequence: none
Existing-decision search: TC-44 and §8.26b own the review-context rule
ADR action: CANONICAL_ARTIFACT
ADR target: docs/arc42/02-architecture-constraints.md (TC-44) and docs/arc42/08-crosscutting-concepts.md (§8.26b)
```

## Status

STATUS: DONE
