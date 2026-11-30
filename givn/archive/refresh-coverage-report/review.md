# Review: refresh-coverage-report

Review kind: self-review
Author: givn-maintainer
Reviewer context: givn-maintainer

README-IMPACT: none

## Fabrication audit

No delta scenarios exist. `Behavior change: none` and `.givn-skip` records the
explicit specs skip.

**Step definition scan**: no delta step definitions were added.

**Commit cross-check**:

| Task batch | Commit | Effect |
|---|---|---|
| Planning layer | `cd72ac3` | Proposal, design, design-review, arc42 assessment, tasks |
| Clean measurement and path guard | `3c32fde` | `measure-coverage.sh`, reference documentation, task evidence |

**Promised components**: the full clean, `check_report_paths`, both report
calls, and the reference note exist in the tree.

**Strict-mode proof**: retained from the existing runner. The previous change
recorded `./run-tests.sh --non-e2e` at 1078 passed, 116 skipped and
`./run-tests.sh --e2e` at 121 passed scenarios. This change does not alter
either runner.

**Design conformance**: the first clean is now full, the second remains
profraw-only, and both Cobertura reports pass through `check_report_paths`.
Matches `design.md`.

**Result:** CLEAN

## Arc42 implementation conformance

All 12 rows in `arc42.md` are marked No. The change edits a repository script
and its reference note; it does not change a product building block, runtime
flow, constraint, or decision.

**ARC42 CONFORMANCE: CLEAN**

## Ubiquitous language conformance

No domain term is added or redefined. Coverage, Cobertura, report, and source
path keep their existing meanings. `docs/glossary.md` and
`docs/domain-model.md` need no edit.

## Structural model

No Component interface, boundary, or relationship changed.

## Overlap dispositions

No delta scenarios and no shape matches.

## Split-or-keep

No long scenario was added.

## Guard evidence

The extracted guard rejected the current published report:

```text
coverage/cobertura-coverage.xml: coverage report names missing source files:
  src/cli/lint/specification.rs
  src/config/specification.rs
  src/ise/ship.rs
exit=2
```

A fixture naming `src/deleted.rs` exited 2 with that path; a fixture naming only
`src/main.rs` exited 0.

## Coverage

The archive coverage gate will run the fixed measurement and republish the
merged report. The current committed report is intentionally stale and is
rejected by the new guard. The review sign-off is for the measurement fix, not
for the old XML.

## Test suite result

No product code changed. The previous change's full runs remain the last
retained-corpus evidence; the archive gate re-runs both instrumented tiers
against the merged candidate.

## Sign-off

- [x] Fabrication audit: clean; no delta scenario or step definition.
- [x] All checked tasks map to a commit containing the described change.
- [x] Every promised script change exists.
- [x] No Component interface was introduced.
- [x] Strict mode remains enforced by the retained runner.
- [x] `arc42.md` records no affected chapter and no chapter contradicts the change.
- [x] The guard rejects the stale report and accepts a clean fixture.

REVIEW: PASS
