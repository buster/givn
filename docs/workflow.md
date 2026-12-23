# How a Givn change works

[Open the diagram at full size](workflow.svg) · [What blocks progress](#gates) · [Recover a change](#verification-and-recovery)

![Start with givn-start. Explore the domain through ideation and domain modelling or go directly to a proposal, then specify examples, design and review the solution, plan tasks, implement, review and archive. The three highlighted checks distinguish changed tests, review evidence and the combined test suite.](workflow.svg)

## Start with the domain

Start with `givn-start`. If the domain, terminology or business rules are
unclear, use `givn-ideation` to frame the problem, run event storming, agree a
shared vocabulary, define a use case and produce a change seed. In knowledge-base
mode, the Kokomo discovery skills under `kokomo/skills/` perform this step and
Givn starts at `givn-propose`. If the scope is
already clear, go directly to step 1. Use [requirements and domain modelling](requirements.md)
for the human side of this work.

The numbered stages are work for your agent, not eight commands for you to run.
A **skill** is a set of instructions the agent loads for a particular job.
Use [getting started](getting-started.md) for setup and [the skill list](reference.md#agent-skills-and-targets) for individual stages.

Before implementation, settle three decisions:

| Question | Where to look |
|---|---|
| What outcome and exceptions does the actor need? | The [use case](use-case-model.md) defines the goal and what the system guarantees. |
| Which examples describe the behavior? | The `.feature` file gives concrete examples. The agent proposes additions, modifications or removals in `givn/changes/<id>/specs/`. This set of differences is the **delta**. |
| How will the test observe the result? | `design.md` describes the test boundary and the affected interfaces. |

Use `givn-challenge` to question a proposed solution against the evidence. It does not require an implementation or count as sign-off.

## Behavior batches

Run the examples against the unchanged application. A test that fails because the existing behavior does not meet the example is **RED**. Setup failures such as an undefined step or missing dependency are **not the observed RED**.

Fix the behavior, rerun the tests, then refactor while they pass. A test that already passes still protects an existing requirement. Record one commit per coherent batch in `tasks.md`, linking each completed scenario to its batch revision.

## Gates

For a behavior change, replace `<id>` with the change name.

| Command | What can stop it | What success means |
|---|---|---|
| `givn check tasks --change <id>` | Unfinished scenarios, missing commits, a dirty tree or failing changed tests | Givn saves a **receipt** recording the tested inputs, commands and results. |
| `givn check review --change <id>` | Stale receipt, invalid scenario placement, unresolved overlap, lint failures or missing required [visual evidence](reference.md#visual-interface-contract) | The evidence passed the checks. The command does not rerun the suites. |
| `givn archive --change <id>` | Missing sign-off, incomplete required documents, unbound steps, conflicts, failing suites or configured coverage checks | The permanent specification includes the accepted changes. The change record lives under `givn/archive/<id>/`. |

## Verification and recovery

Start with `givn status --change <id>`. It reads the files and reports unfinished tasks and verification status without running tests.

| Situation | Next action |
|---|---|
| Review reports a stale receipt after a code edit | Commit the fix, rerun the tasks check, then retry review. Editing the receipt cannot replace the test run. |
| Archive refuses an unsigned design review | Revisit the design with the reviewer, record the decision and retry. |
| The combined tests fail after archive has published the candidate | The change may already be under `givn/archive/`. Fix the candidate on the same branch and repeat `givn archive --change <id>`. Do not start another change. [Resume rules](reference.md#verification-and-recovery) |

## What the gates do not check

Givn checks recorded evidence. It does not independently establish that a reviewer understood the domain, that an assertion tests the right outcome or that the agent saw a genuine failure before writing code. The project owns the [runner](reference.md#testrunner-protocol). A review record alone is not independent human approval.

## Clean trunk and change branches

With `clean-trunk` enabled by default, `givn new <id>` starts on a clean default branch with no active change or unproven candidate and switches to `givn/<id>`. Archive there. **Archiving does not merge the branch.**

If another change lands first, rebase onto the updated default branch and test the combined result before fast-forwarding. The earlier archive only covered the tree it tested. [Team setup and CI](getting-started.md#share-and-enforce-the-change)

## Reverse engineering

You can [adopt Givn](getting-started.md) without documenting every legacy feature. To capture existing behavior rather than change it, use `givn-reverse-engineer` to identify an observable boundary and `givn-characterize` to test it. Correct the examples to match what the product does. Record suspected bugs separately instead of fixing them during characterization.

[Documentation index](INDEX.md)
