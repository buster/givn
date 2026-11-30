# Review: simplify-e2e-runner-command

Review kind: self-review
Author: givn-maintainer
Reviewer context: givn-maintainer

README-IMPACT: none

## Fabrication audit

No delta scenarios exist. `Behavior change: none` and `.givn-skip` records the
explicit specs skip.

**Step definition scan**: no delta step definitions were added. The retained
corpus and the E2E package step definitions are unchanged.

**Commit cross-check**:

| Task batch | Commit | Production or documentation effect |
|---|---|---|
| Planning layer | `cf92e05` | Proposal, design, design-review, arc42 assessment, arc42 chapters, tasks |
| Runner and live callers | `e2f9b52` | `run-tests.sh`, config, CI, scripts, E2E guidance messages |
| Reference documentation | `f202c72` | `docs/reference.md` |
| Verification evidence | `5c53238` | `tasks.md` |

**Promised components**: the parser change, every live caller update, the
reference update, and the ADR amendment exist in the tree. No component or
interface was promised.

**Strict-mode proof**: retained from the existing runner. `./run-tests.sh
--non-e2e` ran the full nextest/Cucumber corpus with 1078 passed and 116
skipped; `./run-tests.sh --e2e` ran 121 scenarios and 793 steps with zero
failures.

**E2E downgrade check**: not applicable. No `@e2e` scenario was added or
changed.

**Runner identity and isolation**: `verify.command` is
`./run-tests.sh --non-e2e`; `verify.e2e_command` is now
`./run-tests.sh --e2e`. The first excludes `@e2e`; the second selects it. The
change does not alter either filter.

**Design conformance**: the implemented parser deletes the `package` variable,
the `--package` case, the value check, and the bare-`--e2e` refusal. The usage
string is `[--e2e|--non-e2e]`. All live references now use the canonical
command. The ADR keeps its original decision and adds the dated amendment.
Matches `design.md`.

**Result:** CLEAN

## Arc42 implementation conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| TC-51 names the canonical E2E command | `docs/arc42/02-architecture-constraints.md` | Row 2 Yes | Architecture impact table | Batch A/B | TC-51 now names `./run-tests.sh --e2e` | Yes |
| Runtime chapter describes the E2E invocation | `docs/arc42/06-runtime-view.md` | Row 6 Yes | Architecture impact table | Batch A/B | The runtime flow names the canonical command | Yes |
| Crosscutting runner contract names the command and no dead rule | `docs/arc42/08-crosscutting-concepts.md` | Row 8 Yes | Architecture impact table | Batch A/B | Command updated; the runner-target sentence is replaced | Yes |
| ADR-079 decision stands | `docs/arc42/adr/ADR-079-standalone-acceptance-package.md` | Row 9 No, existing ADR amended | Design decisions | Batch B | Dated amendment records the command form | Yes |

**ARC42 CONFORMANCE: CLEAN**

## Ubiquitous language conformance

No domain term was added or redefined. The change uses the existing terms
E2E, runner, package, and verification tier. `docs/glossary.md` and
`docs/domain-model.md` need no edit.

## Structural model

No Component interface, boundary, or relationship changed. The repository
runner remains a local adapter around two test tiers.

## Overlap dispositions

No delta scenarios and no shape matches.

## Split-or-keep

No long scenario was added.

## Coverage

Not measured for this change. It edits a shell entry point and documentation;
it adds or changes no product Rust code. The archive coverage gate will publish
a fresh merged report against the current tree.

## Test suite result

```text
./run-tests.sh --non-e2e
1078 tests run: 1078 passed, 116 skipped

./run-tests.sh --e2e
56 features
121 scenarios (121 passed)
793 steps (793 passed)
```

## Sign-off

- [x] Fabrication audit: clean; no delta scenario or step definition.
- [x] All checked tasks map to a commit containing the described change.
- [x] Every promised file and command reference exists.
- [x] No Component interface was introduced, so no consumer-interface check applies.
- [x] Strict mode remains enforced by the retained runner.
- [x] Affected arc42 chapters and ADR-079 match the implementation.
- [x] No stale live `--package e2e` reference remains outside ADR history and the change record.

REVIEW: PASS
