# Proposal: claude-settings-separation

## Release note

Claude Code hook registrations target .claude/settings.json under versioned rules and .claude/settings.local.json under local-only rules.

## Use-Case Context

- Use-case ID: fragments (`rules-policy` support fragment)
- Ideation topic: none
- Seed path: none
- Confirmed Personas: none (CLI configuration behavior, no visual contract)

## Review Context

- Review kind: self-review
- Reason: Scoped policy-based file target selection for Claude Code hook registration.

## Problem / Opportunity

Givn merges its Claude Code hook registrations into `.claude/settings.local.json` regardless of the `rules` policy. Under `rules: versioned`, generated guidance and hook files are committed, but the registrations that invoke them stay in the untracked local settings file. A teammate cloning the project receives the Claude Code skills and hook scripts without the registrations, and every teammate must run a sync before the hooks run.

The `rules: versioned` policy promises versioned generated guidance. Its Claude Code hook registrations belong in the shared project settings file, while `rules: local-only` keeps them out of the repository by targeting the gitignored local settings file.

## Proposed Solution

Under `rules: versioned`, `givn skills sync`, `givn init`, and `givn upgrade` merge the Claude Code attribution and development reporter hook registrations into `.claude/settings.json` and neither create nor modify `.claude/settings.local.json`.

Under `rules: local-only` (the default), the same commands merge the registrations into `.claude/settings.local.json` and neither create nor modify `.claude/settings.json`.

Managed upgrades stage the shared Claude settings file under `rules: versioned` and never stage the local Claude settings file. Existing entries in either file that belong to the user stay untouched.

In this repository, which uses `rules: versioned`, `.claude/settings.local.json` is removed from the repository and added to `.gitignore` when the change is implemented.

## Capability Routing

| Proposed capability | Decision | Rationale |
|---|---|---|
| `rules-policy` | `EXTEND rules-policy` | `rules-policy` already defines how `rules: versioned` and `rules: local-only` govern generated agent artifacts; the change extends that policy to the Claude Code hook registration file. |

## Out of Scope

- Migrating or pruning pre-existing entries from `.claude/settings.local.json` automatically.
- Claude Code plugin packaging.
- Changing the Claude Code hook event set or the hook script behavior.
- Changing the rules policy values, defaults, or config resolution.

## Open Questions

None.
