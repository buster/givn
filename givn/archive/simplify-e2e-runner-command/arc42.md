# arc42 Impact Assessment: simplify-e2e-runner-command

This maintenance change removes a dead flag from the repository's E2E runner
and updates the live architecture text that still describes it. No product
behavior, component boundary, runtime flow, or qualified architecture decision
changes. ADR-079 keeps its decision and gains a dated amendment that records
the command form.

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | Repository tooling only; goals and quality attributes are unchanged. | |
| 2 | 02 architecture-constraints | Yes | TC-51 names the repository's canonical E2E command. | `verify.e2e_command` is now `./run-tests.sh --e2e`. |
| 3 | 03 context-and-scope | No | No product boundary, actor, or external interface changes. | |
| 4 | 04 solution-strategy | No | The two-tier verification strategy is unchanged. | |
| 5 | 05 building-block-view | No | No production building block, module, or package boundary changes. | |
| 6 | 06 runtime-view | Yes | The runtime chapter describes the E2E runner invocation. | The invocation is `./run-tests.sh --e2e`. |
| 7 | 07 deployment-view | No | No packaging, deployment, or infrastructure change. | |
| 8 | 08 crosscutting-concepts | Yes | The crosscutting runner contract repeats the command and the retired runner-target rationale. | The command is canonical and the chapter states that Givn does not inspect command shape. |
| 9 | 09 architecture-decisions | No | ADR-079's decision stands; the command form is amended in the existing record. No new qualified decision. | |
| 10 | 10 quality-requirements | No | The verification quality target and test tiers are unchanged. | |
| 11 | 11 risks-and-technical-debt | No | Removing a dead flag introduces no new architectural risk or debt. | |
| 12 | 12 glossary | No | No new domain term; existing E2E and runner terms still apply. | |

## Status

STATUS: DONE
