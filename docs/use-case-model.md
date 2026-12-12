# The use-case model

This is the durable reference for how givn's use cases are cut, written, and reviewed. The generated ideation guidance carries the authoring rules; the review instruction carries the rejection criteria; this document holds both plus the worked example.

## Definition

> A use case is a contract between one primary actor and the system: the actor's single goal, stated as observable outcome, with the success and minimal guarantees the system makes while pursuing it. A use case stays true if the system is rebuilt with different technology.

## Scoping rules and rejection criteria

Each row is falsifiable. The falsification test is what a reviewer checks; the criterion is what a review rejects.

| ID | Criterion | Falsification / Rule | Proving section |
|---|---|---|---|
| R1 | Goal conjunction | The goal is one active-verb phrase naming the primary actor's outcome. An "and" joining two verb phrases in `## Goal`, or two distinct outcomes in the success guarantee, means split. Closure test: the actor could stop afterward and the system is left consistent. | `## Goal`, `## Success guarantee` |
| R2 | Missing primary actor | The first actor is the primary; others are marked `Supporting:`. `## Goal` and `## Trigger` name the primary actor. Fails when no primary is identifiable or the trigger names nobody. | `## Actors`, `## Goal`, `## Trigger` |
| R3 | Placement failure | No use case or capability names or serves a technical component, mechanism, or channel (server, backend, store, service, panel, browser, CLI). Placement test for every capability: which actor goal does completing this advance? Channel is never an answer; a browser or CLI variant lives under the action's goal. | `## Capabilities` |
| R4 | Mutation under an observing goal | The guarantees declare the case as observing (read-only) or changing. An observing case owns no mutating interaction; a capability whose scenarios assert a state change belongs under a goal whose success guarantee names that change. | `## Guarantees`, capability scenarios |
| R5 | Extension without a step reference | Every extension names the main-flow step it branches from and the guarantee it protects or the recovery it performs. An extension introducing a new actor goal, success outcome, or capability is a new use case or a capability under another goal, never an extension. | `## Extensions` |
| R6 | Inconsistent preconditions | Preconditions hold before the trigger and are never established by the main flow; the success guarantee is established by the flow, never assumed; the trigger is an actor action or event, never a state or desire. | `## Preconditions`, `## Trigger`, `## Main flow` |
| R7 | Mechanism vocabulary | `## Goal`, `## Trigger`, `## Main flow`, and the guarantees stay true if the system were rebuilt in another language and framework. Mechanism vocabulary (branches, compare-and-swap, loopback, tokens, manifests, signals) never appears; non-human actors use "X for Y" (`Agent for the Requester`), and a bare system actor's behavior is a subfunction. | `## Goal`, `## Trigger`, `## Main flow`, guarantees |
| R8 | Component- or channel-shaped name | A use-case or capability name names a technical component or channel. | Names throughout |
| R9 | Oversized leaf | `!` owns capabilities directly; `+` owns zero direct capabilities and only child `!` via `Includes: usecase:`, with coverage the union of its children; `-` stays ideation-only. Promotion rule: a leaf whose flow names three or more distinct actor goals, or whose success guarantee is a conjunction, must be promoted to `+` and split. | `## Level`, `## Main flow`, `## Success guarantee` |
| R10 | Relationship misuse | `Includes` means unconditional reuse (summary to child, leaf to fragment substrate). `Extends` means optional insertion under a stated condition recorded in the extending document, and never targets fragments. The graph stays acyclic. An end-user goal placed as a fragment or vice versa fails. | `## Includes`, `## Extends` |

## Authoring requirements

- **Actors.** The first bullet is the primary actor; others are marked `Supporting:`. Goal and Trigger name the primary actor.
- **Main flow.** Numbered steps, each pairing actor intention with system responsibility (`N. Actor <intent>; System <responsibility>`). Numbers exist so extensions can reference them.
- **Extensions.** `- <step>: <condition> -> <handling>; protects <guarantee>`. Unreferenced extensions are rejected.
- **Guarantees.** Minimal is true even on failure; Success is the goal's observable outcome and nothing else.
- **Out of scope.** Name excluded actor goals (with owning use-case IDs when they exist), not excluded mechanisms.

## Worked repair

The example comes from a real project's corpus. It shows both failure shapes and their repairs.

### An observing mega-leaf

The `follow-the-run` use case promised observation, yet its rules said "Observation does not answer Questions or create Change Requests" while it owned `rename a project`, `submit a driving action`, token auth, SIGTERM handling, and the PWA manifest. That shape fails R4 (mutation under an observing goal) and R8 (component- or channel-shaped name).

The repair splits it into three leaves and one substrate fragment:

- `inspect-project-state`: the observing goal.
- `follow-run-events`: the observing goal for the event stream.
- `manage-project-identity`: the changing goal that owns the rename mutation.
- `web-interface-substrate`: a fragment for the reusable web-server mechanics, included by the goals that need it; it is not a user goal.

### A conjunction-goal leaf

The `run-a-project` use case was 211 lines with 18 capabilities, 23 unnumbered extensions, and a goal that joined four independently valid goals. That shape fails R1 (goal conjunction) and R9 (oversized leaf).

The repair promotes it to a summary (`+`) and splits it into the goals ideation had already named: the leaf's capabilities are re-homed one at a time under the goal each one advances, and the summary's coverage becomes the union of its children. Incremental repair is the expected path; a big-bang rewrite is not required.

### Why the rules exist

The same project had already defined six properly sized goals during ideation. All six shipped as capabilities absorbed into the mega-leaf, because nothing at authoring or review time named the absorption as a defect. The rules and criteria above are that missing signal.

*[Documentation index](INDEX.md)*
