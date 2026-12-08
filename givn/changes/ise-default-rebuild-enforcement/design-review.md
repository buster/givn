Review kind: independent
Author: orchestrator
Reviewer context: deepseek/deepseek-flash (native review, thinking max)

# Design re-review: ise-default-rebuild-enforcement

## Verified hashes

Checked before review with fresh `sha256sum`:

```text
bd900e00e083f597e49715622e1edf7076f11803abf921d657a316b66fc0ba44  givn/changes/ise-default-rebuild-enforcement/design.md
d421cf4fcfcfe4427356a2ab12deb8b6843538ffc468e0d591c3b03c63eed1b6  givn/changes/ise-default-rebuild-enforcement/specs/verify-change/givn-workflow-enforcement.feature
f9cd20ed0b79bbe1316745a76636be3cee9fae97106a8842e108323c440730b2  givn/changes/ise-default-rebuild-enforcement/specs/archive-change/archive-proof.feature
```

All three values match the orchestrator's confirmed hashes. The previous
reviewer artifact was stale: it reported 76 advisories and H8 to H12 against
older line numbers. The current author state reports D8 to D11. This review uses
only the current files above.

## Reviewed skip confirmation

The operator's D1 skip choice remains a bootstrap-only skip. The reason matches
the current design:

Rebuild skip confirmed: The existing CLI components are not rebuilt for this change; it adds the gate check and proves the rebuild and skip paths in isolated test projects.

This confirms the skip exception only. It is not a design-review sign-off.

## Q1

Q1 is closed by the orchestrator and recorded in `proposal.md` D3 and
`design.md` D6. Resolution: evidence-phase refusal. `check design` validates the
declaration and target scope; `check review` and archive refuse when the clean
evidence has no matching removed path for a declared target. Rejected: a
design-time existence check that couples the design check to mutable tracked
state. No open operator question remains.

## H1 to H7

No regression found against the confirmed hashes. The prior resolutions remain:
the additional project/lock opt-in replaces the single lock-only predicate for
the new function, old ISE functions keep their lock semantics, inactive paths
read no Ise file, `implement` is opt-in-only, targeted evidence is active-only,
the token separates archived instances, evidence limits are explicit, and
chapter 08 no longer says there is no rebuild record.

## H8 to H12 resolution

| Finding | Current evidence | Status |
|---|---|---|
| H8: project-off with old lock true activated the new function | `design.md:19-32` defines the additional opt-in: project `addons.ise: true`, change lock not `ise: false`, then `default_rebuild: true`. `design.md:51` records D8. `design.md:204` keeps old ISE functions on `ise_effective_for_change`. `design.md:406-409` covers the four lock cells. The specs cover the same matrix in `specs/obtain-effective-guidance/serve-extended-rules.feature:92-103`, `specs/verify-change/givn-workflow-enforcement.feature:409-419`, `specs/configure-ise/ise-config.feature:31-34`, and `specs/rebuild-in-working-tree/clean-replaceable-source.feature:30-44`. `implement` guards the project first, then uses the existing `tasks` change-context resolution, then the change lock (`design.md:244-252`). No new context requirement was added. | Resolved. |
| H9: per-target removal was not proved | `design.md:52` records D9. `design.md:160-163` uses the flat `removed_paths` list and checks each declared target under the existing file/directory semantics. `specs/verify-change/givn-workflow-enforcement.feature:422-430` covers two targets where only `src/parser` was removed and `src/tui` is refused. The flat list is sufficient here; no new target-to-path data structure is required. | Resolved. |
| H10: archive and recording-off compatibility was not proved | `design.md:54` records D11. `design.md:440-441` states token-through-archive and recording-off behavior. `specs/archive-change/archive-proof.feature:67-73` archives a rebuild with a committed token and checks `givn/archive/<id>/.ise-rebuild-instance`. `specs/rebuild-in-working-tree/clean-replaceable-source.feature:62-67` proves an active opt-in with recording off writes no command, step, or token. `specs/verify-change/givn-workflow-enforcement.feature:444-450` proves review refuses missing evidence in that state. | Resolved. |
| H11: an older clean/check pair could cover a later clean | `design.md:53` records D10. `design.md:160` selects the clean step with the greatest id, and `:173` invalidates an earlier pair after a later clean. `specs/verify-change/givn-workflow-enforcement.feature:433-441` covers clean A, check A, clean B, and no check B; review refuses. | Resolved. |
| H12: the `ise`-off clean test asserted an impossible command entry | `design.md:415-416` distinguishes project-off refusal from project-on inactive command recording. `specs/rebuild-in-working-tree/clean-replaceable-source.feature:30-44` now asserts an `ise`-off clean refuses and writes no command, step, or token; `:47-59` asserts an active-addon inactive-opt-in clean keeps only the existing command entry and writes no step or token. | Resolved. |

## Disabled/inactive lock pass

| Project `addons.ise` | Change lock | New function | Old ISE functions | Evidence |
|---|---|---|---|---|
| off | false | off | existing lock semantics, off | `specs/configure-ise/ise-config.feature:31-34`; `specs/rebuild-in-working-tree/clean-replaceable-source.feature:30-44`. |
| off | true | off, no Ise file read, no new id/gate/history | existing lock semantics, on | `design.md:31`, `:406`; `specs/verify-change/givn-workflow-enforcement.feature:409-419`; `specs/obtain-effective-guidance/serve-extended-rules.feature:100`. |
| on | false | off, no Ise file read | existing lock semantics, off | `design.md:32`, `:408`; the same lock scenarios. |
| on | true | active only with `default_rebuild: true` | existing lock semantics, on | `design.md:33`; active scenarios in the lock and clean specs. |

Old locked functions are unchanged: `check tasks`, `check review`, and archive
keep `ise_effective_for_change`; the new gate is added only in the active cell.
The `implement` alias checks the project guard before any context or Ise read
and uses the existing `tasks` lifecycle context in the active path. It does not
introduce a new context requirement.

## Evidence check

- The clean evidence is a flat `removed_paths` list; matching is per declared
  target. `src/parser, src/tui` with only a parser removal is refused for
  `src/tui`. No extra data structure is required.
- The latest clean is authoritative. A later clean without its check
  invalidates the earlier pair.
- The token file survives archive at
  `givn/archive/<id>/.ise-rebuild-instance`; recording-off writes no command,
  step, or token and review refuses missing evidence.
- The `ise`-off clean is a refusal with no new command entry; the active-addon
  inactive-opt-in clean keeps the existing command entry only.
- Fresh Context remains a recorded reference, not a claim of technical
  isolation or an uncontaminated context.

## Regression check

`givn lint --change ise-default-rebuild-enforcement` reports:

```text
givn lint: 9 file(s) checked, 84 finding(s)
EXIT:2
```

The summary matches the author's 84; the prior reviewer 76 was stale. The
findings are advisory `[SUBST]`/`[SHAPE]` output and no structural lint finding
was found. The confirmed hashes above are the reviewed state.

## Human sign-off

The loaded design-review workflow requires no separate human sign-off. The
independent reviewer records the verdict; the D1 skip is the operator's recorded
decision and Q1 is closed. No open operator question remains. If project policy
adds a separate human acceptance record, it must name the three hashes above and
record accept or revise; it is not a prerequisite of this design-review under
the loaded instruction.

## Sign-off

DESIGN-REVIEW: PASS
