# Proposal: surface-unfinished-transition

## Release note

`givn upgrade` and `givn instructions` report the manual 1.0 transition work a project still has outstanding.

## Use-Case Context

- Use-case ID: `upgrade-a-project`, capability `apply-a-managed-upgrade`.
- Ideation topic: none.
- Seed path: none.
- Confirmed Personas: `developer--primary-user` (runs `givn upgrade` and reads the session instructions) and `givn-maintainer--owner` (owns the migration contract); both are the Personas declared by `upgrade-a-project`.

## Review Context

- Review kind: self-review
- Reason: bounded addition of CLI report text inside an existing capability; no architecture, interface, or gate change.

## Problem / Opportunity

A project that runs `givn upgrade` from an 0.9 configuration can finish the command successfully and still violate the 1.0 transition, without any product surface saying so.

Two leftovers survive a successful managed refresh:

- **Built-in-core addon keys.** `givn/config.yaml` may still declare `architecture_principles`, `dev_principles`, or `challenge` under `addons:`. The loader accepts and ignores them. Only `givn addons list` names them, and only when the maintainer asks. `givn upgrade` prints the managed revision and exits 0.
- **The retired runner contract.** `verify.command` may still run scenarios that include `@e2e`, because the runner defaults its scope when `GIVN_RESULT_SCOPE` is unset. Givn 1.0 sets no such variable and expects `verify.command` to run only non-E2E scenarios while `verify.e2e_command` runs only `@e2e`. The upgrade cannot read an arbitrary runner script, so it says nothing about the gap.

The maintainer has to know that `docs/migrations/README.md` exists, find the relevant sections, and infer which items apply. The product never points there after the upgrade.

Observed case: `passuff` (`/home/buster/projects/gh-notify`, `main`) was upgraded from config version `0.9.17` to `0.9.20` on 2026-11-30. The upgrade reported success and published one managed revision. The project still declares all three built-in-core keys, and its `scripts/verify.sh` still defaults to the retired scope model, so the non-E2E level also runs `@e2e` scenarios.

## Proposed Solution

`givn upgrade` reports the remaining manual transition work after a successful managed refresh, and `givn instructions` repeats the detectable part until it is resolved.

- When the refreshed `givn/config.yaml` still declares a built-in-core addon key, the upgrade ends with a "Manual 1.0 transition" section:
  - one line per key naming `addons.<key>` as built-in core and removable;
  - one line naming the runner contract that Givn cannot verify: `verify.command` runs only non-E2E scenarios, `verify.e2e_command` runs only `@e2e`, and no runner branches on `GIVN_RESULT_SCOPE`; it points at `givn instructions testrunner` and the migration guide.
  The upgrade still succeeds, publishes its managed revision, and changes no exit code.
- When no built-in-core key remains, the section does not appear. A project whose configuration already has the 1.0 shape sees no new output.
- `givn instructions` without a change context prints one advisory line while a built-in-core key remains, naming the keys and the removal action and pointing at the runner contract. It changes no state and no exit code, and it is text-only like the existing README advisory.
- Detection uses the presence of the keys, never the `givn_config_version` marker. The marker proves nothing about migration completion.
- Both surfaces share the same key list and wording, derived from the existing built-in-core key set rather than a new hardcoded list.

## Capability Routing

| Proposed capability | Route's recommendation | Decision | Rationale (if you deviated from route) |
|---|---|---|---|
| `apply-a-managed-upgrade` | `EXTEND givn-workflow-enforcement` (use case `verify-change`), score 17.00, built from incidental `givn check` text in the proposal template | `EXTEND apply-a-managed-upgrade` | The behavior extends the upgrade contract: the upgrade reports its pending manual transition work. Route matched template vocabulary, not behavior. |

## Out of Scope

- Refusing an upgrade because built-in-core keys remain; they stay accepted and ignored.
- Automatically removing the keys or converting a 0.x configuration.
- Static analysis of runner scripts or refusal of a runner that still branches on `GIVN_RESULT_SCOPE`. Givn cannot inspect an arbitrary command, and no heuristic is added.
- A persistent runner-contract warning. Only the built-in-core keys trigger the repeated advisory; the runner line appears with the upgrade section.
- Detecting an old runner in a project that already removed the built-in-core keys. That project has no reliable file-visible signal.
- Changing `givn addons list`, the loader, the addon set, or the runner protocol.

## Open Questions

### D1 — Warn, refuse, or stay silent on remaining built-in-core keys

- Question: When a successful managed refresh leaves built-in-core addon keys in `givn/config.yaml`, should `givn upgrade` warn and continue, refuse, or stay silent?
- Options:
  1. **Warn and continue** — the upgrade publishes its managed revision and ends with the manual transition section; gain: the revision still lands and the gap is visible; cost: the report grows and the keys remain until the maintainer edits the file; in practice: passuff main would have printed the three keys and the runner line after its 0.9.17 to 0.9.20 refresh.
  2. **Refuse** — the upgrade stops before writing while a built-in-core key is present; gain: the configuration must be clean before any revision; cost: a harmless ignored key blocks a legitimate managed refresh; in practice: a project that only kept `challenge: true` could not upgrade until it edited `givn/config.yaml`.
  3. **Stay silent** — no new output; gain: no report noise; cost: the observed gap remains; in practice: the maintainer learns about the keys only by running `givn addons list`.
- Question status: answered — the operator chose warn and continue, surfaced in both `givn upgrade` and `givn instructions`, on 2026-11-30.
