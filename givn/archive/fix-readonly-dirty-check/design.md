# Design: fix-readonly-dirty-check

## Overview

The change makes givn's Git clean-state witness read-only. The witness is one helper, `run_git` in `src/git.rs`, used by `Worktree::dirty_entries` and by every other Git query. The helper starts `git` with `GIT_OPTIONAL_LOCKS=0`, which suppresses the optional lock that `git status` takes for its index refresh. `git diff` still writes the index even with optional locks disabled, so the working-tree revision comparison runs against a temporary copy of the index; the real index is never refreshed or rewritten. Required locks for `git add`, `git commit`, `git rm --cached`, and `git reset --mixed` stay available.

The visible result is a `givn ise clean --dry-run` that reports the same removal count while leaving `.git/index` byte-identical. The same witness serves `givn check tasks`, `givn archive`, and `givn upgrade`; their user actions and refusal text do not change.

KISS precedence applies: one internal helper with one external dependency (`git`) and no complex business rules. The change declares no Component interface and no adapter, and deletes the Component interfaces subsection.

## Decisions

No open questions: the proposal records none, so there is no `D<n>` ledger entry.

Implementation decisions:

- **Set `GIT_OPTIONAL_LOCKS=0` in `run_git`, not only in `dirty_entries`.** Realized in `src/git.rs`. The variable suppresses the optional index lock for `git status` while leaving required index writes intact. A per-command flag would leave the clean-state query with the same side effect.
- **Run `changed_since` against a temporary index copy.** Realized in `src/git.rs`. `git diff` refreshes and writes the index even when `GIT_OPTIONAL_LOCKS=0` is set, so the method copies the resolved index to a temporary directory and passes `GIT_INDEX_FILE`. The diff output is unchanged; the real index is untouched. `dirty_entries` keeps using `git status` with optional locks disabled.
- **Do not use `git stash`/`git read-tree`.** Realized by the same helper change. The reported stash/read-tree path does not exist in givn 1.0.0; introducing it would add state and a different comparison base. The temporary index copy carries the real index, so the comparison base is unchanged.
- **Keep Fossil unchanged.** Realized by leaving `src/fossil.rs` untouched; Fossil has no index.
- **No Ise rebuild decision.** This change does not rebuild source, so it records no rebuild axis and no rebuild-context value.

## Architecture Impact

| Location | Change |
|---|---|
| `src/git.rs` | `run_git` sets `GIT_OPTIONAL_LOCKS=0`; `changed_since` uses a temporary index copy through `run_git_with_index`; `index_path` resolves the real index; new unit test `read_only_queries_do_not_rewrite_the_index` |
| `tests/steps/mod.rs` | `GivnWorld` gains `recorded_git_index: Option<Vec<u8>>` for the component scenario |
| `tests/steps/clean_replaceable_source_steps.rs` | Given step records the index and touches a tracked file; Then step compares the index bytes |
| `givn/specs/rebuild-in-working-tree/usecase.md` | One rule and one example for the read-only witness |
| `docs/reference.md` | Note under `givn ise clean` that the clean-state check leaves the index unchanged |
| `givn/specs/rebuild-in-working-tree/clean-replaceable-source.feature` | Permanent merge target for the new scenario |

The archive merge adds the scenario to the permanent feature. No module is added, no dependency changes, and no runtime interface changes.

### Component interfaces and Components

Deleted. This change declares no Component interface.

## Data Model Changes

None. No schema, configuration key, persisted record, or domain-model relationship changes. `docs/domain-model.md` and `docs/glossary.md` stay unchanged.

## Step Definitions

| Feature | Step definition file | Permanent merge target |
|---|---|---|
| `clean-replaceable-source` | `tests/steps/clean_replaceable_source_steps.rs` | `tests/steps/clean_replaceable_source_steps.rs` |

The new scenario reuses the existing Git, clean-report, working-tree, and success steps. The new phrases `the developer records the Git index and touches "<path>"` and `the Git index is unchanged` bind in `tests/steps/clean_replaceable_source_steps.rs`. The Given step reads `.git/index` into `GivnWorld`, then changes only the modification time of the named tracked file with `std::fs::FileTimes`. The Then step reads `.git/index` again and compares it byte for byte.

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e`; it executes the delta feature through `tests/features_runner.rs`. `verify.e2e_command` is `./run-tests.sh --e2e`. The delta adds no `@e2e` scenario, so the E2E level is not applicable to this delta; the archive still runs both levels over the merged corpus.
- **Strict mode.** `tests/features_runner.rs:58` calls `.fail_on_skipped()`. An undefined or pending step fails the run; no empty step bodies are added.
- **Single-scenario command:**
  ```sh
  GIVN_FEATURES="$PWD/givn/changes/fix-readonly-dirty-check/specs" \
    cargo test --locked --test features_runner -- \
    --name "Dry run leaves the Git index byte-identical"
  ```
- **Unit regression.** `src/git.rs` adds `read_only_queries_do_not_rewrite_the_index`. It creates a temporary Git repository, commits one tracked file, records the index bytes, changes the file's modification time without changing its content, runs `Worktree::dirty_entries` and `Worktree::changed_since`, and asserts the index bytes are identical. The `changed_since` call also asserts a real content edit is still reported. The test fails before the temporary-index change and passes after it.
- **RED/GREEN.** The unit test is written first and fails against the unfixed helper because `changed_since` runs `git diff` and refreshes the index; it passes after the temporary-index change. The component scenario is written first and passes in the installed Git before the fix because `git status` does not take the optional lock for this fixture; it stays as the protected clean-command witness, and the unit test supplies the behavioral RED. The existing archive, upgrade, and rules suites prove that required index writes still work.

## Interaction Coverage Matrix

| Capability | Consumer action | E2E scenario | Change evidence |
|---|---|---|---|
| clean-replaceable-source | remove the replaceable source, wholly without a path or for named component paths (both backends, the dry run, and every refusal are variants of this action) | Developer cleans the whole replaceable source from the working tree | The permanent `@e2e` scenario is unchanged. The new component scenario `Dry run leaves the Git index byte-identical` proves the dry-run variant leaves the index unchanged; no new `@e2e` scenario is added. |

## Use-Case Traceability

Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

| Use-case contract element | Technical decision | Capability evidence |
|---|---|---|
| The working tree is clean as a precondition | Existing `dirty_entries`; now read-only | New scenario `Dry run leaves the Git index byte-identical` |
| The clean-state check is read-only on the version-control backend | `GIT_OPTIONAL_LOCKS=0` in `run_git` and a temporary index for `changed_since` | New scenario and `read_only_queries_do_not_rewrite_the_index` |
| A clean refusal names every dirty path | Dirty classification unchanged | Existing clean refusal scenarios |
| `--dry-run` reports the count and deletes nothing | Deletion path unchanged | New scenario plus existing dry-run scenario |
| `givn check tasks`, `givn archive`, and `givn upgrade` share the witness | All consumers call `Backend::dirty_entries` | Unit test plus existing workflow suites |

### Persona disposition

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Runs the dry run or an archive in a read-only or sandboxed checkout | New component scenario |
| agent--technical-role | Relies on the clean-state precondition during a rebuild | Unit test and existing clean scenarios |
| givn-maintainer--owner | Maintains `run_git` and the regression test | `read_only_queries_do_not_rewrite_the_index` |

## Visual Design Contract

- Interface: none
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The change adds no rendered screen. The existing clean report text is unchanged.
