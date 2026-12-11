# Proposal: ise-default-keep

## Release note

Enabling the Ise addon seeds the Ise configuration with the durable Specification paths the project already holds, so the first rebuild starts from a declared boundary instead of an empty keep list.

## Use-Case Context

- Use-case ID: initialize-project (`enable-optional-addons`), upgrade-a-project (`apply-a-managed-upgrade`)
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role — the existing confirmed Personas in the affected use cases; no new Persona.

## Review Context

- Review kind: self-review
- Reason: localized scaffold content behind existing commands; no architecture boundary, dependency, data model, or runtime interface changes.

## Problem / Opportunity

Enabling the Ise addon today writes `givn/ise.yaml` with empty `keep:`, `e2e:`, and `source:` lists. The developer must reconstruct the retained Specification from memory. The durable paths most likely to be needed already exist and are never deleted by `givn ise clean`: behavior specifications, personas, domain vocabulary, reference documentation, architecture constraints, the design system, and the command and configuration contracts.

Leaving those paths undeclared has three observable costs:

- The first `givn ise clean` refuses until the developer names at least one retained entry.
- The declared Specification is incomplete, so a change to a durable contract is reported as advisory `outside scope` drift instead of Specification drift.
- A rebuild agent has no declared boundary for files it must not rewrite.

Concrete example: a project holds `givn/specs/**`, `givn/personas/**`, `docs/glossary.md`, `docs/domain-model.md`, and `givn/commands.yaml`. Enabling ise today produces `keep: []`; the developer must add each of those paths by hand before the first rebuild.

## Proposed Solution

When the first effective enable of `ise`, or a managed upgrade that finds `ise` effective and no Ise configuration, creates `givn/ise.yaml`, the scaffold's `keep:` list names the durable Specification paths that exist in the project:

- `givn/specs/**` when the tree holds at least one behavior specification
- `givn/personas/**` when personas exist
- `givn/commands.yaml`
- `givn/config.yaml`
- `docs/glossary.md`
- `docs/domain-model.md`
- `docs/reference.md`
- `docs/arc42/02-architecture-constraints.md`
- `docs/arc42/03-context-and-scope.md`
- `docs/design/**` when design documents exist

The scaffold obeys these rules:

- A durable path that is absent is not named.
- Generated and historical paths are never named: change artifacts, archives, ideation records, trials, history, generated agent integrations, documentation screenshots, and coverage output.
- The seed is an explicit path list, never a broad tree such as `givn/**` or `docs/**`.
- `e2e:` and `source:` stay empty; the project declares them.
- An existing Ise configuration is preserved byte for byte, and a repeated enable or upgrade changes nothing.
- The documented keys and guidance defaults do not change.
- The project may edit the seeded list; the seed is a starting point, not a lock.

## Capability Routing

Route reported `EXTEND givn-workflow-enforcement` (score 17.00) from generic `givn check` phrases, and `EXTEND apply-a-managed-upgrade` (score 16.00). The scaffold behavior is owned by the addon enable and managed upgrade contracts.

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| enable-optional-addons | EXTEND givn-workflow-enforcement | `EXTEND enable-optional-addons` | The observable change is the Ise configuration scaffold produced when an optional addon is enabled. `initialize-project` explicitly owns Ise scaffolding and delegates entry validation to `configure-ise`. |
| apply-a-managed-upgrade | EXTEND apply-a-managed-upgrade | `EXTEND apply-a-managed-upgrade` | The managed upgrade already writes the Ise configuration when `ise` is effective and the file is absent; its content now follows the same seed. |

## Out of Scope

- Changing the `givn ise clean` non-empty or anchor checks.
- Inferring or seeding `e2e:` or `source:` entries.
- Seeding language-specific build manifests, CI workflows, README files, frozen runners, or committed reference data. Projects add those as needed.
- Changing the scaffold guidance defaults.
- Rewriting existing downstream `givn/ise.yaml` files or migrating an existing configuration.
- Adding a broad keep tree or an exclusion syntax to the Ise configuration.

## Open Questions

### D1 — Which durable paths seed the keep list?

- Question: Should the scaffold seed broad trees such as `givn/**` and `docs/**`, or an explicit list of durable paths?
- Options:
  1. **Explicit durable paths** — seed only the listed paths that exist; gain: `givn ise check` freezes rebuild inputs and contracts rather than workflow records; cost: the list needs maintenance when a durable path moves; in practice: `givn/specs/**` and `docs/glossary.md` are kept, while `givn/archive/**` and `docs/screenshots/**` are not.
  2. **Broad trees** — seed `givn/**` and `docs/**`; gain: nothing durable is missed by the default; cost: change artifacts, archives, trials, generated reports, and screenshots become Specification and produce drift noise, and the first-rebuild gate is satisfied by configuration alone; in practice: a rebuild trial report written during a rebuild fails `givn ise check`.
- Question status: answered — the operator chose explicit durable paths on 2026-12-03.

### D2 — Should the clean anchor require a behavior specification?

- Question: Should `givn ise clean` refuse when the only retained entries are givn configuration files and no behavior specification is declared?
- Options:
  1. **Harden the anchor now** — require a retained behavior specification before a clean; gain: a spec-less project cannot delete source; cost: a second behavior with its own scenarios in this change; in practice: enabling ise on a project without specs would still refuse a clean.
  2. **Leave the anchor unchanged** — the scaffold seeds what exists and the non-empty check still refuses a truly empty configuration; gain: the change stays scoped to the scaffold; cost: a project with configuration but no behavior specification can clean; in practice: the first-rebuild gate depends on the project declaring its behavior specifications.
- Question status: out of scope — the operator asked for the scaffold default; the clean gate is a separate behavior owned by `rebuild-in-working-tree`.
