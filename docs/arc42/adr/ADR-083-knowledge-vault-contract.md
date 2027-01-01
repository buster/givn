---
status: accepted
date: 2026-12-27
decision-makers: buster (project owner)
consulted: none
informed: none
---

# Govern the shared knowledge vault through one stored link direction and shared vocabulary ownership

## Context and Problem Statement

When the `kokomo` addon is effective, Kokomo and Givn share one vaultdb
vault under `knowledge/`. The earlier model stored mirrored links, generated a
`knowledge/usecases/UC-*.md` index beside the canonical Givn use-case contracts,
kept a second persona store under `givn/personas/`, and forced every
AcceptanceCriterion into Givn coverage as soon as one `@AC-*` tag existed.
Those choices duplicated facts, created graph cycles, and coupled unstarted
Kokomo milestones to Givn checks.

## Decision Drivers

- One stored direction per relationship, readable in reverse through `vaultdb`.
- One owner per fact and a strict Givn-to-Kokomo dependency direction.
- No generated index that duplicates a canonical Givn contract.
- A shared vocabulary and persona source usable by both tools without silent
  promotion.
- Acceptance criteria tracked as separate catalogue records while Story planning
  stays a planning view.
- Checks that do not block future Kokomo milestones before Givn starts them.

## Considered Options

- Keep the generated use-case index and the mixed link directions.
- Remove the index and sync, store child-owned process links, make Term and
  Persona shared, and scope acceptance-criterion coverage to changes.
- Remove the use-case index but keep mixed process directions and duplicated
  persona storage.

## Decision Outcome

Chosen option: "Remove the index and sync, store child-owned process links,
make Term and Persona shared, and scope acceptance-criterion coverage to
changes", because it gives each fact one owner and one stored direction while
keeping the canonical Givn contract in `givn/specs/<usecase-id>/usecase.md`
and leaving unstarted Kokomo milestones independent of Givn checks.

### Consequences

- Good, because Command, Policy, and Event own their `process` link, Process
  owns `context`, and the mixed process-model cycles disappear.
- Good, because Rule.constrains owns every constrained element, including
  Policy, and Policy no longer mirrors rule lists.
- Good, because `knowledge/usecases/` and `givn kokomo sync` are removed;
  the vault no longer stores a generated copy of a Givn contract.
- Good, because Term and Persona have one shared source under `knowledge/`;
  Givn persona gates and persona-reference hygiene resolve `PER-*` records in
  knowledge mode.
- Good, because Story bodies stay story-owned and Story planning checks run
  only for `reviewed`/`approved` stories with process inclusion, so draft work
  and ReadModel/ContextInterface stories are not blocked.
- Good, because acceptance-criterion coverage applies only to stories
  implemented by a Change record; future milestones are not blocked.
- Bad, because existing vaults must migrate record fields, owners, and links
  before `givn kokomo check` passes again.
- Bad, because Givn may write shared Term and Persona records only as draft and
  assumed content; that discipline is carried by instructions and review, not
  provenance enforcement in the vault.
- Bad, because `vaultdb` indexes only `knowledge/`, so queries from a use case
  to its records run through Givn and its contracts rather than the vault.

### Confirmation

`givn kokomo check` enforces the schema, ownership, relation targets,
canonical directions, Story body and planning rules, and change-scoped
acceptance-criterion coverage. The `govern-knowledge-base/check-knowledge-base`
delta scenarios exercise those rules through the CLI, and the embedded asset
drift check keeps the schema, conventions, templates, and Kokomo suite aligned.

### Amendment (integrate-kokomo-discovery-flow)

The vault is the sole discovery-state source while the `kokomo` addon is
enabled. The CLI derives discovery steps 3 through 8 from `knowledge/` through
`kokomo::flow` and exposes the result in `givn kokomo status [--json]`, the
knowledge-mode no-active-change `givn instructions` branch, and
a compact `Discovery` section plus `discovery` JSON field in `givn status`.
`kokomo/state/` is removed from the addon scaffold and rejected by the vault
check; the five Kokomo skills resume from the derived status, draft records,
and open `Feedback` instead of a private handoff file.

### Amendment (rename-knowledge-addon-to-kokomo)

The addon id is `kokomo`: the configuration key is `addons.kokomo`, the CLI
command is `givn kokomo check|status` (absent from the command tree while the
addon is disabled, so the word reads as an unrecognized subcommand), the
instruction id is `kokomo`, and the installed addon skill is `givn-kokomo` with
`givn-knowledge` retired and removed by the next `givn skills sync`. The vault
check, the discovery-state derivation, the vault scaffold, and the embedded
contract documents sit behind one `src/kokomo/` module boundary (façade
`src/kokomo/mod.rs` over `check.rs`, `flow.rs`, and `vault.rs`), so a later
extraction of a standalone Kokomo binary removes no core Givn behavior.
`addons.knowledge` is refused as a retired key naming `kokomo` as its manual
replacement and no alias is accepted; the `knowledge/` vault directory, its
contract documents, and every record path keep their names. The `--knowledge`
flag on `givn coverage` keeps its name and its addon gate reads
`addons.kokomo`, refusing with `kokomo addon is disabled`.

The planning fields `Process.backbone_order`, `Process.backbone_role`,
`Story.order`, `Story.depends_on`, and `Decision.affects` join the vault
schema. Four hard gates guard the workflow: the state-directory ban, the
`givn new` vault gate before the change directory exists, the
`Change.implements` Story maturity, upstream, and cycle gate, and the
reviewed/approved deprecated-target ban with unique `Story.order` per
milestone.

- **Alternatives considered:** keep `kokomo/state` as a temporary handoff
  notebook; duplicate the discovery derivation in skill-side scripts; keep
  validation advisory.
- **Consequences:** existing knowledge-mode projects with a leftover
  `kokomo/state` path must delete it; an interrupted dialogue resumes from draft
  records and open `Feedback` rather than a private state file; authors must
  clean draft or deprecated references and duplicate story order before a
  change can implement affected stories. Reversing the choice requires a
  schema, skill, and vault migration.
- **Confirmation:** the delta `check-knowledge-base` and `derive-discovery-flow`
  scenarios exercise the fields, gates, and CLI surfaces; the embedded schema
  drift check and `givn skills sync` keep the vault contract and Kokomo suite
  aligned.

## Pros and Cons of the Options

### Keep the generated use-case index and mixed link directions

- Good, because existing vault queries can still traverse to a UseCase record
  on one hop.
- Bad, because the index duplicates the canonical contract and needs a sync
  command and drift check.
- Bad, because mirrored links and upward Event links create graph cycles and
  double maintenance.

### Remove the index and sync, use child-owned process links, shared Term/Persona, scoped coverage

- Good, because every stored fact has one owner and one direction.
- Good, because the canonical use-case contract stays in the Givn corpus while
  Kokomo owns the domain records it references by ID.
- Good, because shared vocabulary and persona records serve both tools from
  one place and remain human-confirmed.
- Bad, because existing vaults and exported tooling assumptions need migration.

### Remove the use-case index but keep mixed directions and duplicated personas

- Good, because the index drift disappears with a smaller change.
- Bad, because process-model cycles and mirrored rule lists remain, and persona
  review gates still need a duplicated `givn/personas/` copy.

## More Information

- Proposal: `givn/changes/refine-knowledge-model/proposal.md`.
- Design: `givn/changes/refine-knowledge-model/design.md`.
- Amendment change: `integrate-kokomo-discovery-flow` (proposal and design in
  the change record).
- Contract reference: `knowledge/CONVENTIONS.md` and
  `assets/instructions/kokomo.md`.
- Related architecture: chapter 8.32 and chapter 2 constraints TC-60 and TC-61.
