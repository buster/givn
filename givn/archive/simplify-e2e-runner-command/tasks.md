# Tasks: simplify-e2e-runner-command

Behavior change: none

Release note: The repository verifies E2E with `./run-tests.sh --e2e`, so contributors no longer pass a redundant package flag.

## Setup

- [x] Confirm the existing runner contract and the live-reference inventory; no runner installation or strict-mode change is required. Inventory: `rg -n -- '--package e2e'` found 26 live occurrences across the runner, config, CI, scripts, docs, and E2E messages.
- [x] Planning-layer commit: proposal, design, design-review, arc42 assessment, arc42 chapter updates, and this task list. Never stage unrelated working-tree files.
      Commit: `docs(simplify-e2e-runner-command): plan the runner cleanup`
      Hash: `cf92e05`

## Batch A — Remove the dead flag and update live callers

- [x] `run-tests.sh`: remove the `package` variable, the `--package` case, value validation, and the bare-`--e2e` refusal. Accept `--e2e` and `--non-e2e`; update usage and header comments.
- [x] Update live command sites: `givn/commands.yaml`, `AGENTS.md`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `scripts/qualify-givn-e2e.sh`, `measure-coverage.sh`, `e2e/tests/e2e_runner.rs`, and `e2e/tests/harness/binary.rs`.
- [x] Verify the old form exits 2: `./run-tests.sh --e2e --package e2e` printed `usage: ./run-tests.sh [--e2e|--non-e2e]` and exited 2. `sh -n run-tests.sh` passed. `rg -n -- '--package e2e'` returns only ADR history, the ADR amendment, and change artifacts.
- [x] COMMIT: `e2f9b52 -- Batch: runner-command-cleanup`

## Batch B — Update live reference documentation

- [x] Update `docs/reference.md` command examples and the runner-contract prose. Remove the claim that `--package` selects a package or satisfies a runner-target rule.
- [x] Re-run `rg -n -- '--package e2e'`; only ADR history, the ADR amendment, and change artifacts remain.
- [x] COMMIT: `f202c72 -- Batch: runner-reference-docs`

## Batch C — Full verification

- [x] `./run-tests.sh --non-e2e` passes: 1078 tests passed, 116 skipped.
- [x] `./run-tests.sh --e2e` passes: 56 features, 121 scenarios, 793 steps, all passed.
- [x] `./run-tests.sh --e2e --package e2e` exits 2 with `usage: ./run-tests.sh [--e2e|--non-e2e]`.
- [x] `cargo fmt --all -- --check` passes; the regular scope also ran clippy for both trees.
- [x] Record the final evidence in this task list.
