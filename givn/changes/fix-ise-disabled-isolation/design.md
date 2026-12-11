# Design: fix-ise-disabled-isolation

## Overview

The change makes the project-wide `ise` setting the outer boundary for every
Ise surface. A small predicate in the add-on lock short-circuits when the
project disables the addon; the command tree, the instruction resolver, the
served templates, the change checks, and the archive guard consume the
resulting effective value instead of asking the lock alone. The lock file
stops recording an `ise` key for a change created in an off project, and the
drift comparison omits `ise` while the project is off. No Ise configuration,
change directory, or archive candidate is removed.

## Visual Design Contract

```
- Interface: none
- Viewports: n/a
- Design system: docs/design/design-system.md
```

The change alters CLI output and served text; it introduces no rendered screen
and no visual contract.

## Use-Case Traceability

| Guarantee, rule, or event | Technical decision | E2E evidence |
|---|---|---|
| An off project exposes no Ise command or instruction (obtain-effective-guidance) | D3, D4 | Existing `serve-extended-rules` scenario `An agent receives the extended instruction through the Givn CLI`; the new help and unknown-id scenarios are regular scenarios. |
| Served guidance carries no Ise rule while the addon is off (obtain-effective-guidance) | D6 | The existing `serve-extended-rules` interaction scenario; the delta adds a regular scenario outline over design, design-review, and review. |
| Change checks and archive read no Ise configuration while the addon is off (verify-change, archive-change) | D1, D5 | The existing `require-durable-retained-paths` E2E scenario; the delta adds regular old-lock and drift scenarios. |
| The change-start lock is the per-change authority while the project stays on (create-change) | D1, D2 | Existing `create-a-change` scenario; the delta adds regular lock-shape and opt-out scenarios. |
| Explicit add-on enable and disable stay available (initialize-project) | D3 | Existing `enable-optional-addons` scenarios, unchanged. |

## Technology Decisions

- Rust with the existing `clap` 4.6 derive tree. No new dependency, schema, or
  configuration key is introduced.
- The project's `verify.command` and `verify.e2e_command` stay
  `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`.

## Decisions

No proposal question remains open. The technical decisions below are recorded
for design review.

- **Decides D1: the project-wide off dominates the lock.**
  `ise_effective_for_change` returns `false` before reading a lock when
  `manifest.addons.ise` is false. While the project is on, the lock remains
  authoritative: a recorded `false` or an omitted `ise` key keeps the change
  off, and a recorded `true` keeps it on. Realized in `src/config/lock.rs`;
  consumed by the preflight, adoption, archive guard, and instruction
  resolver.
- **Decides D2: an off project writes no `ise` key into a new lock.**
  `write_for_change` removes the `ise` entry when the project disables the
  addon. The missing key reads as `false` in D1, so a later project-wide
  enable leaves that change opted out and produces no drift. While the
  project is on, the lock keeps the effective `ise: true`. Realized in
  `src/config/lock.rs`.
- **Decides D3: the off state removes the Ise command from the parsed tree.**
  The binary builds the derived clap command. When the effective manifest
  disables `ise`, the root is rebuilt from its own metadata and the surviving
  subcommand trees, omitting the `ise` subcommand entirely. The removed
  command is absent from parsing, top-level help, `givn help`, `givn help
  ise`, `givn ise --help`, and generated shell completions; no hidden
  placeholder or secondary name stays reachable. Addon management is never
  removed. A manifest read failure keeps the full tree. Realized in
  `src/main.rs`.
- **Decides D4: the instruction surface filters `ise` before resolution.**
  `givn instructions ise` falls through to the unknown-artifact error when the
  addon is off; the known-id list is built from the artifacts plus the policy
  ids minus `ise`. No enable tip is emitted. The lock-aware behavior of an
  on-project, lock-off change is unchanged. Realized in
  `src/cli/instructions.rs`.
- **Decides D5: the drift comparison omits only `ise` while the project is
  off.** `lock::check` drops the recorded `ise` key before comparing when
  `manifest.addons.ise` is false. Every other recorded addon is compared
  unchanged; a lock that already omits `ise` produces no `ise` difference in
  either direction. Realized in `src/config/lock.rs`.
- **Decides D6: the three unguarded guidance passages become generic or
  add-on gated.** The design test-runner obligation is reworded without a
  `source:` root. The design-review `source:` sentence and the review
  adopted-rebuild sentence are wrapped in the existing `{{#if addons.ise}}`
  conditional. An on project keeps the Ise wording; an off project renders
  the remaining generic text. Realized in
  `assets/instructions/design.md`, `assets/instructions/design-review.md`,
  and `assets/instructions/review.md`.
- **Decides D7: the design-check success line is conditional.**
  `require_design_gate` reports whether the gate was active; the check prints
  `✓ ise rebuild decision passed` only for an active gate. Realized in
  `src/ise/enforcement.rs` and `src/cli/check.rs`.
- **Decides D8: no Ise rebuild decision.**
  The project's `givn/ise.yaml` resolves `guidance.default_rebuild` to `false`
  (the operator set `fresh_subagent: false` and `default_rebuild: false`), so
  the enforced decision gate is inactive. This change records no `Rebuild
  decision` and no rebuild axis, ran no `givn ise clean` or `givn ise check
  --since`, and claims no adopted rebuild or clean/check evidence.

  Correction: an earlier draft recorded a component rebuild adopted in the
  working tree with `Rebuild execution: same context`. That draft contradicted
  the configured `default_rebuild: false` and had no clean/check evidence. The
  operator authorized a direct working-tree implementation and explicitly
  ruled out `givn ise clean`/rebuild; this entry replaces the stale draft so
  the design matches the configuration and the work actually performed.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `serve-extended-rules` | `tests/steps/serve_extended_rules_steps.rs` | same file |
| `givn-workflow-enforcement` | `tests/steps/default_rebuild_steps.rs` | same file |
| `require-durable-retained-paths` | `tests/steps/require_durable_retained_paths_steps.rs` | same file |
| `create-a-change` | `tests/steps/mod.rs` | same file |
| `check-frozen-specification` | `tests/steps/check_frozen_specification_steps.rs` | same file |
| `clean-replaceable-source` | `tests/steps/clean_replaceable_source_steps.rs` | same file |

Every delta phrase is bound in its permanent file before archive; the delta
introduces no step-definition copy. The generic command-output steps
(`the command exits`, `stdout/stderr contains`, `the file contains`) already
live in `tests/steps/mod.rs`; the archive lock writer, the unknown-id list
assertion, and the design-success assertion are added to the per-capability
files above.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command:

```sh
GIVN_FEATURES="$PWD/givn/changes/fix-ise-disabled-isolation/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --name "The command help omits Ise while the project disables the addon"
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `ise_effective_for_change` | `fn` | One predicate: project-wide off first, then the lock, then the project value. |
| `write_for_change` | `fn` | Writes the change-start lock and omits an off project's `ise` key. |
| `lock::check` | `fn` | Compares recorded addons; drops only `ise` while the project is off. |
| `command_tree` | `fn` | Builds the clap tree and removes the Ise command from an off project's surface. |
| `known_instruction_ids` | `fn` | The unknown-id list, filtered by the effective addon state. |
| `require_design_gate` | `fn` | Runs the gate and returns whether it was active. |

## Strict Mode (mandatory)

`tests/features_runner.rs` calls `.fail_on_skipped()`. An undefined or pending
step fails the regular suite. New step bodies assert concrete output; no empty
or no-op step body is added.

## Local Runnability & Digital Twins (mandatory)

Local run command:

```sh
./run-tests.sh --non-e2e
```

No external service, database, container, or network dependency is involved.
The CLI scenarios run the built binary against temporary fixture projects.
There is no digital twin row because the system has no external dependency.
The anticipated obstacle is the fixture working directory: every scenario runs
`givn` with the fixture as the process working directory, so help and command
resolution read the fixture's own `givn/config.yaml`.

## E2E Smoke Test Infrastructure

Interface type: CLI. The E2E package drives the built binary through
`GIVN_BIN`; the regular suite invokes the same binary through
`common::run_givn`.

E2E runner command: `./run-tests.sh --e2e`.

E2E step location: `e2e/tests/steps/`, one file per capability. This delta adds
no `@e2e` scenario and no new interaction inventory entry, so the existing E2E
files and inventory rows are unchanged. The archive gate still runs both test
levels over the merged corpus.

Interaction Coverage Matrix (unchanged rows for the touched capabilities):

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| request effective instructions by id | An agent receives the extended instruction through the Givn CLI | CLI process | `e2e` step file invokes `GIVN_BIN` |
| archive a change whose declared retained paths survive the move | Consumer archives a change whose declared retained paths survive the move | CLI process | `e2e` step file invokes `GIVN_BIN` |

Local test infrastructure: no browser, server, port, database, or container;
the fixture project is a temporary Git checkout and the product is a CLI
binary.

E2E framework choice and justification: the existing cucumber-rs package in
`e2e/` drives the binary; it matches the CLI interface and needs no new
framework.

## Architecture Impact

The change touches the add-on lock reader/writer, the instruction resolver,
the clap command tree, the design-check adapter, and three instruction assets.
No module is introduced.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ChangeAddonLock` | create a change | `cli::new`, `cli::check`, `cli::archive`, `ise::adopt` | `config::lock` | A second lock format or a non-file lock store appears. |
| `EffectiveGuidance` | obtain effective guidance | `cli::instructions`, `skills::render` | `cli::instructions` | A second guidance consumer needs a different resolution order. |
| `ChangeChecks` | verify a change | `cli::check` | `cli::check` plus `ise::enforcement` | A new gate needs an independent execution lifecycle. |
| `ArchiveGuard` | archive a change | `cli::archive` | `cli::archive` | The archive move gains a second backend-specific guard. |

## Data Model Changes

`AddonLock.addons` stays a `BTreeMap<String, bool>`. The only shape change is
that an off project's new lock omits the `ise` key. No schema version bump is
needed: a missing key already reads as `false`, and old locks with
`ise: true` remain readable.

## Open Technical Questions

None.
