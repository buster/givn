# Kokomo integration (spike)

This directory contains the Kokomo discovery suite adapted for the shared
`knowledge/` vault. The integration is a spike/experiment on this branch; it
is not a merge or release candidate for `main` until the spike results are
reviewed and approved.

## Source and permission

- Kokomo upstream: `https://github.com/SarahRoehe/Kokomo`
- VERSION: see `VERSION`
- The Kokomo author permitted the adaptation for this integration.
- The upstream repository has no `LICENSE` file; this note records the
  permission and the branch-only experiment status for the spike.

## Shared knowledge base

All project knowledge lives in the project-root `knowledge/` directory, owned
and queried through `vaultdb`:

```sh
vaultdb --vault knowledge --recursive query .
vaultdb --vault knowledge links RULE-001 --folder . --recursive --direction both
vaultdb --vault knowledge unresolved . --recursive
vaultdb --vault knowledge schema validate rules
```

Kokomo keeps no second knowledge store and no private state directory. The
ongoing dialogue (current question, queue, unconfirmed drafts) stays in the
session context; only RE-approved results are written as records under
`knowledge/`. Resume from `givn knowledge status` plus draft records and open
`Feedback` records; record lasting decisions as `Decision` (`DEC-*`, `affects`)
and open questions as `Question` (`Q-*`).

- Dateinamen sind `<ID>-<slug>.md` (for example `RULE-011-zweite-freigabe.md`);
  the immutable ID lives in the frontmatter `id`. Legacy `<ID>.md` files are
  still accepted.
- The slug is a readable suffix and may change. Rename with
  `vaultdb rename <old-stem> <new-stem> --folder <collection> --recursive`;
  vaultdb updates every `[[...]]` wikilink and the frontmatter `id` stays
  unchanged.
- vaultdb resolves wikilinks by the filename stem, so a link to a slugged
  record uses `[[ID-slug]]`. Update links through the rename command, not by
  editing files manually.

```text
knowledge/
  vision/VIS-*.md               (workshop record from the VISION template)
  eventstorming/                (input: SVG and generated big-picture.yaml)
  personas/PER-*.md             (shared)
  actors/ACT-*.md
  terms/TERM-*.md               (shared)
  bounded-contexts/BC-*.md
  subdomains/SD-*.md
  aggregates/AGG-*.md
  context-relationships/CM-*.md
  interfaces/IF-*.md
  processes/PROC-*.md
  commands/CMD-*.md
  policies/POL-*.md
  events/EV-*.md
  read-models/RM-*.md
  rules/RULE-*.md
  goals/GOAL-*.md
  milestones/MS-*.md
  epics/EP-*.md
  stories/ST-*.md
  acceptance-criteria/AC-*.md
  questions/Q-*.md
  decisions/DEC-*.md
  evidence/EVID-*.md
  changes/CHG-*.md
  feedback/FB-*.md
```

The canonical record rules, ID prefixes, ownership rules, and relation fields
are in `knowledge/CONVENTIONS.md`. The folder mapping for the old Kokomo
artefacts (paths relative to the project) is:

| Früheres Kokomo-Artefakt | Integrated record location |
|---|---|
| `glossary.md` | `knowledge/terms/TERM-*.md` (Begriff, Definition, Datenfelder, Wertebereiche) |
| `domain/definitions.md` | entfällt; Datenfelder und Wertebereiche gehören zum `Term` (`knowledge/terms/TERM-*.md`) |
| `domain/process-model.md` | `knowledge/processes/PROC-*.md`, `knowledge/commands/CMD-*.md`, `knowledge/events/EV-*.md`, `knowledge/policies/POL-*.md` |
| `domain/actors.md` | `knowledge/actors/ACT-*.md` |
| `domain/rules.md` | `knowledge/rules/RULE-*.md` |
| `domain/read-models.md` | `knowledge/read-models/RM-*.md` |
| `domain/bounded-contexts/` | `knowledge/bounded-contexts/BC-*.md` |
| `domain/subdomains.md` | `knowledge/subdomains/SD-*.md` |
| `domain/interfaces.md` | `knowledge/interfaces/IF-*.md` |
| `context-map.md` | `knowledge/context-relationships/CM-*.md` |
| `roadmap/roadmap.md` | `knowledge/goals/GOAL-*.md`, `knowledge/milestones/MS-*.md` |
| `features/F-*/F-*.md` | `knowledge/epics/EP-*.md` |
| `features/F-*/F-*.n-*.md` | `knowledge/acceptance-criteria/AC-*.md` and `knowledge/stories/ST-*.md` body (story-owned content only; AcceptanceCriteria stay separate; Gherkin stays in Givn) |
| `open-questions.md` | `knowledge/questions/Q-*.md` |

In the integrated mode Kokomo owns the acceptance criteria catalogue
(`knowledge/acceptance-criteria/AC-*.md`, type `AcceptanceCriterion`, flat
IDs such as `AC-001`). Givn owns the canonical use-case contracts under
`givn/specs/<usecase-id>/usecase.md` and the executable `.feature` files; each
Gherkin scenario carries only its `@AC-*` tag. Several Gherkin scenarios may
carry the same `@AC-*` tag, and an `AcceptanceCriterion` title does not have
to match a Gherkin scenario title. Relation tags (`@RULE-*`, `@CMD-*`,
`@POL-*`, `@RM-*`, `@IF-*`) are rejected; `AC.verifies` and `AC.uses` are the
sole source of the rule and model relations. Kokomo writes no second living
Gherkin copy. Every `@AC-*` tag in the Givn corpus must resolve to an
AcceptanceCriterion record; coverage is required only for AcceptanceCriteria
whose Story is referenced by a Change record's `implements`.

A `Story` record (`knowledge/stories/ST-*.md`) uses `epic` (`EP-*`),
`milestone` (`MS-*`), `processes`, and `rules` relations, and is linked from
its `AcceptanceCriterion` records via `AC.story`. Its body carries only
story-owned content (goal and value, UX notes, out of scope and assumptions,
definition of done): it contains no wikilinks and copies no text from other
records. AcceptanceCriteria stay separate records and are not linked from the
Story body; Gherkin stays in Givn. There is no `knowledge/usecases/` collection
and no `givn knowledge sync` command. `knowledge/changes/CHG-*.md` indexes a
Givn change through the required `change_id` without storing paths
(`implements` targets Stories only) and keeps its body empty; a `Change` has
no `milestone` field (milestones are derived through
`implements -> Story.milestone`). There are no `Realization` or `Definition`
records, and Kokomo and shared records never link to Givn-owned records.
`givn skills sync` refreshes the embedded schema, conventions, templates,
`kokomo/`, and target skill copies.

Relation conventions: `STORY.epic` and `STORY.milestone` (not
`EPIC.stories` or `MILESTONE.stories`), `AC.story`, `CM.upstream` and
`CM.downstream` with `CM.pattern` as one enum value (`partnership`,
`shared_kernel`, `customer_supplier`, `conformist`, `anticorruption_layer`,
`open_host_service`, `published_language`, `separate_ways`; no
`CM.interfaces`), `IF.relationship` pointing to `CM-*` (no `IF.from` or
`IF.to`), `Process.trigger` as a list of start-`Event` wikilinks only.
`Command.process`, `Policy.process`, and `Event.process` target `Process`;
only `Process` carries `context`, and `Process` no longer lists commands or
policies. `Policy.trigger` targets only `Event`, `Policy.result` only
`Command`, and `Event.data` targets only `Term` records. `Rule.constrains`
targets `Command`, `Aggregate`, `Policy`, or `Rule`; a Policy carries no
`rules` list. `Term` and `Persona` are `shared` records and the sole
vocabulary and persona source in knowledge mode; Givn writes them only with
`status: draft` and `confidence: assumed`. `Term.see_also` targets only `Term`
and may be symmetric. `Goal.vision`, `Persona.actors`,
`Persona.represents`, and `Actor.tasks` do not exist; `ReadModel.users`
references Actors only; `Subdomain.kind` is `core|supporting|generic`;
`BoundedContext.kind` is `internal|external`, and internal contexts require
`subdomain` while external contexts must not link one. `Goal.metric` is the
optional success measure. `Term` records separate `states` (lifecycle states)
from `value_range` (format or range only; state names must not be repeated
there). `Decision` (`DEC-*`, owner `shared`, `resolves` requires the linked
`Question` to be `answered`) and `Evidence` (`EVID-*`, owner `shared`,
`supports` any Kokomo or shared type) are written by the Kokomo skills;
`Feedback` (`FB-*`, owner `givn`) is written by Givn instructions for
cross-tool change proposals and its `targets` link only Kokomo and shared
domain records. The Kokomo roadmap slice is a `Milestone` (`MS-*`, `MS-001` =
MVP); the word Release is reserved for shipped product versions. Templates
for `Vision`, `Persona`, `Goal`, `Aggregate`, `Decision`, `Evidence`, `Rule`,
`AcceptanceCriterion`, and `Feedback` live in `knowledge/.templates/`.

## Discovery state and planning

`givn knowledge status [--json]` is the canonical view of discovery progress.
It derives steps 3 through 8, the next step, next story, ready stories, open
questions, open feedback, and draft records from `knowledge/`; the same
derivation feeds `givn instructions` and `givn status`. A missing `knowledge/`
reports the all-pending state.

The ongoing dialogue (current question, queue, unconfirmed drafts) stays in the
session context and is never written to a state directory. Records enter
`knowledge/` only after Requirements Engineer approval. Lasting decisions are
`Decision` records (`knowledge/decisions/DEC-*.md`, `affects` lists the changed
records) and open questions are `Question` records
(`knowledge/questions/Q-*.md`).

Planning fields belong to the vault schema:

| Record | Field | Meaning |
|---|---|---|
| `Process` | `backbone_order` | Integer backbone position in user order |
| `Process` | `backbone_role` | `fluss` or `rand` |
| `Story` | `order` | Integer, unique within the milestone |
| `Story` | `depends_on` | Acyclic list of Story wikilinks |
| `Decision` | `affects` | List of changed Kokomo and shared records |

Hard gates enforced while the knowledge addon is enabled:

1. `kokomo/state` must not exist; `givn knowledge check` rejects a leftover directory or file.
2. `givn new` validates the knowledge vault before it creates the change directory.
3. `Change.implements` requires every implemented Story to be `approved` with at
   least one approved `AcceptanceCriterion` and no `draft` or `deprecated`
   upstream record; `Story.depends_on` must be acyclic.
4. `reviewed` and `approved` records may not reference `deprecated` records, and
   `Story.order` is unique per milestone.

Incremental feature requests route by scope:

| Request | Route |
|---|---|
| Technical change with no domain model or behavior change | `givn-propose` / `givn new` |
| New feature in the existing domain model | `feature-map` (Neuplanung) then `feature-story` then `givn new` |
| Change to an approved Story | `feature-story` (Änderungsmodus) then `givn new` |
| New processes, terms, or context boundaries | earliest affected skill, then downstream: `process-modelling` (incremental) -> `ubiquitous-language` -> `context-mapping` -> `feature-map` -> `feature-story` |
| Open `Feedback` (`FB-*`, `status: open`) | the Kokomo skill owning the types in `FB.targets` resolves or rejects it with the RE and records `resolution` |
