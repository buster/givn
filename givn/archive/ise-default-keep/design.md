# Design: ise-default-keep

## Overview

The change replaces the empty `keep:` scaffold in `givn/ise.yaml` with a seed computed from the project's existing durable Specification paths. Two entry points write the scaffold: the first effective enable of `ise` (`initialize-project`) and the managed upgrade that finds `ise` effective and the file absent (`upgrade-a-project`). Both call the same renderer, so the two paths cannot drift.

Three boundaries define the work:

1. **Probe boundary.** The seed names only paths in a fixed durable-path table that already exist in the working tree. An exact file must be a regular file; a `/**` entry counts only when its directory holds at least one file beneath it.
2. **Content boundary.** The seed never names generated or historical paths, never uses a broad tree such as `givn/**` or `docs/**`, and leaves `e2e:` and `source:` empty. An existing Ise configuration is preserved byte for byte.
3. **Entry-point boundary.** `givn addons enable ise` and the absent-file branch of `givn upgrade` both render the same scaffold. The other upgrade branches (existing file, `ise` disabled, guidance backfill) are unchanged.

This change performs no rebuild, so it records no `Ise rebuild decision` and no rebuild axis.

## Decisions

- **Decides D1 (proposal D1):** the scaffold uses an explicit ordered list of durable paths, not a broad tree. The list is `givn/specs/**`, `givn/personas/**`, `givn/commands.yaml`, `givn/config.yaml`, `docs/glossary.md`, `docs/domain-model.md`, `docs/reference.md`, `docs/arc42/02-architecture-constraints.md`, `docs/arc42/03-context-and-scope.md`, and `docs/design/**`. Realized in `src/ise/scaffold.rs`, `assets/ise.yaml.tmpl`, and both use-case contracts.
- **D2 stays out of scope (proposal D2):** the `givn ise clean` non-empty and anchor checks are unchanged. The scaffold seeds what exists; the clean gate remains owned by `rebuild-in-working-tree`. Realized by not editing `src/ise/clean.rs`.

## Architecture Impact

```mermaid
flowchart LR
  T["assets/ise.yaml.tmpl<br/>KEEP_BLOCK placeholder"] --> R["ise::scaffold::render"]
  P["project working tree"] --> S["seed probe"]
  S --> R
  R --> E["givn addons enable ise"]
  R --> U["givn upgrade<br/>(ise effective, file absent)"]
  E --> F["givn/ise.yaml"]
  U --> F
```

Affected modules and assets:

| Location | Change |
|---|---|
| `src/ise/scaffold.rs` | New module: seed table, existence probes, template rendering, unit tests |
| `src/ise/mod.rs` | Declares `pub(crate) mod scaffold;` |
| `src/cli/addons.rs` | `scaffold_ise_config` calls the renderer instead of reading the raw template |
| `src/cli/migration.rs` | The absent-config upgrade branch calls the renderer instead of reading the raw template |
| `assets/ise.yaml.tmpl` | Replaces `keep: []` with a `{{KEEP_BLOCK}}` placeholder; updates the list comment |
| `docs/ise.md`, `docs/reference.md` | Document the seeded scaffold |
| `docs/glossary.md` | Adds the `Ise configuration seed` term |
| `givn/specs/initialize-project/usecase.md` | Scaffold rule, example, and success guarantee |
| `givn/specs/upgrade-a-project/usecase.md` | Scaffold rule and example |
| `tests/steps/enable_optional_addons_ise_steps.rs` | Seed assertions for the enable path |
| `tests/steps/run_upgrade_steps.rs` | Seed assertions for the upgrade path |

KISS precedence applies: one CLI operation with one filesystem dependency and no complex business rules. The change declares no Component interface and deletes the Component interfaces subsection.

## Data Model Changes

No persistent schema, configuration key, or JSON shape changes. The change adds no component boundary or relationship, so `docs/domain-model.md` is unchanged. The seed is a static ordered table:

| Pattern | Probe |
|---|---|
| `givn/specs/**` | `givn/specs/` holds at least one file beneath it |
| `givn/personas/**` | `givn/personas/` holds at least one file beneath it |
| `givn/commands.yaml` | regular file exists |
| `givn/config.yaml` | regular file exists |
| `docs/glossary.md` | regular file exists |
| `docs/domain-model.md` | regular file exists |
| `docs/reference.md` | regular file exists |
| `docs/arc42/02-architecture-constraints.md` | regular file exists |
| `docs/arc42/03-context-and-scope.md` | regular file exists |
| `docs/design/**` | `docs/design/` holds at least one file beneath it |

Rendering rules:

- No seed entries render `keep: []`.
- One or more seed entries render a block list in table order:

```yaml
keep:
  - "givn/specs/**"
  - "givn/config.yaml"
```

- The template carries `{{KEEP_BLOCK}}` on the line where `keep: []` sat. `render` replaces exactly that placeholder and returns an error when the placeholder is absent, so template drift cannot produce a file with a literal placeholder.
- The template comment above the placeholder becomes:

```text
# `keep:` is seeded with the durable Specification paths that already exist in
# the project. `e2e:` and `source:` start empty; declare them before the first
# rebuild, which refuses until at least one `keep:` or `e2e:` entry is declared.
```

- `e2e: []`, `source: []`, the guidance block, and the surrounding comments are unchanged.
- The seed table is compiled into the binary; the probe reads the working tree at the moment of the write.

`givn/specs/**` and `docs/design/**` are the two directory probes. A directory that exists but holds no file does not seed, because a declared entry that matches no tracked file would produce the advisory `declared entry missing` finding before the first specification exists.

## Use-Case Traceability

Owning use cases: `initialize-project` (`enable-optional-addons`) and `upgrade-a-project` (`apply-a-managed-upgrade`).

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| The first effective enable materializes the Ise configuration when absent | D1, shared renderer | `enable-optional-addons`: "Enabling ise writes the setting and scaffolds the Ise configuration"; "Enabling ise seeds the durable Specification paths that exist" |
| The scaffold content is the documented shape, now seeded with existing durable paths | D1, seed table | `enable-optional-addons`: the same two scenarios plus "Enabling ise seeds neither an absent path nor a generated or historical path" |
| An existing Ise configuration is preserved byte for byte | Unchanged behavior | Permanent scenarios: "Enabling ise preserves an edited Ise configuration"; "Repeating the enable changes nothing" |
| A managed upgrade writes the Ise configuration when `ise` is effective and the file is absent | D1, shared renderer | `apply-a-managed-upgrade`: "An upgrade writes and stages the Ise configuration when ise is effective and it is absent" |
| The upgrade leaves an existing Ise configuration unchanged | Unchanged behavior | Permanent scenario: "An upgrade preserves an edited Ise configuration" |

### Persona disposition

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Reads the seeded `keep:` list and edits it when a durable path moves | `enable-optional-addons`, `apply-a-managed-upgrade` |
| agent--technical-role | Uses the declared Specification as the rebuild boundary | `enable-optional-addons` |
| givn-maintainer--owner | Maintains the seed table, template placeholder, and renderer | Unit tests and both capabilities |

## Visual Design Contract

- Interface: none
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The change introduces no browser-rendered or terminal-rendered screen. The visible output is the generated YAML file, which the project reads and edits; the CLI stdout already names the written path. A browser driver does not apply because there is no browser surface.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `enable-optional-addons` | `tests/steps/enable_optional_addons_ise_steps.rs` | same file |
| `apply-a-managed-upgrade` | `tests/steps/run_upgrade_steps.rs` | same file |

Every delta phrase is bound in the permanent per-capability file before archive; no delta step copy is introduced. The existing scaffold assertion in `enable_optional_addons_ise_steps.rs` assumes inline list values; it is rewritten to read the written configuration through the production `IseConfig` loader, so block-style `keep:` entries, empty `e2e:`/`source:` lists, and the guidance values are asserted without a second parser.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

`./run-tests.sh --non-e2e` executes the `.feature` files under `givn/specs/**` and the change's `specs/**`. `./run-tests.sh --e2e` executes the `@e2e` scope through the declared `e2e/` package.

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/ise-default-keep/specs \
  cargo test --locked --test features_runner -- --exact \
  'initialize-project/enable-optional-addons.feature::Enabling ise seeds the durable Specification paths that exist'
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `SeedKind` | `enum { File, Directory }` | Which existence probe applies to a seed entry |
| `SEED_ENTRIES` | `const &[(&str, SeedKind)]` | The ordered durable-path table |
| `KEEP_PLACEHOLDER` | `const &str` | `{{KEEP_BLOCK}}`, the template insertion point |
| `keep_entries` | `fn(&Path) -> Vec<&'static str>` | Probes the working tree and returns the surviving patterns in table order |
| `render` | `fn(&Path) -> Result<String>` | Reads the embedded template, replaces the placeholder, and returns the scaffold |

`render` fails with a named error when the embedded template lacks the placeholder. `scaffold_ise_config` and the upgrade branch propagate that error through their existing write-failure paths.

## Strict Mode

`tests/features_runner.rs` calls `.fail_on_skipped()` on the Cucumber builder in both the filtered suite path and the nextest single-scenario path, so an undefined or pending step fails the run. Delta scenarios carry `@wip` until their bindings exist. New step bodies start as `unimplemented!("TODO")` during RED and are replaced before GREEN; no step body is left empty.

## E2E Smoke Test Infrastructure

No new `@e2e` scenario is added. The change alters a variant of two existing user actions, so the normalized one-E2E-per-action scope keeps the existing smoke evidence:

| Capability | Existing smoke scenario |
|---|---|
| `enable-optional-addons` | Consumer enables the outline addon and it is listed as enabled |
| `apply-a-managed-upgrade` | A clean project without migration requirements receives one managed upgrade commit |

- **E2E runner command:** `./run-tests.sh --e2e`, selecting only `@e2e` from the same `GIVN_FEATURES` path.
- **E2E step location:** the existing `e2e/` package; no new E2E step file.
- **Local test infrastructure:** the compiled `givn` binary through `GIVN_BIN`; no server, browser, database, or digital twin.
- **E2E framework choice:** cucumber-rs through the declared `e2e/` package; it drives the real CLI.
- **E2E strict-mode proof:** the package fails unbound or skipped steps, inherited from the existing suite.

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| Exact file probe | The path is an absent file | Not seeded |
| Exact file probe | The path is a directory | `is_file` is false; not seeded |
| Directory probe | The directory exists but holds no file | Not seeded |
| Directory probe | The directory holds only empty subdirectories | Not seeded |
| Directory probe | The directory holds a symlink to a file | `Path::is_file` follows the link; seeded |
| Directory probe | The directory holds a symlink to a directory | The walk does not follow symlinked directories, so a loop cannot cycle; the link is not a file and does not seed |
| Historical path | `givn/changes/**`, `givn/archive/**`, `givn/ideation/**`, `givn/trials/**` exist | Not in the table; never seeded |
| Generated path | `.agents/**`, `.claude/**`, `.opencode/**`, `.omp/**`, `.maki/**`, documentation screenshots, coverage output | Not in the table; never seeded |
| Template drift | `{{KEEP_BLOCK}}` is missing from the embedded template | `render` returns an error; the scaffold write fails and names the path through the existing error path |
| Existing configuration | The file exists | Preserved byte for byte before any render |
| Upgrade path | `ise` is effective and the file is absent | The same renderer writes the seed |
| Upgrade path | The file exists with project edits | Backfill or preserve branches run; the seed is not applied |
| Write failure | The destination is a directory or is not writable | Existing named write failure; no completion claimed |

## Local Runnability

Local run command:

```text
cargo run -- addons enable ise
```

The command runs inside a temporary initialized project. The product is a local CLI; no database, container, service, or digital twin is involved.

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh` and `merge-coverages.sh`). The change edits `src/ise/scaffold.rs`, `src/cli/addons.rs`, and `src/cli/migration.rs`.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of the test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `keep_entries` returns the seeded patterns for the durable fixture |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the existing smoke scenarios drive `givn addons enable` and `givn upgrade` |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E package, generated code, benchmark-owned probes. Changed after result: forbidden.

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `enable-optional-addons`: enable an optional addon (the Ise-configuration scaffold is a variant) | Consumer enables the outline addon and it is listed as enabled | CLI | spawn the `givn` binary with `addons enable ise` and read stdout and `givn/ise.yaml` |
| `apply-a-managed-upgrade`: run a managed upgrade (an absent, an edited, and an `ise`-disabled Ise configuration are precondition variants) | A clean project without migration requirements receives one managed upgrade commit | CLI | spawn the `givn` binary with `upgrade` and read stdout and the published revision |

The new scenarios are regular variants of these existing actions. No new interaction entry is introduced, and no `@e2e` tag is added or removed.

## Open Technical Questions

None. The seed table, the probe semantics, the rendering form, and the shared entry points are fixed by the proposal and the operator decision.
