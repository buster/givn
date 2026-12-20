# Design: clean-trunk

## Overview

Add the default-enabled `clean-trunk` addon. With the addon enabled, `givn new`
requires a clean checkout on the default branch with no unarchived change, then
creates and switches to `givn/<slug>` before writing the change scaffold.
`givn archive` requires the change branch before any mutation. Givn does not
rebase or merge; the developer or agent rebases on the default branch, archives
on `givn/<slug>`, and fast-forward merges into the default branch.

The policy lives in a new `src/clean_trunk.rs` module and consumes branch
operations added to the existing `scm::Backend` seam, implemented by
`git::Worktree` and `fossil::FossilCheckout`. `cli::new` and `cli::archive`
call the policy only when `manifest.addons.clean_trunk` is true, so disabling
the addon leaves both commands byte-for-byte behaviorally unchanged. The addon
is registered in the existing addon registry, manifest schema, config
scaffold, and skill-render condition table. The package version becomes 1.2.0.

## Decisions

- **Decides D1 (proposal D1): support Git and Fossil through the existing SCM seam.** `scm::Backend` gains `current_branch`, `default_branch`, `branch_exists`, and `create_branch`. Git resolves `default_branch` from `refs/remotes/origin/HEAD`, then existing `init.defaultBranch`, then existing `main`, then existing `master`, then the current local branch; Fossil uses `trunk`. Realized in `src/scm.rs`, `src/git.rs`, `src/fossil.rs`, and `src/clean_trunk.rs`.
- **Decides D2 (proposal D2): the change branch is `givn/<slug>`.** `clean-trunk` validates the change id, default branch, clean state, unarchived changes, and branch collision before `create_branch("givn/<slug>")`; branch creation switches to the new branch. Realized in `src/clean_trunk.rs` and `src/cli/new.rs`.
- **Decides D3 (proposal D3): refusals exit non-zero before any branch or scaffold write and carry human and agent guidance.** Each refusal names the `clean-trunk` addon, the blocking condition, the offending branch or unarchived change ids, and the next action. Realized in `src/clean_trunk.rs` error constructors called by `src/cli/new.rs` and `src/cli/archive.rs`.
- **Decides D4 (proposal D4): the agent owns rebase and merge.** `givn archive` keeps its existing candidate and finalization publication on the current branch; no rebase, merge, or default-branch update command is added. Realized by adding no VCS merge code and keeping archive's publication contract.
- **Decides D5 (proposal D5): archive refuses outside `givn/<id>` before mutation on fresh archive and resume.** The guard runs after `scm::select` and before `ensure_clean`, receipt writes, archive move, or merge on both paths. The refusal names the current or default branch, the required change branch, and the fast-forward merge step. Realized in `src/clean_trunk.rs` and `src/cli/archive.rs`.
- **Decides D6 (proposal D6): the addon is default enabled and disabled changes nothing.** `clean-trunk` has `default_enabled: true` in `KNOWN_ADDONS` and the embedded manifest, a fresh `givn init` writes `clean-trunk: true`, `--no-addons` writes `clean-trunk: false`, and `manifest.addons.clean_trunk == false` bypasses every branch check and branch creation. Realized in `src/config/addons.rs`, `src/config/manifest.rs`, `assets/default-manifest.yaml`, `assets/config.yaml.tmpl`, `src/cli/new.rs`, and `src/cli/archive.rs`.
- **No Ise rebuild decision.** The project guidance sets `default_rebuild: false`; this change does not rebuild and records no rebuild axes.

## Visual Design Contract

- Visual change: none
- Visual change reason: the change alters CLI errors and branch behavior only; no rendered screen changes.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered screen.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Runs `givn new` and `givn archive`, switches branches, and follows the guidance when blocked. | Delta `create-a-change` and `archive-proof` scenarios |
| `agent--technical-role` | Reads refusal guidance, works on `givn/<slug>`, rebases, archives, and fast-forwards the default branch. | Delta refusal guidance and disabled-addon scenarios |
| `givn-maintainer--owner` | Relies on the default-enabled addon, configuration toggle, and 1.2.0 version. | Delta `initialize-project` scenarios and version metadata |

## Use-Case Traceability

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/archive-change/usecase.md`, `givn/specs/initialize-project/usecase.md`.

| Use-case contract element | Technical decision | Capability evidence |
|---|---|---|
| create-change goal: create a change ready to carry | D2: `givn new` creates `givn/<slug>` from the default branch when enabled. | Delta `Consumer starts a change on the default branch and Givn creates the change branch` |
| create-change precondition/refusals: default branch, clean checkout, no unarchived change | D1-D3: the guard resolves the backend, checks current and default branch, clean state, unarchived changes, and branch collision before mutation. | Delta refusal scenarios for another branch, active change, pending archive, dirty checkout, existing branch, and no SCM |
| create-change rule: disabled behavior unchanged | D6: the guard returns before selecting SCM or touching branches when the addon is false. | Delta `Disabled clean-trunk leaves new-change behavior unchanged` |
| archive-change gate: refuse before mutation | D5: the branch guard runs before archive mutation on fresh and resume. | Delta `Archive with clean-trunk refuses to run on the default branch` and `... another branch` |
| archive-change success: proven archive on the change branch | D4-D5: archive publishes on `givn/<id>` without borrowing the merge step. | Delta `Archive with clean-trunk accepts the change branch` and disabled scenario |
| initialize-project addon defaults: per-addon declared posture | D6: `clean-trunk` is registered default-on, written by init, written false by `--no-addons`, and reported by addons list. | Modified init/list/partial-default scenarios and delta disable scenario |
| Success guarantee: default branch carries no unarchived change | D2-D5: start and archive enforce the branch boundary while the agent performs rebase and fast-forward merge. | The added start and archive scenarios together |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no edition or dependency change. |
| Git | Existing repository prerequisite | Already required by the suite and `seam::select`; branch commands use the installed `git`. |
| Fossil | Existing acceptance prerequisite (Fossil 2.26 installed in the environment; no new pin) | Already required by the acceptance suite and `scm::select`; branch commands use the installed `fossil`. |
| Gherkin runner | Existing cucumber-rs `0.23` per `Cargo.lock` | `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no new dependency. |
| Test runner commands | Existing `givn/commands.yaml` values | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |

No new crate or service is added.

## Architecture Impact

```mermaid
flowchart LR
  NEW["src/cli/new.rs"] --> GUARD["src/clean_trunk.rs<br/>start and archive guards"]
  ARCHIVE["src/cli/archive.rs"] --> GUARD
  MANIFEST["src/config/manifest.rs<br/>addons.clean-trunk"] --> NEW
  MANIFEST --> ARCHIVE
  GUARD --> SCM["src/scm.rs Backend branch interface"]
  SCM --> GIT["src/git.rs Worktree"]
  SCM --> FOSSIL["src/fossil.rs FossilCheckout"]
  GUARD --> STATE["src/state.rs list_changes<br/>list_unproven_archives"]
```

| Location | Change |
|---|---|
| `src/config/addons.rs` | Register `clean-trunk` with `default_enabled: true` and `Materialization::None`. |
| `src/config/manifest.rs` | Add `clean_trunk: bool` with config key `clean-trunk`, `NAMES` entry, `entries()` entry, default `true`, and custom deserializer arm. |
| `src/config/lock.rs` | No logic change; iterates `NAMES`, records `clean-trunk`, and keeps old locks without the key drift-free. |
| `src/skills/render.rs` | Add `clean-trunk` to `KNOWN_ADDON_KEYS` and `manifest_addon_enabled`. |
| `assets/default-manifest.yaml`, `assets/config.yaml.tmpl` | Add the default-on `clean-trunk` setting and template documentation. |
| `src/scm.rs`, `src/git.rs`, `src/fossil.rs` | Add `current_branch`, `default_branch`, `branch_exists`, and `create_branch` across the backend seam. |
| `src/clean_trunk.rs` | New policy module: start guard, archive branch guard, unarchived-change collection, and refusal guidance. |
| `src/cli/new.rs` | Run the start guard after all existing validation and before creating the change directory; print the created branch when the addon created one. |
| `src/cli/archive.rs` | Run the archive branch guard before mutation on fresh archive and resume when enabled. |
| `Cargo.toml`, `Cargo.lock` | Bump the package version to `1.2.0`; update the lockfile root package version. |
| `docs/glossary.md`, `docs/internals-glossary.md`, `docs/reference.md`, `README.md` | Add the default branch, change branch, unarchived change, and `clean-trunk` addon vocabulary; document the default-enabled addon and 1.2.0 posture. |
| `docs/arc42/05-building-block-view.md`, `docs/arc42/06-runtime-view.md`, `docs/arc42/08-crosscutting-concepts.md` | Record the new policy module, branch flow, and addon behavior where the architecture already owns them. |
| `tests/common/mod.rs`, `e2e/tests/harness/mod.rs` | Shared unrelated fixtures opt out of `clean-trunk`; add clean-trunk fixtures that enable it and provide branch setup helpers for Git and Fossil. |
| `givn/changes/clean-trunk/specs/**` | Delta features and use-case documents described above. |

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `CleanTrunkStart` | create-change | `cli::new` | `clean_trunk::StartGuard` | Start checks gain state or rules unrelated to branch creation |
| `CleanTrunkArchive` | archive-change | `cli::archive` | `clean_trunk::ArchiveGuard` | Archive branch checks diverge from the start guard or need per-change state |
| `ScmBranches` | create-change and archive-change | `CleanTrunkStart`, `CleanTrunkArchive` | `git::Worktree` and `fossil::FossilCheckout` behind `scm::Backend` | A third SCM backend or a branch operation not common to both |
| `AddonRegistry` | initialize-project | `cli::addons`, `config::lock`, `skills::render` | `config::addons` registry with `config::manifest::Addons` | Addon defaults or registry reads diverge from the manifest |

`CleanTrunkStart` and `CleanTrunkArchive` are consumer-shaped interfaces, each
with one implementing Component; private helpers in `src/clean_trunk.rs` share
the refusal wording and unarchived-change collection. `ScmBranches` is
represented by the four branch methods on the existing `scm::Backend` seam, so
no new adapter is introduced. `AddonRegistry` already exists and only gains one
registry entry, one manifest field, and one configuration key.

## Data Model Changes

- `Addons` gains `clean_trunk: bool` (serialized as `clean-trunk`), default `true`, and becomes the eighth entry in `Addons::NAMES` and `entries()`.
- `givn/config.yaml` uses the addon key `addons.clean-trunk`; `givn/config.yaml` scaffold documents it. `config-lock.yaml` records `clean-trunk: <bool>` through the existing `effective_addons` iteration. Existing locks that omit the key remain accepted because drift compares only recorded keys.
- No new project file, persisted schema, or migration file is introduced. The 1.2.0 package version is metadata; existing 1.1.0 visual migration behavior and thresholds stay unchanged.

### Guard behavior

`CleanTrunk` start guard validation order, all before branch creation:

1. Select the SCM backend; no Git or Fossil checkout refuses with `clean-trunk` and both backend names.
2. Resolve the default branch and the current branch. Detached HEAD, a missing default branch, or a current branch other than the default branch refuses and names the required switch.
3. Refuse when `backend.dirty_entries()` is non-empty; the message names the offending paths and tells the caller to commit or stash.
4. Collect unarchived changes from `state::list_changes` and `state::list_unproven_archives`. Proven and legacy archives do not appear in either list. The refusal names each change id, distinguishes an active change from an unproven archive candidate, and gives the archive command plus the fast-forward merge step.
5. Refuse when `branch_exists("givn/<id>")`; the message names the branch and tells the caller to delete it after merging or pick another id.
6. Create and switch to `givn/<id>` from the default branch.

The archive guard checks, when enabled:

1. Resolve the current branch; detached HEAD refuses.
2. Require `current_branch == "givn/<id>"`. The default branch and any other branch refuse before mutation, naming the current or default branch, the change branch, `givn archive --change <id>`, and the fast-forward merge into the default branch.

The guard is skipped entirely when `manifest.addons.clean_trunk` is false.

### SCM branch resolution

- **Git current branch**: `git symbolic-ref --quiet --short HEAD`; a non-zero exit means detached HEAD.
- **Git default branch**: `git symbolic-ref --quiet --short refs/remotes/origin/HEAD` (strip `origin/`), then `git config --get init.defaultBranch` when that local branch exists, then `main`, then `master`, then the current local branch when it exists; otherwise refuse.
- **Git branch exists**: `git show-ref --verify --quiet refs/heads/<name>` (exit 0 exists, 1 absent, other exits refuse).
- **Git create branch**: `git switch -c <name> <default>` from the default branch.
- **Fossil current branch**: `fossil branch current`; trim output.
- **Fossil default branch**: `trunk`.
- **Fossil branch exists**: parse `fossil branch list`, stripping the leading `*` current marker and whitespace.
- **Fossil create branch**: `fossil branch new <name> <default>`, then `fossil update <name>`; a failure on either step refuses and reports the Fossil stderr.

All SCM commands run in the project root and use existing subprocess error context; no shell interpolation is used.

### Error guidance

`givn new` refusals use the prefix `givn new is blocked by the clean-trunk addon:` and include
the concrete remedy (`git switch <default>` or `fossil update <default>`, commit/stash, `givn archive --change <id>` on `givn/<id>` then fast-forward merge, delete `givn/<id>`, or initialize Git/Fossil or disable the addon). `givn archive` refusals use the prefix `givn archive is blocked by the clean-trunk addon:` and name the required change branch, the current/default branch, and the post-archive fast-forward merge. Errors are returned through `anyhow::bail!` so the CLI prints them on stderr and exits 1.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `create-a-change` | `tests/steps/clean_trunk_new_steps.rs` | same file |
| `create-a-change` (e2e) | `e2e/tests/steps/clean_trunk_new_e2e_steps.rs` | same file |
| `archive-proof` | `tests/steps/clean_trunk_archive_steps.rs` | same file |
| `enable-optional-addons` | `tests/steps/enable_optional_addons_ise_steps.rs` | same file |
| `initialize-a-project` | `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs` | same file |

Existing shared steps in `tests/common/mod.rs`, `e2e/tests/harness/mod.rs`,
`tests/steps/mod.rs`, and the e2e harness are reused for project setup, command
execution, exit status, and file assertions. New clean-trunk steps cover
default-branch fixture setup, branch creation/existence, current-branch and
branch-list assertions, unarchived-change fixtures, refusal-guidance
assertions, and the clean-trunk enabled/disabled toggles. The e2e step file
mirrors the happy-path outline; the archive guard scenarios are regular
scenarios in `tests/steps/clean_trunk_archive_steps.rs`. No delta step copy is
added under the change's specs directory.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/clean-trunk/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --exact "create-change/create-a-change.feature::A new change is refused when the default branch carries an active change"
```

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is `./run-tests.sh --e2e`; both execute the permanent corpus and the change's delta features through `tests/features_runner.rs` and the standalone `e2e` package.
- **Strict mode.** `tests/features_runner.rs` calls `.fail_on_skipped()`; the e2e package keeps the same strict configuration. Every new step body asserts concrete stdout, stderr, filesystem, or branch state.
- **Fixtures.** `make_init_root` and `make_fossil_root` in both test harnesses opt out of `clean-trunk` by default so existing scenarios that create multiple changes or archive on the default branch keep modelling the addon-off behavior. New helpers initialize projects with `clean-trunk` effective, set up Git and Fossil branches (`main`, `master`, `trunk`, `givn/<id>`, and `other-work`), and create active or pending unarchived change fixtures on the default branch.
- **Pending-step stub pattern.** New step modules bind each phrase to a body that fails with `panic!("not implemented: <phrase>")` while the scenario is tagged `@wip`; no empty or no-op step body is accepted, and strict mode turns an unbound step into a failure. The implementation batch replaces each stub with a concrete assertion and removes `@wip` in the same batch.
- **RED/GREEN.** The new scenarios fail against the current binary because the addon is unknown, no branch is created, and no clean-trunk refusal exists. They pass after the addon registration, SCM branch methods, guards, and fixture updates. The disabled scenarios protect the unchanged behavior.
- **Self-dogfood archive branch.** After the addon is implemented, this repository resolves `clean-trunk` on by default while its change also exists on the current working branch. Before archiving `clean-trunk`, the work is on `givn/clean-trunk` (the branch required by the new archive guard) so the archive command itself runs on the change branch; final archive still passes the archive gate and the self-dogfood sequence follows.
- **Single-scenario command.** Use the command above with a delta scenario title; the whole delta can be run with `GIVN_FEATURES=givn/changes/clean-trunk/specs`.
- **Archive scenarios.** Branch-gate refusals run before any archive mutation and assert the change directory remains under `givn/changes/` with no archive candidate. The accepted-branch and disabled scenarios reuse the existing completed-change fixture and runner-count setup so proof publication still succeeds on both Git and Fossil.

### External Boundary Cases

The external boundaries are the Git and Fossil command surfaces and the project filesystem.

| Case | Evidence |
|---|---|
| No Git or Fossil checkout | Delta `A new change is refused without version control when clean-trunk is enabled` |
| Detached or wrong current branch | Delta `A new change is refused outside the default branch` and `Archive with clean-trunk refuses to run on another branch` |
| Git default branch `main` and `master`; Fossil `trunk` | Delta happy-path outline Examples |
| Uncommitted modified or untracked paths | Delta `A new change is refused when the checkout has uncommitted changes` |
| Active unarchived change on default branch | Delta `A new change is refused when the default branch carries an active change` |
| Unproven archive candidate on default branch | Delta `A new change is refused when the default branch carries an unproven archive candidate` |
| Proven and legacy archive on default branch | Delta `Archived changes on the default branch do not block a new change` and existing legacy archive fixtures |
| Existing `givn/<slug>` branch | Delta `A new change is refused when its branch already exists` |
| Malformed or failing SCM command output | SCM helpers return context with stderr and refuse without writing the change directory |
| Disabled addon on both backends | Delta disabled new-change and archive scenarios |
| Detached HEAD | Delta `A new change is refused on a detached HEAD` and `Archive with clean-trunk refuses on a detached HEAD` |
| Archive on default branch or another branch | Delta `Archive with clean-trunk refuses to run on the default branch` and `... another branch` |
| Existing branch on both backends | Delta `A new change is refused when its branch already exists` outline |

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh` and `merge-coverages.sh`). The change edits `src/config/addons.rs`, `src/config/manifest.rs`, `src/skills/render.rs`, `src/scm.rs`, `src/git.rs`, `src/fossil.rs`, `src/cli/new.rs`, `src/cli/archive.rs`, and adds `src/clean_trunk.rs`.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of the test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `clean_trunk::Guard` start refusal and branch creation paths execute through `givn new` |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the clean-trunk happy-path outline drives Git and Fossil branch creation through the real CLI |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E package, generated code, benchmark-owned probes. Changed after result: forbidden.

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `create-a-change`: start a change on the default branch (clean-trunk enabled; blocked preconditions are variants) | Consumer starts a change on the default branch and Givn creates the change branch | CLI | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `new branch-demo` in Git (`main`, `master`) and Fossil (`trunk`) fixtures and reads exit status, stdout, branch, and scaffold files |
| `enable-optional-addons`: list the registered addons (the default `clean-trunk` line is a variant) | A consumer lists addons and each declared default is reported | CLI | existing e2e addon-list scenario modified to assert `[enabled ]  clean-trunk` |
| `archive-proof`: archive a completed change (branch precondition and disabled addon are variants) | Consumer archives a completed change and receives a proven archive | CLI | existing e2e archive outline remains the action; new branch-gate scenarios are regular variants in the non-e2e suite |

No new archive `@e2e` scenario is added because the archive action and its
existing e2e evidence are unchanged; the branch requirement is a precondition
variant of that action.

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`; the e2e package keeps
the same cucumber-rs strict configuration. Every new step body asserts concrete
branch, filesystem, stdout, or stderr conditions and never returns an empty
success.

## Local Runnability & Digital Twins (mandatory)

Local run command for the product:

```sh
cargo run -- instructions
```

Git and Fossil are the real local version-control systems already required by
the acceptance suite; no mock or container is introduced. The test fixtures
create real temporary repositories/checkouts with deterministic identities.
