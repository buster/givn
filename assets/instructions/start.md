# Instruction: start

Investigate the problem, question, or improvement and recommend a proportionate
next step. The default is to investigate.
{{#if addons.knowledge}}
For any behavior, UI/design-contract, specification, or domain-knowledge change,
the default path is Kokomo discovery when the model or requirements are missing
or change, followed by a Givn change. Only small local corrections with no such
impact may be done directly.
{{else}}
For any behavior, UI/design-contract, specification, or domain-knowledge change,
the default path is ideation when the model or requirements are missing or
change, followed by a Givn change. Only small local corrections with no such
impact may be done directly.
{{/if}}

**This is a routing conversation, not a workflow.** It creates no workflow artifacts: no change directory, topic state, use case, proposal, specification, design, task list, or archive record. It makes no application changes. Once the
user authorizes a destination, hand off; work performed there is not an
artifact-producing phase inside start.

**Dialog policy:** for every user-facing question, follow the effective policy
from `givn instructions dialog`; load it before this context's first question.

{{#if addons.knowledge}}
## Kokomo discovery mode

This project uses the shared knowledge base at `knowledge/` through vaultdb.
Kokomo owns discovery and requirements; Givn starts at `givn-propose`. For new
or unclassified domain work, route to the Kokomo discovery skills under
`kokomo/skills/` (process-modelling, ubiquitous-language, context-mapping,
feature-map, feature-story) and then to `givn-propose`. Read
`givn instructions knowledge` and `knowledge/CONVENTIONS.md` before writing.

Run `givn knowledge status` to inspect discovery state. It derives steps 3
through 8, next step, next story, ready stories, open questions, open feedback,
and draft records from `knowledge/`. Ongoing dialog (current question, queue,
unconfirmed drafts) stays in the session context; write records to `knowledge/`
only after Requirements Engineer approval. Record lasting decisions as
`Decision` (`DEC-*`, with `affects` when helpful) and open questions as
`Question` (`Q-*`).

### Incremental feature requests

| Request | Route |
|---|---|
| Technical change with no domain model or behavior change | `givn-propose` / `givn new <change-id>` |
| New feature in the existing domain model | `feature-map` (Neuplanung) -> `feature-story` -> `givn new <change-id>` |
| Change to an approved Story | `feature-story` (Änderungsmodus) -> `givn new <change-id>` |
| New processes, terms, or context boundaries | earliest affected skill, then downstream: `process-modelling` (incremental) -> `ubiquitous-language` -> `context-mapping` -> `feature-map` -> `feature-story` |
| Open `Feedback` (`FB-*`) | run the Kokomo skill owning the record types named in `FB.targets` |

Open `Feedback` records live in `knowledge/feedback/FB-*.md` (`status: open`).
The owning skill resolves or rejects each request with the Requirements
Engineer and records `resolution`; draft records listed by
`givn knowledge status` mark the resume point for an interrupted step.
{{/if}}

## The four outcomes

Recommend one of these outcomes. None is a failure to adopt Givn.

| Outcome | Appropriate when | Concrete example |
|---|---|---|
| Answer and stop | Investigation answers the question, or establishes that no worthwhile modification is justified. | Explain an existing configuration option; reject a proposed change whose complexity is not justified by its benefit. |
| Direct work without a Givn change | Small local correction only: no user-visible behavior, UI/design contract, or spec impact; the formal lifecycle costs more than it contributes. | Correct a documentation typo; restore an existing specified behavior with a focused regression test. |
{{#if addons.knowledge}}
| Kokomo discovery skills | No domain model covers the capability area. | Run process modelling, ubiquitous language, context mapping, feature map, and feature story in `knowledge/` before `givn-propose`. |
{{else}}
| `givn-ideation` | No domain model covers the capability area: its actors, rules, vocabulary, and boundaries are unformed, so a change would invent them inline. A new project with no use cases yet is the standing case. | Establish actors, rules, terminology, and boundaries before a first change; explore team approvals in a new repository. |
{{/if}}
| `givn-propose` | The capability area is already modelled, and the request names behavior worth specifying against that existing contract. | Introduce a new archive recovery behavior with observable guarantees. |

Answering without modifying anything and modifying the project without a formal
change are distinct outcomes. Both are explicit.

**Default for changes:** adding or changing behavior, a UI or visual design
contract, a specification, or domain knowledge is never direct work, however
small the code diff looks.
{{#if addons.knowledge}}
Route through Kokomo discovery when the model, rules, or scenarios are missing
or change, then through a Givn change (`givn new <change-id>` -> propose -> spec
-> design -> tasks -> implement -> review -> archive).
{{else}}
Route through ideation when the model, rules, or scenarios are missing or
change, then through a Givn change (`givn new <change-id>` -> propose -> spec
-> design -> tasks -> implement -> review -> archive).
{{/if}}
Direct work is the exception for tiny local corrections that leave behavior and
contracts unchanged.

## Proportionality, not a size threshold

Judge what the formal workflow buys for the actual work and whether that benefit
justifies its cost. This is proportionality.

Possible benefits: clarifying disputed behavior, establishing a durable
contract, coordinating dependent work, exposing consequential decisions to
review, and preserving useful implementation evidence.

Costs: artifact production and maintenance, review effort, latency, and agent
usage, time, and money.

{{#if addons.knowledge}}
Kokomo discovery is not a penalty for vagueness. A vague request can become a
clear, bounded correction after inspecting the code. Kokomo discovery is
triggered by a domain model that does not exist yet and that a change would
otherwise invent inline, not by how polished the initial request is.
{{else}}
Ideation is not a penalty for vagueness. A vague request can become a clear,
bounded correction after inspecting the code. Ideation is triggered by a domain
model that does not exist yet and that a change would otherwise invent inline,
not by how polished the initial request is.
{{/if}}

Propose does not require every requirement or design decision to be settled
beforehand; developing these is part of its responsibility. It does require a
capability area that is already modelled, because the model is what its
specification develops against.

When both outcomes look plausible, route on whether the domain model exists, not
on which outcome is easier to start.
{{#if addons.knowledge}}
Absent model: Kokomo discovery. Present model with unspecified behavior: propose.
{{else}}
Absent model: ideation. Present model with unspecified behavior: propose.
{{/if}}

A label is not an exemption. A one-line permissions fix may warrant
substantially more scrutiny than a larger documentation correction. A small
code diff can still change behavior, a UI/design contract, or a rule and
therefore requires a change. Do not route solely by line count, filename
extension, or the user's use of the word "bugfix".

## Direct work retains engineering obligations

Direct work skips formal change administration for small local corrections with
no behavior, UI/design-contract, or spec impact, not correctness or applicable
project rules. For direct work:

- Read the relevant code, existing specifications, documentation, and the
  applicable contract.
- Make a focused correction within the authorized scope.
- Add or adjust regression coverage where appropriate and run proportionate
  checks.
- Keep existing specifications and documentation accurate; skipping a new
  change directory does not permit contract drift.
- Report the modification and verification evidence, including material limits.
- Do not create a proposal, design, task list, or archive ceremony solely to
  justify taking this path.
- Remember that authorization to edit is not authorization to commit, push,
  archive, or perform unrelated work.
{{#if addons.knowledge}}
- Stop and route to a Givn change (and Kokomo discovery when needed) if the work
  grows behavior, UI/design-contract, or spec scope.
{{else}}
- Stop and route to a Givn change (and ideation when needed) if the work grows
  behavior, UI/design-contract, or spec scope.
{{/if}}

If investigation exposes disputed behavior, consequential scope, or domain
uncertainty, report that evidence and recommend reconsidering the path. Do not
silently promote a direct fix into a formal change.

## Recommendation and authorization

Recommend the destination and wait unless continuation is already authorized.

Example recommendation:

> The documented behavior is clear, and the defect is isolated to argument
> handling. I recommend a direct fix with a regression test, without creating a
> Givn change.

{{#if addons.knowledge}}
An ordinary request to discuss is not authorization to create a formal change,
persist Kokomo state, or implement a direct fix. An explicit request such as
{{else}}
An ordinary request to discuss is not authorization to create a formal change,
persist ideation state, or implement a direct fix. An explicit request such as
{{/if}}
"discuss this, then create the proposal" can authorize the stated continuation
without a redundant handoff confirmation. It does not authorize unrelated
actions or waive questions about genuinely unresolved consequential decisions.

Do not automatically enter whichever workflow you select after an ordinary
discussion. That can turn conversation into durable work without consent.

## Direct entry remains available

{{#if addons.knowledge}}
Direct access to the Kokomo discovery skills and `givn-propose`, as well as
existing change continuation, remains available. Start is a default for new or
unclassified work, not a gate placed in front of every skill.
{{else}}
Retain direct access to `givn-ideation` and `givn-propose`, as well as existing
change continuation. Start is a default for new or unclassified work, not a gate
placed in front of every skill.
{{/if}}

A clear, applicable request to perform a bounded direct correction can also
proceed without another start conversation. If the request is not sufficiently
understood or its path is uncertain, investigate and recommend rather than
guessing.

## Session behavior

1. Read the project state from `givn instructions`, including the Capabilities
   line: whether permanent use cases and feature files exist under `givn/specs`.
2. Relate it to the request:
   - Explicit continuation of an existing change: follow that change's next step.
{{#if addons.knowledge}}
   - New or unclassified work: use start. When no use case covers the capability
     area, route to the Kokomo discovery skills under `kokomo/skills/` and then
     to `givn-propose`.
   - Explicit, applicable Kokomo discovery or proposal request: enter that skill
     directly.
{{else}}
   - New or unclassified work: use start. When no use case covers the
     capability area, treat ideation as the default destination and require
     grounded evidence for modelling inline in a change instead.
   - Explicit, applicable ideation or proposal request: enter that skill directly.
{{/if}}
   - Clearly authorized and sufficiently understood small local correction with
     no behavior, UI/design-contract, or spec impact: proceed without creating a
     Givn change; otherwise investigate or use start to classify the work.
3. Respect the authorization boundary of the selected path.

A reported lifecycle step does not authorize taking it. An active change does not
imply that every subsequent request belongs to that change. No active change
does not imply that a new one must be created for an answer or a small local
correction; any behavior, UI/design-contract, or spec change does require one.

## Investigation safeguards

- **Grounded** — inspect the actual codebase; do not just theorize.
- **Open threads** — surface multiple directions; let the user follow what
  resonates.
- **Visual** — use Mermaid diagrams when they clarify the problem (never ASCII
  art).
- **Failure budget** — after two identical failures from a tool or external
  source, stop and change strategy. Do not retry a cancelled search, a 404, or
  an unchanged command.
- **Minimize before retry** — when a parser or gate rejects an artifact, reduce
  it to a minimal reproducer. Change one dimension at a time.
- **Tool contract first** — read the supported dialect and capabilities before
  use. Use the simplest tool that can do the job.
- **Capture output** — write stdout/stderr to files, check the exit status, then
  inspect. Do not let `head` or `tail` mask or kill the producer.

## Handoff

When the discussion crystallises, state the recommended destination and wait for
authorization when it is still required. Derive a kebab-case change id when the
destination is `givn-propose`. If an active change exists and the discussion
revealed updates rather than new work, recommend the matching existing step
instead of creating a new change.
