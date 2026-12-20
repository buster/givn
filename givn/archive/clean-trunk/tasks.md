# Tasks: clean-trunk

Owning use cases: `givn/specs/create-change/usecase.md`,
`givn/specs/archive-change/usecase.md`, and
`givn/specs/initialize-project/usecase.md`. Delta use-case documents live under
`givn/changes/clean-trunk/specs/`.

The change adds the default-enabled `clean-trunk` addon, extends the SCM seam
with branch operations, guards `givn new` and `givn archive`, and bumps the
package version to 1.2.0. The project's `givn/ise.yaml` keeps
`guidance.default_rebuild: false`; this change records no rebuild decision and
no rebuild axes.

## Setup

- [x] **Task: prove runner strict mode and establish the fixture baseline**

  **Design constraints**
  - `verify.command` is `./run-tests.sh --non-e2e`; `verify.e2e_command` is
    `./run-tests.sh --e2e`. Both run the retained corpus and delta through the
    existing cucumber-rs runners.
  - Strict mode is `.fail_on_skipped()` in `tests/features_runner.rs` and the
    e2e runner. An undefined or pending step fails the run.
  - Single-scenario command:
    `GIVN_FEATURES="$PWD/givn/changes/clean-trunk/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "create-change/create-a-change.feature::A new change is refused when the default branch carries an active change"`.
  - Strict-mode proof (temporary probe outside the repository, removed after
    the run):
    ```
    GIVN_FEATURES="$tmp/probe.feature" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "probe.feature::Undefined step probe"
    Feature: Strict probe
      Scenario: Undefined step probe
       ✘  Given a phrase no step definition binds
          Step failed:
          Defined: tmp/<probe>/probe.feature:3:5
          Step doesn't match any function
    [Summary]
    1 feature
    1 scenario (1 failed)
    1 step (1 failed)
    exit status: 101
    ```
    The probe was removed and the delta baseline re-run to exit 0.
  - New step modules start with `panic!("not implemented: <phrase>")` stubs
    under `@wip`; no empty or no-op bodies.
  - Shared fixtures `make_init_root` and `make_fossil_root` in
    `tests/common/mod.rs` and `e2e/tests/harness/mod.rs` opt out of `clean-trunk`
    by default; dedicated clean-trunk helpers enable it and create branch
    fixtures for Git (`main`, `master`, `other-work`, detached HEAD) and Fossil
    (`trunk`, `other-work`).

  - [x] COMMIT: 9eb50d068078f825ff51e2099d87589987525ebe -- Batch: setup

## Batch: addon-configuration

Owning use case: `givn/specs/initialize-project/usecase.md`.
Scenario file: `givn/changes/clean-trunk/specs/initialize-project/enable-optional-addons.feature`.

**Design constraints shared by the batch**

- Register `clean-trunk` in `src/config/addons.rs` with `default_enabled: true`
  and `Materialization::None`; add `clean_trunk: bool` with YAML key
  `clean-trunk`, default `true`, `NAMES`, `entries()`, and custom deserializer
  support in `src/config/manifest.rs`.
- Add `clean-trunk` to `assets/default-manifest.yaml`,
  `assets/config.yaml.tmpl`, `src/skills/render.rs` `KNOWN_ADDON_KEYS`, and
  `manifest_addon_enabled`.
- `config-lock.yaml` records `clean-trunk` through existing `NAMES` iteration;
  old locks omitting the key remain drift-free.
- Bump `Cargo.toml` and `Cargo.lock` root package version to `1.2.0`; leave the
  1.1.0 visual migration threshold behavior unchanged.
- Change facts: addon registry and config files; Component interface
  `AddonRegistry` (`config::addons` + `config::manifest::Addons`).

- [x] **Scenario: givn init --no-addons writes an explicit false for every addon including ise**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - `--no-addons` writes explicit false for all eight registry names in order,
    including `ise` and `clean-trunk`; `givn addons list` reports all disabled.
  - Scenario file: `givn/changes/clean-trunk/specs/initialize-project/enable-optional-addons.feature`.

  - [x] COMMIT: 9eb50d068078f825ff51e2099d87589987525ebe -- Batch: addon-configuration

- [x] **Scenario: givn init writes the seven default-on addons and omits ise**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Fresh `givn init --agents opencode` writes `arc42: true`, `outline: true`,
    and `clean-trunk: true`, omits `ise:`, and writes no `givn/ise.yaml`.
  - Scenario file: `givn/changes/clean-trunk/specs/initialize-project/enable-optional-addons.feature`.

  - [x] COMMIT: 9eb50d068078f825ff51e2099d87589987525ebe -- Batch: addon-configuration

- [x] **Scenario: a partial addons block resolves each omitted addon to its declared default**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Omitted default-on addons including `arc42`, `communication_policy`, and
    `clean-trunk` resolve enabled everywhere; explicit `outline: false` stays
    disabled and `ise` stays disabled.
  - Scenario file: `givn/changes/clean-trunk/specs/initialize-project/enable-optional-addons.feature`.

  - [x] COMMIT: 9eb50d068078f825ff51e2099d87589987525ebe -- Batch: addon-configuration

- [x] **Scenario: clean-trunk can be disabled without changing another addon**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - `givn addons disable clean-trunk` exits 0, leaves `clean-trunk` disabled
    and `outline` enabled, and preserves unrelated configuration.
  - Scenario file: `givn/changes/clean-trunk/specs/initialize-project/enable-optional-addons.feature`.

  - [x] COMMIT: 9eb50d068078f825ff51e2099d87589987525ebe -- Batch: addon-configuration

## Batch: clean-trunk-start

Owning use case: `givn/specs/create-change/usecase.md`.
Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

**Design constraints shared by the batch**

- Extend `scm::Backend` and both backends with `current_branch`,
  `default_branch`, `branch_exists`, and `create_branch`. Git default branch
  order: `refs/remotes/origin/HEAD`, existing `init.defaultBranch`, existing
  `main`, existing `master`, current local branch; Fossil uses `trunk`.
- `src/clean_trunk.rs` implements `CleanTrunkStart` (`clean_trunk::StartGuard`):
  select SCM, check current/default branch (detached refuses), clean checkout,
  `state::list_changes` and `state::list_unproven_archives`, then existing
  branch `givn/<id>`, before creating and switching to `givn/<id>` from the
  default branch.
- `src/cli/new.rs` calls the start guard after existing validation and before
  creating the change directory, only when `manifest.addons.clean_trunk` is
  true; prints the created branch. Disabled skips SCM selection and branch
  creation entirely.
- Refusals exit non-zero before branch or directory creation, use prefix
  `givn new is blocked by the clean-trunk addon:`, name the blocking condition,
  offending branch/change ids/paths, and concrete next action for humans and
  agents.
- Component interfaces: `CleanTrunkStart`; `ScmBranches`.

- [x] **Scenario Outline: A new change is refused outside the default branch**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - Git and Fossil fixtures on `other-work`; refusal names `clean-trunk`, the
    current branch, the default branch, and guidance to switch; creates no
    branch or change directory.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario: A new change is refused when the default branch carries an active change**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - A committed active change `stale-change` on the default branch blocks
    `givn new blocked-change`; message names the change, `givn archive --change
    stale-change`, and the default branch; no branch or new directory.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario: A new change is refused when the default branch carries an unproven archive candidate**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - `state::list_unproven_archives` identifies a pending archive candidate
    `pending-change`; refusal names the id and `givn archive --change
    pending-change`; no branch or new directory.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario: A new change is refused when the checkout has uncommitted changes**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - `backend.dirty_entries()` is non-empty for `notes.txt`; refusal names the
    path and tells the caller to commit or stash; no branch or directory.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario Outline: A new change is refused when its branch already exists**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - Git and Fossil `branch_exists("givn/taken-change")` refusal before
    creation; names the branch and addon; no change directory.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario: A new change is refused on a detached HEAD**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - Detached HEAD resolves `current_branch` to `None`; refusal names the default
    branch and guidance to switch; no branch or directory.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario: A new change is refused without version control when clean-trunk is enabled**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - No SCM selection wraps the refusal with the `clean-trunk` prefix and names
    Git and Fossil; no change directory is created.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario: Archived changes on the default branch do not block a new change**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - A proven archive `done-change` is ignored by both unarchived-change helpers;
    `givn new next-change` creates `givn/next-change` and the scaffold.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario Outline: Disabled clean-trunk leaves new-change behavior unchanged**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - With `clean-trunk: false`, Git and Fossil projects with an unarchived change
    still create `allowed-change`, remain on the default branch, and create no
    `givn/allowed-change` branch.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

## Batch: clean-trunk-archive

Owning use case: `givn/specs/archive-change/usecase.md`.
Scenario file: `givn/changes/clean-trunk/specs/archive-change/archive-proof.feature`.

**Design constraints shared by the batch**

- `src/clean_trunk.rs` implements `CleanTrunkArchive`
  (`clean_trunk::ArchiveGuard`): require current branch `givn/<id>`, refuse
  detached HEAD, default branch, or any other branch before mutation, and name
  the addon, current/default branch, change branch, archive command, and
  fast-forward merge guidance.
- `src/cli/archive.rs` calls the guard after `scm::select` and before any
  mutation on fresh archive and resume only while `manifest.addons.clean_trunk`
  is true; disabled skips the guard.
- Givn performs no rebase or merge; archive publication stays branch-local.
- Component interfaces: `CleanTrunkArchive`; `ScmBranches`.

- [x] **Scenario Outline: Archive with clean-trunk refuses to run on the default branch**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  **Design constraints**
  - Git and Fossil projects on the default branch with a completed change on
    `givn/proof-demo` refuse before mutation; message names `clean-trunk`,
    `givn/proof-demo`, and fast-forward merge guidance; change remains active
    with no archive candidate.
  - Scenario file: `givn/changes/clean-trunk/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: b1a435addff46dac1e9a2d2dc705ca17125e27bb -- Batch: clean-trunk-archive

- [x] **Scenario: Archive with clean-trunk refuses on a detached HEAD**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  **Design constraints**
  - Detached HEAD refusal before mutation names `clean-trunk` and
    `givn/proof-demo`; change remains active.
  - Scenario file: `givn/changes/clean-trunk/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: b1a435addff46dac1e9a2d2dc705ca17125e27bb -- Batch: clean-trunk-archive

- [x] **Scenario: Archive with clean-trunk refuses to run on another branch**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  **Design constraints**
  - Current branch `other-work` refuses before mutation; message names
    `clean-trunk`, `other-work`, and `givn/proof-demo`; change remains active.
  - Scenario file: `givn/changes/clean-trunk/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: b1a435addff46dac1e9a2d2dc705ca17125e27bb -- Batch: clean-trunk-archive

- [x] **Scenario Outline: Archive with clean-trunk accepts the change branch**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  **Design constraints**
  - Git and Fossil projects on `givn/proof-demo` with a completed change and
    scenario counts pass the guard and archive to a proven receipt.
  - Scenario file: `givn/changes/clean-trunk/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: b1a435addff46dac1e9a2d2dc705ca17125e27bb -- Batch: clean-trunk-archive

- [x] **Scenario Outline: Disabled clean-trunk leaves archive behavior unchanged**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  **Design constraints**
  - Git and Fossil projects with `clean-trunk: false` archive successfully from
    the default branch to a proven receipt.
  - Scenario file: `givn/changes/clean-trunk/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: b1a435addff46dac1e9a2d2dc705ca17125e27bb -- Batch: clean-trunk-archive

## E2E scenarios

- [x] **Scenario: Consumer starts a change on the default branch and Givn creates the change branch**

  Owning use case: `givn/specs/create-change/usecase.md`.

  **Design constraints**
  - E2E outline on Git (`main`, `master`) and Fossil (`trunk`) invokes the real
    built CLI `givn new branch-demo`, asserts exit 0, branch `givn/branch-demo`,
    scaffold files, and stdout naming the branch.
  - Step definition file: `e2e/tests/steps/clean_trunk_new_e2e_steps.rs`.
  - Scenario file: `givn/changes/clean-trunk/specs/create-change/create-a-change.feature`.

  - [x] COMMIT: b652f899f01cc97cf6e3e04b0ded283147476f2d -- Batch: clean-trunk-start

- [x] **Scenario: A consumer lists addons and each declared default is reported**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Modified e2e scenario asserts `[enabled ]  clean-trunk` in the real
    `givn addons list` output after a fresh `givn init --agents opencode`.
  - Scenario file: `givn/changes/clean-trunk/specs/initialize-project/enable-optional-addons.feature`.

  - [x] COMMIT: 9eb50d068078f825ff51e2099d87589987525ebe -- Batch: addon-configuration

- [x] **Scenario: Consumer selects agent targets during interactive init**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  **Design constraints**
  - Modified e2e scenario asserts the fresh interactive init enables exactly
    `arc42, communication_policy, readme, coverage, domain_modeling, outline,
    clean-trunk` and omits `ise`.
  - Scenario file: `givn/changes/clean-trunk/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 9eb50d068078f825ff51e2099d87589987525ebe -- Batch: addon-configuration
