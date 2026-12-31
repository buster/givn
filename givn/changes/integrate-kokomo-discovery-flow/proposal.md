# Proposal: integrate-kokomo-discovery-flow

## Release note

Integrate Kokomo discovery state derivation, planning schema fields, and knowledge gates into givn without kokomo/state files.

## Use-Case Context

- Use-case ID: govern-knowledge-base
- Kokomo story and acceptance criterion IDs: none
- Confirmed Personas: none (internal Givn capability; no persona-facing interface contract)

## Review Context

- Review kind: self-review
- Reason: internal CLI capability inside one existing use case; the scope and four gates were settled in the planning discussion, so no separate reviewer context is requested.

## Problem / Opportunity

Kokomo discovery keeps its working state in temporary `kokomo/state/` files next to a shared knowledge vault that already stores the confirmed records. The two sources diverge: a restored session can follow a handoff file that contradicts `knowledge/`, and a finished discovery leaves untracked state files behind. Planning data that exists only in the temporary state (backbone order and role, story execution order and dependencies, and decision impact) is not recorded in the vault, so tools and skills cannot reconstruct the discovery plan from the records alone.

The knowledge vault also lacks gates that stop incomplete work from entering implementation: a change can implement a draft story, an approved story can depend on a draft record or form a dependency cycle, reviewed records can keep pointing at deprecated targets, and two stories in one milestone can claim the same execution order. Enabling the knowledge addon additionally creates a `kokomo/state/` directory that the workflow no longer needs.

## Proposed Solution

The knowledge vault is the only source of discovery truth. Givn derives the discovery state for steps 3 through 8 from the records in `knowledge/`: missing records mark a step pending, draft records or open Feedback records targeting that step mark it in progress, and complete reviewed records mark it done. The derivation also names the next step, the next story for execution, stories ready for a change, open questions, and open Feedback.

In knowledge mode, `givn knowledge status` reports this discovery checklist with open Feedback and question records and the next recommended story. It refuses to report when the knowledge addon is disabled. `givn instructions` guides to the Kokomo skill of the earliest incomplete discovery step, surfaces open Feedback and draft records for incremental feature requests, and otherwise points to `givn-start` for new feature requests or technical changes. `givn status` adds a compact discovery section only in knowledge mode; ideation mode keeps its current output.

Planning data becomes part of the vault contract: a Process records its optional backbone order and backbone role, a Story records its optional execution order and dependency links, and a Decision records the records its outcome affects. The Kokomo skills read and write these fields instead of a temporary feature-map or handoff file, and adjust the existing incremental feature-request flow over draft records and open Feedback records.

Four hard gates apply only while the knowledge addon is enabled. A leftover `kokomo/state/` directory or file is rejected by the vault check. Starting a change refuses an invalid knowledge vault before the change is created. A change that implements stories requires each implemented story and at least one of its acceptance criteria to be approved, requires referenced upstream records (including story dependencies) to be neither draft nor deprecated, and rejects dependency cycles between stories. Records being reviewed or approved cannot reference deprecated targets, and a Story order value must be unique within its milestone. Enabling the knowledge addon no longer creates a `kokomo/state/` directory.

When the knowledge addon is disabled, `givn instructions`, `givn status`, `givn new`, `givn check`, `givn archive`, and the synchronized skills keep their current behavior, and no discovery output appears in ideation mode.

## Capability Routing

`givn spec route --change integrate-kokomo-discovery-flow` reported no signal (top candidates tie), so the table omits the recommendation column and records the decisions directly.

| Proposed capability | Decision | Rationale |
|---|---|---|
| check-knowledge-base | `EXTEND check-knowledge-base` | The change extends the existing vault check contract with planning fields (`Process.backbone_order`, `Process.backbone_role`, `Story.order`, `Story.depends_on`, `Decision.affects`), rejection of `kokomo/state/`, the story maturity gate on `Change.implements` with dependency cycle rejection, rejection of `deprecated` targets on reviewed or approved records, and unique `Story.order` per milestone. |
| derive-discovery-flow | `NEW in govern-knowledge-base` | Discovery progress derivation, `givn knowledge status`, knowledge-mode `givn instructions` and `givn status` output, the `givn new` knowledge vault gate, incremental feature-request and `FB-*` feedback routing, Kokomo skill alignment without `kokomo/state/`, and hermetic isolation when `addons.knowledge` is disabled form a new capability alongside the vault check. |

## Out of Scope

- Changing behavior when `addons.knowledge` is disabled.
- Enforcing global draft bans on future milestones; only stories referenced by `Change.implements` and release consistency gates are constrained.
- Modifying non-Kokomo ideation mode.
- Adding dialogue fields or `AcceptanceCriterion.kind` or `AcceptanceCriterion.art` to the knowledge schema.
- Migrating or rewriting other projects' vaults.

## Open Questions

No open questions remain. The planning discussion resolved the four decisions below.

### D1: Where does the live discovery dialogue keep its working state?

- Question: Should the running Kokomo discovery dialogue keep unconfirmed questions, drafts, and handoff notes in temporary files under `kokomo/state/`, or only in the session context with confirmed records in `knowledge/`?
- Options:
  1. **Session context only**: the dialogue keeps questions, queues, and unconfirmed drafts in the session, and only confirmed records enter `knowledge/`; gain: one source of truth and no leftover files; cost: an interrupted session resumes from recorded drafts and open Feedback records instead of a private handoff file; in practice: restarting a skill reads `givn knowledge status` and the draft records in `knowledge/`.
  2. **Temporary state directory**: keep `kokomo/state/` as a working notebook; gain: a local scratchpad across interruptions; cost: duplicate state drifts from `knowledge/` and leaves untracked files; in practice: a stale `kokomo/state/uebergabe.yaml` contradicts the vault.
- Question status: answered. Source: planning discussion and finalized plan; option 1 selected.

### D2: Where does discovery state derivation live?

- Question: Should the discovery state be derived by the Givn CLI from `knowledge/` behind `addons.knowledge`, or duplicated inside skill-side scripts and state files?
- Options:
  1. **CLI derivation behind `addons.knowledge`**: the CLI computes the discovery state from the vault and exposes it through `givn knowledge status`, `givn instructions`, and `givn status`; gain: one derivation used by every command and skill; cost: the CLI gains a knowledge-mode only surface; in practice: `givn knowledge status` works in a vault after `givn addons enable knowledge`.
  2. **Skill-side derivation**: each skill reads and computes its own progress; gain: no CLI surface; cost: the rules drift between skills; in practice: two skills disagree about the next story.
- Question status: answered. Source: planning discussion and finalized plan; option 1 selected.

### D3: Which hard gates apply in knowledge mode?

- Question: Which hard gates should block the knowledge-mode workflow?
- Options:
  1. **No hard gates**: keep validation advisory; gain: no new blocking failures; cost: leftover state, draft stories, dependency cycles, deprecated references, and duplicate story order pass unchecked; in practice: a change implements a draft story without warning.
  2. **Four hard gates**: reject `kokomo/state/`, refuse an invalid vault before `givn new`, enforce story maturity and dependency rules on `Change.implements`, and reject deprecated targets and duplicate story order at release; gain: incomplete or inconsistent knowledge records fail before implementation; cost: authors must clean the vault before starting a change; in practice: `givn new` stops when the vault has a finding.
- Question status: answered. Source: planning discussion and finalized plan; option 2 selected.

### D4: How do later feature requests enter an existing model?

- Question: How should later feature requests work once discovery has run for an initial scope?
- Options:
  1. **Full rediscovery**: restart all discovery skills from step 3; gain: one flow; cost: repeated work on an existing model; in practice: adding one feature repeats process modelling and context mapping.
  2. **Incremental feature-request flow**: route new processes, terms, contexts, features, or existing stories to the earliest affected Kokomo skill, using draft records and open Feedback records; gain: changes touch only affected records and surface open `FB-*` records; cost: skills must support incremental and change modes; in practice: an open `FB-001` routes to the skill owning its targets.
- Question status: answered. Source: planning discussion and finalized plan; option 2 selected.
