# Review: rename-knowledge-addon-to-kokomo

Review kind: self-review
Author: agent
Reviewer context: agent

README-IMPACT: none

## Revision and preflight

- HEAD at review: `ba71153d` (`chore(change): record rename-knowledge-addon-to-kokomo
  tasks verification receipt`; the commit adds the receipt and the two runner
  result files only).
- Verification receipt: `givn/changes/rename-knowledge-addon-to-kokomo/verification/tasks-verification.json`
  schema 4, status `passed`, `head` `0e0b1d4e801f5fb22a5229e83aa12bcff34e00ca`. It
  records `non_e2e` 77/77 passed (102.2 s) and `e2e` 3/3 passed (8.7 s), zero
  failed and zero skipped, with one shared `features_path`
  (`givn/changes/rename-knowledge-addon-to-kokomo/specs`) and one
  `features_digest` (`4996e32afa4b332a7c257c26460d17874077a538414ae3f9a811a9abbc69f279`)
  across both test levels. `givn status --change rename-knowledge-addon-to-kokomo`
  reports the receipt valid across the documentation-only revision `ba71153d`
  (tested at `0e0b1d4e`, 80 scenarios).
- Commands: `verify.command` is `./run-tests.sh --non-e2e` and
  `verify.e2e_command` is `./run-tests.sh --e2e` (`givn/commands.yaml`).
  `run-tests.sh:62` selects `not @e2e and not @givn.removed`; `run_e2e`
  (`run-tests.sh:122-124`) exports the same `GIVN_FEATURES` path;
  `e2e/tests/e2e_runner.rs:144-175` selects `@e2e` and drops `@givn.removed`.
- Coverage configuration: `coverage.measure_command` `./measure-coverage.sh`,
  `coverage.merge_command` `./merge-coverages.sh`, `coverage.output_path`
  `coverage/cobertura-coverage.xml` (`addons.coverage: true` in
  `givn/config.yaml:237`). The archive gate runs both against the committed
  candidate; its Cobertura report is authoritative.
- Strict mode: component runner `.fail_on_skipped()`
  (`tests/features_runner.rs:58`) with exit 1 when `failed > 0 || skipped > 0`
  (`:79`); e2e runner `.fail_on_skipped()` (`e2e/tests/e2e_runner.rs:47`) with
  exit 1 when `failed > 0 || skipped > 0 || total() == 0` (`:69`). `design.md`
  and `tasks.md` cite `:78-80` and `:68-70`; the mechanism matches and the
  `features_runner.rs` offset drifted by one line.
- `givn check review --change rename-knowledge-addon-to-kokomo` reports the run
  declaration passed, `givn lint` clean (8 files), net delta 7 added, 54
  modified, 6 removed, overlap dispositions passed, and scenario commits passed
  for 61 scenarios. Delta scenario blocks: 67 across 8 feature files, of which 6
  are `@givn.removed` placeholders (skipped by both runners) and 3 are `@e2e`.
  No `@wip` tag exists in the delta.

## Implementation Evidence Check

**Step definition scan.** Scan command and result:

```
$ grep -rnE 'fn [a-zA-Z0-9_]+\([^)]*\)\s*\{\s*\}' tests/steps e2e/tests/steps
```

0 empty step bodies in the change's step files
(`tests/steps/knowledge_vault_steps.rs`,
`tests/steps/knowledge_ideation_isolation_steps.rs`,
`tests/steps/scenario_coverage_steps.rs`,
`e2e/tests/steps/knowledge_vault_e2e_steps.rs`,
`tests/common/instruction_references.rs`). The repository-wide scan matches only
pre-existing no-op steps in files unchanged by this change
(`tests/steps/preserve_docstrings_on_archive_steps.rs:801,931`,
`tests/steps/run_command_steps.rs:205`,
`tests/steps/workflow_enforcement_steps.rs:2992,3015,3018`,
`tests/steps/spec_discovery_deterministic_steps.rs:890`,
`tests/steps/llm_attribution_e2e_steps.rs:365` `cfg(not(unix))`,
`e2e/tests/steps/llm_attribution_e2e_steps.rs:345`) plus fixture string literals.
No `todo!()` or `unimplemented!()` exists under `src/kokomo/**` or in the
change's step files; the strict-mode probe was removed before the batch commit.
The renamed bindings assert real output: `givn addons enable kokomo` exit
status, the retired-key refusal text, the parsed `givn/config.yaml` addon key
set, installed skill paths (`givn-kokomo` present, `givn-knowledge` absent), the
`kokomo addon is disabled` refusal, `unrecognized subcommand 'kokomo'`, and the
`knowledge base valid` check output.

**Commit cross-check.** Every checked scenario points at a batch commit that
contains production or test code, and each shared revision names its batch:

| Scenario | Commit hash | Touches production code? |
|---|---|---|
| 4 scenarios, batch `kokomo-addon-registry-and-retirement` | `9501e585` | yes: `src/config/addons.rs` (registry id `kokomo`, new unit test `ise_and_kokomo_are_the_opt_in_addons`), `src/config/manifest.rs` (`pub kokomo: bool`, `Addons::NAMES`, `Addons::RETIRED` + `("knowledge","kokomo")`, `get`, defaults), `src/config/lock.rs` (opt-in list `["ise","kokomo"]`), `assets/config.yaml.tmpl`, `assets/default-manifest.yaml`, `givn/config.yaml` |
| 33 scenarios, batch `kokomo-hermetic-module-and-cli` | `9501e585` | yes: `src/cli/knowledge.rs` -> `src/kokomo/check.rs` and `src/cli/knowledge_flow.rs` -> `src/kokomo/flow.rs` (moves), new `src/kokomo/mod.rs` façade and `src/kokomo/vault.rs`, `src/lib.rs:20` `pub mod kokomo`, `src/cli/mod.rs` (two modules removed), `src/main.rs` (`Commands::Kokomo`, `KokomoCommands`, the second `without_subcommand(command, "kokomo")` gate at `:630-634`, façade dispatch at `:695,701`), `src/cli/{addons,check,archive,new,status,instructions,init,addon_report}.rs`, `src/cli/lint/hygiene.rs`, `src/skills/{render,targets}.rs`, `src/coverage/knowledge.rs`, `src/visual/review.rs`, `tests/steps/knowledge_vault_steps.rs`, `tests/common/instruction_references.rs` |
| 7 scenarios, batch `kokomo-skills-instructions-and-personas` | `9175ea71` | yes: `tests/steps/knowledge_ideation_isolation_steps.rs` (renamed addon and skill bindings, new `kokomo_instruction_unknown` step asserting the `unknown artifact 'kokomo'` refusal, forbidden-phrase list gains `givn-knowledge`), the `instruction-integrity` delta scenarios |
| 17 scenarios, batch `kokomo-coverage-gate-and-e2e` | `9175ea71` | yes: `tests/steps/scenario_coverage_steps.rs` (`set_addon(env, "kokomo", true)`), `e2e/tests/steps/knowledge_vault_e2e_steps.rs` (`givn addons enable kokomo`, unchanged `knowledge/` fixture paths) in `9501e585`, the delta spec renames, and the captured transcript under `evidence/visual/consumer-selects-agent-targets-during-interactive-init/` |

`givn check review` reports `✓ scenario commits passed (61 scenario(s))`.

**Promised-architecture cross-check.** `design.md` declares one Component
interface (`Kokomo`, the `crate::kokomo` façade) and lists the internal
primitives. Every promised item exists and every listed consumer imports through
the façade:

| Primitive (from design.md) | Exists in tree? | Path |
|---|---|---|
| `pub mod kokomo` beside `pub mod ise` | yes | `src/lib.rs:20` |
| `kokomo::check`, `kokomo::status`, `kokomo::validate_vault`, `kokomo::persona_ids`, `kokomo::discovery_state` | yes | `src/kokomo/mod.rs:20,25,30,35,41` |
| `kokomo::{scaffold_vault, sync_suite, refresh_contract_assets}` | yes | `src/kokomo/vault.rs:78,12,35` |
| Re-exports `KNOWLEDGE_FOLDERS`, `KNOWLEDGE_TEMPLATES`, `DiscoveryState`, `DiscoveryStep`, `DraftRecord`, `StepStatus` | yes | `src/kokomo/mod.rs:15-17` |
| `without_subcommand` | yes | `src/main.rs:644`, applied twice in `command_tree` (`:620-635`) |
| `retired_skill_replacement` with the `givn-knowledge => givn-kokomo` arm | yes | `src/skills/targets.rs:531-536` |
| `RETIRED_MANAGED_SKILLS` gains `givn-knowledge` | yes | `src/skills/targets.rs:527` |
| `default_skill_names` lists `givn-kokomo` | yes | `src/skills/render.rs:159` |
| Addon gate reads `manifest.addons.kokomo` | yes | `src/coverage/knowledge.rs:426-431`, `src/skills/targets.rs:343-354`, `src/cli/instructions.rs:697,837` |

`src/kokomo/check.rs`, `flow.rs`, and `vault.rs` are private modules; the only
public surface is `mod.rs`. No second module outside the façade reaches
`kokomo::check` or `kokomo::flow` (they are declared `mod`, not `pub mod`). No
dead code or dead interface member was introduced; `src/cli/addons.rs` keeps the
addon-management functions (`materialize` at `:205`, `addon_skill_name` at
`:799`, `remove_skill_addon_files` at `:812`) and delegates the vault work to
`crate::kokomo`.

**Strict-mode proof.** Recorded in `tasks.md` ("Strict-mode proof (do first)"):
the component probe ran the `not yet implemented` stub in
`tests/steps/knowledge_vault_steps.rs:103`, failed with
`Step panicked. Captured output: not yet implemented` and `exit status: 1`, then
passed after the real assertion was written. The e2e runner's strict mode is the
pre-existing `.fail_on_skipped()` plus exit rule at `e2e/tests/e2e_runner.rs:47,69`
that this change does not modify; the e2e setup task confirms `verify.e2e_command`
reaches the built binary through `GIVN_BIN`.

**Downgraded e2e scenario scan.**

| `@e2e` Scenario | Real-interface assertion present? | Driven via real browser (if UI)? | Downgraded? |
|---|---|---|---|
| A valid knowledge vault reports a clean check (`@givn.modified @e2e`) | yes: `givn kokomo check` exit 0 and stdout containing `knowledge base valid` from a real `knowledge/` vault written by the harness | not a browser UI: the CLI subprocess through `GIVN_BIN` is the real interface; the opposite classification (a rendered page is a Web UI) does not hold because no HTML, CSS, or JS is rendered | no |
| Discovery status reports step progress and next story from the knowledge vault (`@givn.modified @e2e`) | yes: `givn kokomo status` exit 0 and stdout naming `process-modelling`, `feature-story`, `ST-001`, `FB-001` | not a browser UI, same reason | no |
| Consumer selects agent targets during interactive init (`@givn.modified @e2e`) | yes: `script`-driven PTY `givn init`, exit 0, parsed `givn/config.yaml` target line, installed skill paths, and the addon key set naming neither `ise` nor `kokomo`; the transcript is captured | not a browser UI: the PTY-driven CLI is the real interface | no |

**E2E test-level check.**

| Capability | `@e2e` scenario count | Distinct actions? | Over-produced? |
|---|---|---|---|
| `check-knowledge-base` | 1 | yes: validate the vault (`givn kokomo check`); findings and refusal variants are regular scenarios | no |
| `derive-discovery-flow` | 1 | yes: inspect discovery progress (`givn kokomo status`) | no |
| `initialize-a-project` | 1 | yes: interactive `givn init` agent-target selection | no |

Three `@e2e` scenarios cover three distinct inventory entries, matching the
design's Interaction Coverage Matrix row count.

| `verify.command` value | `verify.e2e_command` value | `non_e2e` test-level evidence | `e2e` test-level evidence | Zero failed or skipped? |
|---|---|---|---|---|
| `./run-tests.sh --non-e2e` | `./run-tests.sh --e2e` | passed 77/77 (0 failed, 0 skipped) | passed 3/3 (0 failed, 0 skipped) | yes |

Both levels read the same `features_path`
(`givn/changes/rename-knowledge-addon-to-kokomo/specs`) with the same
`features_digest`
(`4996e32afa4b332a7c257c26460d17874077a538414ae3f9a811a9abbc69f279`) in
`tasks-verification.json`; the e2e receipt names the built product
`target/debug/givn` (`product_sha256 b45162f2...`).

**Duplicate-implementation check.**

| Capability | File(s) `verify.e2e_command` invokes | Other implementation found? (incl. untracked) | Stronger one used instead? |
|---|---|---|---|
| `check-knowledge-base`, `derive-discovery-flow` | `./run-tests.sh --e2e` -> standalone `e2e` package (`cargo test --manifest-path e2e/Cargo.toml --test e2e_runner`), step tree `e2e/tests/steps/**` including `e2e/tests/steps/knowledge_vault_e2e_steps.rs` | no: the phrase `a kokomo-enabled project with a valid knowledge vault` is bound only at `tests/steps/knowledge_vault_steps.rs:103` (component) and `e2e/tests/steps/knowledge_vault_e2e_steps.rs:102` (e2e); `git status --short` shows no untracked step file | n/a |
| `initialize-a-project` | same package, `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs` | no: one PTY driver (`script`) exists in the e2e package | n/a |

**Local environment check.** No multi-service stack, server, container, or
digital twin exists; `run.command` is `cargo run -- instructions` and the
`givn check review` run declaration check passed. The tasks.md local runnability
evidence records the component runner starting cleanly against the delta corpus
(7 features, 83 scenarios passed, 521 steps passed).

## Use-Case And Persona Conformance

| Contract | Evidence | Pass? |
|---|---|---|
| Owning use-case guarantees and rules preserved | `enable-optional-addons` keeps the declared-default rule and the retired-key refusal guarantee (new `("knowledge","kokomo")` pair, no alias); `check-knowledge-base` keeps the vault validation contract and gains the hidden-command rule; `derive-discovery-flow` keeps the derivation and `render_text` output; `instruction-integrity` keeps the skill set per addon state; `measure-scenario-coverage` keeps `--knowledge` and its refusal; `check-specification-health` and `visual-review-gate` keep persona resolution through `crate::kokomo::persona_ids` | yes |
| Capability ownership and typed relationships preserved | Proposal routes eight `EXTEND` capabilities; `givn check review` reports each capability already owned by its `givn/specs/<usecase>` directory; no new use case, no new `Extends` target | yes |
| Confirmed Persona-relevant outcomes preserved | No Persona is confirmed (`proposal.md`, `design.md` Use-Case Traceability); the change has no rendered interface (`Visual change: none`) | yes |
| Actors remain distinct from Persona biographies | Gherkin actor is the consumer running `givn kokomo check\|status`, `givn addons enable kokomo`, and `givn init`; no Persona biography is used as an actor | yes |
| Migration ledger and coverage evidence complete, if applicable | Not an Ise rebuild; no migration ledger. Coverage has no archive receipt yet (see Coverage) | n/a |

The use-case scope rejection criteria were checked against the eight touched
use-case documents: no goal conjunction, no missing primary actor, no mutation
under an observing goal, no extension without a step reference, no inconsistent
precondition, no mechanism vocabulary or component-shaped name introduced, no
oversized leaf, and no relationship misuse was introduced by the delta.

PERSONAS: none — no Persona is confirmed in `proposal.md`, the design declares
`Visual change: none` with a reason, and the observable output is CLI text,
`givn/config.yaml` keys, and generated Markdown guidance.

## Deferred mandatory checks

None — no mandatory check is deferred.

## Design.md conformance check

| Decision (from design.md) | design.md says | Actually built | Matches? | If not: recorded in design.md? | Substantive: design-review re-run? |
|---|---|---|---|---|---|
| Registry entry | `KNOWN_ADDONS` id `"kokomo"`, `default_enabled: false`, `Materialization::FilesAndSkill { files: [knowledge/vaultdb-schema.yaml, knowledge/CONVENTIONS.md], skill: "givn-kokomo" }` | `src/config/addons.rs:92-100` matches verbatim | yes | n/a | no |
| Manifest key and retirement | `Addons::NAMES` swaps, `Addons::RETIRED` gains `("knowledge","kokomo")`, `Addons::kokomo: bool` default `false` | `src/config/manifest.rs:303,321,334,403,440` | yes | n/a | no |
| Lock opt-in list | `["ise", "kokomo"]` | `src/config/lock.rs:63` | yes | n/a | no |
| Command surface | `Commands::Kokomo` + `KokomoCommands { Check, Status }`, no `sync` | `src/main.rs:108-111,469-481` and the dispatch at `:695,701` | yes | n/a | no |
| Hidden command gate | `command_tree` applies `without_subcommand(command, "kokomo")` when the addon is off, independently of `ise` | `src/main.rs:620-635` | yes | n/a | no |
| Module move | `src/cli/knowledge.rs -> src/kokomo/check.rs`, `src/cli/knowledge_flow.rs -> src/kokomo/flow.rs`, `src/cli/mod.rs` drops both, `src/lib.rs` adds `pub mod kokomo` | `src/kokomo/{check,flow}.rs` exist; `src/cli/mod.rs` has neither module; `src/lib.rs:20` | yes | n/a | no |
| Façade | `src/kokomo/mod.rs` is the whole public surface; `check`, `flow`, `vault` private | `mod check; mod flow; mod vault;` with `pub use`/`pub fn` façade at `src/kokomo/mod.rs:7-43` | yes | n/a | no |
| Vault scaffold | `src/kokomo/vault.rs` owns `scaffold_vault`, `sync_suite`, `refresh_contract_assets`; callers `cli::addons:187` and `skills::targets:462-463` | `src/kokomo/vault.rs:12,35,78`; `src/skills/targets.rs` calls `crate::kokomo::sync_suite`/`refresh_contract_assets` | yes | n/a | no |
| Skill set | `default_skill_names` lists `givn-kokomo`; `RETIRED_MANAGED_SKILLS` gains `givn-knowledge`; `retired_skill_replacement` maps `givn-knowledge => givn-kokomo` | `src/skills/render.rs:159`, `src/skills/targets.rs:527,533` | yes | n/a | no |
| Instruction registry | `assets/instructions/kokomo.md` registered in `POLICY_INSTRUCTION_IDS` and `ADDON_BOUND_INSTRUCTION_IDS` as `("kokomo","kokomo")` | `src/cli/instructions.rs:24,37`; `assets/instructions/kokomo.md` exists | yes | n/a | no |
| Coverage gate | `src/coverage/knowledge.rs` gates on `manifest.addons.kokomo` and bails `kokomo addon is disabled: run \`givn addons enable kokomo\` …` | `src/coverage/knowledge.rs:426-431` | yes | n/a | no |
| Assets and templates | `assets/addons/kokomo/`, `assets/instructions/kokomo.md`, `assets/skills/givn-kokomo/`, and the 42 `{{#if addons.kokomo}}` conditionals | `git show --stat 9501e585` records all renames and the 42 conditional edits | yes | n/a | no |
| Strict-mode citations | `features_runner.rs:79-82`, `e2e_runner.rs:72-76` | current files `:79` and `:69` | mechanism matches; line offsets drifted | not a behavior change | no |
| Step definitions | No new step file; every phrase edits a durable binding in the owning file | `tests/steps/{knowledge_vault,knowledge_ideation_isolation,scenario_coverage}_steps.rs` and `e2e/tests/steps/knowledge_vault_e2e_steps.rs` only | yes | n/a | no |

No substantive deviation from `design.md` exists, so no design-review re-run is
required. `design-review.md` records `DESIGN-REVIEW: PASS` with the same
`Review kind` as this review.

## Interaction coverage verification

The three owning fragment and use-case contracts (`govern-knowledge-base`,
`initialize-project`, and their `## Interactions` rows) declare three inventory
entries; `design.md`'s Interaction Coverage Matrix has three rows and no extras.

| Inventory entry | Matrix row exists? | `@e2e` scenario exists? (title) | Promised driving mechanism | Actual driving mechanism (from step defs) | Match? |
|---|---|---|---|---|---|
| `check-knowledge-base`: validate the shared knowledge vault (`givn/specs/govern-knowledge-base/usecase.md`) | yes | A valid knowledge vault reports a clean check | CLI: built `GIVN_BIN` invoked with `givn kokomo check` | `e2e/tests/steps/knowledge_vault_e2e_steps.rs:102-108` enables `kokomo` through the binary and writes the vault; the check step runs `givn kokomo check` and asserts exit 0 plus `knowledge base valid` | yes |
| `derive-discovery-flow`: inspect Kokomo discovery progress (`givn/specs/govern-knowledge-base/usecase.md`) | yes | Discovery status reports step progress and next story from the knowledge vault | CLI: built `GIVN_BIN` invoked with `givn kokomo status` | the same harness runs `givn kokomo status` and asserts exit 0 plus `process-modelling`, `feature-story`, `ST-001`, `FB-001` | yes |
| `initialize-a-project`: select agent targets in the interactive terminal (`givn/specs/initialize-project/usecase.md`) | yes | Consumer selects agent targets during interactive init | CLI (real PTY via `script`) | `e2e/tests/steps/enable_optional_addons_ise_e2e_steps.rs` drives `givn init` through `script`, parses `givn/config.yaml`, checks the installed skill paths and that the addon key set names neither `ise` nor `kokomo` | yes |

## Visual Review

N/A. `design.md` declares `Visual change: none` with a reason (no rendered
screen; the change renames an addon identifier in configuration keys, CLI text,
and generated Markdown). The opposite classification (Web UI) does not hold: the
observable output is CLI text, a CLI JSON report, and a YAML configuration key,
with no HTML/CSS/JS surface. No screen reference exists, no `visual-diff.md` is
produced, and no `VISUAL-REVIEW:` verdict applies. The `@e2e` interactive-init
scenario keeps the project's `cli` transcript contract: its captured terminal
transcript is committed at
`givn/changes/rename-knowledge-addon-to-kokomo/evidence/visual/consumer-selects-agent-targets-during-interactive-init/transcript.txt`
and shows `givn init` reaching the agent-target prompt and reporting
`addons: 7 default enabled, 2 opt-in disabled`.

## Retirements

The delta carries no `@givn.retired` capability. The retired identifiers it
introduces belong to one addon rename inside existing capabilities
(`addons.knowledge`, `givn knowledge`, `givn-knowledge`), not to a retired
capability.

## Arc42 implementation conformance

| Arc42 chapter or architectural fact | Durable-doc source | `arc42.md` claim | `design.md` treatment | `tasks.md` treatment | Completed implementation evidence | Match? / finding |
|---|---|---|---|---|---|---|
| 02 architecture-constraints: TC-60 to TC-63 name the addon, module, command, and assets | `docs/arc42/02-architecture-constraints.md` | Yes | Overview and Architecture Impact | batch 1 constraint and docs task | `9501e585` renames TC-60..TC-63 to `kokomo`, `givn kokomo check`, `src/kokomo/`, `assets/addons/kokomo/` | yes |
| 03 context-and-scope: CLI row and knowledge-mode paragraphs | `docs/arc42/03-context-and-scope.md` | Yes | Overview | batch 1 docs task | `9501e585` names `givn kokomo check\|status`, `givn addons enable kokomo`, and the hidden-command rule | yes |
| 05 building-block-view: one `kokomo` module row | `docs/arc42/05-building-block-view.md` | Yes | Architecture Impact | batch 2 docs task | `9501e585` replaces the two `cli::knowledge*` rows with the `src/kokomo/mod.rs` façade over `check.rs`, `flow.rs`, `vault.rs` | yes |
| 06 runtime-view: sequences 6.26 and the coverage refusal | `docs/arc42/06-runtime-view.md` | Yes | Technology Decisions | batch 2 docs task | `9501e585` names `givn kokomo check\|status`, `crate::kokomo::*`, and `kokomo addon is disabled` | yes |
| 08 crosscutting-concepts §8.32 | `docs/arc42/08-crosscutting-concepts.md:873,945` | Yes | Overview and Interaction Coverage | batch 2 docs task | `9501e585` names the `kokomo` addon, `src/kokomo/flow.rs`, the hidden surface, and the retired `givn-knowledge` skill | yes |
| 09 architecture-decisions: ADR-083 and ADR-084 amendments | `docs/arc42/adr/ADR-083-knowledge-vault-contract.md:80-102`, `docs/arc42/adr/ADR-084-vaultdb-core-knowledge-graph.md`, chapter 09 register | Yes | Technology Decisions | batch 1 docs task | `9501e585` amends both ADRs and the chapter-09 rows; `addons.knowledge` stays documented as the retired key | yes |
| 10 quality-requirements: QC-23 and QC-24 | `docs/arc42/10-quality-requirements.md` | Yes | Overview | batch 2 docs task | `9501e585` names the `kokomo` addon and the `kokomo addon is disabled` refusal; the `--knowledge` selector is unchanged | yes |
| 11 risks-and-technical-debt: R-187 updated, R-190 added | `docs/arc42/11-risks-and-technical-debt.md:40` | Yes | Technology Decisions and proposal out-of-scope | batch 1 docs task | `9501e585` adds R-190 with the manual `addons.knowledge` rename and the `givn-knowledge` manual-transition report | yes |
| 07 deployment-view, 12 glossary, 01, 04 | `docs/arc42/07-deployment-view.md`, `docs/arc42/12-glossary.md`, 01, 04 | No (each with a reason in `arc42.md`) | n/a | n/a | No project path, no new domain term, and no goal or strategy change; `knowledge/` and `--knowledge` keep their names | yes |

- [x] Every row in `arc42.md` carries an explicit Yes/No and a reason.
- [x] Every chapter marked affected was opened once and checked for stale, contradictory, or placeholder content.
- [x] Every Arc42 fact or architecture decision relevant to this change is represented in `design.md` and mapped to one or more tasks in `tasks.md`.
- [x] The completed implementation follows those facts and decisions; evidence names the built file, command, test, or observable result.
- [x] Architecture changes discovered in the completed implementation are recorded in the durable Arc42 chapter and the change-level assessment.
- [x] No mismatch remains.

ARC42 CONFORMANCE: CLEAN

**Result:** CLEAN.

## Ubiquitous language conformance

`docs/glossary.md` and `docs/domain-model.md` carry no new domain term: the
change renames an addon identifier, not a domain concept, and the vault
vocabulary (`knowledge/`, the record types, "knowledge mode") stays intact.
`docs/internals-glossary.md` and `docs/reference.md` keep the technical terms.
Specs, design, and code use the same nouns: the addon id `kokomo`, the
configuration key `addons.kokomo`, the instruction id `kokomo`, the skill
`givn-kokomo`, the command `givn kokomo check|status`, the façade `crate::kokomo`,
and the retired names `addons.knowledge` and `givn-knowledge`.

The sweep for stale values found only intentional mentions: `addons.knowledge`
appears in `docs/arc42/adr/ADR-083`, `docs/arc42/08-crosscutting-concepts.md:945`,
`docs/arc42/09-architecture-decisions.md:26`, `docs/arc42/11-risks-and-technical-debt.md:40`
and `src/config/manifest.rs:334` as the retired key; `givn-knowledge` appears in
`src/skills/targets.rs:527,533`, `docs/reference.md`, `docs/arc42/08-crosscutting-concepts.md`,
`docs/arc42/adr/ADR-083`, `docs/arc42/11-risks-and-technical-debt.md`, and the
ideation-mode forbidden-phrase list at
`tests/steps/knowledge_ideation_isolation_steps.rs:298`. The permanent
`givn/specs/**` corpus still names `givn knowledge check`; the archive merge
replaces those 54 modified scenarios with the renamed ones.

Structural impact: none. The bounded contexts, aggregates, and external systems
in `docs/domain-model.md` are unchanged, so no diagram or relationship table
maintenance is needed.

## External contract conformance

The change adds no external boundary. The two existing boundaries it touches
keep their documented contract:

- **`knowledge/` vault (vaultdb format).** The embedded schema path moves to
  `assets/addons/kokomo/vaultdb-schema.yaml` (`src/coverage/knowledge.rs:28`);
  no field, collection, or relation changes. The e2e harness writes a real
  vault in the temporary project root and asserts the built binary's exit status
  and output; the component scenarios assert the parsed findings text. There is
  no permissive fake: the fixture is the real vault format the binary reads.
- **`clap` command tree.** `without_subcommand` (`src/main.rs:644`) removes the
  subcommand from the rebuilt root; clap itself emits
  `unrecognized subcommand 'kokomo'`, which the scenarios assert verbatim
  instead of a loosened substring.

No issue found.

## Coverage

No measured coverage receipt exists yet for this change:
`givn/changes/rename-knowledge-addon-to-kokomo/verification/` holds the tasks
receipt and the two runner result files, and the archive gate runs
`./measure-coverage.sh` and `./merge-coverages.sh` against the committed
candidate, whose Cobertura report is authoritative. No percentage is claimed
here; the classification below is from static inspection of the changed source,
the delta scenarios, and the classic tests. No branch instrumentation was
removed by this change.

## Coverage gap classification

| Location | Lines | Classification | Action taken |
|---|---|---|---|
| `src/config/addons.rs` registry entry (`id: "kokomo"`, `Materialization::FilesAndSkill`) | changed | covered, no gap | "Enabling the kokomo addon scaffolds the refined vault without a use-case index" and "givn init --no-addons writes an explicit false for every addon including ise" drive the compiled binary; `ise_and_kokomo_are_the_opt_in_addons` pins the declared defaults |
| `src/config/manifest.rs` `Addons::kokomo`, `NAMES`, `RETIRED`, `get`, defaults, `next_value` | changed | covered, no gap | the retired-key refusal scenario, the `--no-addons` scenario, and the addon list scenarios; the existing `src/config/lock.rs` unit tests cover the lock serialization path with the renamed keys |
| `src/config/lock.rs` opt-in list | changed | covered, no gap | updated lock unit tests (`:299-391`) plus the archive lock flow in the permanent corpus |
| `src/main.rs` `Commands::Kokomo`, `KokomoCommands`, `command_tree` gate, dispatch | changed | covered, no gap | "The kokomo command is hidden while the kokomo addon is disabled" asserts `givn --help` omission and the three refusals; "The removed kokomo sync subcommand is refused"; the `@e2e` check and status scenarios exercise the dispatch arms |
| `src/kokomo/mod.rs` façade | new | covered, no gap | every façade entry point is reached through the binary by the `kokomo check`, `kokomo status`, vault-gate, persona, and scaffold scenarios |
| `src/kokomo/check.rs`, `src/kokomo/flow.rs` | moved | covered, no gap | behavior unchanged by the move; 30 `check-knowledge-base` and 8 `derive-discovery-flow` delta scenarios run the paths through the binary |
| `src/kokomo/vault.rs` `scaffold_vault`, `sync_suite`, `refresh_contract_assets` | moved | covered, no gap | the scaffold scenarios assert the created `knowledge/` collections and the absence of `kokomo/state`; `givn skills sync` scenarios in the permanent corpus refresh the suite and contract assets |
| `src/cli/addons.rs` enable/disable branches, `materialize`, `addon_skill_name`, `remove_skill_addon_files` | changed | covered, no gap | the three `instruction-integrity` scenarios assert the installed `givn-kokomo` skill, the removed `givn-knowledge` skill, and the restored ideation set |
| `src/skills/render.rs`, `src/skills/targets.rs` skill set and retirement arm | changed | covered, no gap | the same three scenarios plus the permanent `givn-explore` retirement scenarios; `retired_skill_replacement("givn-knowledge")` is reached by the retirement report asserted there |
| `src/coverage/knowledge.rs` addon gate | changed | covered, no gap | "A knowledge selector is refused when the kokomo addon is disabled" asserts exit non-zero and the `kokomo addon is disabled` message; 15 further scenarios run the enabled path |
| `src/cli/instructions.rs` instruction registry and knowledge-mode routing | changed | covered, no gap | "Knowledge mode serves and installs only Kokomo discovery guidance", "Ideation mode serves and installs only the legacy ideation guidance", and the `unknown artifact 'kokomo'` step |
| `src/cli/{check,archive,new,status,init,addon_report}.rs`, `src/cli/lint/hygiene.rs`, `src/visual/review.rs` | changed | covered, no gap | renamed call paths only; the persona scenarios ("A knowledge-mode persona reference …", "A knowledge-mode visual review …") and the `@e2e` interactive init scenario reach them |
| `assets/**` templates and conditionals | changed | covered, no gap | `tests/common/instruction_references.rs` and the instruction-integrity scenarios assert the rendered guidance and the forbidden `givn-knowledge` phrase |
| Delta and e2e step files | changed | not executable production source | test code; every step body asserts real output, files, or skill paths |
| Branch instrumentation | not measured in this review | archive measures the committed candidate | no instrumentation was removed by this change |

No uncovered production region remains; no dead code was introduced, and no gap
is excused outside the three buckets.

## Scenario execution evidence

```json
{
  "schema": 4,
  "change": "rename-knowledge-addon-to-kokomo",
  "status": "passed",
  "head": "0e0b1d4e801f5fb22a5229e83aa12bcff34e00ca",
  "features_path": "givn/changes/rename-knowledge-addon-to-kokomo/specs",
  "features_digest": "4996e32afa4b332a7c257c26460d17874077a538414ae3f9a811a9abbc69f279",
  "command": "./run-tests.sh --non-e2e",
  "runner_exit": 0,
  "result": { "total": 77, "passed": 77, "failed": 0, "skipped": 0 },
  "test_levels": {
    "non_e2e": { "status": "passed", "total": 77, "passed": 77, "failed": 0, "skipped": 0 },
    "e2e": { "status": "passed", "total": 3, "passed": 3, "failed": 0, "skipped": 0 }
  }
}
```

**Receipt status:** passed at `0e0b1d4e` for 80 scenario executions (77
non_e2e, 3 e2e) with zero failed or skipped scenarios; the later commits record
the receipt (`ba71153d`) and change no behavior inputs. The `e2e` result file
names the built product `target/debug/givn` (`product_sha256
b45162f2f7b409fe32dc67b6a9e6d4b38ddc8ac214e95b408f2e29730ff95a90`).

## Overlap dispositions

`givn check review` reports `✓ overlap dispositions passed` on the net delta
(7 added, 54 modified, 6 removed). The 860 `[SHAPE]` and `[SUBST]` lint
advisories that name the delta are advisory shape matches between the permanent
`verify-change` scenarios and the delta's modified knowledge-mode scenarios;
they are not contradiction overlaps and the review gate requires no disposition
row for a non-contradiction shape match (`src/overlap/analysis.rs:621-660`,
pinned by `shape_advisory_does_not_require_disposition`). No contradiction
overlap and no duplicate finding names the delta, so no finding pair needs a
classification.

| Scenario A | Scenario B | Decision |
|---|---|---|

## Split-or-keep

`givn lint --change rename-knowledge-addon-to-kokomo` reports no long-scenario
finding for the delta, so no split-or-keep decision applies.

| Scenario | Decision | Reason |
|---|---|---|

## Removed and added scenario pairs

Net delta: 7 added, 54 modified, 6 removed. Each removed record is a
`@givn.removed` placeholder for a scenario the delta replaces; the new scenario
is the kokomo-named successor:

| Removed scenario | Added scenario | Relation |
|---|---|---|
| Enabling the knowledge addon scaffolds the refined vault without a use-case index (`initialize-project/enable-optional-addons.feature`) | Enabling the kokomo addon scaffolds the refined vault without a use-case index | supersedes: same behavior under the renamed addon id |
| The removed knowledge sync subcommand is refused (`govern-knowledge-base/check-knowledge-base.feature`) | The removed kokomo sync subcommand is refused | supersedes: same refusal for `givn kokomo sync` |
| Knowledge status is refused when the knowledge addon is disabled (`govern-knowledge-base/derive-discovery-flow.feature`) | The kokomo command is hidden while the kokomo addon is disabled | supersedes: the retired refusal is replaced by the command-tree absence rule plus the `givn kokomo status` refusal |
| Enabling the knowledge addon does not create a kokomo state directory (`govern-knowledge-base/derive-discovery-flow.feature`) | Enabling the kokomo addon does not create a kokomo state directory | supersedes: same no-state-directory assertion under the renamed key |
| Disabling the knowledge addon restores the ideation skill set (`fragments/instruction-integrity.feature`) | Disabling the kokomo addon restores the ideation skill set | supersedes: same skill-set restoration under the renamed key |
| A knowledge selector is refused when the knowledge addon is disabled (`measure-scenario-coverage/measure-scenario-coverage.feature`) | A knowledge selector is refused when the kokomo addon is disabled | supersedes: same `--knowledge` refusal naming the `kokomo` addon |

One added scenario has no removed counterpart: "The retired knowledge addon key
is refused with the kokomo replacement" is new behavior (the `Addons::RETIRED`
pair). It is unrelated to any removed scenario.

## Advisory outline evidence

`givn outline report` covers the Rust and Python units in this tree and omits
tests, e2e, embedded assets, and documentation, which were assessed directly
from source. The changed units reconstructed from their signatures:

- `src/kokomo/mod.rs` — `check(json)`, `status(json)`, `validate_vault(project_root, change)`,
  `persona_ids(project_root)`, `discovery_state(project_root)`. Each name states
  the vault operation it performs; the module depends on the private `check`,
  `flow`, and `vault` modules only.
- `src/kokomo/vault.rs` — `scaffold_vault()`, `sync_suite(project_root)`,
  `refresh_contract_assets(project_root)`. Responsibilities are cohesive: each
  writes one artifact class into `knowledge/` or `kokomo/`.
- `src/main.rs::command_tree` — loads the effective manifest and removes the
  `ise` and `kokomo` subcommands independently; the dependency points from `main`
  into `config` and `using clap`.
- `src/config/manifest.rs::Addons` — the named field, `NAMES`, `RETIRED`, `get`,
  and the default table describe the addon keys; `RETIRED` carries the
  `("knowledge", "kokomo")` pair that `config::overlay` reports.

Responsibilities are cohesive, the façade interface is narrow (five functions
plus re-exported discovery types), dependencies point from `cli`/`main` into
`kokomo` and `config`, and no generic machinery name replaces a domain noun.
No readability finding.

## README impact decision

README-IMPACT: none

`README.md` names no addon id, no `givn knowledge` command, and no settings key;
its only related row (line 41) names the Shared Kokomo knowledge base and the
`docs/reference.md#addons` anchor, which still resolves. `docs/reference.md`
carries the user-facing update for the command, flag, addon table, and file
layout rows.

## Sign-off

- [x] Implementation evidence check: CLEAN (0 empty step bodies in the changed step files; all 61 scenario commits verified against production or test code; every promised primitive and the `Kokomo` façade exist and are the only consumers' entry point; no downgraded `@e2e` scenario; no parallel e2e implementation; no over-produced e2e coverage).
- [x] Scenario evidence is recorded per scope in the verification receipt; review does not re-run. Both test levels (`non_e2e` 77/77, `e2e` 3/3) have zero failures and skips.
- [x] Every coverage gap is classified under the three buckets from static inspection; no measured receipt exists yet and the archive measurement is authoritative.
- [x] Runner capabilities proven: Scenario Outline with `Examples`, data tables, docstrings, and shared step bindings across capabilities are exercised by the delta corpus; strict undefined/ambiguous/pending failure holds in both runners.
- [x] No `@wip` tag remains in the delta; the delta spec contains no implementation-layer detail (the vault paths and CLI commands it names are user-facing).
- [x] Canonical E2E policy was read; three normalized inventory actions map to three `@e2e` scenarios; each has a real-interface assertion (exit status, stdout, `givn/config.yaml`, installed skill paths, or the captured transcript) and the reviewed CLI driver. Browser UI is never replaced by HTTP/fetch, and no browser UI exists.
- [x] The exact file(s) `verify.e2e_command` invokes were read (`e2e/tests/e2e_runner.rs` and `e2e/tests/steps/**`) and the tree including untracked files was searched for a second `@e2e` file implementation.
- [x] Design match: commands, file layout, and framework/driver match `design.md`; only line-offset citations drifted.
- [x] External adapters and their test doubles match the documented provider contract; no permissive double exists and no boundary was added.
- [x] Interaction coverage maps every inventory entry to a matrix row, an existing `@e2e` scenario, and step definitions using the promised driving mechanism.
- [x] The local run command (`cargo run -- instructions`) starts the product cleanly; there is no multi-service stack or digital twin.
- [x] arc42 conformance is CLEAN and every affected chapter carries a reason and completed evidence.
- [x] No finding anywhere in this report is excused with a classification outside the three buckets.

REVIEW: PASS
