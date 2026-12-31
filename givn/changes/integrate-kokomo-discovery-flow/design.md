# Design: integrate-kokomo-discovery-flow

## Overview

The change makes the shared knowledge vault the only source of Kokomo discovery
state. It extends the embedded vault contract with the planning fields
`Process.backbone_order`, `Process.backbone_role`, `Story.order`,
`Story.depends_on`, and `Decision.affects`, adds four hard gates that apply while
`addons.knowledge` is enabled, and adds a read-only derivation module that
computes discovery steps 3 through 8 from `knowledge/`.

The derivation is exposed through three existing command surfaces: a new
`givn knowledge status [--json]` subcommand, the no-active-change branch of
`givn instructions`, and a compact `Discovery` section plus `discovery` JSON
field in `givn status` (knowledge mode only). `givn new` refuses an invalid
vault before creating the change directory. Enabling the knowledge addon stops
creating `kokomo/state/`, the vault check rejects a leftover `kokomo/state`
directory or file, and every Kokomo skill and document resumes from
`givn knowledge status` plus draft records and open `Feedback` records instead
of a private state file.

No new crate, service, configuration key, addon, or fifth top-level command is
introduced. The existing `src/cli/knowledge.rs` validation module is extended;
the derivation lives in a new `src/cli/knowledge_flow.rs` module.

## Decisions

- **Decides D1: session context only; no `kokomo/state/`.** The dialogue keeps
  unconfirmed working notes in the session; only confirmed records enter
  `knowledge/`, and a restarted skill reads `givn knowledge status`, draft
  records, and open `Feedback` records. Realized in the state-directory ban in
  `src/cli/knowledge.rs`, the removal of the `kokomo/state` directory creation
  in `src/cli/addons.rs`, and the rewritten Kokomo skill and documentation
  assets under `kokomo/` and `assets/instructions/start.md`.
- **Decides D2: CLI derivation behind `addons.knowledge`.** Discovery progress is
  computed once in `src/cli/knowledge_flow.rs` (`DiscoveryState::from_vault`)
  and consumed by `givn knowledge status`, `givn instructions`, and
  `givn status`; no skill-side script duplicates the rules. Realized in
  `src/cli/knowledge_flow.rs`, `src/cli/mod.rs`, `src/main.rs`,
  `src/cli/instructions.rs`, and `src/cli/status.rs`.
- **Decides D3: four hard gates while the knowledge addon is enabled.** The
  `kokomo/state` ban, the `givn new` vault gate, the Story maturity, upstream,
  and cycle gate on `Change.implements`, and the deprecated-target plus unique
  `Story.order` gate are enforced in `src/cli/knowledge.rs` and
  `src/cli/new.rs`. Realized in the vault check, `verify_project`, and
  `givn new`; when `addons.knowledge` is disabled no gate runs and no discovery
  output appears.
- **Decides D4: incremental feature-request flow over draft records and open
  Feedback.** `givn instructions` in knowledge mode names the earliest incomplete
  Kokomo step skill and lists draft records and open `FB-*` records; all five
  Kokomo skills consume open `Feedback` targeting their record types and
  resolve or reject it after approval, and `process-modelling` and
  `context-mapping` gain an explicit incremental mode that updates only
  affected records. Realized in `src/cli/instructions.rs`, the five
  `kokomo/skills/*` skill trees, and `assets/instructions/start.md`.
- **Planning data lives in the vault schema.** The five planning fields are
  optional frontmatter fields in `assets/addons/knowledge/vaultdb-schema.yaml`
  and its project copy `knowledge/vaultdb-schema.yaml`, documented once in
  `assets/addons/knowledge/CONVENTIONS.md` and
  `assets/instructions/knowledge.md`, and validated in `src/cli/knowledge.rs`
  (integer type check, enum check, typed wikilink list check).
- **Discovery derivation is read-only and never mutates the vault.** Steps are
  derived from record presence and status; the same derivation feeds status,
  instructions, and story recommendations.
- **No Ise rebuild decision.** `givn/ise.yaml` resolves `guidance.default_rebuild`
  to `false`; this change does not rebuild and records no rebuild axes. The
  declared replaceable roots `src/**` and `tests/**` already cover the new
  module and the reused step-definition files, so `source:` stays unchanged.
- **Carried decisions: none.** All proposal questions are answered above.

## Visual Design Contract

- Visual change: none
- Visual change reason: the change adds CLI text and JSON output and edits
  embedded knowledge assets and Kokomo skill files; no rendered Web UI screen,
  token, design system, or component changes.

### Persona disposition

No `PERSONAS:` review entry is recorded because the change alters no rendered
screen; the declared `cli` and `web` interfaces keep the existing contract. The
existing confirmed Personas remain review lenses for the CLI text and developer
workflow.

| Persona | Relevance | Evidence |
|---|---|---|
| `developer--primary-user` | Runs `givn knowledge check`, `givn knowledge status`, `givn instructions`, `givn status`, and `givn new` in knowledge mode. | Delta `check-knowledge-base` and `derive-discovery-flow` scenarios |
| `agent--technical-role` | Follows the knowledge-mode instruction routing and the five Kokomo skills; resumes discovery from draft records and open Feedback. | Delta `derive-discovery-flow` scenarios and the rewritten `kokomo/` assets |
| `givn-maintainer--owner` | Maintains the vault contract, schema fields, gates, and Kokomo suite alignment. | Delta `check-knowledge-base` scenarios and embedded contract drift checks |

## Use-Case Traceability

Owning use case: `givn/specs/govern-knowledge-base/usecase.md`. Capabilities:
`check-knowledge-base` (extended) and `derive-discovery-flow` (new in the use
case). The use-case contract records both capabilities and the new interaction
inventory row.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| govern-knowledge-base rule: the vault validates against the embedded schema and conventions | The schema adds the five optional planning fields; `check_schema_record` validates `type: integer` and enums; `RELATION_TARGETS` and `WIKILINK_LIST_RELATIONS` gain `depends_on` and `affects`. | Delta `Planning schema fields on Process, Story, and Decision pass validation`, `A non-integer planning order is rejected`, and `A story dependency list must contain wikilinks` |
| govern-knowledge-base rule: Story planning view and status-gated rules | Existing Story planning check stays; `Story.order` uniqueness per milestone and `depends_on` cycle detection extend the Story checks. | Delta `Duplicate story order within the same milestone is rejected` and `A cycle in story dependencies is rejected` |
| govern-knowledge-base rule: Change index records and change scope | `Change.implements` now requires every implemented Story to be approved with at least one approved AcceptanceCriterion and only non-draft, non-deprecated upstream records. | Delta `A change implementing a draft story is rejected`, `A change implementing an approved story with a draft upstream dependency is rejected`, and the superseding `A change-implemented story passes when its acceptance criteria have tagged scenarios` |
| govern-knowledge-base rule: one stored link direction, one owner | Reviewed or approved records may not reference deprecated targets; Kokomo-owned and shared records still never link to Givn records. | Delta `A reviewed record referencing a deprecated target is rejected` |
| govern-knowledge-base minimal guarantee: findings exit non-zero without modifying records | The vault check is read-only; `givn new` checks the vault before creating a change directory; the checks never write records. | Delta `Creating a change in knowledge mode refuses an invalid knowledge vault` and the non-zero check scenarios |
| govern-knowledge-base capability `check-knowledge-base` | `givn knowledge check` keeps its report and gains the state-directory ban and the new gates. | Permanent `@e2e` scenario `A valid knowledge vault reports a clean check`; delta check scenarios |
| govern-knowledge-base capability `derive-discovery-flow` | `DiscoveryState::from_vault` derives steps 3 through 8, the next step, the next story, ready stories, open questions, and open feedback behind `addons.knowledge`. | Delta `@e2e` scenario `Discovery status reports step progress and next story from the knowledge vault`; `Knowledge status is refused when the knowledge addon is disabled`; `Enabling the knowledge addon does not create a kokomo state directory` |
| derive-discovery-flow: knowledge-mode instructions route to Kokomo skills and surface open Feedback and drafts | `givn instructions` no-active-change branch renders the discovery state; `givn status` adds its compact `Discovery` section only in knowledge mode. | Delta `Instructions in knowledge mode guide to the earliest incomplete discovery step`, `Instructions in knowledge mode surface open feedback and draft records for incremental feature requests`, and `Status in knowledge mode reports discovery progress without leaking into ideation mode` |
| Persona impact: developer and agent read the CLI discovery output | CLI text and JSON are read-only, deterministic, and absent when the addon is disabled; Persona lenses inform the wording and the incremental routing. | Delta `derive-discovery-flow` scenarios and the Persona disposition table |

## External contracts and test doubles (mandatory)

No new external service or protocol boundary is introduced. The existing
optional `vaultdb` CLI invocation in `check_with_vaultdb` keeps its contract and
is not required by the fixtures. Discovery derivation reads local Markdown
records under `knowledge/`; the state-directory check inspects the local
project filesystem. All vaults and projects are temporary local directories; no
network, container, or external service is used, and no test double is added.

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | Pinned by `rust-toolchain.toml` | Existing pin; no edition or dependency change. |
| Gherkin runner | Existing `cucumber-rs` version from `Cargo.lock` | `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`; no new dependency. |
| Test runner commands | Existing `givn/commands.yaml` values | `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e`. |
| `vaultdb` | Existing optional external CLI (version named by `assets/instructions/knowledge.md`) | Same optional invocation; no version change. |
| Embedded assets | Existing `rust-embed` asset set | Updated schema, conventions, templates, instructions, and Kokomo skill files; no new asset kind. |
| JSON output | Existing `serde_json` | `givn knowledge status --json` and the `discovery` field; no new dependency. |

## Step Definitions

All delta phrases already bind in permanent files; no new step-definition file
is introduced and no delta step copy exists under the change's `specs/`. Any
derive-specific phrase added later belongs in the named permanent file.

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `check-knowledge-base` | `tests/steps/knowledge_vault_steps.rs` | same file |
| `derive-discovery-flow` | `tests/steps/knowledge_vault_steps.rs` | same file |
| `derive-discovery-flow` (`@e2e`) | `e2e/tests/steps/knowledge_vault_e2e_steps.rs` | same file |
| `derive-discovery-flow` shared project fixtures | `tests/steps/default_all_addons_steps.rs` | same file |
| `derive-discovery-flow` shared project fixtures | `tests/steps/knowledge_ideation_isolation_steps.rs` | same file |
| `derive-discovery-flow` shared project fixtures | `tests/steps/enable_optional_addons_ise_steps.rs` | same file |
| `check-knowledge-base` / `derive-discovery-flow` command and output assertions | `tests/steps/mod.rs` | same file |

The knowledge fixture vocabulary (`a knowledge-enabled project with a valid
knowledge vault`, `a knowledge record at "<path>" with:`, `a Gherkin scenario
tagged "@AC-001" exists`) already lives in
`tests/steps/knowledge_vault_steps.rs`. Shared bindings provide
`the user runs ...`, exit codes, stdout/stderr containment, `the directory "<path>"
does not exist`, and `an initialized project`; the `@e2e` package binds the
valid-vault fixture in `e2e/tests/steps/knowledge_vault_e2e_steps.rs`.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

Single-scenario run command (non-`@e2e` change delta):

```sh
GIVN_FEATURES="$PWD/givn/changes/integrate-kokomo-discovery-flow/specs" \
GIVN_TEST_RUNNER=cargo \
  cargo test --locked --test features_runner -- \
  --exact "govern-knowledge-base/check-knowledge-base.feature::A leftover kokomo state directory is rejected"
```

Scoped run command (`@e2e` change delta; the e2e runner takes no scenario
filter and selects every `@e2e` scenario under `GIVN_FEATURES`):

```sh
GIVN_FEATURES="$PWD/givn/changes/integrate-kokomo-discovery-flow/specs" \
GIVN_BIN="$PWD/target/debug/givn" \
  cargo test --locked --manifest-path e2e/Cargo.toml --test e2e_runner
```

## Test Strategy

- **Test runner.** `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e`; both execute the retained
  `givn/specs/**` corpus and the change's delta features for their test level.
- **Strict mode.** `tests/features_runner.rs` and `e2e/tests/e2e_runner.rs`
  call `.fail_on_skipped()` and exit non-zero on failed, skipped, undefined, or
  pending scenarios; every delta phrase binds to an existing non-empty step
  body that asserts concrete exit codes, stdout/stderr text, or filesystem
  state.
- **Fixtures.** The existing valid vault fixture in
  `tests/steps/knowledge_vault_steps.rs` and
  `e2e/tests/steps/knowledge_vault_e2e_steps.rs` supplies all reviewed records
  plus one open `Feedback` targeting `ST-001`. Scenarios override single
  records through `a knowledge record at ... with:` and path fixtures through
  the shared `the path "... " is a directory` binding.
- **Unit tests.** No new classic unit test duplicates CLI-observable behavior.
  Existing `src/cli/knowledge.rs` unit tests remain for embedded-schema
  consistency and pure validator helpers; assertions about the schema tables are
  updated only where the new fields change their expected data.
- **RED/GREEN.** The new delta scenarios fail before the implementation: the
  current schema rejects unknown fields `backbone_order`, `backbone_role`,
  `order`, `depends_on`, and `affects`; no `knowledge status` subcommand exists;
  the instructions and status outputs carry no discovery content; `givn new`
  creates a change despite findings; and the addon creates `kokomo/state`.
  After the schema, validation, derivation, CLI, and asset changes the delta
  and retained corpus pass.
- **Self-dogfood.** `givn knowledge check` validates the repository's own
  `knowledge/` vault; the change deletes the repository's empty `kokomo/state`
  directory so the new ban passes; `givn skills sync` regenerates the checked-in
  kokomo target copies and knowledge contract copies.

### External Boundary Cases

| Case | Evidence |
|---|---|
| Missing vault directory | Existing `knowledge/ not found` refusal paths in `run_check`, `verify_project`, and `knowledge status`; `givn instructions` derives a pending state |
| Malformed planning shape | Delta `A non-integer planning order is rejected` and `A story dependency list must contain wikilinks`; existing enum unit test for `backbone_role` |
| Leftover state path (file or directory) | Delta `A leftover kokomo state directory is rejected` and the shared `is a directory` fixture |
| Wrong record status on implemented Story | Delta `A change implementing a draft story is rejected` |
| Draft or deprecated upstream Story dependency | Delta `A change implementing an approved story with a draft upstream dependency is rejected` |
| Dependency cycle | Delta `A cycle in story dependencies is rejected` |
| Deprecated target from a reviewed record | Delta `A reviewed record referencing a deprecated target is rejected` |
| Duplicate Story order in one milestone | Delta `Duplicate story order within the same milestone is rejected` |
| Addon disabled | Delta `Knowledge status is refused when the knowledge addon is disabled` and `Status in knowledge mode reports discovery progress without leaking into ideation mode` |
| Missing or partial vault content | Discovery derivation treats missing required record types as pending and missing `knowledge/` as the all-pending state; instructions never fails in knowledge mode |
| Optional `vaultdb` absent | Existing optional behavior stays; delta and retained scenarios run without it |
| Replay / repeated check | The vault check and derivation are read-only; repeated `knowledge check` and `knowledge status` produce identical output and modify no record |

## Strict Mode (mandatory)

`tests/features_runner.rs` and `e2e/tests/e2e_runner.rs` build the Cucumber
runner with `.fail_on_skipped()` and exit non-zero when `failed > 0`,
`skipped > 0`, or no scenario ran. Every delta step reuses an existing binding
whose body asserts a concrete exit status, stdout or stderr substring, or
filesystem path state; no empty or no-op step body is added. The setup task
re-proves that an undefined or pending step fails the configured runner.

## Local Runnability & Digital Twins (mandatory)

- **Local run command**: `cargo run -- instructions` (the `run.command` from
  `givn/commands.yaml`).
- **Isolated network**: not applicable; the product is a local CLI and tests
  create temporary project roots.
- **Digital twin per external/third-party dependency**: none. The optional
  `vaultdb` CLI is not required by fixtures.
- **Anticipated interface obstacles and their fix**: none. The component
  scenarios run in-process through `TestEnv` and the `@e2e` scenario spawns the
  built `givn` binary through `GIVN_BIN`.

## E2E Smoke Test Infrastructure

- **Interface type**: CLI.
- **E2E runner command**: `./run-tests.sh --e2e` (from `verify.e2e_command`).
- **E2E step location**: `e2e/tests/steps/knowledge_vault_e2e_steps.rs`,
  registered in `e2e/tests/steps/mod.rs`; command and output assertions use the
  shared bindings in `e2e/tests/steps/mod.rs`.
- **Local test infrastructure**: built `givn` binary via `GIVN_BIN` and
  temporary project roots; no browser, server, database, or container.
- **E2E framework choice and justification**: existing standalone `cucumber-rs`
  package in `e2e/`; it drives the built binary through the real CLI boundary.
- **E2E strict-mode proof**: existing `e2e/tests/e2e_runner.rs`
  `.fail_on_skipped()` configuration plus the nonzero exit on failed or skipped
  scenarios; the setup task proves an undefined step fails.

### Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `check-knowledge-base`: validate the shared knowledge vault | A valid knowledge vault reports a clean check | CLI | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `givn knowledge check` in a knowledge-enabled fixture and reads exit status and stdout |
| `derive-discovery-flow`: inspect Kokomo discovery progress from the knowledge vault | Discovery status reports step progress and next story from the knowledge vault | CLI | `e2e/tests/e2e_runner.rs` spawns the built `givn` binary with `givn knowledge status` in a knowledge-enabled fixture and reads exit status and stdout |

The remaining `check-knowledge-base` scenarios are validation variants of the
same check action, and the remaining `derive-discovery-flow` scenarios are
variants of the same addon-gated knowledge surface or CLI guidance; they stay
regular scenarios and add no interaction inventory row. `--json` on
`givn knowledge status` and `givn status --json` are output-affecting flag
variants of the same actions, so they add no inventory row.

## Architecture Impact

```mermaid
flowchart LR
  SCHEMA["assets/addons/knowledge/vaultdb-schema.yaml"] --> CHECK["src/cli/knowledge.rs"]
  CONV["assets/addons/knowledge/CONVENTIONS.md"] --> CHECK
  CHECK --> NEW["src/cli/new.rs vault gate"]
  CHECK --> CHECKCLI["givn knowledge check / check / archive"]
  CHECK --> STATUS_CMD["givn knowledge status"]
  FLOW["src/cli/knowledge_flow.rs DiscoveryState"] --> STATUS_CMD
  FLOW --> INSTR["src/cli/instructions.rs knowledge branch"]
  FLOW --> STATUS["src/cli/status.rs Discovery section"]
  VAULT["knowledge/**/*.md"] --> FLOW
  VAULT --> CHECK
  ADDONS["src/cli/addons.rs scaffold"] -->|"no kokomo/state"| KOKOMO["kokomo/ skills and docs"]
  INSTR --> KOKOMO
  START["assets/instructions/start.md"] --> INSTR
  KINSTR["assets/instructions/knowledge.md"] --> CHECKCLI
```

| Location | Change |
|---|---|
| `assets/addons/knowledge/vaultdb-schema.yaml`, `knowledge/vaultdb-schema.yaml` | Add optional `Process.backbone_order` (integer), `Process.backbone_role` (enum `fluss`, `rand`), `Story.order` (integer), `Story.depends_on` (list), and `Decision.affects` (list); copies stay byte-identical. |
| `assets/addons/knowledge/CONVENTIONS.md`, `knowledge/CONVENTIONS.md` | Document the planning fields, the four hard gates, discovery status, the state-directory ban, and Feedback resolution. |
| `assets/addons/knowledge/templates/DECISION.md` | Add `affects: []` to the shared Decision template. |
| `assets/instructions/knowledge.md` | Document `givn knowledge status`, planning fields, gates, discovery routing, and the removed `kokomo/state/`. |
| `assets/instructions/start.md` | Knowledge-mode section names `givn knowledge status`, draft records, open Feedback, and incremental feature requests. |
| `src/cli/knowledge.rs` | Add integer field validation, `depends_on`/`affects` relation targets and list checks, the state-directory finding, the Change.implements Story gate, cycle detection, deprecated-target checks, and per-milestone Story order uniqueness. |
| `src/cli/knowledge_flow.rs` (new) | `DiscoveryState::from_vault(project_root)` and the `run_status(json)` adapter; step definitions, next step/story, ready stories, open questions, open feedback, draft records, JSON serialization. |
| `src/cli/mod.rs` | Register `pub mod knowledge_flow;`. |
| `src/main.rs` | Add `KnowledgeCommands::Status { json }` and dispatch it. |
| `src/cli/new.rs` | When `manifest.addons.knowledge`, run `knowledge::verify_project(&project_root, None)` before the clean-trunk guard and before `create_dir_all`. |
| `src/cli/instructions.rs` | Knowledge-mode no-active-change branch renders discovery guidance, draft records, open Feedback, and the `givn-start` fallback; knowledge-mode JSON carries `discovery`. |
| `src/cli/status.rs` | Print the compact `Discovery` section and add the `discovery` JSON object only when the knowledge addon is enabled. |
| `src/cli/addons.rs` | Remove `create_dir_all(root.join("state"))` from `refresh_kokomo_assets`; update the doc comment. |
| `kokomo/skills/process-modelling/**`, `ubiquitous-language/**`, `context-mapping/**`, `feature-map/**`, `feature-story/**` | Remove every `kokomo/state/` reference, resume from `givn knowledge status` plus drafts/open Feedback, document the planning fields, add incremental modes to `process-modelling` and `context-mapping`, and consume/resolve `FB-*` in all five skills. |
| `kokomo/INTEGRATION.md`, `kokomo/README.md`, `kokomo/CLAUDE.md`, `kokomo/docs/spec-workflow-overview.md`, `kokomo/project-template/CLAUDE.md` | Replace the state-file description with session-only working state and `givn knowledge status`; document planning fields and Feedback handling. |
| `.agents/skills/**`, `.claude/skills/**`, `.maki/skills/**`, `.omp/skills/**` | Regenerated by `givn skills sync` from the updated `kokomo/skills/` tree. |
| `docs/reference.md` | Add `givn knowledge status [--json]`, update the knowledge check and knowledge addon rows, and remove the `kokomo/` state note. |
| `docs/arc42/**` | Updated chapters and amended ADR-083 recorded in the `arc42-docs` artifact. |
| `kokomo/state` (empty directory in this checkout) | Delete so the state-directory ban passes for this repository. |
| `givn/changes/integrate-kokomo-discovery-flow/specs/**` | Delta scenarios for the planning fields, gates, discovery status, instructions, status, `givn new` gate, addon scaffold, and malformed schema cases. |

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `KnowledgeVaultCheck` | validate the shared knowledge vault and refuse invalid knowledge state before a change | `givn knowledge check`, `givn check`, `givn archive`, `givn new` | `cli::knowledge` (`check_vault`, `check_givn_contracts`, `verify_project`) | a second vault contract, or a consumer needs a non-filesystem vault source |
| `DiscoveryFlow` | inspect Kokomo discovery progress and route knowledge-mode guidance | `givn knowledge status`, `givn instructions`, `givn status` | `cli::knowledge_flow` (`DiscoveryState::from_vault`, `run_status`) | another consumer needs a non-CLI presentation, or the derivation gains a second responsibility |

The vault check and the derivation are two responsibilities with distinct
consumers; `cli::knowledge_flow` imports only record parsing and identifiers
from `cli::knowledge` and never mutates the vault. The CLI command dispatch in
`src/main.rs` is the composition root; no consumer imports an implementation
type other than these modules.

## Data Model Changes

### Embedded vault schema

| Collection | Field | Type | Validation |
|---|---|---|---|
| `processes` | `backbone_order` | optional integer | `type: integer`; a non-integer value is a finding |
| `processes` | `backbone_role` | optional string enum `fluss`, `rand` | enum values match the `feature-map` backbone roles |
| `stories` | `order` | optional integer | `type: integer`; unique per milestone among Stories with an order |
| `stories` | `depends_on` | optional list of Story wikilinks | added to `WIKILINK_LIST_RELATIONS` and `RELATION_TARGETS` (`depends_on` -> `Story`) |
| `decisions` | `affects` | optional list of domain record wikilinks | added to `WIKILINK_LIST_RELATIONS` for `Decision`; target set is `DOMAIN_RECORD_TYPES` via the existing `affects` relation |

`src/cli/knowledge.rs` additions:

- `check_schema_record` reads `field_schema.<field>.type`; when it is `integer`
  and the frontmatter value is not a YAML integer, it reports
  `<path>: field `<field>` must be an integer`. The existing enum check remains
  for `backbone_role` and every other enum field.
- `RELATION_TARGETS` adds `("depends_on", &["Story"])`; `affects` already
  targets `DOMAIN_RECORD_TYPES`.
- `WIKILINK_LIST_RELATIONS` adds `Story` `depends_on` and `Decision` `affects`
  to the existing `Story` list (`processes`, `rules`). A non-list value or a
  non-wikilink item produces the existing typed-list findings.
- Both the embedded schema and the project copy under `knowledge/` are updated
  together; `check_embedded_contract` rejects drift between them.

### Hard gates

All four gates run while the `knowledge` addon is enabled; the first, third,
and fourth are part of the vault check so they also run for explicit
`givn knowledge check`, while `givn check`, `givn archive`, and `givn new`
reach the same check through `verify_project` only when `manifest.addons.knowledge`
is true. When the addon is disabled, no gate, finding, or discovery output
appears.

1. **State-directory ban.** `check_kokomo_state(project_root, report)` runs in
   `run_check` and `verify_project`. If `kokomo/state` exists as a directory or
   file, it adds `kokomo/state must not exist; Kokomo discovery state lives in knowledge/`.
   `refresh_kokomo_assets` stops creating `kokomo/state`; the repository's empty
   `kokomo/state` directory is removed in the same batch.
2. **`givn new` vault gate.** In `src/cli/new.rs`, after `load_effective()?`
   and before the clean-trunk `StartGuard` and `create_dir_all(&change_dir)`,
   when `manifest.addons.knowledge` is true the command calls
   `crate::cli::knowledge::verify_project(&project_root, None)` with context
   `knowledge check failed`. `verify_project` prints the findings to stdout and
   returns the error; the change directory is never created and the exit code is
   non-zero.
3. **Story maturity, upstream, and cycle gate on `Change.implements`.** In
   `check_givn_contracts`, for every `Change` record and every Story ID resolved
   from `implements`:
   - The Story record must exist and have `status: approved`; otherwise report
     `<change path>: implements story <ST> whose status is <status>; implemented stories must be approved`.
   - At least one `AcceptanceCriterion` whose `story` links the Story must have
     `status: approved`; otherwise report the Story ID and the missing approved
     acceptance criterion.
   - The upstream set is every wikilink target in the Story frontmatter
     (`epic`, `milestone`, `processes`, `rules`, `depends_on`) plus every
     `verifies` and `uses` target of its AcceptanceCriteria; each resolved
     target with `status: draft` or `status: deprecated` produces a finding
     naming the implemented Story, the target ID, and the status word.
   In `check_vault`, the Story dependency graph over all `depends_on` links is
   checked for cycles; each cycle is reported once at the lexicographically
   smallest Story path as `story dependency cycle: ST-A -> ST-B -> ST-A`, naming
   every participating Story ID and the word `cycle`. The retained permanent
   scenario `A change-implemented story passes when its acceptance criteria have
   tagged scenarios` predates this gate: its fixture implements a `reviewed`
   Story with a `reviewed` acceptance criterion, so the delta supersedes it with
   a `@givn.modified` scenario whose fixture approves `ST-001` and `AC-001` and
   keeps the tagged-scenario coverage rule under test.
4. **Deprecated targets and unique Story order.** For every record with status
   `reviewed` or `approved`, every frontmatter wikilink target that resolves to
   a record with status `deprecated` produces
   `<source path>: <source ID> (<status>) references deprecated <target ID>`.
   For Story records carrying an integer `order`, Stories with the same
   resolved milestone ID and the same order value produce
   `<source path>: duplicate story order <n> in milestone <MS> with <other Story ID>`;
   Stories without a milestone group under the empty key and Stories without an
   order are exempt from uniqueness.

### Discovery state model

`src/cli/knowledge_flow.rs` defines the `DiscoveryFlow` Component interface:

```rust
pub(crate) struct DiscoveryState { /* steps, next_step, next_story, ready_stories, open_questions, open_feedback, draft_records */ }

impl DiscoveryState {
    pub(crate) fn from_vault(project_root: &Path) -> Result<Self>;
}
```

`from_vault` reads every Markdown record under `knowledge/` (hidden directories
skipped) with the shared frontmatter parser, builds `id`, `type`, `status`, and
relation maps, and derives:

- **Steps 3 through 8** in fixed order with their skill names and record types:

  | Step | Skill | Required record types | Additional observed types |
  |---|---|---|---|
  | 3 | `process-modelling` | `Process`, `Command`, `Event`, `Actor`, `Rule` | `Policy`, `ReadModel`, `Aggregate` |
  | 4 | `ubiquitous-language` | `Term` | none |
  | 5 | `context-mapping` | `BoundedContext`, `Subdomain` | `ContextRelationship`, `ContextInterface` |
  | 6 | `feature-map` | `Epic`, `Goal` | none |
  | 7 | `feature-map` | `Milestone`, `Story` | none |
  | 8 | `feature-story` | `AcceptanceCriterion` | none |

  A step is `in_progress` when any record of its observed types has status
  `draft` or an open `Feedback` record targets a record whose type is one of the
  step's observed types; otherwise it is `pending` when any required type has
  no record; otherwise it is `done` (every observed record is reviewed or
  approved and every required type exists). A missing `knowledge/` directory
  yields the all-pending state with empty lists rather than an error.
- **Next step**: the skill of the first step in order whose status is not
  `done`, or `None` when all steps are done.
- **Next story**: the first Story with status `reviewed` or `approved` that is
  not referenced by any `Change.implements`, sorted by
  `(milestone_id, story.order or i64::MAX, story_id)`.
- **Ready stories**: Stories with status `approved`, not referenced by any
  `Change.implements`, with at least one AcceptanceCriterion whose records are
  all `approved`, whose `depends_on` targets all exist with status `reviewed` or
  `approved`, and that are not part of a dependency cycle; same sort order.
- **Open questions**: Question records with status `open` or `blocked`, sorted
  by ID.
- **Open feedback**: Feedback records with status `open`, sorted by ID.
- **Draft records**: every record with status `draft` as `(id, type, skill)`,
  sorted by ID, used by the instruction output (`ST-001 (Story, draft)`).

Serialization uses `serde_json` field names `steps`, `next_step`, `next_story`,
`ready_stories`, `open_questions`, `open_feedback`, and `draft_records`; each
step object carries `number`, `skill`, `status`, `draft_records`, and
`open_feedback`.

### CLI and scaffold surface

- **`givn knowledge status [--json]`**: `KnowledgeCommands::Status { json }` in
  `src/main.rs` dispatches to `cli::knowledge_flow::run_status(json)`. It loads
  the effective manifest and refuses with stderr `knowledge addon is disabled`
  when `addons.knowledge` is false. Text output lists each step skill and
  status (`process-modelling`, `ubiquitous-language`, `context-mapping`,
  `feature-map`, `feature-story`), then `next step`, `next story`, `ready
  stories`, `open questions`, and `open feedback` with IDs; JSON prints the
  serialized `DiscoveryState`. Missing `knowledge/` yields the all-pending
  state.
- **`givn instructions` knowledge branch**: in `run_generic`, the 0-active-change
  branch when `manifest.addons.knowledge` is true renders the discovery state
  instead of the ideation wording: the step checklist, the earliest incomplete
  skill and its draft record IDs, all draft record IDs with `(Type, draft)`, and
  all open feedback IDs. When `next_step` is `None` it points to `givn-start`
  for new feature requests or technical changes. The JSON response adds a
  `discovery` object in knowledge mode; the active-change report keeps its
  current shape.
- **`givn status`**: in `src/cli/status.rs`, when the effective manifest has
  `addons.knowledge` true, every non-archived text view prints a compact block:

  ```text
  Discovery:
    next step: ubiquitous-language
    next story: ST-001
    open feedback: FB-001
  ```

  JSON views add a top-level `discovery` object (the serialized state) only in
  knowledge mode. When the addon is disabled, neither `Discovery` text nor
  `discovery` JSON is emitted and no vault file is read.
- **`givn addons enable knowledge`**: `refresh_kokomo_assets` no longer creates
  `kokomo/state`; no other scaffold path changes.
- **Kokomo skills and documents**: all five skill trees and the Kokomo
  integration documents remove every `kokomo/state/` reference and resume from
  `givn knowledge status` plus draft records and open `Feedback` in
  `knowledge/`. `process-modelling` and `context-mapping` gain an incremental
  mode that starts from an existing model and open `FB-*` records instead of
  restarting the full dialogue; all five skills read open `Feedback` targeting
  their record types and, after RE approval, apply the record change and set the
  Feedback to `resolved` with `resolution` (or `rejected` with `resolution`).
  The `feature-map` and `feature-story` templates document
  `Process.backbone_order`, `Process.backbone_role`, `Story.order`,
  `Story.depends_on`, and `Decision.affects`.

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`). The change edits production source
in `src/cli/knowledge.rs`, the new `src/cli/knowledge_flow.rs`, `src/cli/mod.rs`,
`src/main.rs`, `src/cli/new.rs`, `src/cli/instructions.rs`, `src/cli/status.rs`,
and `src/cli/addons.rs`, plus embedded assets.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of `tests/features_runner.rs` and `givn` | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | the delta `check-knowledge-base` and `derive-discovery-flow` scenarios execute the vault gates, discovery derivation, instructions branch, and status section |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | the `@e2e` `givn knowledge status` scenario runs through the built binary |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E
package, generated code, benchmark-owned probes and mocks. Changed after result:
forbidden; move the file or fix the measurement instead.
