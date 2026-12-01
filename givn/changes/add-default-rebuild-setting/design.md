# Design: add-default-rebuild-setting

## Decisions

- `Decides D1`: `default_rebuild` is a boolean inside the existing `guidance:` section, `false` when omitted, and not a fourth rebuild axis. `false` states that a new change rebuilds only when it explicitly records a rebuild decision; `true` states that a new change is expected to rebuild by default. Realized in `src/config/ise.rs` (`IseGuidance`, `IseGuidanceDocument::resolve`) and `assets/ise.yaml.tmpl`. Only the loader reads the value: `givn check`, `givn archive`, and `givn ise` never read it, so the setting stays advisory.
- `Decides D2`: `givn upgrade` inserts the missing setting inside an existing block-style `guidance:` block. `backfill_guidance` locates the block after the top-level `guidance:` line, finds the last of the indented `scope:`, `access:`, `outcome:`, `fresh_subagent:` lines, and inserts the comment line and `  default_rebuild: false` immediately after it, preserving every other byte. A flow-style block, an unparsable document, or a block whose guidance keys cannot be located stays untouched and is reported project-owned. Realized in `src/config/ise.rs::backfill_guidance` and the existing-file branch of `apply_managed_upgrade` in `src/cli/migration.rs`.
- `Decides D3`: the `Default rebuild` line and its sentence are served by `givn instructions design` and `givn instructions ise` only. `givn instructions steps` keeps its fresh-subagent line and gains nothing, so the stance sits where the rebuild decision is made and `steps` does not repeat it. Realized in `configured_guidance_section` in `src/cli/instructions.rs`.
- This change performs no rebuild and records no `Ise rebuild decision` and no rebuild axis. It adds a configuration value and the advisory guidance that is read before a future rebuild decision.

## Architecture Impact

The loader stays the only parser of `givn/ise.yaml`, the instruction renderer stays the only producer of the configured-guidance section, and the upgrade path stays the only writer that can modify an existing Ise configuration. The backfill remains a pure text transform beside the configuration type because it owns the key scan and the scaffold text.

```mermaid
flowchart TB
  FILE["givn/ise.yaml"] --> LOADER["IseConfig / IseGuidanceDocument (src/config/ise.rs)"]
  TEMPLATE["assets/ise.yaml.tmpl"] --> LOADER
  LOADER --> RENDERER["configured_guidance_section (src/cli/instructions.rs)"]
  LOADER --> BACKFILL["backfill_guidance (src/config/ise.rs)"]
  BACKFILL --> MIGRATION["apply_managed_upgrade (src/cli/migration.rs)"]
  RENDERER --> DESIGN["givn instructions design"]
  RENDERER --> ISE["givn instructions ise"]
```

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `IseConfigurationLoader` | `configure-ise` | `cli::instructions`, `cli::migration`, `cli::lint::ise_config`, `cli::check`, `cli::archive`, `ise::*` | `IseConfig` and `IseGuidanceDocument` in `src/config/ise.rs`, with `assets/ise.yaml.tmpl` as the scaffold | A second configuration authority appears, the loader gains a write responsibility, or the guidance schema needs versioning |
| `InstructionGuidanceRenderer` | `obtain-effective-guidance`, `create-change` | `cli::instructions` text path and `--json` path for `design` and `ise` | `with_configured_guidance` and `configured_guidance_section` in `src/cli/instructions.rs` | Guidance needs per-addon templates, a channel other than stdout, or extension-specific ordering |
| `IseConfigBackfill` | `upgrade-a-project` | `givn upgrade` managed preparation | `apply_managed_upgrade` in `src/cli/migration.rs`, calling `backfill_guidance` in `src/config/ise.rs` | The backfill must rewrite existing keys, merge comments, or support flow-style documents |

`backfill_guidance` has no I/O and owns no configuration authority of its own; it is the text transform behind the existing upgrade Component. The three interfaces map to three existing module responsibilities, and no new module, provider, or command surface is introduced.

## Data Model Changes

### `src/config/ise.rs` types

`IseGuidance` gains one boolean field and one accessor:

```rust
pub struct IseGuidance {
    scope: IseGuidanceScope,
    access: IseGuidanceAccess,
    outcome: IseGuidanceOutcome,
    fresh_subagent: bool,
    default_rebuild: bool,
}

impl Default for IseGuidance {
    fn default() -> Self {
        Self {
            scope: IseGuidanceScope::Component,
            access: IseGuidanceAccess::WorkingTree,
            outcome: IseGuidanceOutcome::Adopt,
            fresh_subagent: false,
            default_rebuild: false,
        }
    }
}

impl IseGuidance {
    /// Whether a new change is expected to rebuild by default.
    pub fn default_rebuild(self) -> bool;
}
```

`IseGuidanceDocument` gains one raw field so the resolver can name the field, the offending value, and the supported values in one refusal:

```rust
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IseGuidanceDocument {
    #[serde(default)]
    scope: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    access: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    outcome: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    fresh_subagent: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    default_rebuild: Option<serde_yaml_ng::Value>,
}
```

`resolve` maps an absent field to `false`, accepts `serde_yaml_ng::Value::Bool`, and produces `InvalidGuidance` for every other value:

```rust
default_rebuild: match self.default_rebuild {
    None => defaults.default_rebuild,
    Some(serde_yaml_ng::Value::Bool(value)) => value,
    Some(value) => {
        return Err(invalid_guidance(
            "guidance.default_rebuild",
            &value,
            "true, false",
        ));
    }
},
```

The refusal detail is:

```text
'guidance.default_rebuild' value 'yes' is not supported; supported values: true, false
```

`Display` keeps the `givn/ise.yaml: ` prefix, so `givn lint` names the file, the field, the value, and the supported values, and writes nothing. `KEYS` and `REQUIRED_KEYS` are unchanged: `default_rebuild` is nested under `guidance:` and is never a top-level key.

### `assets/ise.yaml.tmpl` and `GUIDANCE_SCAFFOLD`

The guidance block gains the setting with a comment naming both directions:

```yaml
# default_rebuild: `false` states that a new change rebuilds only when it
# explicitly records a rebuild decision; `true` states that a new change is
# expected to rebuild by default.
guidance:
  scope: component
  access: working-tree
  outcome: adopt
  fresh_subagent: false
  default_rebuild: false
```

The template and `GUIDANCE_SCAFFOLD` carry the same text, and the existing unit test that compares them keeps the two managed writes from drifting.

### Rendered guidance in `src/cli/instructions.rs`

`configured_guidance_section` keeps its signature and its two callers. For `design` and `ise` the section gains the value line after the outcome bullet:

```text
## Configured Ise guidance

- Rebuild scope: `component`
- Rebuild access: `working-tree`
- Rebuild outcome: `adopt`
- Default rebuild: `false`

This is the project's advisory guidance for the `Ise rebuild decision` of a new change. It is not a runtime guarantee: `givn check` and `givn archive` do not enforce it.

A new change rebuilds only when it explicitly records a rebuild decision.
```

With `true` the bullet reads `- Default rebuild: \`true\`` and the trailing sentence is `A new change is expected to rebuild by default.` The fresh-subagent bullet and paragraph keep their current condition and position. The `steps` section is unchanged. Both output paths receive the same `content`, so text and `--json` stay identical.

### `backfill_guidance`

The signature stays `pub fn backfill_guidance(existing: &str) -> Option<String>` and the function has three outcomes:

1. **No top-level `guidance:` key**: the current append path stays. A top-level flow mapping, a document the key scan refuses, or a missing `keep`, `e2e`, or `source` key returns `None`. Otherwise the default block is appended after normalizing the final newline run, so `default_rebuild: false` arrives with the whole guidance block.
2. **`guidance:` present and block-style**: `IseConfig::from_content(existing).ok()?` must accept the document, and the block must not already declare `  default_rebuild:`. The function then finds the last line that starts with two spaces followed by `scope:`, `access:`, `outcome:`, or `fresh_subagent:` inside the guidance block. It inserts the comment line and `  default_rebuild: false` immediately after that line and returns the result with every other byte preserved.
3. **`guidance:` flow-style, unparsable, or without a locatable key line**: `None`. The file is not rewritten, the path is not staged, and the report calls the Ise configuration project-owned. A `guidance:` value of `null` or an empty block also returns `None`.

A second call finds the indented `  default_rebuild:` line inside the guidance block and returns `None`, so a file that already declares the setting is never rewritten and a repeated upgrade produces no diff and no revision.

In `src/cli/migration.rs`, the existing-file branch keeps its current reporting split: `Some(backfilled)` writes, pushes `givn/ise.yaml (updated with default guidance)`, prints the updated line, and sets `ise_config_written = true`; `None` prints `  exists   givn/ise.yaml  (project-owned; not staged)` and leaves the flag false. `ise_config_written` continues to feed `commit_managed_upgrade`, so only a written file joins the staging allowlist.

Implementation note (small technical adjustment, 2026-12-01): the upgrade fixtures build their YAML with `concat!` because Rust line continuations strip leading whitespace, which had flattened the guidance keys to column zero. The preservation fixture declares `default_rebuild: true` so preservation is distinguishable from insertion. Neither change alters observable behavior, an external contract, or a Component interface.

## Use-Case Traceability

| Use case | Rule or guarantee | Confirmed Personas | Technical decision | Capability and E2E evidence |
|---|---|---|---|---|
| `configure-ise` | The Ise configuration is `givn/ise.yaml` with the required `keep:`, `e2e:`, and `source:` entries and the optional advisory `guidance:` section; a refusal names the offending key and rewrites nothing. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `guidance.default_rebuild` joins the resolved guidance as an optional boolean defaulting to `false`; a non-boolean is refused as `InvalidGuidance` with the field path, value, and `true, false`. | `ise-config`; "The declared entries are read by the project-health pass" and the three added scenarios |
| `obtain-effective-guidance` | The text path and the machine-readable path carry the same effective content, and a request mutates no project state. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `configured_guidance_section` adds the `Default rebuild` line and one sentence to the shared `content` before either output branch. | `serve-extended-rules`; "An agent receives the extended instruction through the Givn CLI" and the two added scenarios |
| `create-change` | A change that rebuilds records one `Ise rebuild decision`; a change that does not rebuild records no decision and no rebuild axis. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | The served design guidance states the project's stance before the decision is made; this change rebuilds nothing and records no `Ise rebuild decision`. | `ise-rebuild-decision`; "The design guidance requires one Ise rebuild decision for a rebuilding change" and the added scenario |
| `upgrade-a-project` | An existing Ise configuration is project-owned: byte-for-byte, never rewritten, never staged as a modification, and reported as project-owned. | `developer--primary-user`, `givn-maintainer--owner` | Narrowed to one append: a block-style `guidance:` block that omits `default_rebuild` receives the comment and the setting, and every other document stays byte-for-byte. | `apply-a-managed-upgrade`; "A clean project without migration requirements receives one managed upgrade commit" and the added and modified scenarios |
| `initialize-project` | The first effective enable materializes `givn/ise.yaml` from its documented shape when absent and preserves an existing file byte-for-byte; a repeated enable changes nothing. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `assets/ise.yaml.tmpl` and `GUIDANCE_SCAFFOLD` gain `default_rebuild: false` with the comment; the scaffold path and the preserve path are unchanged. | `enable-optional-addons`; "Consumer enables the outline addon and it is listed as enabled" and the modified scenario |

Confirmed Personas across the five use cases are `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner`; `upgrade-a-project` confirms the first and third. No use-case guarantee is widened: the `upgrade-a-project` preserve rule gains one stated append condition, and the `configure-ise` strictness rule gains one optional resolved field.

## Visual Design Contract

- Interface: terminal
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The visible surface is the `givn instructions design` and `givn instructions ise` text, its `--json` `instruction` field, and the `givn upgrade` report lines for the Ise configuration. The scenarios drive the real `givn` binary. No browser screen renders, no screenshot baseline applies, and `@e2e` terminal scenarios capture a transcript under `givn/changes/add-default-rebuild-setting/evidence/visual/<scenario-slug>/transcript.txt`.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `ise-config` | `tests/steps/ise_config_steps.rs` | same file |
| `serve-extended-rules` | `tests/steps/serve_extended_rules_steps.rs` | same file |
| `ise-rebuild-decision` | `tests/steps/change_strategy_steps.rs` | same file |
| `apply-a-managed-upgrade` | `tests/steps/run_upgrade_steps.rs` | same file |
| `enable-optional-addons` | `tests/steps/enable_optional_addons_ise_steps.rs` | same file |

Each delta feature extends the permanent file for its capability. No delta step copy is introduced, so no new permanent merge target is needed. The delta phrases needing new bindings are the default-rebuild configuration steps, the served-guidance steps, the upgrade backfill steps, and the scaffold assertion; they join the file named for their capability.

Test runner commands:

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/add-default-rebuild-setting/specs cargo nextest run --locked --test features_runner -- '<usecase>/<capability>.feature::<title>'
```

The runner treats the unit as `<feature path>::<scenario title>` and runs it with an exact name predicate.

Versions verified from files on 2026-12-01: Rust 1.97.1 (`rust-toolchain.toml`), cucumber 0.23.0 and gherkin 0.16.0 (`Cargo.lock`). No dependency is added or upgraded.

## Strict Mode

Strict mode is unchanged in both runners. `tests/features_runner.rs` calls `.fail_on_skipped()` on the Cucumber builder for the normal run and for the single-scenario `nextest_run` builder, then exits 1 when `stats.failed > 0 || stats.skipped > 0`. `e2e/tests/e2e_runner.rs` calls `.fail_on_skipped()` and exits 1 when `stats.failed > 0 || stats.skipped > 0 || stats.total() == 0`. An undefined, ambiguous, or pending step therefore fails instead of passing or skipping. The delta scenarios carry `@wip` until their bindings exist.

## E2E Smoke Test Infrastructure

No new `@e2e` scenario is added. The five touched capabilities keep their canonical smoke scenarios:

- "The declared entries are read by the project-health pass"
- "An agent receives the extended instruction through the Givn CLI"
- "The design guidance requires one Ise rebuild decision for a rebuilding change"
- "A clean project without migration requirements receives one managed upgrade commit"
- "Consumer enables the outline addon and it is listed as enabled"

E2E runner command: `./run-tests.sh --e2e`, which runs the `e2e/Cargo.toml` `e2e_runner` binary with the `@e2e` filter and the same `GIVN_FEATURES` path; `./run-tests.sh --non-e2e` excludes `@e2e`. The E2E package links no production crate and drives the built `givn` binary through `common::run_givn`, which spawns a real subprocess in a temporary project.

E2E step definitions stay in the existing per-capability files: `e2e/tests/steps/ise_config_e2e_steps.rs`, `e2e/tests/steps/serve_extended_rules_steps.rs`, `e2e/tests/steps/change_strategy_e2e_steps.rs`, `e2e/tests/steps/run_upgrade_steps.rs`, and `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs`.

Framework: the existing cucumber-rs `e2e_runner` against a real CLI subprocess, which is the real interface for this product. No browser driver, server, port, database, container, or third-party service is required. Local infrastructure is the same temporary Git checkpoint the upgrade scenarios already build.

E2E strict-mode proof: `.fail_on_skipped()` plus the nonzero exit rule above. The proof is the runner test that asserts a skipped step yields exit 1, re-proved after any runner or failure-configuration change.

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| `guidance.default_rebuild` | `default_rebuild: "yes"` | Refused as `InvalidGuidance`; the message names `guidance.default_rebuild`, `yes`, and `true, false`; `givn lint` exits non-zero and the file bytes are unchanged. |
| `guidance.default_rebuild` | `1`, `null`, a sequence, or a mapping | The same refusal with the scalar or shape rendering (`<sequence>`, `<mapping>`); no value is coerced. |
| `guidance` block | Block-style `guidance:` without `default_rebuild` | `givn upgrade` inserts the comment and `  default_rebuild: false` after the last recognized guidance key, preserves every other byte, stages the path, and reports updated with default guidance. |
| `guidance` block | Flow-style block, unparsable document, or no locatable guidance key line | The file stays byte-for-byte, is not staged, and is reported project-owned; the loader default of `false` applies. |
| `guidance` section | Absent from the file | The existing append path writes the whole default block including `default_rebuild: false`; the command is accepted and the resolved value is `false`. |
| `ise` disabled | A leftover `givn/ise.yaml` declaring `default_rebuild` | No reader reads it: `givn lint`, `givn check`, `givn archive`, `givn ise`, `givn instructions`, and `givn upgrade` skip it; no finding, no section, and no write. |
| Served guidance | `givn instructions steps` while `default_rebuild` is configured | No `Default rebuild` line and no sentence; the fresh-subagent line keeps its existing condition and text. |
| Scaffold | `givn addons enable ise` on a project with no Ise configuration | The template writes `default_rebuild: false` with the comment; a repeated enable preserves the file byte-for-byte. |

Sensitivity checks: the tests must distinguish a configured `true` from the default `false`, a boolean from a quoted string, a locatable block from a flow-style or unparsable document, and an appended block from a preserved file. A scenario that only reads the default file cannot distinguish a hard-coded renderer from a configured one.

## Local Runnability

The change runs offline as a single CLI binary. There are no services, databases, queues, or digital twins. The local run command is:

```text
cargo run -- instructions design
```

Test commands:

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

`givn upgrade` requires a clean Git or Fossil checkout; the E2E harness creates that checkpoint inside a temporary directory. No scenario depends on a live third-party service.

## Coverage Process Boundaries

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| Feature runner | `./run-tests.sh --non-e2e` | `features_runner` and the `givn` binary it invokes | `target/llvm-cov-target` | `merge-coverages.sh` | `config::ise::backfill_guidance` and the `IseGuidanceDocument` resolution |
| E2E runner | `./run-tests.sh --e2e` | The built `givn` binary through `GIVN_BIN`; `e2e_runner` is the plain test harness | `target/llvm-cov-target` | `merge-coverages.sh` | `cli::migration::apply_managed_upgrade` existing-file branch through a real `givn upgrade` |
| Ready fixture | `run-tests.sh` before the suite | `ready_fixture` | same profile set, discarded | n/a | fixture startup only |

Measured population: production source under `src/`. Excluded: tests, `e2e/`, generated guidance, and embedded templates. The population is declared before the first run and does not change to meet a threshold.

## Interaction Coverage Matrix

| Inventory entry | `@e2e` scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `ise-config`: declare `keep:`, `e2e:`, and the replaceable `source:` entries (refusal variants included) | The declared entries are read by the project-health pass | CLI | `e2e/tests/steps/ise_config_e2e_steps.rs` sets the fixture; the generic command step runs the built `givn` through `common::run_givn(&env, &["lint"])` |
| `serve-extended-rules`: request effective instructions by id | An agent receives the extended instruction through the Givn CLI | CLI | `e2e/tests/steps/serve_extended_rules_steps.rs` runs `common::run_givn(env, &["instructions", id, ...])` and compares the text and `--json` content |
| `ise-rebuild-decision`: read the design guidance for a rebuilding change | The design guidance requires one Ise rebuild decision for a rebuilding change | CLI | `e2e/tests/steps/change_strategy_e2e_steps.rs` runs `givn instructions design --change <id>` through `common::run_givn` |
| `apply-a-managed-upgrade`: run a managed upgrade | A clean project without migration requirements receives one managed upgrade commit | CLI | `e2e/tests/steps/run_upgrade_steps.rs` runs `common::run_givn(env, &["upgrade"])` and inspects the published revision |
| `enable-optional-addons`: enable an optional addon (the Ise-configuration scaffold is a variant) | Consumer enables the outline addon and it is listed as enabled | CLI | The generic backticked-command step runs `givn addons enable outline` through `common::run_givn`; `e2e/tests/steps/default_all_addons_steps.rs` runs `givn addons list` |

Every row names a real CLI subprocess. The delta scenarios are variants of these actions, so the inventory and the `@e2e` set stay unchanged.
