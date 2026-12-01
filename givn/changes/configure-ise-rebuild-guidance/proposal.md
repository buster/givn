# Proposal: configure-ise-rebuild-guidance

## Release note

Add an optional `guidance` section to `givn/ise.yaml` that configures project rebuild guidance (`scope`, `access`, `outcome`, and `fresh_subagent`) for served instructions and backfills its defaults during `givn upgrade`.

## Use-Case Context

- Use-case ID: `configure-ise`, `obtain-effective-guidance`, `create-change`, `upgrade-a-project`, `initialize-project`
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` (recorded in the owning use-case contracts)

## Review Context

- Review kind: self-review
- Reason: Extends existing modelled Ise configuration, instruction serving, and managed upgrade contracts with additive optional settings and no breaking migration; no independent review requested.

## Problem / Opportunity

When the `ise` addon is enabled, Givn requires rebuilding changes to record an `Ise rebuild decision` with three axes (`Rebuild scope`, `Rebuild access`, and `Rebuild outcome`), and serves the canonical working-tree rebuild instructions. Today, however, a project cannot configure which Ise rebuild variant its workflow instructions should recommend for new changes, nor can it instruct agents to execute rebuilds in a fresh subagent without prior implementation context.

As a result, every new change must re-decide whether the project prefers single-component or whole-system rebuilds, and agents running in a long conversation retain memory of the deleted implementation instead of working solely from the frozen Specification. Existing projects that already have `givn/ise.yaml` also need a managed upgrade path that adds the new default `guidance` section and explanatory comments without overwriting their declared `keep`, `e2e`, and `source` entries.

## Proposed Solution

1. **Optional `guidance` section in `givn/ise.yaml`.**
   - Extend the Ise configuration (`givn/ise.yaml`) with an optional top-level `guidance` mapping holding four keys, all with defaults when omitted:
     - `scope`: `component` (default) or `system` (matching `iseprinciple.org` "one component" vs "whole system").
     - `access`: `working-tree` (default). `clean-room` is refused as unsupported so a project cannot configure an unimplemented access mode.
     - `outcome`: `adopt` (default). `discard` is refused as unsupported for feature-change guidance so a project cannot configure a discard default for new changes.
     - `fresh_subagent`: `false` (default) or `true`.
   - The `guidance` mapping and each of its keys are optional in existing `givn/ise.yaml` files; omitted keys resolve to their defaults. Unknown keys under `guidance` and invalid or unsupported values are refused by name by the strict Ise configuration loader.
   - Update the embedded `givn/ise.yaml` scaffold (`givn addons enable ise` and `givn upgrade` when `givn/ise.yaml` is absent) to include the `guidance` section with its default values and comments explaining that `guidance` adds workflow guidance to served instructions and is not a runtime guarantee.
   - Projects with `ise` disabled never read `givn/ise.yaml`.

2. **Config-driven rebuild guidance in served instructions.**
   - When `ise` is effective, `givn instructions` reads the effective `guidance` settings from `givn/ise.yaml` (or their defaults when `givn/ise.yaml` is absent) and injects a clear configured-guidance section into the served `design`, `ise`, and `steps` instructions (identically on both text and `--json` paths):
     - In `design` and `ise`: states the project's configured rebuild guidance (`Rebuild scope`, `Rebuild access`, `Rebuild outcome`) for new changes and notes explicitly that it is guidance to inform the `Ise rebuild decision`, not a runtime guarantee.
     - In `ise` and `steps`: when `fresh_subagent` is `true`, adds explicit guidance to run the rebuild in a fresh subagent without prior implementation context so the rebuild relies on the frozen Specification and tests; when `fresh_subagent` is `false`, omits the fresh-subagent delegation requirement.
   - If `givn/ise.yaml` is malformed when serving instructions, `givn instructions` warns on stderr and serves the built-in guidance with defaults rather than breaking instruction retrieval, while `givn lint`, `givn check`, `givn ise`, and `givn archive` continue to refuse the malformed Ise configuration.

3. **Idempotent `guidance` backfill during `givn upgrade`.**
   - When `ise` is effective and `givn/ise.yaml` already exists without a top-level `guidance` key, `givn upgrade` appends the default `guidance` section and its explanatory comments to `givn/ise.yaml`, preserves all existing `keep`, `e2e`, and `source` entries and comments unchanged, stages `givn/ise.yaml` in the managed upgrade revision, and reports the backfill.
   - When `ise` is effective and `givn/ise.yaml` already contains a `guidance` key, `givn upgrade` preserves `givn/ise.yaml` byte-for-byte, does not stage it, and reports it as project-owned.
   - Repeating `givn upgrade` after the backfill produces no second diff and no second revision.
   - When `ise` is not effective, `givn upgrade` still never reads, writes, or backfills `givn/ise.yaml`.

## Capability Routing

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| `serve-extended-rules` | `EXTEND serve-extended-rules` (score 41.50) | `EXTEND serve-extended-rules` | Matches route: owns `givn instructions ise` and `givn instructions steps` serving and fallback behavior. |
| `apply-a-managed-upgrade` | `EXTEND apply-a-managed-upgrade` (score 39.50) | `EXTEND apply-a-managed-upgrade` | Matches route: owns `givn upgrade` scaffolding and idempotent `guidance:` backfill for `givn/ise.yaml`. |
| `enable-optional-addons` | `EXTEND enable-optional-addons` (score 33.00) | `EXTEND enable-optional-addons` | Matches route: owns `givn addons enable ise` scaffold assertion for `givn/ise.yaml`. |
| `ise-rebuild-decision` | `EXTEND ise-rebuild-decision` (score 31.00) | `EXTEND ise-rebuild-decision` | Matches route: owns `givn instructions design` guidance for the `Ise rebuild decision`. |
| `ise-config` | `EXTEND serve-extended-rules` (top candidate) | `EXTEND ise-config` | `configure-ise/ise-config` owns the `givn/ise.yaml` schema and strict loader validation (`keep`, `e2e`, `source`, and new optional `guidance`). |

## Out of Scope

- Automating or verifying `clean-room` rebuilds (`access: clean-room` remains unsupported and refused in `guidance`).
- Automating `discard` workflows as a default for new feature changes (`outcome: discard` remains unsupported and refused in `guidance`).
- Enforcing `guidance` choices as hard gates during `givn check` or `givn archive` (the section is advisory workflow guidance, not a runtime guarantee).
- Changing `addons.ise` from its opt-in default (`false`).
- Changing the `keep`, `e2e`, and `source` boundary semantics or archive retained-path rules.

## Open Questions

### D1: Configuration home and top-level key for Ise rebuild guidance

- Question: Where should the Ise rebuild guidance settings live in project configuration, and under what key?
- Options:
  1. **Top-level `guidance:` key inside `givn/ise.yaml`**: keeps all Ise configuration in the single project-owned Ise configuration file and names the section `guidance` to signal advisory intent; gain: preserves single-authority Ise config (`configure-ise`) and keeps `givn/config.yaml` `addons:` a flat boolean map; cost: extends `givn/ise.yaml` from three keys to four (with `guidance` optional/defaulted); in practice: `givn/ise.yaml` holds `keep`, `e2e`, `source`, and `guidance`.
  2. **Nested settings under `addons.ise` in `givn/config.yaml`**: splits Ise configuration across two files and turns `addons:` from a boolean map into mixed types; gain: keeps `givn/ise.yaml` strictly path-only; cost: breaks the flat boolean `addons:` schema and splits Ise config across two authorities; in practice: `givn/config.yaml` would hold `addons.ise.guidance` while `givn/ise.yaml` holds paths.
- Question status: answered (user confirmed top-level `guidance:` key in `givn/ise.yaml` with explanatory template comments, 2026-12-01).

### D2: Handling existing `givn/ise.yaml` files during `givn upgrade`

- Question: Should `givn upgrade` leave existing `givn/ise.yaml` files untouched or backfill the new `guidance:` section and comments when absent?
- Options:
  1. **Idempotent backfill when `guidance:` is absent**: appends the default `guidance:` section and comments to existing `givn/ise.yaml` files lacking `guidance:`, while preserving existing `keep`/`e2e`/`source` bytes and leaving files that already contain `guidance:` untouched; gain: existing Ise-enabled projects discover and see the documented `guidance:` defaults automatically on upgrade; cost: narrows the `upgrade-a-project` "never modifies existing `givn/ise.yaml`" rule to an idempotent append-only backfill when `guidance:` is missing; in practice: running `givn upgrade` on an existing project appends the `guidance:` block once and stages `givn/ise.yaml` in the managed upgrade commit.
  2. **Never touch existing `givn/ise.yaml` files**: relies purely on implicit defaults in the loader; gain: zero changes to `upgrade-a-project`; cost: existing users never see the new `guidance:` keys or explanatory comments in their `givn/ise.yaml`; in practice: `givn upgrade` prints `exists givn/ise.yaml (project-owned)` and adds nothing.
- Question status: answered (user requested that `givn upgrade` add the default `guidance:` keys and comments to existing `givn/ise.yaml` files, 2026-12-01).

### D3: Behavior when `givn/ise.yaml` is absent or malformed during `givn instructions`

- Question: How should `givn instructions` handle an absent or malformed `givn/ise.yaml` while `addons.ise` is enabled?
- Options:
  1. **Use defaults when absent; warn on stderr and fall back to defaults when malformed**: aligns with `obtain-effective-guidance`'s minimal guarantee ("a rejected configuration entry is skipped with a warning and the request serves the built-in guidance alone") while `givn lint`, `givn check`, `givn ise`, and `givn archive` remain strict; gain: instruction retrieval never deadlocks an agent trying to read guidance to fix a broken `givn/ise.yaml`, and existing instruction tests without `givn/ise.yaml` stay valid; cost: malformed `guidance:` values are caught with a warning in `givn instructions` and blocked in `givn lint`/`givn check`; in practice: `givn instructions design` prints a warning to stderr and serves default guidance if `givn/ise.yaml` has an invalid `guidance.access`.
  2. **Hard-fail `givn instructions` whenever `givn/ise.yaml` is absent or invalid**: enforces strict config on every instruction request; gain: immediate hard error on invalid config; cost: blocks reading `givn instructions ise` to diagnose a missing/invalid file and breaks `ise`-enabled projects before `givn/ise.yaml` exists; in practice: `givn instructions ise` exits non-zero if `givn/ise.yaml` is missing.
- Question status: carried (owner: `design.md`; default: Option 1, matching `obtain-effective-guidance` minimal guarantee).
