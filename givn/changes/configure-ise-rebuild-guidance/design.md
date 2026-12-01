# Design: configure-ise-rebuild-guidance

## Decisions

- `Decides D1`: Top-level `guidance:` mapping in `givn/ise.yaml` (`src/config/ise.rs`, `assets/ise.yaml.tmpl`), keeping `givn/config.yaml` `addons:` flat booleans. The mapping holds `scope` (`component` or `system`, default `component`), `access` (`working-tree`, default `working-tree`), `outcome` (`adopt`, default `adopt`), and `fresh_subagent` (`true` or `false`, default `false`). `IseConfig` stores the resolved value and exposes it once; `IseConfigDocument` accepts the section as optional; `scan_top_level_keys` accepts `guidance` as a known top-level key. `givn/config.yaml` gains no `addons.ise.guidance` key, and `addons:` stays a flat boolean map.
- `Decides D2`: Idempotent append-only backfill of the default `guidance:` section and comments in `givn upgrade` (`src/config/ise.rs::backfill_guidance`, `src/cli/migration.rs`), preserving existing `keep`/`e2e`/`source` bytes and leaving files that already contain `guidance:` byte-for-byte untouched. The existing file joins the failure snapshot before the write, the backfilled path joins the staged allowlist, and the report says the Ise configuration was updated with default guidance rather than project-owned.
- `Decides D3`: `givn instructions` uses `IseGuidance::default()` when `givn/ise.yaml` is absent, and prints a stderr warning plus falls back to `IseGuidance::default()` when `givn/ise.yaml` is malformed (`src/cli/instructions.rs`), while `givn lint`, `givn check`, `givn ise`, and `givn archive` continue to refuse malformed configs via `IseConfig::load`.
- This change adds configuration and instruction guidance and does not perform an Ise rebuild, so it records no `Ise rebuild decision` and no rebuild axis. The guidance it serves is advisory input to that decision, not an enforcement gate.

## Architecture Impact

The loader remains the only parser of `givn/ise.yaml`. `cli::instructions` is the only renderer of configured guidance. `cli::migration` is the only writer that can modify an existing Ise configuration, through the pure text transform `backfill_guidance` that lives beside the configuration type because it owns the top-level key scan and the scaffold text. The lint, check, archive, and `ise` readers receive the wider `IseConfig` and ignore `guidance`; none needs a code change beyond the type it already loads.

```mermaid
flowchart TB
  FILE["givn/ise.yaml"] --> CONFIG["IseConfig (src/config/ise.rs)"]
  CONFIG --> INSTRUCTIONS["cli::instructions"]
  CONFIG --> MIGRATION["cli::migration"]
  CONFIG --> LINT["cli::lint::ise_config"]
  CONFIG --> CHECK["cli::check"]
  CONFIG --> ARCHIVE["cli::archive"]
  CONFIG --> ISE["ise::*"]
```

`cli::migration` reads the effective addon posture through `IseConfig::is_effective` and writes through `backfill_guidance`; it does not read the entry lists. No reader gains a second configuration path.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `IseConfigurationLoader` | `configure-ise` | `cli::instructions`, `cli::migration`, `cli::lint::ise_config`, `cli::check`, `cli::archive`, `ise::*` | `IseConfig` and `IseConfigDocument` in `src/config/ise.rs`, with `assets/ise.yaml.tmpl` as the scaffold | A second configuration authority appears, the loader gains a write responsibility, or the guidance schema needs versioning |
| `InstructionGuidanceRenderer` | `obtain-effective-guidance`, `create-change` | `cli::instructions` text path and `--json` path for `design`, `ise`, and `steps` | `with_configured_guidance` and `configured_guidance_section` in `src/cli/instructions.rs` | Guidance needs per-addon templates, a channel other than stdout, or extension-specific ordering |
| `IseConfigBackfill` | `upgrade-a-project` | `givn upgrade` managed preparation | `apply_managed_upgrade` in `src/cli/migration.rs`, calling `backfill_guidance` in `src/config/ise.rs` | The backfill must rewrite existing keys, merge comments, or support flow-style documents |

`backfill_guidance` is a pure text function with no I/O, so it is not a second Component behind the loader and not a second configuration authority. The three Component interfaces map to three existing module responsibilities; no new module or provider is introduced.

## Data Model Changes

### `src/config/ise.rs` types

`IseConfig` gains one value field and one accessor:

```rust
pub struct IseConfig {
    keep: Vec<String>,
    e2e: Vec<String>,
    source: Vec<String>,
    guidance: IseGuidance,
}

impl IseConfig {
    /// The advisory rebuild guidance, resolved from an optional section.
    pub fn guidance(&self) -> IseGuidance;
}
```

The guidance value and its three closed enums are:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IseGuidance {
    scope: IseGuidanceScope,
    access: IseGuidanceAccess,
    outcome: IseGuidanceOutcome,
    fresh_subagent: bool,
}

impl Default for IseGuidance {
    fn default() -> Self {
        Self {
            scope: IseGuidanceScope::Component,
            access: IseGuidanceAccess::WorkingTree,
            outcome: IseGuidanceOutcome::Adopt,
            fresh_subagent: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IseGuidanceScope {
    #[default]
    Component,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IseGuidanceAccess {
    #[default]
    WorkingTree,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IseGuidanceOutcome {
    #[default]
    Adopt,
}
```

Each enum renders its configuration value: `IseGuidanceScope::as_str` returns `component` or `system`, `IseGuidanceAccess::as_str` returns `working-tree`, and `IseGuidanceOutcome::as_str` returns `adopt`. `IseGuidance::fresh_subagent` returns the boolean. A single-variant enum is intentional: an unsupported value is refused by the resolver before the enum is constructed.

The refusal variant names the field, the offending value, and the supported values:

```rust
pub enum IseConfigError {
    UnknownKey { key: String },
    RepeatedKey { key: String },
    MissingKey { key: &'static str },
    OutsideProject { path: String },
    InvalidGuidance {
        field: &'static str,
        value: String,
        supported: String,
    },
    Malformed { reason: String },
}
```

`detail()` renders, for example:

```text
'guidance.access' value 'clean-room' is not supported; supported values: working-tree
```

`Display` keeps the `givn/ise.yaml: ` prefix. The deserialization shape is:

```rust
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IseConfigDocument {
    keep: Vec<String>,
    e2e: Vec<String>,
    source: Vec<String>,
    #[serde(default)]
    guidance: Option<IseGuidanceDocument>,
}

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
}
```

`IseGuidanceDocument::resolve` maps absent fields and an absent section to `IseGuidance::default()`. It accepts `Value::String` values `component` or `system` for `scope`, `working-tree` for `access`, and `adopt` for `outcome`, and `Value::Bool` for `fresh_subagent`. Any other value, including `clean-room`, `discard`, an unknown scope, a number, a sequence, or a mapping, produces `InvalidGuidance` with the field path (`guidance.access`, `guidance.outcome`, `guidance.scope`, or `guidance.fresh_subagent`), a scalar rendering of the value (`<sequence>` and `<mapping>` for non-scalars), and the supported list. An unknown key under `guidance:` is refused by `deny_unknown_fields` and surfaces as `Malformed` naming the key. A `guidance:` value of `null` resolves to the defaults; a `guidance:` value that is a sequence or scalar is refused by the parse.

`from_content` resolves the section after the parse:

```rust
let guidance = match document.guidance {
    Some(document) => document.resolve()?,
    None => IseGuidance::default(),
};
```

The top-level scan keeps one accepted list and one required list:

```rust
const KEYS: [&str; 4] = ["keep", "e2e", SOURCE_KEY, "guidance"];
const REQUIRED_KEYS: [&str; 3] = ["keep", "e2e", SOURCE_KEY];
```

`from_content` scans with `KEYS`, then requires every entry of `REQUIRED_KEYS`, then parses. The unknown-key detail becomes `unknown key '{key}': the Ise configuration holds only keep, e2e, source, and guidance`. Nested `guidance` keys are indented in block form and have a brace depth above one in flow form, so the top-level scan never treats them as top-level keys. The module comment names the two managed writes (`cli::addons` scaffold and `cli::migration` backfill); `IseConfig` itself stays read-only.

### `assets/ise.yaml.tmpl`

The template gains this block after `source: []`, separated by one blank line:

```yaml
# guidance: advisory rebuild guidance served with `givn instructions design`,
# `givn instructions ise`, and `givn instructions steps`. It shapes the
# instructions Givn serves for a new change; it is not a runtime guarantee and
# `givn check` and `givn archive` do not enforce it.
#
# scope: "component" recommends a single-component rebuild; "system"
# recommends a whole-system rebuild.
# access: "working-tree" is the only supported access mode.
# outcome: "adopt" is the only supported outcome for feature-change guidance.
# fresh_subagent: `true` asks the rebuild to run in a fresh subagent with no
# prior implementation context; `false` omits that instruction.
guidance:
  scope: component
  access: working-tree
  outcome: adopt
  fresh_subagent: false
```

The opening file comment names `guidance:` alongside `keep:`, `e2e:`, and `source:`. The same text is the `GUIDANCE_SCAFFOLD` constant used by the backfill. A unit test asserts that `Assets::get_str("ise.yaml.tmpl")` ends with that constant, so the template and the backfill cannot drift.

### Rendered guidance in `src/cli/instructions.rs`

One renderer owns both served paths:

```rust
fn with_configured_guidance(
    content: String,
    artifact: &str,
    ise_effective: bool,
    project_root: &Path,
) -> String;

fn effective_guidance(project_root: &Path) -> IseGuidance;

fn configured_guidance_section(artifact: &str, guidance: IseGuidance) -> Option<String>;
```

`with_configured_guidance` returns `content` unchanged when `ise_effective` is false or the artifact is not `design`, `ise`, or `steps`. Otherwise it loads `IseConfig::load(project_root)`:

- `Ok(Some(config))` uses `config.guidance()`.
- `Ok(None)` uses `IseGuidance::default()` with no warning.
- `Err(error)` prints `warning: {error}; serving the built-in Ise guidance with defaults` to stderr and uses `IseGuidance::default()`.

When a section is produced, the content is `format!("{}\n\n{}", content.trim_end(), section)`. The section heading is always `## Configured Ise guidance`.

For `design` and `ise`, the exact section is:

```text
## Configured Ise guidance

- Rebuild scope: `component`
- Rebuild access: `working-tree`
- Rebuild outcome: `adopt`

This is the project's advisory guidance for the `Ise rebuild decision` of a new change. It is not a runtime guarantee: `givn check` and `givn archive` do not enforce it.
```

When `fresh_subagent` is `true`, both ids add, after the outcome bullet:

```text
- Fresh subagent rebuild guidance: `true`
```

and, after the advisory paragraph:

```text
Run the rebuild in a fresh subagent with no prior implementation context, so the rebuild relies on the frozen Specification and tests.
```

When `fresh_subagent` is `false`, neither id adds the bullet or the paragraph. For `steps`, the section is produced only when `fresh_subagent` is `true`, and it carries the fresh-subagent bullet and paragraph without the three rebuild-axis bullets:

```text
## Configured Ise guidance

- Fresh subagent rebuild guidance: `true`

Run the rebuild in a fresh subagent with no prior implementation context, so the rebuild relies on the frozen Specification and tests.
```

The `steps` artifact receives no section when `fresh_subagent` is `false`. The section is appended after the built-in instruction, the conditional rendering, and the project extension. Both `run_artifact` branches (the policy branch that serves `ise` and the artifact branch that serves `design` and `steps`) call the same function before they choose between `println!` and the JSON object. The text path prints the same `content`; the JSON path places the same `content` in `instruction`, and `id`, `generates`, `requires`, and `skill_to_load` keep their current values.

### `backfill_guidance` and its upgrade integration

The exact signature is:

```rust
pub fn backfill_guidance(existing: &str) -> Option<String>;
```

The behavior is:

- `None` when the document's first meaningful line starts a top-level flow mapping (`{`), because appending a block key after a flow mapping would produce invalid YAML.
- `None` when `scan_top_level_keys(existing)` refuses the document, when any of `keep`, `e2e`, and `source` is absent, or when `guidance` is already present. The file is left untouched and reported as project-owned.
- `Some(backfilled)` otherwise, where:

```rust
Some(format!(
    "{}\n\n{GUIDANCE_SCAFFOLD}",
    existing.trim_end_matches(|character| character == '\n' || character == '\r')
))
```

Only the final newline run is normalized. Every byte of the existing entries, comments, and trailing spaces is preserved, and the appended block carries its own comments. A second call sees `guidance` in the scanned keys and returns `None`.

Implementation note (small technical adjustment, 2026-12-01): the committed code uses `trim_end_matches(['\n', '\r'])` instead of the closure form above. The behavior is identical, and clippy rejects the closure form.

In `src/cli/migration.rs`, `prepare_managed_upgrade` adds the existing Ise configuration to `snapshot_paths` whenever `ise` is effective and `ise_config_path.is_file()`, before `apply_managed_upgrade` runs. The absent scaffold case already pushes the path when it does not exist. A later failure therefore restores the previous bytes through `FileSnapshot`.

`apply_managed_upgrade` keeps its existing branches and adds the backfill between the absent scaffold and the project-owned report:

1. `ise_config_absent`: write `assets/ise.yaml.tmpl`, which now includes `guidance:`, push `givn/ise.yaml (Ise configuration)` onto `UpgradeReport::completed`, and set `ise_config_written = true`.
2. Existing file: read the bytes, call `crate::config::ise::backfill_guidance(&existing)`.
   - `Some(backfilled)`: write the bytes, push `givn/ise.yaml (updated with default guidance)` onto `UpgradeReport::completed`, print `  updated  givn/ise.yaml  (default guidance backfilled)`, and set `ise_config_written = true`.
   - `None`: print `  exists   givn/ise.yaml  (project-owned; not staged)` and leave `ise_config_written` false.
3. `ise` not effective: no read and no write.

`ise_config_written` continues to feed `commit_managed_upgrade(..., ise_config_written.then_some(ise_config_path.as_path()), ...)`, so the backfilled path joins the calculated staging allowlist and the managed revision. A file that already declares `guidance:` joins neither the write set nor the staging set.

The backfill is not gated on a version bump. `cli::upgrade::run` calls `prepare_managed_upgrade` even when `source_version` equals `target_version`, so an already-current project that lacks `guidance:` performs the one-time backfill on its next upgrade. `commit_managed_upgrade` returns `None` when the staged tree has no diff, so the following upgrade produces no revision.

## Use-Case Traceability

| Use case | Rule or guarantee | Confirmed Personas | Technical decision | Capability and E2E evidence |
|---|---|---|---|---|
| `configure-ise` | The Ise configuration holds `keep:`, `e2e:`, and `source:`. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `guidance` becomes an optional fourth top-level key; the three path keys stay required; `givn/config.yaml` is unchanged. | `ise-config`; "The declared entries are read by the project-health pass" |
| `configure-ise` | The schema is strict: an unknown, repeated, or omitted key, an absent `source:` list, and an entry outside the project are refused by name. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `scan_top_level_keys` accepts four keys and requires three; `IseGuidanceDocument` denies unknown fields; `InvalidGuidance` names the field, value, and supported values. | `ise-config`; External Boundary Cases |
| `configure-ise` | Minimal guarantee: a refused Ise configuration leaves the previous file byte-for-byte unchanged and exposes no partial entry set. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | The loader stays read-only and refuses before path normalization; `backfill_guidance` refuses to append to a document that does not scan. | `ise-config`; the byte-equality assertions in the refusal outline |
| `configure-ise` | One Ise configuration feeds every reader. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `IseGuidance` is stored once on `IseConfig`; no second configuration source exists. | `ise-config` and `serve-extended-rules` |
| `obtain-effective-guidance` | Success guarantee: the caller holds the extended instruction, identical on the text and machine-readable paths. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | The guidance section is appended to `content` before the text or JSON branch. | `serve-extended-rules`; "An agent receives the extended instruction through the Givn CLI" |
| `obtain-effective-guidance` | Minimal guarantee: a request never modifies project state; a rejected configuration entry is skipped with a warning and the request serves the built-in guidance. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | An absent file uses defaults; a malformed file warns on stderr and uses defaults; no write occurs. | `serve-extended-rules`; the malformed-file boundary |
| `obtain-effective-guidance` | An addon-bound id is served only while its addon is effective. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | The section is appended only when `addons.ise` is effective; `ise` still refuses when disabled. | `serve-extended-rules`; the `ise`-disabled boundary |
| `create-change` | A change that rebuilds records one `Ise rebuild decision` with the three axes; a change that does not rebuild records no decision and no axis. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | The design guidance states the configured axes as advisory input; this change records no rebuild decision and no rebuild axis. | `ise-rebuild-decision`; "The design guidance requires one Ise rebuild decision for a rebuilding change" |
| `create-change` | The decision is the design's `Decides D` entry and adds no mandatory design field. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | The rendered section is guidance only; it adds no design field and no gate. | `ise-rebuild-decision` |
| `create-change` | A fresh-subagent rebuild relies on the frozen Specification and tests. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `fresh_subagent: true` adds the fresh-subagent bullet and paragraph to `design`, `ise`, and `steps`; `false` omits both. | `serve-extended-rules` and `ise-rebuild-decision`; the fresh-subagent scenarios |
| `upgrade-a-project` | An existing Ise configuration is project-owned: byte-for-byte, never rewritten, never staged as a modification, and reported as project-owned. | `developer--primary-user`, `givn-maintainer--owner` | Narrowed to an append-only backfill when `guidance:` is absent; a file that declares `guidance:` stays byte-for-byte and is not staged. | `apply-a-managed-upgrade`; "A clean project without migration requirements receives one managed upgrade commit" |
| `upgrade-a-project` | `givn/ise.yaml` is written only when `ise` is effective and the file is absent. | `developer--primary-user`, `givn-maintainer--owner` | Absent writes the full template with `guidance`; existing without `guidance` is backfilled; existing with `guidance` is untouched; `ise` off is not read or written. | `apply-a-managed-upgrade` |
| `upgrade-a-project` | A current project with an effective `ise` and no Ise configuration still receives the scaffold as one managed revision. | `developer--primary-user`, `givn-maintainer--owner` | The backfill is not gated on a version bump; an up-to-date project lacking `guidance:` performs it once. | `apply-a-managed-upgrade`; the repeated-upgrade scenario |
| `upgrade-a-project` | A repeated upgrade on an unchanged project produces no diff and no revision. | `developer--primary-user`, `givn-maintainer--owner` | `backfill_guidance` returns `None` when `guidance` is present; only a written file joins the staging allowlist. | `apply-a-managed-upgrade` |
| `initialize-project` | The first effective enable materializes `givn/ise.yaml` from its documented shape when absent and preserves an existing file byte-for-byte. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | `assets/ise.yaml.tmpl` gains the `guidance:` block with defaults and comments; the scaffold path is unchanged. | `enable-optional-addons`; "Consumer enables the outline addon and it is listed as enabled" |
| `initialize-project` | A repeated enable changes nothing. | `developer--primary-user`, `agent--technical-role`, `givn-maintainer--owner` | The scaffold is written only when the file is absent; an existing file, including one without `guidance`, is preserved. | `enable-optional-addons` |

Across the five use cases the confirmed Personas are `developer--primary-user`, `agent--technical-role`, and `givn-maintainer--owner`; `upgrade-a-project` confirms the first and third. The `configure-ise` rule quoted above is extended by the optional key, and the `upgrade-a-project` preserve rule is narrowed to the append-only backfill condition when the section is absent. No other use-case guarantee changes.

## Visual Design Contract

- Interface: terminal
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The visible surface is CLI text output and its JSON equivalent. The scenarios drive the real `givn` binary. No browser screen is rendered and no screenshot baseline applies; terminal scenarios capture a transcript instead.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `ise-config` | `tests/steps/ise_config_steps.rs` | same file |
| `ise-rebuild-decision` | `tests/steps/change_strategy_steps.rs` | same file |
| `serve-extended-rules` | `tests/steps/serve_extended_rules_steps.rs` | same file |
| `apply-a-managed-upgrade` | `tests/steps/run_upgrade_steps.rs` | same file |
| `enable-optional-addons` | `tests/steps/enable_optional_addons_ise_steps.rs` | same file |

Each delta feature extends the permanent file for its capability. No delta step copy is introduced, so no new permanent merge target is needed beyond these five files. The integrity hook resolves every delta phrase against them.

Test runner commands:

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/configure-ise-rebuild-guidance/specs cargo nextest run --locked --test features_runner -- '<usecase>/<capability>.feature::<title>'
```

The runner treats the unit as `<feature path>::<scenario title>` and runs it with an exact name predicate.

Versions verified from files on 2026-12-01: Rust 1.97.1 (`rust-toolchain.toml`), cucumber 0.23.0 and gherkin 0.16.0 (`Cargo.toml` / `Cargo.lock`), and serde_yaml_ng 0.10.0 (`Cargo.lock`, an existing production dependency with no version change).

## Strict Mode

Strict mode is unchanged. `tests/features_runner.rs` calls `.fail_on_skipped()` on the Cucumber builder, both for the normal `GivnWorld::cucumber()` builder and the single-scenario `nextest_run` builder, then exits 1 when `stats.failed > 0 || stats.skipped > 0`. An undefined, ambiguous, or pending step therefore fails the run instead of passing or skipping.

`e2e/tests/e2e_runner.rs` enforces the same rule for the `@e2e` level: `.fail_on_skipped()` plus an exit of 1 when `stats.failed > 0 || stats.skipped > 0 || stats.total() == 0`. The delta scenarios carry `@wip` until their bindings exist.

## E2E Smoke Test Infrastructure

`./run-tests.sh --e2e` runs the `e2e/Cargo.toml` `e2e_runner` binary with the `@e2e` filter. No new `@e2e` scenario is added: all five touched capabilities keep their canonical `@e2e` scenario, and this change adds config and guidance variants only. The E2E package links no production crate and drives the built `givn` binary through `common::run_givn`, which spawns a real subprocess in a temporary project.

E2E step definitions stay in the existing per-capability files: `e2e/tests/steps/ise_config_e2e_steps.rs`, `e2e/tests/steps/change_strategy_e2e_steps.rs`, `e2e/tests/steps/serve_extended_rules_steps.rs`, `e2e/tests/steps/run_upgrade_steps.rs`, and `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs`. The new regular scenarios assert the distinct invariants (default resolution, refusal messages, backfill idempotence, and the fresh-subagent condition) without a second smoke per action. No browser driver, server, port, database, container, or external service is required.

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| `guidance.access` | `clean-room` | Refused as `InvalidGuidance`; the message names `guidance.access`, `clean-room`, and `working-tree`. `givn lint` exits non-zero and the file bytes are unchanged. |
| `guidance.outcome` | `discard` | Refused as `InvalidGuidance`; the message names `guidance.outcome`, `discard`, and `adopt`. |
| `guidance.scope` | An unknown value such as `module` | Refused as `InvalidGuidance`; the message names `guidance.scope`, `module`, and `component, system`. |
| `guidance` keys | An unknown key such as `mode` | Refused by `deny_unknown_fields`; the parse error surfaces as `Malformed` and names the key and the four accepted keys. |
| `guidance.fresh_subagent` | A non-boolean such as `yes` or `maybe` | Refused as `InvalidGuidance`; the message names `guidance.fresh_subagent` and `true, false`. |
| `guidance` section absent | No top-level `guidance:` key | Accepted; `scope` resolves to `component`, `access` to `working-tree`, `outcome` to `adopt`, and `fresh_subagent` to `false`. No warning and no write. |
| Malformed Ise configuration during `givn instructions` | Invalid YAML or an invalid `guidance` value while `addons.ise` is effective | A stderr warning names the file and the reason; stdout and `--json` carry the same default guidance; the command exits 0 and writes nothing. |
| Existing Ise configuration during `givn upgrade` | Block-style file with `keep`, `e2e`, and `source` but no `guidance:` | The default block and its comments are appended once, the existing bytes stay intact, the path is staged, and the report says updated with default guidance. |
| Existing Ise configuration during `givn upgrade` | File already declares `guidance:` | Byte-for-byte; not staged; reported as project-owned; no second diff and no second revision. |
| Existing Ise configuration during `givn upgrade` | Top-level flow mapping without `guidance:` | `backfill_guidance` returns `None`; the file is not rewritten and is reported as project-owned; implicit defaults apply. |
| Existing Ise configuration during `givn upgrade` | Unknown or duplicated top-level key, or a missing required key | `backfill_guidance` returns `None`; the file is not modified; `givn lint` reports the refusal. |
| `ise` disabled with a malformed Ise configuration | `givn/ise.yaml` present while `addons.ise` is false | No reader reads it: `givn instructions` adds no section, lint, check, archive, and `ise` skip the file, and upgrade neither reads nor writes it. |

Sensitivity checks: the tests must distinguish the configured value from the default (a configured `system` must not render `component`), the optional fourth key from the three required keys, a present `guidance` key from an absent one, the append path from the untouched path, and the `ise`-effective path from the `ise`-disabled path. A test that only exercises the default file cannot distinguish a hard-coded renderer from a configured one.

## Local Runnability

The change runs offline as a single CLI binary. There are no services, databases, queues, digital twins, or external interfaces. The local run command is:

```text
cargo run -- instructions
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
| E2E runner | `./run-tests.sh --e2e` | The built `givn` binary through `GIVN_BIN`; `e2e_runner` is the plain test harness | `target/llvm-cov-target` | `merge-coverages.sh` | `cli::migration::apply_managed_upgrade` backfill branch through a real `givn upgrade` |
| Ready fixture | `run-tests.sh` before the suite | `ready_fixture` | same profile set, discarded | n/a | fixture startup only |

Measured population: production source under `src/`. Excluded: tests, `e2e/`, generated guidance, and embedded templates. The population is declared before the first run and does not change to meet a threshold.

## Interaction Coverage Matrix

| Inventory entry | `@e2e` scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `ise-config`: declare `keep:`, `e2e:`, and the replaceable `source:` entries (refusal variants included) | The declared entries are read by the project-health pass | CLI | `e2e/tests/steps/ise_config_e2e_steps.rs` sets the fixture; the generic command step in `e2e/tests/steps/mod.rs` runs the built `givn` through `common::run_givn(&env, &["lint"])` |
| `ise-rebuild-decision`: read the design guidance for a rebuilding change | The design guidance requires one Ise rebuild decision for a rebuilding change | CLI | `e2e/tests/steps/change_strategy_e2e_steps.rs` calls `serve_extended_rules_steps::request_change_guidance(env, "design")`, which runs `givn instructions design --change <id>` through `common::run_givn` |
| `serve-extended-rules`: request effective instructions by id | An agent receives the extended instruction through the Givn CLI | CLI | `e2e/tests/steps/serve_extended_rules_steps.rs` runs `common::run_givn(env, &["instructions", id, ...])` and compares the text and `--json` content |
| `apply-a-managed-upgrade`: run a managed upgrade | A clean project without migration requirements receives one managed upgrade commit | CLI | `e2e/tests/steps/run_upgrade_steps.rs` runs `common::run_givn(env, &["upgrade"])` and inspects the published revision |
| `apply-a-managed-upgrade`: request project-state instructions with an unfinished 1.0 transition | Instructions surface an unfinished 1.0 transition | CLI | The generic command step in `e2e/tests/steps/mod.rs` runs `givn instructions` through `common::run_givn`; `e2e/tests/steps/run_upgrade_steps.rs` asserts the transition advisory |
| `apply-a-managed-upgrade`: invoke a retired engine command | A consumer invoking a retired engine command is told it does not exist | CLI | `e2e/tests/steps/release_0_3_0_steps.rs` runs `givn spec index` through `common::run_givn` |
| `apply-a-managed-upgrade`: invoke the retired history rewrite command | A consumer invoking the retired history rewrite command is told it does not exist | CLI | `e2e/tests/steps/release_0_3_0_steps.rs` runs `givn rewrite-history` through `common::run_givn` |
| `apply-a-managed-upgrade`: archive a maintenance migration | A completed maintenance migration can be archived without a product specification | CLI | `e2e/tests/steps/release_0_3_0_e2e_steps.rs` runs `common::run_givn(env, &["archive", "--change", id])` |
| `enable-optional-addons`: enable an optional addon (the Ise-configuration scaffold is a variant) | Consumer enables the outline addon and it is listed as enabled | CLI | The generic backticked-command step in `e2e/tests/steps/mod.rs` runs `givn addons enable outline` through `common::run_givn`; `e2e/tests/steps/default_all_addons_steps.rs` runs `givn addons list` |
| `enable-optional-addons`: disable an optional addon | A consumer disables another addon while ise stays enabled | CLI | The generic command step in `e2e/tests/steps/mod.rs` runs `givn addons disable outline` through `common::run_givn`; `e2e/tests/steps/enable_optional_addons_ise_steps.rs` asserts the addon posture |
| `enable-optional-addons`: list the registered addons | A consumer lists addons and each declared default is reported | CLI | `e2e/tests/steps/default_all_addons_steps.rs` runs `common::run_givn(env, &["addons", "list"])` |
| `enable-optional-addons`: list addons with their materialized files | Consumer lists addons and sees each addon's materialized files reported | CLI | `e2e/tests/steps/addon_artifact_report_e2e_steps.rs` runs `common::run_givn(env, &["addons", "list"])` |

Every row names a real CLI subprocess. The new delta scenarios are variants of these actions, so the inventory and the `@e2e` set stay unchanged.
