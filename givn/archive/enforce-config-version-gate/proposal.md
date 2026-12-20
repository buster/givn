# Proposal: enforce-config-version-gate

## Release note

Refuse project commands with a clear upgrade instruction when the installed Givn version differs from the project's configuration version.

## Use-Case Context

- Use-case ID: upgrade-a-project
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, givn-maintainer--owner — the change affects every developer command against a project configuration and the maintainer's release-upgrade contract.

## Review Context

- Review kind: self-review
- Reason: the change is bounded to a command-entry version check and the refusal guidance was decided with the user during start.

## Problem / Opportunity

A developer who installs a newer Givn binary can keep running commands against a project whose configuration still records an older Givn version. Nothing stops `givn 1.2.0 status` or `givn 1.2.0 new` from executing against a `1.0.0` configuration. The configuration and managed files have not been upgraded, so commands may interpret settings from the older contract or write state that only `givn upgrade` was supposed to prepare.

The project has no single precondition that makes the upgrade boundary visible. An upgrade is only one command among many, and a user who forgets it receives no warning or refusal until an unrelated operation fails or produces drift.

## Proposed Solution

Givn treats the project's configuration version as a compatibility boundary. Before a project command does any work, Givn compares the project's recorded configuration version with the installed Givn version:

- When both versions match, the command runs unchanged.
- When the configuration version is older than the installed Givn version, Givn refuses the command before performing its work. The refusal exits non-zero, names the installed version, the configuration version, and the next command `givn upgrade`, and changes no project file or development record. Examples: running `givn status`, `givn new`, or `givn commit` with a `1.2.0` binary against a `1.0.0` configuration prints the two versions and `Run \`givn upgrade\` before other commands`, then exits non-zero.
- When the configuration version is newer than the installed Givn version, Givn refuses the command as well, including `givn upgrade`, and tells the developer to use a Givn version that matches or exceeds the configuration. An older binary never interprets or rewrites a newer configuration.
- When the configuration has no readable version marker, Givn treats it as needing upgrade: only `givn upgrade` runs, and the refusal names the missing or unreadable marker and points to `givn upgrade`.

`givn upgrade` remains the only way past an older configuration. On a supported project it advances the configuration marker to the installed Givn version through the existing managed upgrade flow; it never lowers a newer configuration marker to the installed version. After a successful upgrade, the commands that were refused run normally.

Commands that do not depend on a project configuration, such as help, version, and shell completion output, remain available. A directory without a project configuration is not version-gated, so initial setup and existing non-project behavior are unchanged.

The refusal is deterministic and read-only. Repeating a refused command produces the same refusal and no completed work; only the installed binary changing or `givn upgrade` completing changes the outcome.

## Capability Routing

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| apply-a-managed-upgrade | `EXTEND apply-a-managed-upgrade` (use case `upgrade-a-project`, score 30.50, confidence: signal) | `EXTEND apply-a-managed-upgrade` | Upgrade owns the configuration-version contract and is the only command that advances the marker; the gate enforces that boundary for other commands. |

## Out of Scope

- Running `givn upgrade` automatically from another command, or making any other command write upgrade revisions.
- Downgrading a project from a newer configuration to an older binary's version.
- Changing the managed upgrade flow, migration catalog, visual migration preparation, or configuration format.
- Defining ordering for development prerelease or build-metadata versions beyond the release comparison used by upgrade.
- Adding version checks outside a Givn project or for commands that do not read project configuration.

## Open Questions

### D1 — Enforcement posture

- Question: Should a configuration and binary version mismatch warn and continue, or refuse the command?
- Options:
  1. **Hard refusal** — every project command refuses before work, exits non-zero, and names `givn upgrade`; gain: a mismatched binary never executes against the old configuration; cost: the developer must upgrade before any other command after installing a newer binary; in practice: `givn status` with a `1.2.0` binary and `1.0.0` configuration prints the versions and exits non-zero.
  2. **Warning only** — the command prints a warning and continues; gain: no interruption; cost: the mismatched binary still executes and can write incompatible state; in practice: `givn status` reports against the old configuration after printing a warning.
- Question status: answered — user direction: the mismatch must be enforced, not merely suggested.

### D2 — Automatic versus explicit upgrade

- Question: Should the first project command run `givn upgrade` automatically, or should the developer run it explicitly?
- Options:
  1. **Explicit upgrade** — the refusal names `givn upgrade` and writes nothing; gain: read-only commands never create revisions or touch managed files, and upgrade keeps its clean-checkpoint requirement; cost: the developer runs one extra command; in practice: `givn lint` refuses, then `givn upgrade` publishes the managed revision and succeeds.
  2. **Automatic upgrade** — the first command runs the upgrade before continuing; gain: one command completes the transition; cost: any invocation, including inspection, can fail on a dirty checkout or publish revisions and migration changes; in practice: `givn status` creates an upgrade commit.
- Question status: answered — user direction: enforcement guides the developer to `givn upgrade`; no other command mutates the project.

### D3 — Newer configuration than binary

- Question: What happens when the configuration version is newer than the installed binary?
- Options:
  1. **Refuse every command, including upgrade** — an older binary cannot run or rewrite the newer configuration; gain: newer settings and markers are never interpreted or lowered by an older binary; cost: the developer must install a matching or newer Givn binary; in practice: `givn upgrade` with a `1.2.0` binary and `1.3.0` configuration refuses and changes nothing.
  2. **Allow the older binary to continue** — commands run and `givn upgrade` may lower the marker; gain: the binary remains usable; cost: newer configuration may be misread or overwritten; in practice: `givn upgrade` rewrites the `1.3.0` marker to `1.2.0`.
- Question status: answered — user direction: do not run a mismatched binary against the configuration.

### D4 — Missing or unreadable version marker

- Question: How should a configuration without a readable version marker be treated?
- Options:
  1. **Treat as needing upgrade** — only `givn upgrade` runs and the refusal names the marker problem and `givn upgrade`; gain: legacy and damaged markers reach the one command that can repair the configuration; cost: other commands stay blocked until upgrade or manual repair; in practice: a configuration without a readable marker refuses `givn status` and points to `givn upgrade`.
  2. **Allow commands to continue** — the missing marker is ignored; gain: no refusal; cost: the same unverified configuration runs under an unknown contract; in practice: `givn status` executes against a configuration whose version cannot be determined.
- Question status: answered — user direction: a configuration that does not identify the installed version needs `givn upgrade` before other commands.

### D5 — Command exceptions

- Question: Which commands remain available while a configuration mismatch exists?
- Options:
  1. **Global commands and upgrade only** — help, version, and shell completions run without project configuration; when the configuration is older, `givn upgrade` also runs; gain: the developer always has a path to diagnose and resolve the mismatch; cost: every other project command is refused; in practice: `givn --help` and `givn upgrade` work, while `givn status`, `givn lint`, and `givn new` refuse.
  2. **All commands except upgrade** — only upgrade is allowed; gain: simplest list; cost: help and version output become unavailable in a mismatched project; in practice: `givn --help` refuses because of a stale configuration.
- Question status: answered — user direction: global commands stay usable and `givn upgrade` resolves the mismatch.
