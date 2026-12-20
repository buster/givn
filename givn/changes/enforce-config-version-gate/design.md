# Design: enforce-config-version-gate

## Overview

Check the project's recorded `givn_config_version` against the installed Givn
version before a project command runs. When both parse to the same release
version, the command continues unchanged. When the configuration is older than
the binary or carries no readable marker, every project command except
`givn upgrade` exits non-zero before writing anything and names both versions
and the upgrade command. When the configuration is newer than the binary,
every command including `givn upgrade` refuses and names the mismatch. Help,
version output, shell completions, and hidden attribution helpers remain
available.

The rule lives in one new module, `src/config/version.rs`, beside the existing
configuration modules. `src/main.rs` classifies the parsed command and calls
the gate before installing the history recorder or dispatching. `cli::upgrade`
and `visual::migration` reuse the same marker reader and release-version
parser from that module, so the gate and the upgrade path cannot disagree
about what a version means.

## Decisions

- **Decides D1 (proposal D1): a mismatch is a hard refusal, not a warning.**
  `config::version::enforce` returns an error before command dispatch, and
  `main` prints the error and exits 1 with no recorder installed. Realized in
  `src/config/version.rs` and `src/main.rs`.
- **Decides D2 (proposal D2): upgrade is explicit and never automatic.** Only
  `givn upgrade` is allowed to run against an older configuration; no other
  command invokes it. The refusal names `givn upgrade` and writes nothing.
  Realized by the `GateScope::Upgrade` branch in `src/config/version.rs` and
  by keeping the call in `main` read-only.
- **Decides D3 (proposal D3): a newer configuration refuses every command,
  including upgrade.** The parser compares the recorded release with the
  installed release in both directions; the newer branch refuses without
  considering the command scope, so `givn upgrade` cannot lower the marker.
  Realized in `src/config/version.rs`.
- **Decides D4 (proposal D4): a missing or unparseable marker is treated as
  needing upgrade.** `active_config_version` returns `None` for an absent
  marker and `parse_release_version` returns `None` for an unreadable value;
  both take the upgrade-only refusal path and name the marker problem.
  Realized in `src/config/version.rs`.
- **Decides D5 (proposal D5): global commands and upgrade remain available.**
  `main` maps `Completions` and the hidden `Attribution` helpers to
  `GateScope::Global`, maps `Upgrade` to `GateScope::Upgrade`, and maps every
  other subcommand to `GateScope::Project`. Clap handles `--help` and
  `--version` before the gate. The hidden attribution helpers are
  version-control and harness hooks rather than project workflow commands.
  Realized in `src/main.rs`.
- **No Ise rebuild decision.** `givn/ise.yaml` sets
  `guidance.default_rebuild: false`, the change records no rebuild axis, and
  the implementation runs no rebuild.

## Visual Design Contract

- Visual change: none
- Visual change reason: the change alters CLI refusal text and exit behavior only; no rendered screen changes.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered screen.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Installs a new Givn binary and expects project commands to refuse a stale configuration with a clear next action. | Delta `A project command refuses an older configuration and directs to upgrade` and the matching/newer/global scenarios |
| `givn-maintainer--owner` | Owns the configuration-version contract and prevents a newer configuration from being lowered by an older binary. | Delta `A newer configuration refuses every project command` and `The upgrade command remains available for an older configuration` |

## Use-Case Traceability

Owning use case: `givn/specs/upgrade-a-project/usecase.md`.

| Use-case contract element | Technical decision | Capability evidence |
|---|---|---|
| Precondition: a project command runs only when configuration and binary versions match | D1: `config::version::enforce` compares the recorded and installed releases before dispatch. | Delta `A matching configuration version allows a project command` and `A project command refuses an older configuration and directs to upgrade` |
| Extension 9: older version or unreadable marker refuses before work and allows only upgrade | D1, D2, D4: older and unreadable markers take the upgrade-only refusal path. | Delta `A project command refuses an older configuration and directs to upgrade`, `A mutating project command refuses an older configuration before creating a change`, and `A configuration without a readable version marker requires upgrade` |
| Extension 9: newer configuration refuses every command and never lowers the marker | D3: the newer branch refuses regardless of scope. | Delta `A newer configuration refuses every project command` |
| Rule: refusal is read-only and names versions and next action | D1, D2: gate runs before the history recorder and dispatch and returns a message naming the versions. | Delta refusal scenarios assert unchanged files, revisions, and development record |
| Rule: upgrade advances an older marker and later commands succeed | D2: `GateScope::Upgrade` allows upgrade; existing upgrade path advances the marker. | Delta `The upgrade command remains available for an older configuration` |
| Rule: global commands stay available | D5: `GateScope::Global` returns before reading the configuration; clap handles help and version. | Delta `Global commands remain available with an older configuration` |
| Rule: a directory without configuration is not gated | D1: `enforce` returns success when `givn/config.yaml` is absent. | Existing `initialize-project` scenarios and setup fixtures |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` (channel `1.97.1`, existing project pin) | Existing pin; no edition or dependency change. |
| Clap | Existing workspace dependency in `Cargo.toml` / `Cargo.lock` | Existing argument parsing; no new dependency. |
| Cucumber-rs | Existing `0.23.0` in `Cargo.lock` | Existing `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no new dependency. |
| Git and Fossil | Existing acceptance prerequisites | Existing `scm::select`/fixture backends; the gate reads the filesystem and runs no SCM command. |
| Test runner commands | Existing `givn/commands.yaml` values | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |

No new crate or service is added.

## Architecture Impact

```mermaid
flowchart LR
  MAIN["src/main.rs<br/>classify command and enforce"] --> GATE["src/config/version.rs<br/>GateScope + enforce"]
  GATE --> CONFIG["givn/config.yaml"]
  MAIN --> UPGRADE["src/cli/upgrade.rs"]
  MAIN --> OTHER["other command dispatch"]
  UPGRADE --> PARSE["src/config/version.rs<br/>active_config_version + parse_release_version"]
  VISUAL["src/visual/migration.rs"] --> PARSE
```

KISS precedence applies: the change has one external dependency (the project
configuration file), no external service, and no complex business rules. It
stays in one new module, `src/config/version.rs`; no Component interface,
adapter, or composition root is introduced.

| Location | Change |
|---|---|
| `src/config/mod.rs` | Declare `pub mod version;`. |
| `src/config/version.rs` | New module: `GateScope`, `active_config_version`, `parse_release_version`, and `enforce`; unit tests for comparison, missing/unparseable markers, message content, absent configuration, and unreadable configuration. |
| `src/main.rs` | Map each parsed `Commands` variant to `GateScope`, call `config::version::enforce` after parsing and before `history::install`/`dispatch`; on error print `error: ...` and exit 1. |
| `src/cli/upgrade.rs` | Use `config::version::active_config_version`; remove the local marker reader. |
| `src/visual/migration.rs` | Use `config::version::parse_release_version`; remove the local parser. |
| `tests/steps/config_version_gate_steps.rs` | New non-e2e step module for `apply-a-managed-upgrade`. |
| `tests/steps/mod.rs` | Register the new non-e2e step module. |
| `e2e/tests/steps/config_version_gate_e2e_steps.rs` | New e2e step module for the older-configuration refusal scenario. |
| `e2e/tests/steps/mod.rs` | Register the new e2e step module. |
| `tests/steps/visual_contract_migration_steps.rs`, `e2e/tests/steps/visual_contract_migration_e2e_steps.rs` | Update legacy visual-migration fixtures to record the installed configuration version while keeping source version `1.0.0` in the prepared migration metadata, so post-upgrade visual migration scenarios are not blocked by the new dispatch gate. |
| `tests/steps/init_agent_target_selection_steps.rs`, `tests/steps/default_all_addons_steps.rs` | Update arbitrary config-shape fixtures from obsolete markers to the installed version so they continue exercising `skills sync` and `addons` behavior rather than the gate. |
| `tests/steps/run_upgrade_steps.rs` | Align the synthetic migration fixture's configuration marker with the installed binary before its follow-up `givn status` assertion, because the test-only seam simulates a historical target below the installed release. |
| `docs/reference.md`, `README.md` | Document the dispatch version gate and the after-install `givn upgrade` step. |
| `CHANGELOG.md` | Add one user-visible feature entry under `## [Unreleased]`. |

## Data Model Changes

- `givn_config_version` remains a quoted string in `givn/config.yaml`; the
  gate reads the active, uncommented line exactly as `givn upgrade` does.
- No new persisted file, schema, or migration is introduced. The change
  records no new configuration key.

## Gate behavior

### Command classification

| Scope | Commands | Behavior when a configuration exists |
|---|---|---|
| `Global` | `completions`, hidden `attribution` helpers; clap-handled `--help` and `--version` | Gate skipped; command runs. |
| `Upgrade` | `upgrade` | Older configuration or unreadable marker: allowed. Equal: allowed. Newer configuration: refused. |
| `Project` | Every other subcommand, including `init`, `status`, `new`, `lint`, `instructions`, `history`, `archive`, `run`, and `addons` | Equal: allowed. Older configuration or unreadable marker: refused with `givn upgrade` guidance. Newer configuration: refused with matching/newer binary guidance. |

When `givn/config.yaml` does not exist, `enforce` returns success for every
scope; `init` and existing non-project behavior stay unchanged. When the file
exists but cannot be read, `enforce` returns the filesystem error with the
config path as context.

### Version comparison

`parse_release_version` parses the three numeric release components and
ignores a `-prerelease` suffix. Both the installed version and the recorded
marker are parsed with the same function. The outcomes are:

1. Recorded release equals installed release: proceed.
2. Recorded release is lower: proceed only for `Upgrade`; otherwise refuse
   with the older-configuration message.
3. Recorded release is higher: refuse for every scope, including `Upgrade`,
   with the newer-configuration message.
4. Marker absent, empty, or unparseable: proceed only for `Upgrade`; otherwise
   refuse with the unreadable-marker message.

### Refusal messages

- Older configuration:
  `givn/config.yaml records Givn <recorded>, but this binary is <installed>. Run \`givn upgrade\` before other commands. No files were changed.`
- Missing or unreadable marker:
  `givn/config.yaml has no readable Givn version marker (recorded <detail>), but this binary is <installed>. Run \`givn upgrade\` before other commands. No files were changed.`
  The detail is omitted when the marker is absent and includes the raw value
  when it is present but unparseable.
- Newer configuration:
  `givn/config.yaml records Givn <recorded>, but this binary is <installed>: the configuration is newer than this binary. Install Givn <recorded> or newer; do not run \`givn upgrade\` with an older binary. No files were changed.`

The message is returned through `anyhow::bail!`; `main` prints `error: ...` on
stderr and exits 1. The gate runs after argument parsing and before
`history::install` and `dispatch`, so a refused invocation creates no history
entry and mutates no project file or revision.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `apply-a-managed-upgrade` | `tests/steps/config_version_gate_steps.rs` | same file |
| `apply-a-managed-upgrade` (e2e) | `e2e/tests/steps/config_version_gate_e2e_steps.rs` | same file |

The non-e2e module binds the configuration-version Givens, the stderr
version/marker assertions, the configuration-marker assertion, the snapshot
no-change assertion, and the non-empty-stdout assertion. The e2e module binds
the checkpointed older-configuration Given, the same metadata/refusal
assertions, and the no-change assertion; the scenario reuses the existing e2e
`the user runs`, exit-code, and terminal-transcript steps. Both modules use
the existing fixtures (`make_init_root`, Git commit helpers) and write the
snapshot JSON into the world's existing changed-boundary slot.

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e`; both execute the permanent
  corpus and this change's delta through `tests/features_runner.rs` and the
  standalone `e2e` package.
- **Strict mode.** `tests/features_runner.rs` calls `.fail_on_skipped()`;
  `e2e/tests/e2e_runner.rs` calls `.fail_on_skipped()` and treats an undefined
  step, skipped scenario, or zero scenarios as a failure. No new step body is
  empty or a no-op.
- **Fixtures.** A new-test fixture helper uses `make_init_root()` (Git
  initialized and committed, `user-interfaces: [none]`, `clean-trunk`
  disabled), rewrites the active `givn_config_version` line or removes it for
  the absent case, commits the fixture, and snapshots every file outside
  `.git`, the development record, and the Git revision count. The e2e helper
  mirrors it in the `e2e/tests/harness` package using `product_version()`.
- **RED/GREEN.** The new scenarios are tagged `@wip` while their step bodies
  are stubs. Before the gate exists, `givn status` with a `1.0.0` configuration
  succeeds and the refusal scenarios fail; after the gate and step bodies are
  implemented, they pass. The matching-version and upgrade scenarios protect
  the allowed paths.
- **Single-scenario command:**
  `GIVN_FEATURES="$PWD/givn/changes/enforce-config-version-gate/specs" GIVN_TEST_RUNNER=cargo cargo test --locked --test features_runner -- --exact "upgrade-a-project/apply-a-managed-upgrade.feature::A project command refuses an older configuration and directs to upgrade"`.
- **Release workflow alignment.** Keep `Cargo.toml`, `Cargo.lock`, and `givn/config.yaml` at `1.1.0` so the GitHub release workflow can accept dispatch version `1.2.0` and perform its own version bump and config update. `CHANGELOG.md` keeps `## [Unreleased]` (the workflow creates the dated 1.2.0 section), `release-notes/v1.2.0.md` carries the curated 1.2.0 body, and the permanent upgrade package-version assertions use the installed package version rather than a literal.
- **Existing-behavior regression.** Fixtures created by `givn init` record the
  installed version, so matching-version commands continue; scenarios that
  deliberately rewrite the marker to an older version before an upgrade keep
  running `givn upgrade` (allowed).
- **Old-marker fixture audit.** Permanent scenarios that write an old
  `givn_config_version` and then run a non-upgrade command must model the state
  after upgrade, not a pre-upgrade project: the legacy visual-migration
  fixtures keep source version `1.0.0` in `visual-migration.yaml` but record the
  installed version in `givn/config.yaml`, and the config-shape fixtures for
  `givn skills sync` and `givn addons` use the installed version. Scenarios
  that exercise `givn upgrade` keep their older markers; the synthetic migration
  fixture that subsequently runs `givn status` aligns its marker with the
  installed binary after the simulated-target upgrade.

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `GateScope` | `enum` | Classifies a parsed command as `Global`, `Upgrade`, or `Project` for the dispatch gate. |
| `active_config_version` | `fn` | Reads the active uncommented `givn_config_version` line and ignores scaffold comments. |
| `parse_release_version` | `fn` | Parses the numeric release triple shared by the gate and visual migration threshold. |
| `enforce` | `fn` | Compares the recorded and installed versions and returns the read-only refusal for the command scope. |
| `GateSnapshot` | `struct` (test-only) | Captures the fixture file bytes and Git revision count for the refusal no-change assertions. |

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`; the e2e package keeps
the same cucumber-rs strict configuration. Every new step body asserts concrete
exit status, stderr/stdout content, configuration bytes, filesystem snapshot,
or revision count and never returns an empty success.

## E2E Smoke Test Infrastructure

- **E2E runner command:** `./run-tests.sh --e2e` runs `verify.e2e_command`
  with `@e2e`-tagged scenarios from the shared feature corpus, driving
  `GIVN_BIN` with the same `GIVN_FEATURES` path.
- **E2E step definition location:** `e2e/tests/steps/config_version_gate_e2e_steps.rs`
  for the new scenario; existing e2e command/exit/transcript steps are reused.
- **Local test infrastructure:** the real compiled `givn` binary and temporary
  Git repositories created by `make_init_root`; no browser, server, container,
  or mock service is needed.
- **E2E framework choice and justification:** existing cucumber-rs e2e runner
  drives the real CLI subprocess, matching the CLI interface boundary.
- **E2E strict-mode proof:** `.fail_on_skipped()` plus the runner's exit rule
  (`failed > 0 || skipped > 0 || total == 0`) fail undefined, pending, skipped,
  or zero-scenario runs. The proof is the runner's existing configuration,
  unchanged by this change.

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `apply-a-managed-upgrade`: run a managed upgrade | A clean project without migration requirements receives one managed upgrade commit | CLI | existing e2e runner spawns `givn upgrade` in a clean Git fixture and reads stdout, exit status, and revision |
| `apply-a-managed-upgrade`: request project-state instructions with an unfinished 1.0 transition | Instructions surface an unfinished 1.0 transition | CLI | existing e2e outline spawns `givn instructions` in a legacy-transition fixture and reads stdout |
| `apply-a-managed-upgrade`: invoke the retired engine command | A consumer invoking a retired engine command is told it does not exist | CLI | existing e2e runner spawns `givn spec index` and reads stderr and exit status |
| `apply-a-managed-upgrade`: invoke the retired history rewrite command | A consumer invoking the retired history rewrite command is told it does not exist | CLI | existing e2e runner spawns `givn rewrite-history` and reads stderr and exit status |
| `apply-a-managed-upgrade`: archive a maintenance migration | A completed maintenance migration can be archived without a product specification | CLI | existing e2e runner spawns `givn archive` on a completed no-behavior-change fixture and reads stdout and archived paths |
| `apply-a-managed-upgrade`: run a project command while the configuration version differs from the installed Givn version | A project command refuses an older configuration and directs to upgrade | CLI | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `status` in a committed Git fixture whose config records `1.0.0` and reads exit status, stderr, unchanged files, and the captured transcript |

## External Boundary Cases

The external boundary is the project configuration file and the CLI process.

| Case | Evidence |
|---|---|
| Configuration older than binary | Delta e2e refusal scenario and mutating-command refusal scenario |
| Configuration newer than binary, including `upgrade` | Delta newer-configuration outline; marker and tree unchanged |
| Missing version marker | Delta unreadable-marker outline `absent` row |
| Unparseable version marker | Delta unreadable-marker outline `incompatible` row |
| Matching configuration and binary versions | Delta matching-version scenario |
| Unreadable configuration path | Unit test in `src/config/version.rs` using a directory at `givn/config.yaml` returns an error naming the path |
| Global command with stale configuration | Delta global-commands outline (`--help`, `--version`, `completions bash`) |
| Upgrade allowed on older configuration and marker advanced | Delta upgrade scenario followed by a successful `givn status` |
| No project configuration | Existing initialization scenarios and fixture setup; `enforce` returns success when the file is absent |
| Refusal leaves no side effects | Snapshot step checks files, revision count, and development record on refusal scenarios |
| Refusal of an existing older configuration during initialization | Delta `Initialization refuses an existing older configuration` |

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh` and
`merge-coverages.sh`). The change edits `src/config/mod.rs`, adds
`src/config/version.rs`, edits `src/main.rs`, `src/cli/upgrade.rs`,
`src/visual/migration.rs`, and adds the two step modules.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of the test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | the older, newer, and unreadable marker gate branches execute through `givn status`, `givn new`, and `givn upgrade` |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the older-configuration refusal executes through the real CLI |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E
package, generated code, benchmark-owned probes. Changed after result: forbidden.

## Local Runnability & Digital Twins

Local run command for the product:

```sh
cargo run -- instructions
```

The gate reads only the project filesystem. Git and Fossil remain the real
local version-control systems already required by the acceptance suite; no
mock, container, network service, or digital twin is introduced.
