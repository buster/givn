# Proposal: add-default-rebuild-setting

## Release note

Add a `default_rebuild` guidance value to `givn/ise.yaml` so a project can state that a new change rebuilds only when it explicitly decides to, and have `givn instructions` serve that stance and `givn upgrade` backfill it into an existing guidance block.

## Use-Case Context

- Use-case ID: `configure-ise`, `obtain-effective-guidance`, `create-change`, `upgrade-a-project`, `initialize-project`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` (recorded in the owning use-case contracts)

## Review Context

- Review kind: self-review
- Reason: Additive optional key on an already modelled advisory configuration section, with no migration of existing values and no new gate; no independent review requested.

## Problem / Opportunity

The `guidance:` section states which rebuild variant a project prefers, but it says nothing about whether a new change rebuilds at all. Givn's design guidance currently only says that a change which rebuilds records an `Ise rebuild decision`; an agent reading it can treat a rebuild as the normal next step. The user's requirement is the opposite default: a new change does not rebuild unless it is explicitly triggered, and a project must be able to state this in its configuration and see it in the served instructions.

Existing projects also carry `givn/ise.yaml` files with a `guidance:` block that predates the new key, so the upgrade path has to add the missing setting without rewriting the values or comments the project already declared.

## Proposed Solution

1. **New optional key `default_rebuild: false` (default) or `true` inside `guidance:`.**
   - `false` states that a new change rebuilds only when it explicitly triggers a rebuild and records its decision; `true` states that a new change is expected to rebuild.
   - Omitted, it resolves to `false`, so an existing project without the key already behaves as "no rebuild unless explicitly triggered".
   - A non-boolean value is refused by name, like the existing `fresh_subagent` refusal.
   - The embedded `givn/ise.yaml` scaffold states the key with its default and a comment naming both directions.

2. **Served guidance states the rebuild trigger.**
   - When `ise` is effective, the configured-guidance section served by `givn instructions design` and `givn instructions ise` adds a `Default rebuild` line with the configured value and, for `false`, one sentence saying that a new change rebuilds only when it explicitly records a rebuild decision.
   - The same section keeps every existing line and remains advisory; no gate reads the value.

3. **`givn upgrade` backfills the key into an existing guidance block.**
   - An `givn/ise.yaml` that already declares `guidance:` but omits `default_rebuild` receives the missing line and its comment inside that block, once, with every other byte preserved and the path staged in the managed revision.
   - A file whose `guidance:` block already declares `default_rebuild` stays byte-for-byte and is reported project-owned.
   - A flow-style or otherwise unparsable document is left untouched and reported project-owned, matching the existing backfill limit.

## Capability Routing

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| `apply-a-managed-upgrade` | `EXTEND apply-a-managed-upgrade` (score 31.00) | `EXTEND apply-a-managed-upgrade` | Matches route: owns the managed upgrade backfill of an existing `givn/ise.yaml`. |
| `serve-extended-rules` | `EXTEND serve-extended-rules` (score 30.50) | `EXTEND serve-extended-rules` | Matches route: owns the served `ise` instruction section. |
| `ise-config` | `EXTEND apply-a-managed-upgrade` (top candidate) | `EXTEND ise-config` | `configure-ise/ise-config` owns the `givn/ise.yaml` schema, so the new key and its refusal belong there. |
| `ise-rebuild-decision` | `EXTEND serve-extended-rules` (top candidate) | `EXTEND ise-rebuild-decision` | `create-change/ise-rebuild-decision` owns the served design guidance for the rebuild decision. |
| `enable-optional-addons` | `EXTEND apply-a-managed-upgrade` (top candidate) | `EXTEND enable-optional-addons` | `initialize-project/enable-optional-addons` owns the first scaffold of `givn/ise.yaml`. |

## Out of Scope

- Enforcing the trigger as a gate: `givn check` and `givn archive` do not read `default_rebuild`.
- Changing the three rebuild axes or their values.
- Changing `access` or `outcome` support beyond what the archived change established.
- Migrating an existing `guidance:` block that is flow-style or unparsable.

## Open Questions

### D1: Which key and value shape expresses the trigger

- Question: Should the trigger be `trigger: explicit | always`, `rebuild: explicit | always`, or the boolean `default_rebuild: false | true`?
- Options:
  1. **`trigger: explicit | always`**: two named states; gain: reads as "when to rebuild"; cost: a fourth noun that overlaps the three axes.
  2. **`rebuild: explicit | always`**: same meaning under a shorter key; gain: names the action; cost: collides with the `Rebuild ...` axis names in the glossary.
  3. **`default_rebuild: false | true`**: boolean, `false` means no rebuild without an explicit trigger; gain: closest to the requirement and minimal; cost: a later third state would break the shape.
- Question status: answered (user selected `default_rebuild: false | true`, 2026-12-01).

### D2: Does `givn upgrade` insert the key inside an existing guidance block

- Question: Should `givn upgrade` add `default_rebuild` to an `givn/ise.yaml` that already declares `guidance:` but lacks the key?
- Options:
  1. **Insert the missing line inside the existing block**: appends `  default_rebuild: false` and its comment after the last recognized guidance key line; gain: existing projects see the new setting without editing the file; cost: the backfill must locate a nested block safely and must leave flow-style or unparsable documents untouched.
  2. **Leave existing files untouched and rely on the loader default**: gain: no new write path; cost: an existing project never sees the key in its file, even though the effective value is already `false`.
- Question status: carried (owner: `design.md`; default: option 1 with the flow-style and unparsable document left untouched).

### D3: Which served instructions carry the trigger line

- Question: Should the `Default rebuild` line appear in `givn instructions steps` as well as `design` and `ise`?
- Options:
  1. **`design` and `ise` only**: gain: the line sits where the rebuild decision is made; cost: an agent loading `steps` alone does not see it.
  2. **`design`, `ise`, and `steps`**: gain: every rebuild-relevant instruction states the stance; cost: the `steps` section grows a line that repeats `design`.
- Question status: carried (owner: `design.md`; default: option 1, because `steps` already carries the fresh-subagent line only when that setting is `true`).
