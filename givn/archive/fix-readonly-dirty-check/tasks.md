# Tasks: fix-readonly-dirty-check

Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

All scenarios in this change are non-`@e2e`. No `@e2e` scenario is added or removed.

## Setup

- [x] **Task: re-prove runner strict mode**

  **Design constraints**
  - Runner `./run-tests.sh --non-e2e`; strict mode `fail_on_skipped` in `tests/features_runner.rs:58`.
  - Single-scenario command: `GIVN_FEATURES="$PWD/givn/changes/fix-readonly-dirty-check/specs" cargo test --locked --test features_runner -- --name "Dry run leaves the Git index byte-identical"`.
  - `verify.command` and `verify.e2e_command` unchanged.

  **Strict-mode proof.** `GIVN_FEATURES=<probe-dir> cargo test --locked --test features_runner -- --name "Undefined step fails"` exited 1 with `1 scenario (1 failed)`, `1 step (1 failed)`, and `Step doesn't match any function`. The probe directory and feature were removed; no baseline file changed.

## Batch: read-only-witness

Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

**Design constraints (shared by the batch)**
- `src/git.rs::run_git` starts Git with `GIT_OPTIONAL_LOCKS=0`; required locks for `add`, `commit`, `rm --cached`, and `reset --mixed` stay available.
- `src/git.rs::changed_since` copies the resolved index to a temporary directory, passes it through `GIT_INDEX_FILE`, and runs `git diff` against that copy; the real index is untouched. `index_path` resolves `git rev-parse --git-path index`.
- `src/git.rs` unit test `read_only_queries_do_not_rewrite_the_index`: temporary repository, one commit, record `.git/index`, change only the tracked file's modification time with `std::fs::FileTimes`, run `Worktree::dirty_entries` and `Worktree::changed_since`, compare index bytes.
- `tests/steps/mod.rs` adds `recorded_git_index: Option<Vec<u8>>` to `GivnWorld`.
- `tests/steps/clean_replaceable_source_steps.rs` adds the Given step `the developer records the Git index and touches "<path>"` and the Then step `the Git index is unchanged`.
- The delta scenario keeps `@givn.added` and removes `@wip` after the steps are bound. It passes before the helper change in the installed Git because `git status` does not rewrite the index for this fixture; the unit test is the behavioral RED.
- The change declares no Component interface; no adapter or composition root changes.
- Durable documentation in `givn/specs/rebuild-in-working-tree/usecase.md`, `docs/reference.md`, and `docs/arc42/08-crosscutting-concepts.md` is committed with this batch.

- [x] **Scenario: Dry run leaves the Git index byte-identical**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.
  - [x] COMMIT: `55a2fb12cf1a` -- Batch: read-only-witness

  Batch commit: `COMMIT: 55a2fb12cf1a -- Batch: read-only-witness`
