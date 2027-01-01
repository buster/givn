# Design: rename-knowledge-addon-to-kokomo

## Overview

One addon gets the product's own name. The addon id `knowledge` becomes
`kokomo`; every surface that names the addon id moves with it:

| Surface | Before | After |
|---|---|---|
| Config key | `addons.knowledge` | `addons.kokomo` |
| Registry entry | `KNOWN_ADDONS` id `"knowledge"` | id `"kokomo"`, same declared default `false` |
| CLI command | `givn knowledge check\|status` | `givn kokomo check\|status`, absent from the command tree while the addon is disabled |
| Instruction | `givn instructions knowledge` | `givn instructions kokomo` |
| Skill | `givn-knowledge` | `givn-kokomo` (installed by the addon, `givn-knowledge` retired) |
| Template conditionals | `{{#if addons.knowledge}}` | `{{#if addons.kokomo}}` (42 sites, 17 files) |
| Coverage gate | `knowledge addon is disabled` | `kokomo addon is disabled` |

Three names deliberately keep the word `knowledge`: the `knowledge/` vault
directory and its contract documents, the `givn coverage --knowledge <ID>`
flag, and the `knowledge` object key of the coverage JSON report. The rename
leaves `knowledge` meaning the vault.

The addon's behavior moves behind one module boundary, `src/kokomo/`, so a
later extraction of a standalone Kokomo binary removes no core Givn behavior.

```mermaid
flowchart LR
    REG["config::addons::KNOWN_ADDONS<br/>id = kokomo"] --> MAN["config::manifest::Addons<br/>pub kokomo: bool"]
    REG --> LOCK["config::lock<br/>opt-in list"]
    MAN --> TREE["main::command_tree<br/>without_subcommand(kokomo)"]
    TREE --> CMD["Commands::Kokomo<br/>check | status"]
    CMD --> MOD["src/kokomo/ (facade)"]
    MOD --> CHECK["kokomo::check"]
    MOD --> FLOW["kokomo::flow"]
    MOD --> VAULT["kokomo::vault"]
    CHECK --> CORE["cli::check, cli::archive, cli::new,<br/>cli::lint, visual::review"]
    FLOW --> CORE2["cli::status, cli::instructions"]
    VAULT --> ADD["cli::addons, cli::addon_report"]
    MAN --> REN["skills::render + skills::targets<br/>givn-kokomo, retire givn-knowledge"]
    MAN --> COV["coverage::knowledge<br/>addons.kokomo gate"]
```

## Visual Design Contract

- Visual change: none
- Visual change reason: no rendered screen changes; the change renames an addon identifier in configuration keys, CLI text output, and generated Markdown guidance, and introduces no HTML, CSS, or JavaScript surface.

## Use-Case Traceability

> Owning use-case IDs: `initialize-project` (`enable-optional-addons`,
> `initialize-a-project`), `govern-knowledge-base` (`check-knowledge-base`,
> `derive-discovery-flow`), `measure-scenario-coverage`, `verify-change`
> (`check-specification-health`, `visual-review-gate`), and the `fragments`
> support fragment (`instruction-integrity`)
> Ideation source: none
> Confirmed Persona IDs: none (the change renames a configuration key and CLI
> identifiers; it introduces no rendered interface)

| Use-case contract element | Technical decision | Capability / scenario evidence |
|---|---|---|
| `enable-optional-addons` rule: each addon declares its default; the two Opt-in addons are named in `givn addons list` | `KNOWN_ADDONS` entry id `"kokomo"` with `default_enabled: false` (`src/config/addons.rs:92-100`); `Addons::NAMES` (`src/config/manifest.rs:313-323`) swaps `"knowledge"` for `"kokomo"` | "Enabling the kokomo addon scaffolds the refined vault without a use-case index"; "givn init --no-addons writes an explicit false for every addon including ise" |
| `enable-optional-addons` guarantee: a retired addon key is refused before any write and names its replacement | `Addons::RETIRED` (`src/config/manifest.rs:330-334`) gains `("knowledge", "kokomo")`; the existing refusal in `src/config/overlay.rs:105-134` and `src/cli/addons.rs:617-641` prints it with no alias | "The retired knowledge addon key is refused with the kokomo replacement" |
| `initialize-project` rule: a fresh `givn init` writes no key for the opt-in addons | `assets/default-manifest.yaml:69` and `givn/config.yaml:231` rename the key; `assets/config.yaml.tmpl:202-205` documents it | @e2e "Consumer selects agent targets during interactive init" |
| `check-knowledge-base` main flow: the vault check command validates the vault and reports its record count | `src/cli/knowledge.rs` moves to `src/kokomo/check.rs`; `Commands::Kokomo` + `KokomoCommands` replace `Commands::Knowledge` (`src/main.rs:106-110,467-481,685-694`) | "A valid knowledge vault reports a clean check" and the 20 non-@e2e findings scenarios |
| `check-knowledge-base` rule: the `kokomo` command offers `check` and `status` while the addon is effective and is absent from the command tree while it is disabled | `command_tree()` (`src/main.rs:612-628`) applies `without_subcommand` for `"ise"` and `"kokomo"` independently; `KokomoCommands` declares no `sync` subcommand | "The kokomo command is hidden while the kokomo addon is disabled"; "The removed kokomo sync subcommand is refused" |
| `derive-discovery-flow` main flow: discovery progress is derived from the vault | `src/cli/knowledge_flow.rs` moves to `src/kokomo/flow.rs`; the derivation and `render_text` output stay byte-identical | "Discovery status reports step progress and next story from the knowledge vault"; "Instructions in knowledge mode guide to the earliest incomplete discovery step" |
| `derive-discovery-flow` rule: no `kokomo/state` directory exists | `scaffold_vault` in `src/kokomo/vault.rs` creates only `knowledge/` collections and templates | "Enabling the kokomo addon does not create a kokomo state directory" |
| `measure-scenario-coverage` rule: `--knowledge` requires the addon before touching `knowledge/` | `src/coverage/knowledge.rs:426-431` gates on `manifest.addons.kokomo` and bails `kokomo addon is disabled: run \`givn addons enable kokomo\` …` | "A knowledge selector is refused when the kokomo addon is disabled" and the 14 other `measure-scenario-coverage` scenarios whose precondition enables `kokomo` |
| `instruction-integrity` guarantee: with the addon enabled the targets hold the addon skill and the Kokomo discovery skills and no ideation skill; with it disabled the ideation set is restored | `resolved_skill_names` (`src/skills/targets.rs:339-355`) and `reconcile_addon_artifacts` (`:396-438`) read `manifest.addons.kokomo`; `default_skill_names` (`src/skills/render.rs:143-161`) lists `givn-kokomo`; `RETIRED_MANAGED_SKILLS` (`src/skills/targets.rs:527`) gains `givn-knowledge` | "Disabling the kokomo addon restores the ideation skill set"; "Knowledge mode serves and installs only Kokomo discovery guidance"; "Ideation mode serves and installs only the legacy ideation guidance" |
| `check-specification-health` rule: persona gates resolve `knowledge/personas/PER-*.md` in knowledge mode | `knowledge_persona_ids` stays as the resolver but is reached through `crate::kokomo::persona_ids` (`src/cli/lint/hygiene.rs:134-137`) | "A knowledge-mode persona reference resolves a shared persona record"; "A knowledge-mode persona reference ignores an ideation persona file" |
| `visual-review-gate` rule: a visual review resolves the shared persona disposition | same resolver through `crate::kokomo::persona_ids` (`src/visual/review.rs:465-468`) | "A knowledge-mode visual review resolves a shared persona disposition"; "A knowledge-mode visual review rejects a persona missing from the knowledge vault" |
| Interaction inventory: `check-knowledge-base` / validate the shared knowledge vault (`givn/specs/govern-knowledge-base/usecase.md`) | built `givn` binary invoked with `kokomo check` | @e2e "A valid knowledge vault reports a clean check" |
| Interaction inventory: `derive-discovery-flow` / inspect Kokomo discovery progress (`givn/specs/govern-knowledge-base/usecase.md`) | built `givn` binary invoked with `kokomo status` | @e2e "Discovery status reports step progress and next story from the knowledge vault" |
| Persona impact: none confirmed | CLI text output and configuration keys only; no rendered interface, so no Persona review gate applies | `Visual change: none`; the @e2e interactive-init scenario captures the terminal transcript |

## Technology Decisions

No new language, runtime, library, dependency, or Cargo feature. The move
`src/cli/knowledge.rs` → `src/kokomo/check.rs` and
`src/cli/knowledge_flow.rs` → `src/kokomo/flow.rs` is a
`git mv` plus one `mod` declaration in `src/lib.rs`; no code inside the two
files changes behavior.

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain and crate dependencies | unchanged from this checkout's `rust-toolchain.toml` and `Cargo.lock` | no new version-bearing choice; no dependency added |
| cucumber-rs runners | locked in `Cargo.lock` (component runner) and `e2e/Cargo.lock` (e2e package); unchanged | existing runners, no version change |
| `vaultdb-core` | locked in `Cargo.lock` (`src/coverage/knowledge.rs`); unchanged | the coverage resolver keeps its existing reader |

Decisions:

- **The `src/kokomo/` module is declared in the library crate only.**
  `src/lib.rs:19` already exposes `pub mod ise;`; `pub mod kokomo;` is added
  beside it. `src/main.rs` reaches it as `givn::kokomo` (it already imports
  `use givn::{cli, history};` at `src/main.rs:1`), so no `src/cli/kokomo.rs`
  adapter is added and the dispatch keeps its current shape: the two entry
  points own their exit code the way `cli::knowledge::run_check` does today.

- **`src/kokomo/mod.rs` is the whole public surface; consumers never import
  `kokomo::check` or `kokomo::flow` directly.** The façade is:

  | Facade item | Origin | Callers |
  |---|---|---|
  | `kokomo::check(json) -> Result<i32>` | `cli::knowledge::run_check` (`src/cli/knowledge.rs:279`) | `src/main.rs:687` |
  | `kokomo::status(json) -> Result<()>` | `cli::knowledge_flow::run_status` (`src/cli/knowledge_flow.rs:475`) | `src/main.rs:693` |
  | `kokomo::validate_vault(root, change) -> Result<()>` | `cli::knowledge::verify_project` (`:320`) | `src/cli/check.rs:34`, `src/cli/archive.rs:148,430`, `src/cli/new.rs:28` |
  | `kokomo::persona_ids(root) -> Vec<String>` | `cli::knowledge::knowledge_persona_ids` (`:2211`) | `src/cli/lint/hygiene.rs:137`, `src/visual/review.rs:468` |
  | `kokomo::discovery_state(root) -> DiscoveryState` | `DiscoveryState::from_vault` + `all_pending` fallback (`src/cli/knowledge_flow.rs:107,326`) | `src/cli/instructions.rs:697`, `src/cli/status.rs:25` |
  | `kokomo::scaffold_vault() -> Result<()>` | `cli::addons::scaffold_kokomo` at `src/cli/addons.rs:317` + `scaffold_knowledge_dirs` at `:326` | `src/cli/addons.rs:187` |
  | `kokomo::refresh_contract_assets(root) -> Result<()>` | `cli::addons::refresh_knowledge_contract_assets` (`src/cli/addons.rs:272`) | `src/skills/targets.rs:463` |
  | `kokomo::sync_suite(root) -> Result<()>` | `cli::addons::refresh_kokomo_assets` (`src/cli/addons.rs:249`) | `src/skills/targets.rs:462`, `kokomo::scaffold_vault` |
  | `kokomo::{KNOWLEDGE_FOLDERS, KNOWLEDGE_TEMPLATES, DiscoveryState, DiscoveryStep, DraftRecord, StepStatus}` | re-exported unchanged | `src/cli/addons.rs:302,328,333`, `src/cli/instructions.rs:1,2218`, `src/cli/status.rs:1,566` |

  `check.rs` keeps `pub(crate)` for the helpers `flow.rs` imports at
  `src/cli/knowledge_flow.rs:9` (`collect_markdown`, `linked_ids`,
  `parse_frontmatter`, `single_wikilink_id`, `string_field`); they become
  `pub(super)`. Nothing else gains visibility.

- **`src/kokomo/vault.rs` owns the vault scaffold.** The four functions
  (`src/cli/addons.rs:244-346`) move out of `cli::addons` unchanged except the
  embedded asset prefix
  (`addons/knowledge/…` → `addons/kokomo/…`). `cli::addons::materialize`
  keeps its registry-driven dispatch and only changes the two asset strings it
  passes to `scaffold_document_at` (`src/cli/addons.rs:226-240`).

- **`cli::addon_report::observe_knowledge` stays in the report.**
  `observe_knowledge` (`src/cli/addon_report.rs:148-176`) consumes the
  report-private `Observed` enum, so moving it into `src/kokomo/` would pull a
  report type across the boundary. Only the id comparison at
  `src/cli/addon_report.rs:70` changes to `"kokomo"`.

- **`skills::targets::sync_kokomo_skills` stays in the agent-integration
  module.** Copying skills into `.opencode`, `.claude`, `.agents`, `.omp`, and
  `.maki` is Givn's agent integration (ADR-013), not Kokomo's domain; it keeps
  calling `crate::kokomo::*` for the suite and contract refresh.

- **`command_tree` gains a second `without_subcommand` call.** The existing
  early return at `src/main.rs:624-626` becomes two independent gates:

  ```rust
  let command = Cli::command();
  let Ok(manifest) = givn::config::overlay::load_effective() else {
      return command;
  };
  let command = if manifest.addons.ise {
      command
  } else {
      without_subcommand(command, "ise")
  };
  if manifest.addons.kokomo {
      command
  } else {
      without_subcommand(command, "kokomo")
  }
  ```

  `without_subcommand` (`src/main.rs:636-653`) reconstructs the root from its
  own metadata, so applying it twice removes exactly the two disabled names and
  leaves every other subcommand intact. `givn kokomo sync` is not a variant of
  `KokomoCommands`, so it fails as `unrecognized subcommand 'sync'` on stderr
  with a non-zero exit while the addon is enabled.

- **The in-function addon guard stays as defence in depth.** `run_status`
  (`src/cli/knowledge_flow.rs:478-480`) and the `knowledge/ not found` messages
  (`src/cli/knowledge.rs:284,321`) are unreachable from the CLI once the
  command is hidden, but they still guard a library caller. The wording changes
  to `kokomo addon is disabled` and `run \`givn addons enable kokomo\` first`.
  The delta specs observe no message here; no classic test is added.

- **`givn-knowledge` retires through the existing reconciliation.**
  `RETIRED_MANAGED_SKILLS` (`src/skills/targets.rs:527`) gains
  `"givn-knowledge"` and `retired_skill_replacement` (`:530-536`) gains
  `"givn-knowledge" => "givn-kokomo"`. `is_generated_skill` (`:544-552`) already
  recognizes the old content (frontmatter `name: givn-knowledge` plus the
  `givn instructions knowledge` direction in `assets/skills/givn-knowledge/SKILL.md.tmpl:11`),
  so a generated copy is deleted from every selected target on the next
  `givn skills sync` and a project-authored override is preserved with a
  manual-transition line naming `givn-kokomo`.

- **The asset directory moves with the id.** `assets/addons/knowledge/` becomes
  `assets/addons/kokomo/` (schema, conventions, nine templates). The embedded
  path strings in `src/cli/addons.rs:230,237,284,303,338` and in the
  `src/kokomo/vault.rs` copies follow. `assets/instructions/knowledge.md`
  becomes `assets/instructions/kokomo.md` and its heading becomes
  `# Instruction: kokomo`; `assets/skills/givn-knowledge/SKILL.md.tmpl` becomes
  `assets/skills/givn-kokomo/SKILL.md.tmpl` with `name: givn-kokomo`.

- **No alias, no conversion.** `Addons::RETIRED` entries are refused, never
  read as configuration. `givn instructions knowledge` is not an addon-bound id
  after the rename, so it fails as an unknown artifact whose refusal lists the
  known ids (`src/cli/instructions.rs:208-217`), which is what the delta
  scenarios expect.

- **Classic unit tests in `src/`.** Only existing unit tests are updated (see
  *Existing tests and fixtures updated*); no new classic test is planned,
  because every renamed behavior in this change is observable through the CLI.

## Decisions

- **Proposal open questions: none.** No `D<n>` exists to resolve or carry.
- **Ise rebuild decision: not recorded.** `guidance.default_rebuild` is false
  in `givn/ise.yaml`, and this change records no rebuild: it renames an addon
  id, moves two files between modules, and changes no behavior. No rebuild
  axis lines are declared.
- **Ise `source:` maintenance: no change.** The moved files
  (`src/cli/knowledge.rs`, `src/cli/knowledge_flow.rs` →
  `src/kokomo/{check,flow,vault}.rs`) and the updated step files sit under the
  existing `source:` entries `src/**` and `tests/**`; no new replaceable root
  is added, moved, or revealed.
- **Carried decision: the coverage JSON report keeps its `knowledge` key.**
  Default: the JSON key stays `knowledge` (the proposal keeps it out of scope).
  Trigger that forces the answer: a consumer asks for the report key to follow
  the addon name. Switching is cheap: one field name in
  `src/coverage/knowledge.rs` plus its documentation. Owner: the maintainer of
  the coverage report.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| enable-optional-addons (component) | `tests/steps/enable_optional_addons_ise_steps.rs` | permanent home (no delta step copy) |
| enable-optional-addons (retired key refusal, component) | `tests/steps/addon_artifact_report_steps.rs` | permanent home (no delta step copy) |
| initialize-a-project (@e2e) | `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs` | permanent home (no delta step copy) |
| check-knowledge-base (component, `givn kokomo check`) | `tests/steps/knowledge_vault_steps.rs` | permanent home (no delta step copy) |
| check-knowledge-base (@e2e) | `e2e/tests/steps/knowledge_vault_e2e_steps.rs` | permanent home (no delta step copy) |
| derive-discovery-flow (component, `givn kokomo status`) | `tests/steps/knowledge_vault_steps.rs` | permanent home (no delta step copy) |
| derive-discovery-flow (@e2e) | `e2e/tests/steps/knowledge_vault_e2e_steps.rs` | permanent home (no delta step copy) |
| instruction-integrity (component) | `tests/steps/knowledge_ideation_isolation_steps.rs` | permanent home (no delta step copy) |
| check-specification-health (component) | `tests/steps/knowledge_vault_steps.rs` | permanent home (no delta step copy) |
| visual-review-gate (component) | `tests/steps/knowledge_vault_steps.rs` | permanent home (no delta step copy) |
| measure-scenario-coverage (component) | `tests/steps/scenario_coverage_steps.rs` | permanent home (no delta step copy) |

No delta step file is created: every phrase this change needs already has a
durable binding in a permanent step file, and the renamed phrases are edits to
those bindings.

Test runner command (from `verify.command` in `givn/commands.yaml`):

```
./run-tests.sh --non-e2e
```

E2E runner command (from `verify.e2e_command` in `givn/commands.yaml`):

```
./run-tests.sh --e2e
```

Single-scenario run command (component, delta corpus):

```
GIVN_FEATURES=givn/changes/rename-knowledge-addon-to-kokomo/specs \
  cargo test --test features_runner -- --name "<scenario title>"
```

Single-scenario run command (@e2e, delta corpus):

```
GIVN_FEATURES=givn/changes/rename-knowledge-addon-to-kokomo/specs \
  GIVN_CUCUMBER_TAGS='@e2e and @check-knowledge-base' ./run-tests.sh --e2e
```

### Step binding plan

Component scenarios (`tests/steps/`):

- Reused unchanged: `Given a project root with givn/ initialised`
  (`tests/steps/mod.rs:341`); `Given a project root without a givn/ directory`;
  `Given an initialized project`; `When the user runs \`givn ...\``
  (`tests/steps/mod.rs:632`); `Then the command exits 0` (`:686`);
  `Then the file "..." exists` / `does not exist` (`:1101-1123`);
  `Then the directory "..." does not exist` (`:1123`);
  `Then stdout contains "..."` / `stdout does not contain "..."` (`:1192`);
  `Then stderr contains "..."` (`:859`);
  `Given(regex) givn addon "([^"]+)" is "([^"]+)"` (`:1136`);
  `Given an initialized project with scaffolding materialized`
  (`tests/steps/addon_artifact_report_steps.rs:23`);
  `Given(regex) the givn config contains the retired key "([^"]+)"` (`:248`);
  `Then(regex) stderr names "([^"]+)" as retired` (`:168`);
  `Then(regex) stderr names "([^"]+)" as the replacement` (`:176`);
  `Then(regex) the active addon settings disable exactly "([^"]+)"`
  (`tests/steps/enable_optional_addons_ise_steps.rs:102`).
- Edited in `tests/steps/knowledge_vault_steps.rs`:
  - `:103` `#[given("a knowledge-enabled project with a valid knowledge vault")]`
    → `#[given("a kokomo-enabled project with a valid knowledge vault")]`;
    the body's `run_givn(&env, &["addons", "enable", "knowledge"])` and its
    assertion message become `kokomo`.
  - `:116`
    `#[given("the project has a valid knowledge vault with the knowledge addon enabled")]`
    → `#[given("the project has a valid knowledge vault with the kokomo addon enabled")]`;
    body `addons enable kokomo`.
  - `:165` `a shared knowledge persona record "..." exists` is unchanged (it
    writes `knowledge/personas/<id>.md`, which keeps its path);
    `write_valid_knowledge_vault` (`:11`) is unchanged.
- Edited in `tests/steps/knowledge_ideation_isolation_steps.rs`:
  - `:97` `Given a Givn project with the kokomo addon enabled and every agent
    target selected` — body `run_checked(&env, &["addons", "enable", "kokomo"])`.
  - `:105` `Given a Givn project with the kokomo addon disabled and every agent
    target selected` — unchanged body.
  - `:113` `Then every selected target holds the kokomo skill and every Kokomo
    discovery skill` — body asserts `givn-kokomo` plus `KOKOMO_SKILLS`.
  - `:132` `Then no selected target holds the kokomo skill or any Kokomo
    discovery skill` — body asserts absence of `givn-kokomo` plus
    `KOKOMO_SKILLS`.
  - `:141` `the knowledge-mode served instructions contain no ideation
    guidance` — the id list at `:154` swaps `"knowledge"` for `"kokomo"`.
  - `:174` `the knowledge-mode served instructions carry the Kokomo discovery
    requirements` — the needle pair at `:193` becomes
    `("kokomo", vec!["givn kokomo check"])`, and the forbidden-history list at
    `:203-205` swaps `"knowledge"` for `"kokomo"` while keeping
    `"Run \`givn knowledge sync\`"`.
  - `:214`, `:246`, `:274`, `:348` phrases are unchanged; the `:348` body keeps
    requesting `givn instructions knowledge` and asserting
    `unknown artifact 'knowledge'`.
- Edited in `tests/steps/scenario_coverage_steps.rs`:
  - `:553` `#[given("a Givn project with script-based coverage commands and the
    knowledge addon enabled")]` → `… and the kokomo addon enabled`;
    `:557` `common::set_addon(env, "knowledge", true)` →
    `common::set_addon(env, "kokomo", true)`.
  - The pre-existing `#[given("a Givn project with script-based coverage
    commands")]` step already satisfies the new
    "A knowledge selector is refused when the kokomo addon is disabled"
    scenario; no new binding is needed.
- Edited in `tests/common/instruction_references.rs:40`
  (`ADDON_GATED_POLICY_IDS`): `("knowledge", "knowledge")` →
  `("kokomo", "kokomo")`. `shipped_instruction_ids` (`:297-311`) reads
  `assets/instructions/*.md` from disk, so the renamed asset file changes the
  id list with no code edit.

E2E scenarios (`e2e/tests/steps/`):

- `e2e/tests/steps/knowledge_vault_e2e_steps.rs:102`
  `#[given("a knowledge-enabled project with a valid knowledge vault")]` →
  `a kokomo-enabled project with a valid knowledge vault`, body
  `["addons", "enable", "kokomo"]`. The vault fixture
  (`write_valid_knowledge_vault`, `:10-100`) keeps every `knowledge/…` path.
- `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs:73`
  `the active addon settings do not name "([^"]+)"` already parameterizes the
  addon name; the delta scenario supplies `"kokomo"`.
- `e2e/tests/steps/mod.rs:56` keeps `pub mod knowledge_vault_e2e_steps;`.

### Existing tests and fixtures updated

- `src/config/addons.rs:147-172`: `ise_and_knowledge_are_the_opt_in_addons`
  becomes `ise_and_kokomo_are_the_opt_in_addons`; ids `"knowledge"` →
  `"kokomo"` at `:155`, `:160`, `:165`.
- `src/config/lock.rs:302,320,391`: `lock.addons.get("knowledge")` →
  `get("kokomo")`; the fixture configs in those tests write `kokomo: …`.
- `src/cli/addons.rs:1122-1151`:
  `knowledge_refresh_creates_missing_templates_and_contract_docs` keeps its
  name and asserts the renamed asset paths `addons/kokomo/…`; `:1182-1186`
  renders `("kokomo", true)` / `("kokomo", false)`.
- `src/skills/targets.rs:1596-1652`:
  `knowledge_addon_exclusively_selects_the_discovery_skill_family` and
  `knowledge_mode_removes_generated_ideation_skill_without_kokomo_assets` swap
  `manifest.addons.knowledge` → `manifest.addons.kokomo`,
  `"givn-knowledge"` → `"givn-kokomo"`, and the embedded config fixtures from
  `knowledge: true/false` to `kokomo: true/false`;
  `:1884-1900` asserts the `addons/kokomo/` asset path through
  `kokomo::refresh_contract_assets`.
- `src/cli/instructions.rs:2218` and `src/cli/status.rs:566` import the
  discovery types from `crate::kokomo`.

### Repository self-dogfood (part of the implementation)

This repository enables no `kokomo` addon: `givn/config.yaml:231` carries the
explicit `knowledge: false` key, which the rename turns into `kokomo: false`.
No vault exists in this checkout, so no `knowledge/` record moves. After the
batch that updates the skills, `givn skills sync` is expected to report the
retired `givn-knowledge` skill removal path for any target that still carries a
copy; this checkout tracks none, so the sync output stays silent.

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `kokomo::check` | `pub fn(bool) -> Result<i32>` in `src/kokomo/mod.rs`, delegating to `check::run_check` | `givn kokomo check [--json]`; returns the exit code |
| `kokomo::status` | `pub fn(bool) -> Result<()>` in `src/kokomo/mod.rs`, delegating to `flow::run_status` | `givn kokomo status [--json]` |
| `kokomo::validate_vault` | `pub fn(&Path, Option<&str>) -> Result<()>` in `src/kokomo/mod.rs` | The `givn check`, `givn archive`, and `givn new` vault gate |
| `kokomo::persona_ids` | `pub fn(&Path) -> Vec<String>` in `src/kokomo/mod.rs` | Persona resolution for lint hygiene and the visual review gate |
| `kokomo::discovery_state` | `pub fn(&Path) -> DiscoveryState` in `src/kokomo/mod.rs` | Knowledge-mode discovery guidance; falls back to `all_pending()` |
| `kokomo::scaffold_vault` / `kokomo::sync_suite` / `kokomo::refresh_contract_assets` | `pub fn() -> Result<()>` / `pub fn(&Path) -> Result<()>` in `src/kokomo/vault.rs` | `knowledge/` collections and templates; the `kokomo/` vendor suite; the vault contract documents |
| `without_subcommand` | existing `fn(clap::Command, &str) -> clap::Command` at `src/main.rs:636-653` | Applied twice in `command_tree` with the single change described above |
| `retired_skill_replacement` | existing `fn(&str) -> &'static str` at `src/skills/targets.rs:531-536` | Gains the `"givn-knowledge" => "givn-kokomo"` arm |

## Strict Mode (mandatory)

- Component runner (`tests/features_runner.rs`): cucumber-rs with
  `.fail_on_skipped()` (`:58`); the process exits 1 when `failed > 0 ||
  skipped > 0` (`:78-80`); undefined, ambiguous, and pending steps fail their
  scenario.
- E2E runner (`e2e/tests/e2e_runner.rs`): `.fail_on_skipped()` (`:47`); exits 1
  when `failed > 0 || skipped > 0 || total() == 0` (`:68-70`); undefined steps
  fail their scenario.
- Not-implemented stub for Rust: `unimplemented!()` or `todo!()`; step bodies
  are never empty.
- Mechanical empty-body check before each batch commit:
  `grep -rnE 'fn [a-zA-Z0-9_]+\([^)]*\)\s*\{\s*\}' tests/steps e2e/tests/steps`
  plus review of every new step body; any `{}` or bare `return` body rejects
  the batch.

## External contracts and test doubles (mandatory)

The change adds no external boundary. Two existing boundaries are touched, and
both keep their contract:

| External boundary | Contract source | Operations and fields | Domain mapping | Test-double enforcement |
|---|---|---|---|---|
| `knowledge/` vault (vaultdb format), read by the vault check and by `givn coverage --knowledge` | `assets/addons/kokomo/vaultdb-schema.yaml` (embedded schema, renamed path) and `vaultdb-core` in `Cargo.lock` | Every record frontmatter field, collection folder, and relation the schema declares; the coverage reader uses `Vault::with_root`, `load_records_with_content`, `links::extract_links`, and `LinkGraph` | A record is a vault file under `knowledge/<collection>/<ID>.md`; a relation is a wikilink in a declared relation field | Step fixtures write real markdown records into a temporary project root; the vault check reads them from disk with no fake. The rename changes no field, folder, or relation |
| `clap` command tree (the process' own argument parser) | `clap` 4 in `Cargo.lock`; `Cli::command()` is the source of truth | `without_subcommand` rebuilds the root from `get_about`, `get_long_about`, `is_subcommand_required_set`, `is_arg_required_else_help_set`, and `get_subcommands` | A removed subcommand is an absent CLI name; clap itself produces `unrecognized subcommand '<name>'` | Scenario "The kokomo command is hidden while the kokomo addon is disabled" drives the built binary and asserts the real stderr text; the existing unit test at `src/main.rs:851-862` proves `without_subcommand` removes only the named command |

Adversarial cases named for these boundaries:

| Case | Handling | Covering test |
|---|---|---|
| Malformed shape: a stale `addons.knowledge` key in `givn/config.yaml` | `config::overlay` refuses with `retired addon setting 'addons.knowledge' … rename it manually to 'addons.kokomo'` before any write; no alias is accepted | Scenario "The retired knowledge addon key is refused with the kokomo replacement" |
| Alternative coverage: a project that never enables `kokomo` | No `kokomo` key is written by a fresh `givn init`; `givn addons list` keeps reporting the addon as a declared default without materializing it | @e2e "Consumer selects agent targets during interactive init" and the permanent `enable-optional-addons` scenarios |
| Precedence: both `ise` and `kokomo` disabled | `command_tree` applies both removals in sequence, so neither name appears in help and both parse as unrecognized | Scenario "The kokomo command is hidden while the kokomo addon is disabled" (with `ise` disabled by default in the fixture) |
| Replay: a target that already carries the retired `givn-knowledge` skill | `reconcile_retired_skills` deletes a recognizable generated copy on every sync and never deletes a project-authored override | Scenario "Disabling the kokomo addon restores the ideation skill set" and the existing permanently covered retirement scenarios for `givn-explore` |
| Wrong argument: `givn kokomo sync` while the addon is enabled | `KokomoCommands` declares only `Check` and `Status`; clap refuses the unknown subcommand | Scenario "The removed kokomo sync subcommand is refused" |

## Local Runnability & Digital Twins (mandatory)

- **Local run command:** no multi-service stack exists; the product is the CLI
  binary. `cargo run -- instructions` (the `run.command` in
  `givn/commands.yaml`) starts it, and `./run-tests.sh` (or
  `./run-tests.sh --non-e2e` / `./run-tests.sh --e2e`) is the one-command local
  verification.
- **Isolated network:** not applicable and not required: every scenario runs in
  a temporary project root with the locally built binary; no network access,
  server, port, database, or container is used.
- **Digital twins per external dependency:**

| External dependency | Digital twin (fake/stub/emulator) | Runs where |
|---|---|---|
| none | none: the only external boundary is the local filesystem (`givn/config.yaml`, `knowledge/` markdown records) write-read inside the temporary project root | not applicable |

- No scenario depends on a live third-party service.
- **Anticipated interface obstacles and their fix:**
  - The `@e2e` interactive-init scenario drives a real PTY. `./run-tests.sh
    --e2e` builds `givn` and exports `GIVN_BIN`; the scenario's `@then` steps
    read `givn/config.yaml` from the temporary root, so the renamed key list is
    asserted from the file the PTY-driven process wrote, not from its output.
  - The delta spec corpus is not the default `verify.features_path`. The
    single-scenario commands above set `GIVN_FEATURES` to the change's `specs`
    directory, which is also what makes the terminal transcript land under the
    change's `evidence/visual/<scenario-slug>/`.
  - `givn --help` output is asserted to omit `"  kokomo "` (two leading spaces
    plus the name plus a trailing space), which is clap's subcommand column
    layout; the assertion must not be loosened to a bare `kokomo` substring,
    because other help text names Kokomo.

## E2E Smoke Test Infrastructure

- **Interface type:** CLI — a real subprocess invocation of the built `givn`
  binary (`GIVN_BIN`) by the standalone `e2e` package. No browser is involved:
  the capability renders no HTML/CSS/JS.
- **E2E runner command (-> `verify.e2e_command`):** `./run-tests.sh --e2e`.
  The e2e runner selects `@e2e` scenarios and excludes `@givn.removed`
  (`e2e/tests/e2e_runner.rs:150-175`); `GIVN_CUCUMBER_TAGS` narrows the run.
- **E2E step location:** `e2e/tests/steps/knowledge_vault_e2e_steps.rs`
  (`check-knowledge-base` and `derive-discovery-flow`) and
  `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs`
  (`initialize-a-project`), both registered in `e2e/tests/steps/mod.rs`.
- **Local test infrastructure:** no server, port, database, container, or
  browser. `./run-tests.sh --e2e` builds `givn` and exports `GIVN_BIN`; the
  harness creates a temporary project root, runs the binary, and for the
  interactive-init scenario drives the real terminal prompt through `script`.
- **E2E framework choice and justification:** cucumber-rs (locked in
  `e2e/Cargo.lock`) in the standalone `givn-e2e` package; it drives the real
  CLI through `GIVN_BIN`, matches the CLI interaction surface, and links no
  product crate (preflight check at `e2e/tests/e2e_runner.rs:74-110`).
- **E2E strict-mode proof:** `.fail_on_skipped()` at
  `e2e/tests/e2e_runner.rs:47` plus the exit rule at `:68-70`; undefined and
  pending steps fail their scenario.

### Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `check-knowledge-base`: validate the shared knowledge vault (`givn/specs/govern-knowledge-base/usecase.md` §Interactions) | A valid knowledge vault reports a clean check | CLI | The standalone e2e harness enables the `kokomo` addon, writes a valid `knowledge/` vault into the temporary project root, runs the built `GIVN_BIN` with `givn kokomo check`, asserts exit 0 and stdout containing `knowledge base valid` |
| `derive-discovery-flow`: inspect Kokomo discovery progress from the knowledge vault (`givn/specs/govern-knowledge-base/usecase.md` §Interactions) | Discovery status reports step progress and next story from the knowledge vault | CLI | The same harness runs `GIVN_BIN` with `givn kokomo status` and asserts exit 0 plus stdout naming `process-modelling`, `feature-story`, `ST-001`, and `FB-001` |
| `initialize-a-project`: select agent targets in the interactive terminal (`givn/specs/initialize-project/usecase.md` §Interactions) | Consumer selects agent targets during interactive init | CLI (real PTY) | `script` drives `givn init` in the temporary root, the consumer selects `opencode` and `claude`, and the steps assert exit 0, the parsed `givn/config.yaml` target line, the installed skill paths, and the addon key set that names neither `ise` nor `kokomo` |

- **Real-interface assertion rule:** every primary assertion is a CLI exit
  status, CLI stdout/stderr, a file the CLI wrote in the temporary project
  root, or the captured terminal transcript; no assertion is made through an
  internal library call.
- **Real-interface driving rule:** the CLI is a real subprocess through
  `GIVN_BIN`; no HTTP client or browser driver applies because no capability
  renders a browser UI.
- **E2E test level:** each inventory entry has exactly one `@e2e` scenario; the
  non-`@e2e` scenarios cover the finding, refusal, and configuration variants.

## Architecture Impact

New module and its consumers:

- **New `src/kokomo/`** — `mod.rs` (façade), `check.rs` (moved from
  `src/cli/knowledge.rs`, 4394 lines), `flow.rs` (moved from
  `src/cli/knowledge_flow.rs`, 960 lines), `vault.rs` (moved from
  `src/cli/addons.rs:245-346`).
- **`src/lib.rs:19`** — add `pub mod kokomo;` beside `pub mod ise;`.
- **`src/cli/mod.rs:17-18`** — remove `pub mod knowledge;` and
  `pub mod knowledge_flow;`.
- **`src/main.rs`** — `Commands::Kokomo` replaces `Commands::Knowledge`
  (`:106-110`), `KokomoCommands` replaces `KnowledgeCommands` (`:467-481`),
  `command_tree` gains the second `without_subcommand` gate (`:612-628`), the
  dispatch arm calls `kokomo::check` / `kokomo::status` (`:685-694`).
- **`src/config/`** — `addons.rs:92-100` registry entry, `manifest.rs`
  (`:300-303`, `:313-323`, `:330-334`, `:337-349`, `:392-406`, `:425-453`),
  `lock.rs:63`.
- **`src/cli/`** — `addons.rs` (enable/disable branches `:185-198`, `:604-610`;
  `materialize` asset paths `:226-240`; `addon_skill_name` `:902-905`;
  `remove_skill_addon_files` `:915-936`), `addon_report.rs:70`, `instructions.rs`
  (`:1`, `:13-32`, `:37`, `:84-88`, `:697`, `:835-853`), `check.rs:33-36`,
  `archive.rs:147-150,429-431`, `new.rs:27-30`, `status.rs:1,25`,
  `init.rs:275`, `lint/hygiene.rs:134-137`.
- **`src/skills/`** — `render.rs` (`:21-31`, `:34-47`, `:143-161`) and
  `targets.rs` (`:262`, `:292`, `:343-354`, `:398-438`, `:527-536`, `:546-552`,
  `:556-582`, `:717`).
- **`src/coverage/knowledge.rs:426-431`** — the addon gate.
- **`src/visual/review.rs:465-468`** — `persona_ids` through the façade.
- **Assets** — `assets/addons/knowledge/` → `assets/addons/kokomo/`,
  `assets/instructions/knowledge.md` → `assets/instructions/kokomo.md`,
  `assets/skills/givn-knowledge/` → `assets/skills/givn-kokomo/`,
  `assets/config.yaml.tmpl:202-205`, `assets/default-manifest.yaml:69`, and the
  42 `{{#if addons.knowledge}}` lines in the 16 asset files
  (`assets/agents-project-hint.md:11`,
  `assets/addons/arc42-docs/instructions.md:206,213`,
  `assets/instructions/{proposal:27,44,67; start:5,24,66,79,103,122,152,174,190,211;
  design:52,109; specs:57; design-review:240;
  domain-modeling:16,27,63,97,106,143,172,187,209,247; review:289,381; tasks:23}.md`,
  `assets/skills/givn-domain-modeling/SKILL.md.tmpl:7`,
  `assets/skills/givn-start/SKILL.md.tmpl:6`,
  `assets/templates/{design:49,88,100; glossary:3; proposal:12,23; tasks:52}.md`).
  The 3 `givn instructions knowledge` directions
  (`assets/instructions/start.md`, `assets/instructions/domain-modeling.md`,
  `assets/skills/givn-knowledge/SKILL.md.tmpl:12`) and the `givn knowledge
  check` / `givn knowledge status` / `givn knowledge sync` prose inside
  `assets/instructions/**`, `assets/addons/kokomo/CONVENTIONS.md`, and
  `assets/addons/arc42-docs/instructions.md` follow the command rename.
- **Test tree** — `tests/steps/knowledge_vault_steps.rs`,
  `tests/steps/knowledge_ideation_isolation_steps.rs`,
  `tests/steps/scenario_coverage_steps.rs`, `tests/common/instruction_references.rs`,
  `e2e/tests/steps/knowledge_vault_e2e_steps.rs`.
- **Docs** — see `arc42.md`; `docs/reference.md`, `docs/getting-started.md`,
  `docs/requirements.md`, `docs/internals-glossary.md`, `docs/workflow.md`,
  the affected `docs/arc42/` chapters, and the ADR register.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `Kokomo` (`crate::kokomo` façade: `check`, `status`, `validate_vault`, `persona_ids`, `discovery_state`, `scaffold_vault`, `sync_suite`, `refresh_contract_assets` plus the re-exported discovery types and vault folder/template lists) | `check-knowledge-base`, `derive-discovery-flow`, and the addon's contribute path inside `enable-optional-addons` | `src/main.rs`, `cli::check`, `cli::archive`, `cli::new`, `cli::status`, `cli::instructions`, `cli::addons`, `cli::lint`, `visual::review`, `skills::targets` | `src/kokomo/` (`mod.rs`, `check.rs`, `flow.rs`, `vault.rs`) | the Kokomo addon becomes a standalone binary, or `check.rs` and `flow.rs` gain separate owners |

The façade is consumer-shaped: it names vault operations, not the internal
`check` and `flow` modules, and every caller listed above compiles unchanged
after the import path changes.

## Data Model Changes

No persisted record or schema changes. The only data change is one renamed
configuration key:

| Shape | Before | After |
|---|---|---|
| `givn/config.yaml` `addons:` key | `knowledge: <bool>` | `kokomo: <bool>` |
| `Addons` struct field | `pub knowledge: bool` | `pub kokomo: bool` (declared default `false`) |
| `Addons::RETIRED` | 3 pairs | 4 pairs, adding `("knowledge", "kokomo")` |
| `Addons::NAMES` / `Addons::entries()` | 9 ids with `"knowledge"` | 9 ids with `"kokomo"` (same order, same length) |
| `config::lock` opt-in list | `["ise", "knowledge"]` | `["ise", "kokomo"]` |
| `knowledge/` vault records | unchanged | unchanged: every path, field, collection, and relation keeps its name |
| `givn coverage --json` report | `knowledge: { records, acceptance_criteria }` | unchanged |

## Coverage process boundaries (coverage addon enabled)

Measured: production source under `src/`.
Excluded: `tests/`, `e2e/`, generated assets, fixtures, and test doubles.
Changed after result: forbidden; move the file or fix the measurement instead.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` component test process | `./measure-coverage.sh` -> `cargo llvm-cov [nextest] --test features_runner` with `GIVN_FEATURES` | instrumented test binary linking `src/` | `target/llvm-cov-target` profraw set (per level after `cargo llvm-cov clean --profraw-only`) | `cargo llvm-cov report --cobertura --output-path coverage/non-e2e-cobertura.xml`, then `./merge-coverages.sh` | The `check-knowledge-base` scenarios run `kokomo::check` from `src/kokomo/check.rs`; the `measure-scenario-coverage` scenarios run `coverage::knowledge::resolve`; the `instruction-integrity` scenarios run `skills::targets::reconcile_retired_skills` |
| `givn` product binary launched by the e2e package | `./measure-coverage.sh` -> `./run-tests.sh --e2e` with `GIVN_BIN=target/llvm-cov-target/debug/givn` and `LLVM_PROFILE_FILE=.../givn-%p-%m.profraw` | instrumented `givn` binary built by `cargo llvm-cov run --no-report --locked --bin givn -- --version` | same profile dir with per-process `%p-%m` names | `cargo llvm-cov report --cobertura --output-path coverage/e2e-cobertura.xml`, then `./merge-coverages.sh` | The @e2e scenarios' `givn kokomo check`, `givn kokomo status`, and interactive `givn init` execute the same production paths through the built binary |

## Open Technical Questions

None.
