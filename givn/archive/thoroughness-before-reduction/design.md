# Design: thoroughness-before-reduction

## Overview

The change moves three product surfaces and deletes one:

1. **Placement boundary.** The managed `givn-project` block is inserted directly below the leading level-one heading on first insertion, or at the top of `AGENTS.md` when no level-one heading exists. An existing block is refreshed in place, so its position and every surrounding byte survive.
2. **Served-guidance boundary.** The `steps`, `architecture-principles`, `review`, `challenge`, and communication-policy text gain one phase-specific thoroughness rule each. The unique coding rules of `dev-principles` move into `steps`; its modular-boundaries paragraph moves into `architecture-principles`, where the existing development-guidance scenario already requires it.
3. **Retirement boundary.** `dev-principles` leaves the callable instruction surface and `givn-dev-principles` leaves the generated skill set. A safe request is refused with a pointer to `givn instructions steps`; a generated skill directory is removed, a custom copy is preserved and reported for manual transition.
4. **Unchanged boundary.** The legacy `dev_principles` and `architecture_principles` configuration keys stay accepted and ignored, and `src/config/manifest.rs` keeps its built-in-key list.

The change rebuilds one Component (see `Decides D4`).

## Decisions

- **Decides D1 (proposal D1): first insertion goes below the leading level-one heading.** A new helper writes the block under the first `# ` line outside a fenced code block and at the top of the file when none exists. An existing block keeps its position and is replaced in place. Rejected: the current append at the end of the file (guidance sits under project notes) and reusing `apply_after_title` (it moves an existing block to the top, which breaks developer-chosen positions). Realized in `src/cli/agents_block.rs` and `src/cli/project_hint.rs`.
- **Decides D2 (proposal D2): `dev-principles` retires and its unique rules fold into `steps`.** The instruction id moves to `RETIRED_INSTRUCTION_IDS` with replacement `givn instructions steps`; the asset is deleted; the generated skill leaves `default_skill_names()` and joins `RETIRED_MANAGED_SKILLS`. The `challenge` Dev list is deleted and its canonical pointer rewritten. The modular-boundaries paragraph moves to `architecture-principles`, because the retained `serve-extended-rules` scenario asserts that served guidance rather than the retired instruction. Legacy configuration keys stay accepted through the unchanged `Addons::BUILT_IN` list in `src/config/manifest.rs`. Realized in `src/cli/instructions.rs`, `src/skills/render.rs`, `src/skills/targets.rs`, `assets/instructions/challenge.md`, `assets/instructions/steps.md`, and `assets/instructions/architecture-principles.md`.
- **Decides D3 (proposal D3): the startup block quotes the English sentence.** The block carries the English quote and no French wording, in one paragraph with the three rules. Realized in `assets/agents-project-hint.md`.
- **Decides D4: single-component rebuild of the managed-block placement Component.**
  Rebuild scope: component
  Rebuild access: working-tree
  Rebuild outcome: adopt

  Consumers: `givn init` and `givn skills sync` through `src/cli/project_hint.rs`; the same block writer also serves the `communication-policy` block through `src/skills/targets.rs` and the README coverage badge through `src/cli/coverage_gate.rs`. Persisted state: none; the blocks are regenerated on every synchronization. Rebuild boundary: `src/cli/agents_block.rs` and `src/cli/project_hint.rs`. The rebuild replaces the block upsert helpers and the project-hint call while preserving `apply`, `apply_after_title`, and `remove`; the `givn-project` and `communication-policy` blocks in `AGENTS.md` and the README badge are its output contract.
- **Decides D5: one new placement helper, no change to the coverage-badge path.** `apply_after_title_if_absent` delegates to `upsert_block` when the markers exist and to `upsert_after_title` otherwise. `apply_after_title` and `upsert_after_title` stay byte-compatible for `src/cli/coverage_gate.rs`, which must keep moving the badge under the README title. Rejected: adding a position parameter to `apply_after_title` (the coverage badge needs the moving behavior, the project block does not). Realized in `src/cli/agents_block.rs`.
- **Decides D6: the retired-skill manual transition names the replacement skill per name.** `givn-dev-principles` maps to `givn-steps`; `givn-explore` keeps `givn-start`. One constant and one lookup function replace the hard-coded sentence. Realized in `src/skills/targets.rs`.
- **Decides D7: the communication block stays within 300 words by trimming three restatements.** The new Documentation bullet adds 17 whitespace tokens (16 words plus the list marker); the intro sentence and two trailing clauses remove 20 tokens. The managed block therefore counts 297 tokens including its opening fence marker against the 300-token scenario. Rejected: raising the budget. Realized in `assets/addons/communication-policy/policy.md`.

Enforced rebuild record for this change:

Rebuild decision: rebuild
Rebuild targets: src/cli/agents_block.rs, src/cli/project_hint.rs
Rebuild execution: same context
Rebuild execution reason: the development record holds no change-scoped fresh-context subagent or session reference, so the fresh-context claim is not evidenced and the review records the context it can substantiate.

Inspected paths: `src/cli/agents_block.rs`, `src/cli/project_hint.rs`, `src/cli/instructions.rs`, `src/skills/render.rs`, `src/skills/targets.rs`, and the step files under `tests/steps/`. `givn/ise.yaml` matches these paths with `source: src/**` and `source: tests/**`, so the change has hits under `source:` and a skip is void. The rebuild covers the placement Component named in `Decides D4`; the catalogue and skill-set edits stay outside that boundary and appear in `Changed outside scope`.

## Architecture Impact

```mermaid
flowchart LR
  INIT["givn init"] --> HINT["project_hint::apply"]
  SYNC["givn skills sync"] --> HINT
  HINT --> NEW["agents_block::apply_after_title_if_absent"]
  NEW --> MARK{"block markers exist?"}
  MARK -->|yes| INPLACE["upsert_block: replace in place"]
  MARK -->|no| UNDER["upsert_after_title: below leading H1 or top"]
  INPLACE --> AGENTS["AGENTS.md givn-project block"]
  UNDER --> AGENTS
  SYNC --> NAMES["default_skill_names()"]
  NAMES --> RETIRED["RETIRED_MANAGED_SKILLS reconciliation"]
  RETIRED -->|generated| REMOVE["remove skill directory"]
  RETIRED -->|custom| KEEP["manual transition, bytes preserved"]
  REQ["givn instructions dev-principles"] --> REFUSE["RETIRED_INSTRUCTION_IDS refusal"]
  REFUSE --> STEPS["point to givn instructions steps"]
```

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `ManagedStartupBlock` | initialize-project | `givn init`, `givn skills sync` | `src/cli/project_hint.rs` over `src/cli/agents_block.rs` | A second managed project file, or a per-project placement setting |
| `InstructionCatalogue` | obtain-effective-guidance | `givn instructions <id>` | `run_artifact` and the two id tables in `src/cli/instructions.rs` | A per-project retirement, or a second replacement target per id |
| `GeneratedSkillSet` | initialize-project, fragments | `givn skills sync`, `givn upgrade` | `default_skill_names()` in `src/skills/render.rs` plus `RETIRED_MANAGED_SKILLS` and `reconcile_retired_skills` in `src/skills/targets.rs` | A non-name-based retirement rule, or a per-target skill policy |

The block writer keeps one responsibility (fenced-block lifecycle). It is shared by `src/cli/project_hint.rs`, `src/skills/targets.rs` (communication policy), and `src/cli/coverage_gate.rs` (README badge); only the placement call and the new helper are in this change's rebuild, and the other call sites keep their current surface. The catalogue owns id resolution and refusal. The skill set owns generation and retirement. No Component gains a second external adapter.

## Data Model Changes

No Rust type, schema, persistent store, configuration key, or JSON shape changes. The two instruction tables keep their `&[&str]` and `&[(&str, &str)]` shapes; `RETIRED_MANAGED_SKILLS` stays a `&[&str]`.

Rust edits:

| File | Edit |
|---|---|
| `src/cli/agents_block.rs:30` | Add `pub fn apply_after_title_if_absent(path, name, body)` beside `apply_after_title`; leave `apply`, `apply_after_title`, `upsert_after_title`, `first_title_end`, and `remove_block` unchanged. |
| `src/cli/agents_block.rs:96` | Add `fn upsert_after_title_if_absent(content, name, body)`. Markers present: return `upsert_block(content, name, body)`. Markers absent: return `upsert_after_title(content, name, body)`. |
| `src/cli/project_hint.rs:48` | Replace `crate::cli::agents_block::apply(&agents_path, BLOCK_NAME, &hint)` with `apply_after_title_if_absent`. |
| `src/cli/instructions.rs:14` | Remove `"dev-principles"` from `POLICY_INSTRUCTION_IDS`. |
| `src/cli/instructions.rs:37` | Add `("dev-principles", "givn instructions steps")` to `RETIRED_INSTRUCTION_IDS`. The existing refusal prints ``the 'dev-principles' entry point is retired; use `givn instructions steps` instead``. |
| `src/skills/render.rs:137` | Remove `"givn-dev-principles"` from `default_skill_names()`. |
| `src/skills/targets.rs:400` | `RETIRED_MANAGED_SKILLS = &["givn-explore", "givn-dev-principles"]`. |
| `src/skills/targets.rs:421` | `reconcile_retired_skills` prints the per-name replacement from `retired_skill_replacement(name)`, not the literal `givn-start`. |
| `src/skills/targets.rs:1255` | Extend `retired_managed_skill_names_include_explore` with `givn-dev-principles` membership and the absent default-skill assertion. |
| `src/skills/targets.rs:1263` | Remove `"givn-dev-principles"` from the `all_skill_templates_are_embedded` extension list. |
| `src/spec/routing_table.rs:31` | Locate the `Decision` column from the proposal table header. Accept the canonical three-column `Proposed capability | Decision | Rationale` table and keep the existing four-column index. Add one parser test for the three-column shape. |

Review correction R1 (small technical adjustment): the proposal guidance says to omit the recommendation column when `givn spec route` reports no signal, but `parse_routing_table` required a fourth cell. The parser now reads the `Decision` column from the header, so the canonical three-column table is accepted; four-column tables keep the same column. This changes no observable behavior, external contract, or Component interface. The proposal drops the recommendation column.

New helper (exact shape):

```rust
pub fn apply_after_title_if_absent(path: &Path, name: &str, body: &str) -> Result<()> {
    let existing = if path.exists() {
        std::fs::read_to_string(path)?
    } else {
        String::new()
    };

    let updated = upsert_after_title_if_absent(&existing, name, body.trim_end());
    if updated != existing {
        std::fs::write(path, updated)?;
    }
    Ok(())
}
```

`first_title_end` already skips headings inside fenced code and returns the first `# ` line, so the "leading heading" rule needs no new scanner.

Asset edits:

| File | Edit |
|---|---|
| `assets/agents-project-hint.md` | Insert one paragraph between the two-line intro and the first bullet: `"Perfection is achieved, not when there is nothing more to add, but when there is nothing left to take away." Think thoroughly before cutting, take no shortcuts on effort, and keep only the essential.` |
| `assets/instructions/steps.md` | Insert `## Rule: thoroughness before reduction` after the dialog paragraph (line 9): `Think thoroughly before cutting: finish the analysis before removing a layer, an interface, or a branch. Take no shortcuts on effort: choose the right fix, not the cheaper one. Keep only the essential: remove code, tests, and documentation nothing needs.` |
| `assets/instructions/steps.md` | Insert `## Rule: fix at the source` before `## Step reuse` (line 102): `No hypothetical providers or plugin registries for imagined consumers. Remove obsolete code: no leftover aliases, re-exports, or commented-out scaffolding. Never suppress a warning or special-case an input instead of fixing the cause. Code ownership is collaborative: leave touched code better than you found it, and treat unexpected changes as another author's work.` |
| `assets/instructions/architecture-principles.md` | Insert `## Modular boundaries from the first implementation` before `## Decision timing`: `Build cohesive responsibility modules with narrow Component interfaces, keep external adapters separate, compose them in one explicit root, and make dependency direction explicit. A narrow module API is acceptable unless isolation or substitution needs an explicit interface.` |
| `assets/instructions/architecture-principles.md` | Append to `## Precedence: KISS before Component interfaces`: `Do not reject a sound solution because the refactor costs effort. After the full analysis, cut unnecessary layers and interfaces.` |
| `assets/instructions/review.md` | Add item 10 to `## Implementation evidence check`: `10. **Effort shortcuts and removable output.** Check for effort shortcuts: a weaker fix chosen because the right one costs more work, or a test level weakened to avoid the work. Check for code, tests, and documentation that can be removed without losing a needed requirement.` |
| `assets/instructions/challenge.md:26` | Add to `### Simplify`: `- Check for effort shortcuts: a weaker fix chosen because the right one costs more work.` and `- Check for code or documentation that can be removed.` |
| `assets/instructions/challenge.md:99` | Replace the canonical line with ``- Canonical: `givn instructions steps` and `givn instructions architecture-principles`.`` and delete the `### Dev` list. Keep `### Architecture` and `## Quality Lenses`. |
| `assets/addons/communication-policy/policy.md:27` | Append the Documentation bullet `- **Omit what is unnecessary.** Do not create documentation that can be omitted without losing needed information.` |
| `assets/addons/communication-policy/policy.md:3` | Delete `Presentation, wording, and documentation rules for this project.` |
| `assets/addons/communication-policy/policy.md:11` | Trim the Show-examples tail from `A label is not an example.` |
| `assets/addons/communication-policy/policy.md:22` | Trim the Point-to-artifacts tail from `; do not describe layouts in prose`. |
| `assets/config.yaml.tmpl:152` | Replace the comment with `The architecture-principles and challenge instructions and the givn-challenge skill are built-in core behavior. They are not addons and have no addon setting.` |
| `docs/reference.md:84` | Delete the `givn-dev-principles` skill row. |

The three policy trims total 20 whitespace tokens and the new bullet totals 17, so the managed block counts 297 tokens including its opening fence marker against the 300-token budget.

Deletions:

- `assets/instructions/dev-principles.md`
- `assets/skills/givn-dev-principles/SKILL.md.tmpl`

`tests/common/instruction_references.rs` treats every `assets/instructions/*.md` file as a served source and resolves its directions through the built binary. Deleting the asset, removing the policy-list entry, and rewriting the `challenge` direction together keep it green; leaving the asset, the policy entry, or the challenge direction alone leaves a defect.

## Use-Case Traceability

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| First insertion sits below a leading H1, or at the top without one | D1, D5 | `initialize-a-project` first-insertion scenarios; existing init E2E |
| A refresh keeps position and surrounding bytes | D1, D5 | `initialize-a-project` refresh scenario. This scenario passes immediately: the current `upsert_block` path already refreshes in place. It is a regression guard against the placement change, not a RED-first requirement. |
| The block opens with the quote and the three rules | D3 | `initialize-a-project` quote scenario |
| `dev-principles` is refused with a pointer to `steps` | D2 | `serve-extended-rules` refusal scenario |
| Coding rules reach the implementation step | D2 | `serve-extended-rules` steps and folded-rules scenarios |
| Modular boundaries reach the first production implementation | D2 | `serve-extended-rules` modified development-guidance scenario |
| Served prose stays coherent across steps, review, challenge, and the startup block | D1, D2, D3, D7 | `serve-extended-rules`, `enable-optional-addons`, `initialize-a-project` scenarios |
| Architecture guidance weighs effort after the analysis | D2 | `serve-extended-rules` architecture scenario |
| Review and challenge check effort shortcuts and removable output | D2 | `serve-extended-rules` review scenario; `enable-optional-addons` challenge outline |
| Generated dev-principles skills are removed, custom copies preserved and pointed to `givn-steps` | D2, D6 | `refresh-generated-guidance` scenarios |
| The communication block forbids unnecessary documentation | D7 | `enable-optional-addons` communication scenario |
| Legacy `dev_principles` keys stay accepted | D2 | `upgrade-a-project` scenarios, unchanged |

### Persona disposition

| Persona | Relevance | Evidence |
|---|---|---|
| developer--primary-user | Initializes a project, reads the startup block, may keep a custom dev-principles skill | `initialize-a-project`, `refresh-generated-guidance` |
| agent--technical-role | Follows the startup block, the step rules, and the retired-instruction refusal | `serve-extended-rules`, `initialize-a-project` |
| givn-maintainer--owner | Maintains the assets, the instruction tables, and the skill retirement | `refresh-generated-guidance`, `enable-optional-addons` |

## Visual Design Contract

- Interface: terminal
- Viewports: not applicable
- Design system: not applicable
- Persona: developer--primary-user, agent--technical-role, givn-maintainer--owner

The visible surface is served CLI text, generated `AGENTS.md` blocks, and generated skill files. No browser screen is involved. The scenarios spawn the real binary, run `givn skills sync`, and read the written files.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| `initialize-a-project` | `tests/steps/initialize_a_project_steps.rs` | same file |
| `enable-optional-addons` | `tests/steps/default_all_addons_steps.rs` | same file |
| `serve-extended-rules` | `tests/steps/serve_extended_rules_steps.rs` | same file |
| `refresh-generated-guidance` | `tests/steps/prose_consolidation_steps.rs` | same file |

Every delta phrase is bound in the permanent per-capability file; no delta step copy is introduced. `refresh-generated-guidance` keeps its existing bindings in `tests/steps/prose_consolidation_steps.rs` (the retired-explore block at line 923), so the two dev-principles steps join that block and reuse its `write_project_file` helper.

Permanent step edits in the same batch:

- **`tests/steps/initialize_a_project_steps.rs`**: Bind every new phrase in the four scenarios: the four fixture Givens, the placement and refresh Thens (one is shared), the quote Then, and the three rule Thens. Reuse `fixture`, `report`, and `common::run_givn`.
- **`tests/steps/prose_consolidation_steps.rs`**: Add `a recognizable generated dev-principles skill at "<path>"` and `a custom dev-principles skill at "<path>" with content "<text>"`; the generated fixture carries `name: givn-dev-principles` plus `givn instructions dev-principles`. The custom scenario asserts the `givn-steps` replacement in stdout, so a wrong lookup fails.
- **`tests/steps/default_all_addons_steps.rs:538`**: Delete `challenge_names_canonical_principles` and `challenge_includes_condensed_principles`; add `does not direct the author to givn instructions dev-principles`, `carries no separate engineering-principles list`, `checks for effort shortcuts`, `checks for code or documentation that can be removed`, and the communication documentation bullet. Split the report binding at line 673: keep `the report names the domain-modeling and givn-challenge skills`, and add `the report does not name the dev-principles skill`.
- **`tests/steps/serve_extended_rules_steps.rs:1418`**: `first_production_implementation` serves `architecture-principles` instead of `dev-principles`. Add the retired-id assertions, the steps content assertions, the `the author requests the architecture-principles instruction through the Givn CLI` binding and its content assertions, and the review content assertions.

Semantic replacements at archive: four `@givn.modified` scenarios replace the body of the same-titled permanent scenario (`Challenge guidance researches the subject before asking unresolved decisions`, `The communication block binds documentation to named artifacts`, `Served development guidance requires modular boundaries from the start`, `givn skills sync includes skill and command addons when enabled`). The served assets change in the same batch, so the permanent feature bodies are updated to the delta bodies while this change is active; otherwise the permanent suite fails. The eleven `@givn.added` scenarios append new titles. `instruction-integrity` gains no delta scenario; its existing steps stay unchanged. The dropped `does not demand hypothetical providers or plugin registries` assertion moves to the new steps folded-rules scenario, which owns that rule after the retirement.

Test runner commands (from `givn/commands.yaml`):

```text
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

`./run-tests.sh --non-e2e` executes the feature corpus selected by `GIVN_FEATURES`: `givn/specs/**` by default and the change's `specs/**` when `givn check tasks --change` sets it. The retained corpus and the delta are separate runs. `./run-tests.sh --e2e` executes the `@e2e` scope through the declared `e2e/` package.

Single-scenario command:

```text
GIVN_FEATURES=givn/changes/thoroughness-before-reduction/specs \
  cargo test --locked --test features_runner -- --exact \
  'fragments/refresh-generated-guidance.feature::Synchronization removes a recognizable generated dev-principles skill'
```

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `apply_after_title_if_absent` | `pub fn` | Write a named block, placing a new one below the leading H1 and replacing an existing one in place |
| `upsert_after_title_if_absent` | `fn` | Pure content transform behind `apply_after_title_if_absent` |
| `retired_skill_replacement` | `fn` | Map a retired skill name to the skill that replaces it in the manual-transition report |

## Strict Mode

`tests/features_runner.rs` calls `.fail_on_skipped()` on the Cucumber builder in both the filtered suite path (line 58) and the single-scenario path (line 163), so an undefined or pending step fails the run. Delta scenarios carry `@wip` until their bindings exist. New step bodies start as `unimplemented!("TODO")` during RED and are replaced before GREEN; no step body is left empty.

## E2E Smoke Test Infrastructure

No new `@e2e` scenario is added. The change adds no user action: it changes file placement and served text behind existing requests, so the normalized one-E2E-per-action scope keeps the existing smoke evidence:

| Capability | Existing smoke scenarios |
|---|---|
| `initialize-a-project` | Consumer selects agent targets during interactive init; Consumer runs init non-interactively and gets opencode skills; Consumer re-syncs skills after init and the selection is honoured |
| `enable-optional-addons` | Consumer enables the outline addon and it is listed as enabled; A consumer disables another addon while ise stays enabled; A consumer lists addons and each declared default is reported; Consumer lists addons and sees each addon's materialized files reported |
| `serve-extended-rules` | An agent receives the extended instruction through the Givn CLI; The implement instruction is served as its own id |
| `prose-consolidation` | Canonical E2E policy is emitted by specs instructions; Generated guidance points to the canonical E2E policy |
| `refresh-generated-guidance` | Synchronized guidance explains how to resolve the deterministic gates |
| `instruction-integrity` | An agent requests machine-readable artifact guidance; Author starts a session with the universal dialog obligation |
| `apply-a-managed-upgrade` | A clean project without migration requirements receives one managed upgrade commit; Instructions surface an unfinished 1.0 transition; A consumer invoking a retired engine command is told it does not exist; A consumer invoking the retired history rewrite command is told it does not exist; A completed maintenance migration can be archived without a product specification |

- **E2E runner command:** `./run-tests.sh --e2e`, selecting only `@e2e` from the same `GIVN_FEATURES` path.
- **E2E step location:** the existing `e2e/` package; no new E2E step file.
- **Local test infrastructure:** the compiled `givn` binary through `GIVN_BIN`; temporary project roots; no server, browser, database, or digital twin.
- **E2E framework choice:** cucumber-rs through the declared `e2e/` package; it drives the real CLI and reads the written files.
- **E2E strict-mode proof:** the package fails unbound or skipped steps, inherited from the existing suite.

## External Boundary Cases

| Boundary | Adversarial case | Handling |
|---|---|---|
| `AGENTS.md` without a leading H1 | Project notes only | The block is inserted at the top; repeated refreshes do not accumulate blank lines (`upsert_after_title` trim rule). |
| `AGENTS.md` with an H1 inside a fence | Fenced `# ` line above the real heading | `first_title_end` skips fenced lines; the block lands under the real heading. |
| Existing block away from the heading | Hand-written architecture note above the block | Markers exist, so `upsert_block` replaces in place and both notes stay byte-for-byte unchanged. |
| Missing `AGENTS.md` | Fresh project root | The file is created with the block; the first-insertion path supplies the top position. |
| Generated dev-principles skill | Recognizable generated bytes at `<target>/skills/givn-dev-principles/SKILL.md` | The directory is removed and the report names it. |
| Custom dev-principles skill | Same path, project-authored bytes | Bytes are preserved and the report prints `manual transition` naming `givn-dev-principles`. |
| Retired instruction id | `givn instructions dev-principles` | Refused before the cascade, so a project-owned override cannot restore it. |
| Legacy configuration keys | `addons.dev_principles: true` in an existing project | Accepted and ignored by the unchanged `Addons::BUILT_IN` list; no upgrade refusal. |
| Word budget | Policy edits push the block past 300 words | The three planned trims leave 297 tokens including the fence marker; the scenario fails on a higher count. |

## Local Runnability

Local run command:

```text
cargo run -- instructions
```

The retired id is observed with `cargo run -- instructions dev-principles`. The change's guidance is read with `cargo run -- instructions design --change thoroughness-before-reduction`. The product is a local CLI; no database, container, service, or digital twin is involved. Test fixtures create temporary project roots and run `givn init` and `givn skills sync` against them.

## Coverage Process Boundaries

Coverage is enabled (`addons.coverage: true`, `measure-coverage.sh` + `merge-coverages.sh`). The change edits `src/cli/agents_block.rs`, `src/cli/project_hint.rs`, `src/cli/instructions.rs`, `src/skills/render.rs`, and `src/skills/targets.rs`, so both instrumented replays exercise the new helper and the retirement paths.

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| `features_runner` non-e2e | `measure-coverage.sh` (`cargo llvm-cov nextest`, `not @e2e`) | instrumented `target/llvm-cov-target` build of the test harness and `givn` binary | profraw under `target/llvm-cov-target` | `cargo llvm-cov report --cobertura` to `coverage/non-e2e-cobertura.xml` | `upsert_after_title_if_absent` runs both branches; `serve-extended-rules` exercises the refusal |
| `features_runner` e2e | `measure-coverage.sh` (`@e2e` through `./run-tests.sh --e2e`) | instrumented `givn` binary handed to the package through `GIVN_BIN` | profraw reset with `cargo llvm-cov clean --profraw-only`, pattern exported through `LLVM_PROFILE_FILE` | `cargo llvm-cov report --cobertura` to `coverage/e2e-cobertura.xml` | init and sync scenarios exercise `project_hint::apply` and `reconcile_retired_skills` |
| `ready_fixture` | `measure-coverage.sh` | plain `ready_fixture` binary, independent of the product | discarded with the profraw clean before the replay | n/a | fixture startup path only; not changed here |

Measured population: production source under `src/`. Excluded: tests, the E2E package, generated code, benchmark-owned probes. Changed after result: forbidden.

## Interaction Coverage Matrix

| Inventory entry | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| `initialize-a-project` select agent targets in the interactive terminal | Consumer selects agent targets during interactive init | CLI | spawn `givn init` in a PTY, mark `.claude`, and read the terminal stream and `AGENTS.md` |
| `initialize-a-project` initialize with an explicit noninteractive target selection | Consumer runs init non-interactively and gets opencode skills | CLI | spawn `givn init --agents opencode` in a temporary root and read `AGENTS.md` |
| `initialize-a-project` resynchronize selected targets | Consumer re-syncs skills after init and the selection is honoured | CLI | run `givn skills sync` and read `AGENTS.md` |
| `enable-optional-addons` enable an optional addon | Consumer enables the outline addon and it is listed as enabled | CLI | run `givn addons enable outline` and read the `AGENTS.md` block |
| `enable-optional-addons` disable an optional addon | A consumer disables another addon while ise stays enabled | CLI | run `givn addons disable <name>` and read the report and the `AGENTS.md` blocks |
| `enable-optional-addons` list the registered addons | A consumer lists addons and each declared default is reported | CLI | run `givn addons list` and read the declared defaults |
| `enable-optional-addons` list addons with their materialized files | Consumer lists addons and sees each addon's materialized files reported | CLI | run `givn addons list` and read the reported files |
| `serve-extended-rules` request effective instructions by id | An agent receives the extended instruction through the Givn CLI | CLI | spawn `givn instructions proposal` with the recorded project extension and read stdout |
| `serve-extended-rules` request the implementation-step guidance by its own id | The implement instruction is served as its own id | CLI | spawn `givn instructions implement --change enforced-change` and read stdout |
| `prose-consolidation` request canonical E2E guidance | Canonical E2E policy is emitted by specs instructions | CLI | spawn `givn instructions specs` and read the canonical E2E policy |
| `prose-consolidation` synchronize and inspect generated E2E guidance | Generated guidance points to the canonical E2E policy | CLI | run `givn skills sync` and read the generated guidance |
| `instruction-integrity` resolve an instruction and expose the machine contract | An agent requests machine-readable artifact guidance | CLI | spawn `givn instructions specs --json` and parse the response |
| `instruction-integrity` request normal session-start instructions | Author starts a session with the universal dialog obligation | CLI | spawn `givn instructions` and read the startup guidance |
| `refresh-generated-guidance` synchronize selected skills | Synchronized guidance explains how to resolve the deterministic gates | CLI | run `givn skills sync` and read `.opencode/skills/` |
| `apply-a-managed-upgrade` run a managed upgrade | A clean project without migration requirements receives one managed upgrade commit | CLI | run `givn upgrade` in a committed fixture and read the managed revision |
| `apply-a-managed-upgrade` request project-state instructions with an unfinished 1.0 transition | Instructions surface an unfinished 1.0 transition | CLI | spawn `givn instructions` in the transition fixture and read stdout |
| `apply-a-managed-upgrade` invoke a retired engine command | A consumer invoking a retired engine command is told it does not exist | CLI | spawn the retired engine command and read stderr |
| `apply-a-managed-upgrade` invoke the retired history rewrite command | A consumer invoking the retired history rewrite command is told it does not exist | CLI | spawn the retired history-rewrite command and read stderr |
| `apply-a-managed-upgrade` archive a maintenance migration | A completed maintenance migration can be archived without a product specification | CLI | run `givn archive --change <id>` and read the receipt |

The new scenarios are regular variants of these existing actions. No new inventory entry, `@e2e` tag, or driving mechanism is introduced. `prose-consolidation` and `apply-a-managed-upgrade` keep their existing scenarios because this change adds no delta for them; their rows record the evidence the design relies on.

## Open Technical Questions

None. The operator fixed the placement rule, the retirement, and the quote language; the remaining choices are helper shape, text placement, and the word-budget trims recorded above.
