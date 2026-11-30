# Tasks: refresh-coverage-report

Behavior change: none

Release note: Coverage reports are measured from a clean build and cannot publish deleted source files.

## Setup

- [x] Confirm the stale-report evidence: the published merged XML names `src/config/specification.rs`, `src/cli/lint/specification.rs`, and `src/ise/ship.rs`, none of which exist; all three contribute 0% lines.
- [x] Planning-layer commit: proposal, design, design-review, arc42 assessment, and this task list.
      Commit: `docs(refresh-coverage-report): plan the coverage refresh`
      Hash: `cd72ac3`

## Batch A — Clean measurement and reject missing paths

- [x] `measure-coverage.sh`: replace the first `cargo llvm-cov clean --profraw-only` with a full `cargo llvm-cov clean` before the instrumented product build. Keep the second clean profraw-only.
- [x] Add `check_report_paths` and call it after both Cobertura reports. It must print every missing `src/` filename and exit 2.
- [x] Prove the guard rejects a fixture that names a missing `src/` file and accepts the current tree: bad fixture exited 2 with `src/deleted.rs`; good fixture exited 0.
- [x] COMMIT: `3c32fde -- Batch: clean-coverage-measurement`

## Archive verification

The archive coverage gate runs `./measure-coverage.sh` and
`./merge-coverages.sh` against the merged candidate, passes the path guard,
merges the two reports, and republishes the README block. This is the archive
step, not a separate implementation task.
