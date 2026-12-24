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

Kokomo keeps no second knowledge store. `kokomo/state/` is only transient
dialogue state and drafts. Approved results are written as records under
`knowledge/`:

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
  personas/PER-*.md
  actors/ACT-*.md
  terms/TERM-*.md
  definitions/DEF-*.md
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
  releases/REL-*.md
  features/F-*.md
  stages/F-*.n.md
  scenarios/SC-*.md
  questions/Q-*.md
  decisions/DEC-*.md
```

The canonical record rules, ID prefixes, ownership rules, and relation fields
are in `knowledge/CONVENTIONS.md`. The folder mapping for the old Kokomo
artefacts is:

| Kokomo artefact | Integrated record location |
|---|---|
| `knowledge/glossary.md` | `knowledge/terms/TERM-*.md` |
| `knowledge/domain/process-model.md` | `knowledge/processes/PROC-*.md`, `knowledge/commands/CMD-*.md`, `knowledge/events/EV-*.md`, `knowledge/policies/POL-*.md` |
| `knowledge/domain/actors.md` | `knowledge/actors/ACT-*.md` |
| `knowledge/domain/rules.md` | `knowledge/rules/RULE-*.md` |
| `knowledge/domain/definitions.md` | `knowledge/definitions/DEF-*.md` |
| `knowledge/domain/read-models.md` | `knowledge/read-models/RM-*.md` |
| `knowledge/domain/bounded-contexts/` | `knowledge/bounded-contexts/BC-*.md` |
| `knowledge/domain/subdomains.md` | `knowledge/subdomains/SD-*.md` |
| `knowledge/domain/interfaces.md` | `knowledge/interfaces/IF-*.md` |
| `knowledge/context-map.md` | `knowledge/context-relationships/CM-*.md` |
| `knowledge/roadmap/roadmap.md` | `knowledge/goals/GOAL-*.md`, `knowledge/releases/REL-*.md` |
| `knowledge/features/F-*/F-*.md` | `knowledge/features/F-*.md`, `knowledge/stages/F-*.n.md` |
| `knowledge/features/F-*/F-*.n-*.md` | `knowledge/scenarios/SC-*.md` and the `knowledge/stages/F-*.n.md` body (self-contained story; Gherkin stays in Givn) |
| `knowledge/open-questions.md` | `knowledge/questions/Q-*.md` |

In the integrated mode Kokomo owns the scenario catalogue (`SC-*`). Givn owns
the canonical use-case contracts under `givn/specs/<usecase-id>/usecase.md` and
the executable `.feature` files; each scenario carries its `@SC-*` tag. Kokomo
writes no second living Gherkin copy. `knowledge/usecases/UC-*.md` is a
Givn-owned index record with relations only; `knowledge/changes/CHG-*.md`
indexes a Givn change through `change_id` without storing paths. There are no
`Realization` records, and Kokomo records never link to Givn-owned records.

## Dialogue state

Use `kokomo/state/` for `_state/*.yaml` and drafts. It is outside the vault
and is not indexed by concrete project collections. Nothing becomes project
knowledge until the Requirements Engineer approves it.
