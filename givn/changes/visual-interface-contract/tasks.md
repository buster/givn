# Tasks: visual-interface-contract

Owning use cases: `archive-change`, `configure-ise`, `create-change`, `declare-user-interfaces`, `describe-screens`, `initialize-project`, `rebuild-in-working-tree`, `verify-change`. New use-case documents currently live under `givn/changes/visual-interface-contract/specs/<id>/usecase.md` and archive to `givn/specs/<id>/usecase.md`; each task names the durable path.

This change adds 168 delta scenarios: 161 non-`@e2e` and 7 `@e2e`. All boxes start unchecked; record the actual batch commit on each scenario line when the batch passes. Non-`@e2e` batches run first, then the `@e2e` setup and batches.

## Setup

- [x] **Task: re-prove runner strict mode and create the per-capability step skeletons**

  **Design constraints**

  - Runner `./run-tests.sh --non-e2e`; strict mode `.fail_on_skipped()` in `tests/features_runner.rs`; not-implemented stub `unimplemented!("TODO")`; no empty step bodies.

  - Single-scenario command: `GIVN_FEATURES=givn/changes/visual-interface-contract/specs cargo test --locked --test features_runner -- --exact '<usecase>/<capability>.feature::<scenario title>'`.

  - Create the regular and E2E step files named in `design.md` per capability and register them in `tests/steps/mod.rs` and `e2e/tests/steps/mod.rs`; add `tests/steps/visual_contract_support.rs` and `e2e/tests/steps/visual_contract_support.rs` with the declared-project, tokens, screen description, image, contract, delta, and evidence fixture builders.

  - `verify.command` is `./run-tests.sh --non-e2e` and `verify.e2e_command` is `./run-tests.sh --e2e`; both stay configured.

  **Strict-mode proof.** Regular runner probe `/tmp/givn-strict-probe/probe.feature` held the unbound phrase `Given an undefined step probe`. Command: `GIVN_FEATURES=/tmp/givn-strict-probe/probe.feature cargo test --locked --test features_runner -- --exact 'probe.feature::Strict mode probe'`. Output: `1 scenario (1 failed)` / `1 step (1 failed)` / `Step doesn't match any function`, exit 101. E2E runner probe `/tmp/givn-strict-probe-e2e/probe.feature` was tagged `@e2e` and held `Given an undefined e2e step probe`. Command: `GIVN_FEATURES=/tmp/givn-strict-probe-e2e/probe.feature ./run-tests.sh --e2e`. Output: `1 scenario (1 failed)` / `1 step (1 failed)` / `Step doesn't match any function`, exit 1. Both probe directories were removed; no repository file changed. Baseline re-runs at exit 0: `GIVN_FEATURES=givn/specs/initialize-project cargo test --locked --test features_runner -- --exact 'initialize-a-project.feature::Interactive init installs only the agents the user selects'` (1 passed) and `GIVN_FEATURES=givn/specs/verify-change/check-specification-health.feature ./run-tests.sh --e2e` (1 passed). Per-capability step files, the two `visual_contract_support.rs` fixture builders, and their module registrations are in place.


## Batch: declaration-config-lock

Owning use cases: `givn/specs/declare-user-interfaces/usecase.md`.

**Design constraints (shared by the batch)**

- `src/config/user_interfaces.rs` owns `UserInterfaceDeclaration`: `UserInterfaces::{Legacy, Declared(Vec<UserInterface>)}`, scalar or list of `web`, `tui`, `cli`, `none`, canonical lexicographic order; empty, unknown, duplicate, mixed `none`, and bare `interfaces` are refused by name without rewriting `givn/config.yaml`.
- `src/config/overlay.rs` recognizes `user-interfaces` and refuses the bare `interfaces` key by name in `validate_config_ownership`.
- `src/config/lock.rs` adds optional `user-interfaces: [...]` to `AddonLock`; `givn new` writes the canonical list when declared and omits the key for legacy; a lock with the key is authoritative, a lock without it or no lock resolves the current declaration; `config::lock::check` ignores declaration drift.
- `src/cli/status.rs` prints `User interfaces: <values|legacy>` on project and change views and writes `no user interface declaration` to stderr for legacy; exit stays 0.
- `src/cli/lint/mod.rs` reports the legacy advisory `legacy visual path` with severity Advisory and exit 0; a refused declaration is a blocking error naming the offending value.
- Component interface: `UserInterfaceDeclaration`. No new external adapter.

- [x] **Scenario: A single interface value is accepted and reported**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: `user-interfaces: tui` parses to `[tui]`; `givn status` prints `User interfaces: tui` and exits 0. Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: A hybrid interface list activates both contracts**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: `user-interfaces: [cli, web]` keeps the CLI transcript contract and activates the web visual gate; `givn check design` refuses an omitted Visual Design Contract with `Visual Design Contract` in stderr. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: The change lock records the declaration from change start**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: `givn new` writes the canonical `user-interfaces: [web]` into `config-lock.yaml`. Component `UserInterfaceDeclaration` + `config::lock`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: A mid-change declaration edit does not change the frozen change declaration**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: A lock that records `user-interfaces: [web]` wins over a later config edit to `[tui]`; `givn status --change` reports `User interfaces: web`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: A declaration edit applies to the next change**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: The edited `user-interfaces: [tui]` is frozen in the next change lock; `givn status --change` reports `User interfaces: tui`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: An invalid declaration is refused without rewriting configuration**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: Each invalid form (empty list, unknown value, mixed `none`, duplicate, empty scalar, bare `interfaces`) is refused by name; bytes of `givn/config.yaml` stay identical; exit non-zero. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: A project without a declaration reports the legacy path with an advisory**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: Absent `user-interfaces` resolves `Legacy`; `givn status` exits 0, prints `User interfaces: legacy`, and writes `no user interface declaration` to stderr. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: The legacy advisory from lint does not change the exit code**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: `givn lint` emits the advisory `legacy visual path` with exit 0 on a clean legacy project. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


- [x] **Scenario: The none declaration keeps the project exempt**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: `user-interfaces: [none]` skips the visual contract gate; a change omitting the Visual Design Contract exits 0 from `givn check design`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: d1098c96840699130a9d5e888d0b47ae33992943 -- Batch: declaration-config-lock


## Batch: init-user-interfaces

Owning use cases: `givn/specs/initialize-project/usecase.md`.

**Design constraints (shared by the batch)**

- `src/main.rs` adds `--user-interfaces` to `Commands::Init` as comma-split values; `src/cli/init.rs` validates the flag or interactive answer before the first write and never writes `givn/config.yaml` on refusal.
- After the agent-target prompt, init reads one interface answer line; EOF or an empty answer leaves the declaration unset; an invalid answer refuses before the first write; a terminal or piped two-line fixture works without breaking the existing single-line and PTY init flows.
- Init appends a canonical `user-interfaces: [...]` block only when declared, preserves existing addon/skills/rules choices, and never scaffolds `docs/design/`.
- For declared `web` or `tui`, init stdout names `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/`; `none` and `cli` print no token guidance.
- Component interface: `UserInterfaceDeclaration`; consumer `givn init`.

- [x] **Scenario: Init records the declared user interfaces with the user-interfaces flag**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  Design constraints: `givn init --user-interfaces web` validates before writes, records `user-interfaces: [web]`, prints the three `docs/design/` artifact paths, and exits 0. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 1983d0eb0aeef741ee629477d655ae73f63e0003 -- Batch: init-user-interfaces


- [x] **Scenario: Interactive init asks for user interfaces and records the answer**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  Design constraints: After the agent prompt, init reads the interface answer (`web, cli`), writes canonical `user-interfaces: [cli, web]`, and exits 0. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 1983d0eb0aeef741ee629477d655ae73f63e0003 -- Batch: init-user-interfaces


- [x] **Scenario: Init leaves the declaration unset when no interface is chosen**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  Design constraints: A fresh init with no flag and no answer writes no `user-interfaces` key; `givn status` reports `User interfaces: legacy` and stderr names `no user interface declaration`. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 1983d0eb0aeef741ee629477d655ae73f63e0003 -- Batch: init-user-interfaces


- [x] **Scenario: Init declares none and keeps the project exempt**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  Design constraints: `givn init --user-interfaces none` writes `[none]` and prints no `docs/design/tokens.json` guidance. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 1983d0eb0aeef741ee629477d655ae73f63e0003 -- Batch: init-user-interfaces


- [x] **Scenario: Init refuses an invalid user interface declaration without writing configuration**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  Design constraints: `--user-interfaces "web app"` is refused by name before `givn/config.yaml` exists. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 1983d0eb0aeef741ee629477d655ae73f63e0003 -- Batch: init-user-interfaces


- [x] **Scenario: Init refuses an empty user interface declaration by name**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  Design constraints: `--user-interfaces ""` is refused naming `user-interfaces` before `givn/config.yaml` exists. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 1983d0eb0aeef741ee629477d655ae73f63e0003 -- Batch: init-user-interfaces


- [x] **Scenario: Init does not scaffold tokens or screen descriptions**

  Owning use case: `givn/specs/initialize-project/usecase.md`.

  Design constraints: A fresh init with `--user-interfaces web` never creates `docs/design/tokens.json` or `docs/design/screens/`. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: 1983d0eb0aeef741ee629477d655ae73f63e0003 -- Batch: init-user-interfaces


## Batch: durable-contract-tokens-screens

Owning use cases: `givn/specs/describe-screens/usecase.md`.

**Design constraints (shared by the batch)**

- `src/visual/tokens.rs` implements `VisualTokens`: parse `docs/design/tokens.json`; validate `color` (`#rgb`/`#rrggbb`), non-negative `spacing`, positive `typography`, `motion.reduced_motion`, WCAG contrast pairs, and `screen_capture_sizes` (`<width>x<height>`); require `360x780`/`1920x1080` for declared web and `80x24`/`120x40` for declared tui; name the token key or missing size in every refusal; never write the file.
- `src/visual/screens.rs` implements `ScreenDescriptions`: require `docs/design/tokens.json`, `docs/design/design-system.md`, and at least one `docs/design/screens/<screen>.md` for declared web/tui; require the six headings `Hierarchy`, `Layout`, `Overlays`, `Focus and keymap`, `Motion`, `References` with non-empty content; parse Markdown image/link targets; validate canonical `<screen>/<size>--<state>.<png|svg>` names, one-screen ownership, embedded references, dead links, orphans, and extra files under `docs/design/`; findings carry project-relative paths; active-change pending reference targets from reference steps and listed removed references are allowed; declared `none` and `cli` skip the durable contract.
- `src/cli/lint/mod.rs` adds blocking visual findings with exit 1, keeps the legacy advisory at exit 0, and renders the findings in prose and JSON.
- Component interfaces: `VisualTokens`, `ScreenDescriptions`; consumers `givn lint`, `givn check design`, `givn check review`.

- [x] **Scenario: A screen description missing a required section is refused**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Each missing `Hierarchy`, `Layout`, `Overlays`, `Focus and keymap`, `Motion`, or `References` section refuses naming the screen and section. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A screen description with no embedded reference is refused**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: A screen description with sections but no embedded reference refuses naming the screen. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A dead link in a screen description is refused**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: An embedded `reader/1920x1080--default.png` without a file refuses naming the path. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: An unembedded canonical reference file is refused as an orphan**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: An existing canonical file not embedded by its screen description refuses naming `docs/design/screens/reader/1920x1080--toc-open.png`. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A screen reference with a malformed file name is refused**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: `docs/design/screens/reader/desktop.png` fails the `<size>--<state>.<ext>` rule and is refused naming `desktop.png`. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A screen description may not embed another screen's reference**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: An embedded `vault/120x40--default.svg` in `reader.md` is refused naming that path. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: An extra file under docs/design is refused**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: `docs/design/manifest.yaml` is refused naming the project-relative path. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A declared web or tui project requires a token file**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Missing `docs/design/tokens.json` is a blocking lint finding naming that path. Component `VisualTokens`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A declared web or tui project requires a design system document**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Missing `docs/design/design-system.md` is a blocking lint finding naming that path. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A malformed token value is refused with a named finding**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Each invalid JSON, color, negative spacing, missing reduced_motion, low contrast, or malformed screen_capture_sizes names the token key and leaves tokens bytes unchanged. Component `VisualTokens`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A web token set must declare the default browser viewports**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Missing `360x780` or `1920x1080` in web sizes is refused naming both sizes. Component `VisualTokens`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A tui token set must declare the default terminal sizes**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Missing `120x40` in tui sizes is refused naming `120x40`. Component `VisualTokens`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A declared none project requires no token file**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: `user-interfaces: [none]` skips durable contract validation; lint exits 0 with no visual finding. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


- [x] **Scenario: A declared cli project requires no token file**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: `user-interfaces: [cli]` skips durable contract validation; lint exits 0 with no visual finding. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: e0fdef5df42eff81ce237968c034e8c1733cab6b -- Batch: durable-contract-tokens-screens


## Batch: design-contract-and-reference-steps

Owning use cases: `givn/specs/create-change/usecase.md`.

**Design constraints (shared by the batch)**

- `src/visual/contract.rs` implements `VisualDesignContract`: parse `## Visual Design Contract` through `state::actual_markdown`; support `- Interface:`, `- Screens: <screen> (<state>, ...)`, `- Removed references:`, `- Visual change: none`, and `- Visual change reason:`; refuse a missing section (`Visual Design Contract`), `Interface: none` on a declared visual change, an undeclared/mismatched `Interface`, a missing `Screens:` line, a missing reason, `Visual change: none` on a rebuild, and `Visual change: none` while the Q12 durable structure predicate (tokens, design system, one screen description, one visual reference step) is false; name all four structure items.
- `src/visual/reference_steps.rs` implements `VisualReferenceSteps`: scan delta `.feature` scenarios for the step value `record visual reference "<path>"`; validate the canonical path pattern, reject duplicates and non-`@e2e` scenarios, map targets to evidence paths, compare the required affected states/sizes from the design `Screens:` line and tokens, and refuse missing or undeclared targets; a fresh UI change refusal contains `visual reference step`.
- `src/cli/check.rs` runs the visual design checks after the existing ISE design gate for declared web/tui changes; `none` and legacy skip the declared checks; `cli` accepts the transcript contract.
- `src/visual/contract.rs` reads the effective declaration through `UserInterfaceDeclaration`; `src/visual/reference_steps.rs` consumes the parsed contract, `VisualTokens`, and `ScreenDescriptions`.
- Component interfaces: `VisualDesignContract`, `VisualReferenceSteps`, `ScreenDescriptions`, `VisualTokens`, `UserInterfaceDeclaration`.

- [x] **Scenario: A declared web change omitting the Visual Design Contract is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: `givn check design` refuses a declared web change with no `## Visual Design Contract` and names `Visual Design Contract`. Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A declared web change declaring Interface none is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A declared web change with `Interface: none` refuses with `Interface: none` in stderr. Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A declared tui change naming a mismatched interface is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A declared tui change with `Interface: web` refuses naming `Interface` and `tui`. Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A declared visual change without a Screens line is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A declared web change with `Interface: web` and no `Screens:` line refuses naming `Screens`. Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A backend-only declared change records Visual change none with a reason**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A declared web change with complete durable structure and `Visual change: none` plus a reason exits 0 from `givn check design`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: Visual change none without a reason is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: `Visual change: none` without `Visual change reason:` refuses naming `Visual change reason`. Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A fresh declared web project refuses Visual change none while the structure is empty**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: With no durable artifacts and no visual reference step, `Visual change: none` refuses and names `docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/`, and `visual reference step`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A project changing from none to web must establish the visual structure on its first UI change**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: After editing `user-interfaces: [none]` to `[web]` and starting a change, `Visual change: none` refuses with the missing token, design-system, screens, and reference-step messages. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A fresh declared web change establishes the visual contract structure**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A first web change that adds tokens, design-system, `screens/plan-form.md`, and delta reference steps at both web sizes passes `givn check design`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: An ISE rebuild never records Visual change none**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A design recording a rebuild and `Visual change: none` refuses naming `Visual change`. Component `VisualDesignContract` + rebuild detection. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A legacy project without a declaration keeps the existing contract behavior**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: An undeclared project with `Interface: none` exits 0 from `givn check design`; legacy path unchanged. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A visual reference step with a malformed path is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A malformed `docs/design/reader-toc.png` is refused with the path and the `docs/design/screens/<screen>/<screen-capture-size>--<state>` pattern. Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: Two scenarios recording the same canonical path are refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: Duplicate canonical targets across the change are refused naming the path. Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A visual reference step outside an @e2e scenario is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A reference step in a regular scenario is refused with `@e2e` in stderr. Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: An affected screen state without a visual reference step is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A design `Screens: reader (toc-open)` with no matching reference step refuses naming `reader` and `toc-open`. Component `VisualReferenceSteps` + `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A visual reference step naming a screen state absent from the design is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A reference step for `reader` state `toc-open` when the design declares only `default` refuses naming `reader` and `toc-open`. Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


- [x] **Scenario: A fresh declared UI change without a visual reference step is refused**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A fresh web change with structure but no reference step refuses with `visual reference step` in stderr. Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: f5f28e919492b2fe39056663fd119f75a74c69b5 -- Batch: design-contract-and-reference-steps


## Batch: instruction-guidance-assets

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/describe-screens/usecase.md`, `givn/specs/verify-change/usecase.md`.

**Design constraints (shared by the batch)**

- Edit `assets/instructions/design.md` to serve both the legacy and declared contract forms, the exact fields `Screens:`, `Removed references:`, `Visual change: none`, `Visual change reason:`, the three durable artifacts `docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/`, `no manifest`, `no handbook`, `record visual reference`, `evidence/visual/screens/`, and the rebuild `visual verification obligation`, `every canonical`, `Behavior change: none` text. Wrap the rebuild obligation block in standalone `{{#if addons.ise}}...{{/if}}` directive lines; keep non-rebuild visual guidance unconditional.
- Edit `assets/instructions/steps.md` for the explicit `record visual reference` step and `evidence/visual/screens/` while keeping the legacy `evidence/visual/`, final-state, frozen animations, and `reports/` phrases.
- Edit `assets/instructions/review.md` for `keymap`, `focus`, `overlay`, `reduced motion`, `optional`, `not required`, `evidence/visual/screens/`, `VISUAL-REVIEW: PASS`, `visual-diff.md`, `no Visual approval receipt`, `visual difference`, `Rebuild finding`, and the four outcomes. Wrap the rebuild visual difference and `Rebuild finding` bullet in standalone `{{#if addons.ise}}...{{/if}}` directive lines; keep non-rebuild visual review guidance unconditional and keep existing permanent phrases.
- Edit `assets/instructions/specs.md` for the declared evidence layout beside the legacy layout; update `assets/templates/design.md` and `assets/templates/review.md` with the declared fields and diff report.
- No new instruction id or command; the existing cascade serves the edited assets.

- [x] **Scenario: Design guidance states the rebuild visual verification obligation**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: In an ISE-enabled fixture (`Given a Givn project with the ise addon enabled and the skills synchronized`), `givn instructions design --change visual-ui-review` contains `visual verification obligation`, `every canonical`, and `Behavior change: none`; the block is inside `{{#if addons.ise}}...{{/if}}` so non-ISE guidance omits it. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: dc7ddff0df0f591a0a0ce01b51453c80e2e022f7 -- Batch: instruction-guidance-assets


- [x] **Scenario: Review guidance classifies a rebuild visual difference as a Rebuild finding**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: In an ISE-enabled fixture (`Given a Givn project with the ise addon enabled and the skills synchronized`), `givn instructions review --change visual-ui-review` contains `visual difference`, `Rebuild finding`, `spec gap`, `implementation bug`, `e2e test bug`, and `irrelevant deviation`; the bullet is inside `{{#if addons.ise}}...{{/if}}` so non-ISE guidance omits it. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/rebuild-finding.feature`.

  - [x] COMMIT: dc7ddff0df0f591a0a0ce01b51453c80e2e022f7 -- Batch: instruction-guidance-assets


- [x] **Scenario: Design guidance describes the declared-interface visual contract**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: `givn instructions design --change visual-ui-review` contains `Visual change: none`, `Visual change reason:`, `Removed references:`, `Screens:`, and `declared`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: b24660b3124c2d7e3c3092ed64500d9958d23572 -- Batch: instruction-guidance-assets


- [x] **Scenario: Design and step guidance names the canonical path and evidence location**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: Design and steps guidance contain `record visual reference`, `docs/design/screens/`, and `evidence/visual/screens/`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: b24660b3124c2d7e3c3092ed64500d9958d23572 -- Batch: instruction-guidance-assets


- [x] **Scenario: Review guidance requires interaction assertions and keeps video optional**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Review guidance contains `keymap`, `focus`, `overlay`, `reduced motion`, `optional`, and `not required`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: b24660b3124c2d7e3c3092ed64500d9958d23572 -- Batch: instruction-guidance-assets


- [x] **Scenario: Design guidance names the three durable design artifacts**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: Design guidance contains `docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/`, `no manifest`, and `no handbook`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: b24660b3124c2d7e3c3092ed64500d9958d23572 -- Batch: instruction-guidance-assets


- [x] **Scenario: Review guidance names the declared evidence layout and verdict**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Review guidance contains `evidence/visual/screens/`, `VISUAL-REVIEW: PASS`, `visual-diff.md`, and `no Visual approval receipt`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b24660b3124c2d7e3c3092ed64500d9958d23572 -- Batch: instruction-guidance-assets


## Batch: ise-retention-and-frozen

Owning use cases: `givn/specs/configure-ise/usecase.md`, `givn/specs/rebuild-in-working-tree/usecase.md`.

**Design constraints (shared by the batch)**

- `src/visual/retention.rs` implements `VisualRetention`: enumerate durable `docs/design/` files and compare them with `IseConfig::keep_entries()` only while `ise` is effective for the project or change; an uncovered file yields the `ise_config_docs_design_unretained` advisory for `givn lint` (naming `docs/design/`, exit 0) and a refusal for `givn check design` on a declared web/tui change (naming `docs/design/`, exit non-zero).
- `src/cli/lint/ise_config.rs` adds the advisory finding kind and prose/JSON severity; `src/cli/check.rs` calls the retention refusal for declared visual changes.
- `src/ise/scaffold.rs` already seeds `docs/design/**` from `SEED_ENTRIES` when a file exists; no new seed entry is required; `src/ise/check.rs` already compares every `keep:` match, so `givn ise check --since` reports changed screen descriptions and missing canonical references.
- Component interface: `VisualRetention`; consumers `givn lint`, `givn check design`; existing `keep:` matcher owns the frozen comparison.

- [x] **Scenario: An Ise configuration omitting docs/design is reported while a durable visual contract exists**

  Owning use case: `givn/specs/configure-ise/usecase.md`.

  Design constraints: An `ise`-effective declared web project whose `keep:` omits `docs/design/**` gets an advisory `ADVISORY` finding naming `docs/design/`; lint exits 0. Component `VisualRetention`. Scenario file: `givn/changes/visual-interface-contract/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: 61110ce336a9edd20064129ae545aa312a3a9884 -- Batch: ise-retention-and-frozen


- [x] **Scenario: A declared web change is refused while docs/design is not retained in keep**

  Owning use case: `givn/specs/configure-ise/usecase.md`.

  Design constraints: `givn check design` refuses a declared web change when `keep:` does not cover the durable `docs/design/` files, naming `docs/design/`. Component `VisualRetention`. Scenario file: `givn/changes/visual-interface-contract/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: 61110ce336a9edd20064129ae545aa312a3a9884 -- Batch: ise-retention-and-frozen


- [x] **Scenario: An Ise configuration retaining docs/design is accepted**

  Owning use case: `givn/specs/configure-ise/usecase.md`.

  Design constraints: `keep: docs/design/**` produces exit 0 with no visual keep finding. Component `VisualRetention`. Scenario file: `givn/changes/visual-interface-contract/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: 61110ce336a9edd20064129ae545aa312a3a9884 -- Batch: ise-retention-and-frozen


- [x] **Scenario: The Ise scaffold seeds docs/design when the directory holds a contract file**

  Owning use case: `givn/specs/configure-ise/usecase.md`.

  Design constraints: Enabling `ise` with `docs/design/design-system.md` present seeds `docs/design/**` in `keep:`; existing `src/ise/scaffold.rs` behavior. Component `VisualRetention` context. Scenario file: `givn/changes/visual-interface-contract/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: 61110ce336a9edd20064129ae545aa312a3a9884 -- Batch: ise-retention-and-frozen


- [x] **Scenario: A retained screen description changed during the rebuild is reported**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: `givn ise check --since HEAD~1` reports a changed `docs/design/screens/reader.md` and exits non-zero. Existing `keep:` matcher. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/check-frozen-specification.feature`.

  - [x] COMMIT: 61110ce336a9edd20064129ae545aa312a3a9884 -- Batch: ise-retention-and-frozen


- [x] **Scenario: A retained canonical screen reference missing during the rebuild is reported**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: `givn ise check --since HEAD~1` reports a deleted canonical reference path and exits non-zero. Existing `keep:` matcher. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/check-frozen-specification.feature`.

  - [x] COMMIT: 61110ce336a9edd20064129ae545aa312a3a9884 -- Batch: ise-retention-and-frozen


## Batch: visual-contract-guidance-forms

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/declare-user-interfaces/usecase.md`, `givn/specs/describe-screens/usecase.md`, `givn/specs/verify-change/usecase.md`.

**Design constraints (shared by the batch)**

- This batch supersedes the unconditional dual-form rendering in the `instruction-guidance-assets` batch: each rendered guidance output now shows only the form applicable to the project or selected change.
- `src/skills/render.rs` adds the instruction/template-only condition `{{#if user_interfaces.declared}}...{{else}}...{{/if}}` alongside `{{#if ise.default_rebuild}}`, with fail-closed errors for unknown, unavailable, or unbalanced conditionals. Skill templates reject it; served instructions and artifact templates resolve it.
- `src/cli/instructions.rs` resolves the effective declaration for served instructions: `UserInterfaceDeclaration::effective_for_change(project_root, change_dir)` when a change context exists (including an explicit `--change` for non-artifact instructions such as `steps`), otherwise `UserInterfaceDeclaration::load(project_root)`. `src/cli/eject.rs` renders artifact template conditionals for the project declaration without substituting `{{CHANGE_ID}}`.
- `assets/instructions/design.md`, `steps.md`, `specs.md`, and `review.md` show exactly one visual contract form in their visual sections: the declared form (`Interface: web | tui | cli | none`, `Screens:`, `Removed references:`, `Visual change: none`, `Visual change reason:`, `evidence/visual/screens/`, `record visual reference`) in the `{{#if user_interfaces.declared}}` branch and the legacy form (`Interface: web | terminal | none`, `Viewports:`, `States:`, `Design system:`, `evidence/visual/<scenario-slug>/`, `transcript.txt`, `final-state`, `reports/`) in the `{{else}}` branch. `assets/templates/design.md` and `review.md` split the same way. Shared style, classification, verdict, Persona, and improvement rules stay outside the branch. Keep the ISE rebuild visual verification obligation and `Rebuild finding` bullet inside standalone `{{#if addons.ise}}...{{/if}}` lines nested in the declared branch.
- `src/visual/legacy.rs` is the single legacy visual boundary: legacy `VisualContract`/`VisualInterface`/`parse_visual_contract`, `scenario_slug` moved to shared `src/visual/paths.rs` and re-exported from `src/integrity_hook.rs`, `LegacyVisualContract::refuse_in_declared_project`, `LegacyVisualContract::migration_advisory`, and the legacy visual review gate. `src/visual/contract.rs` exposes `validate_declared_form` and refuses legacy fields before other validation; `src/cli/check.rs` and `src/cli/lint/mod.rs` emit the non-blocking `givn 1.1.0` advisory for undeclared projects and refuse legacy fields for all declared projects; `givn lint --change` exit stays 0 for advisories. Remove legacy support by deleting this module, its re-exports, the legacy advisory call sites, and the guidance/template `{{else}}` branches.
- Guidance fixtures: existing delta scenarios that assert declared-only guidance phrases run on `Given a givn project declaring user-interfaces: [web] in givn/config.yaml`; the ISE-gated design/review guidance scenarios run on `Given a declared web project with a complete valid visual contract and ise effective`. Legacy guidance scenarios run on `Given a givn project without a user-interfaces key`.
- Component interfaces: no new Component interface; `LegacyVisualContract` is an internal legacy boundary helper and `InstructionConditions` is renderer state.

- [x] **Scenario: Declared project design guidance shows only the declared visual contract form**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: On a declared project, `givn instructions design --change visual-ui-review` contains `Interface: web | tui | cli | none`, `Screens: reader (default, toc-open), vault (default)`, `Removed references:`, `Visual change: none`, `Visual change reason:`, and `evidence/visual/screens/`, and does not contain `Interface: web | terminal | none`, `Viewports:`, `States:`, `Design system:`, or `evidence/visual/<scenario-slug>/`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Undeclared project design guidance shows only the legacy visual contract form**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: On an undeclared project, `givn instructions design --change legacy-ui-review` contains the legacy fields `Interface: web | terminal | none`, `Viewports: mobile (360x780), desktop (1920x1080)`, `States: empty, loading, error`, `Design system: docs/design/design-system.md`, and `evidence/visual/<scenario-slug>/<viewport>.png`, and does not contain `Interface: web | tui | cli | none`, `Screens:`, `Removed references:`, `Visual change: none`, `evidence/visual/screens/`, or `record visual reference`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Declared project step and review guidance shows only the declared layout**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: On a declared project, `givn instructions steps --change visual-ui-review` contains `record visual reference` and `evidence/visual/screens/` and omits `evidence/visual/<scenario-slug>/`, `Viewports:`, and `transcript.txt`; `givn instructions review --change visual-ui-review` contains `evidence/visual/screens/`, `visual-diff.md`, and `no Visual approval receipt` and omits `evidence/visual/<scenario-slug>/` and `contract viewport`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Undeclared project step and review guidance keeps the legacy layout**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: On an undeclared project, `givn instructions steps --change legacy-ui-review` contains `evidence/visual/<scenario-slug>/<viewport>.png`, `transcript.txt`, and `final-state` and omits `evidence/visual/screens/` and `record visual reference`; `givn instructions review --change legacy-ui-review` contains `contract viewport` and `transcript` and omits `evidence/visual/screens/`, `visual-diff.md`, and `Rebuild finding`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Declared project specs guidance shows only the declared evidence layout**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: On a declared project, `givn instructions specs --change visual-ui-review` contains `evidence/visual/screens/` and `record visual reference` and omits `evidence/visual/<scenario-slug>` and `<viewport>--<state>.png`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Undeclared project specs guidance keeps the legacy evidence layout**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: On an undeclared project, `givn instructions specs --change legacy-ui-review` contains `evidence/visual/<scenario-slug>/` and `<viewport>--<state>.png` and omits `evidence/visual/screens/` and `record visual reference`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Guidance uses the change's frozen declaration when the project declaration is removed**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: A change created with `user-interfaces: [web]` keeps declared guidance after the key is removed from `givn/config.yaml`: `givn instructions design --change locked-change` shows `Screens:` and omits `Viewports:`; a change without a lock (`later-change`) falls back to the legacy form showing `Viewports:` and omitting `Screens:`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: A declared project refuses a legacy Visual Design Contract field**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: `givn check design --change web-change` refuses `- Viewports:`, `- States:`, and `- Design system:` in a declared web contract, naming the legacy field and pointing at `Screens:` or `docs/design/design-system.md`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Change-scoped lint refuses a legacy field in a declared project**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: `givn lint --change web-change` on a declared web change whose contract carries `Viewports:` exits non-zero naming `Viewports:` and `Screens:`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: A declared project refuses the legacy Interface terminal form**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: `givn check design --change web-change` refuses `Interface: terminal` in a declared project naming `Interface: terminal` and `tui`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: An undeclared legacy change reports a migration advisory for declared-only markers**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: On an undeclared project, `givn check design --change legacy-change` exits 0 and stderr contains `givn 1.1.0`, `migrate`, and the marker name for `Screens:`, `Removed references:`, `Visual change:`, and `Interface: tui`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: Legacy lint reports the migration advisory without changing the exit code**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: On an undeclared project, `givn lint --change legacy-change` with a `Screens:` marker exits 0 and stderr contains `givn 1.1.0` and `Screens:`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: The ejected design template shows only the declared visual contract form**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: In a declared project, `givn eject design:template` writes the rendered declared branch containing `Interface: web | tui | cli | none`, `Screens:`, and `Removed references:` and omitting `Interface: web | terminal | none`, `Viewports:`, `States:`, and `Design system:`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: The ejected design template keeps only the legacy visual contract form**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: In an undeclared project, `givn eject design:template` writes the rendered legacy branch containing `Interface: web | terminal | none`, `Viewports:`, `States:`, and `Design system:` and omitting `Interface: web | tui | cli | none`, `Screens:`, and `Removed references:`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: The ejected review template shows only the declared evidence layout**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: In a declared project, `givn eject review:template` contains `evidence/visual/screens/` and `visual-diff.md` and omits `evidence/visual/<scenario-slug>/`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


- [x] **Scenario: The ejected review template keeps only the legacy evidence layout**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: In an undeclared project, `givn eject review:template` contains `evidence/visual/<scenario-slug>/` and omits `evidence/visual/screens/` and `visual-diff.md`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: 101be25d39ce2289136520e65edfb725af836fef -- Batch: visual-contract-guidance-forms


## Batch: review-gate-and-diff

Owning use cases: `givn/specs/declare-user-interfaces/usecase.md`, `givn/specs/verify-change/usecase.md`.

**Design constraints (shared by the batch)**

- `src/visual/review.rs` implements `VisualReviewGate`: dispatch declared `none`/`cli`/`web`/`tui` separately from legacy; for declared web/tui require the contract, evidence at `evidence/visual/screens/<screen>/<size>--<state>.<ext>` for every reference step, non-empty files, PNG/SVG header and dimension validation against `<size>`, `VISUAL-REVIEW: PASS`, a confirmed Persona resolving to `givn/personas/<id>.md`, valid removed references, and rebuild completeness; `Visual change: none` with a reason skips visual evidence and verdict; provide the `for_archive` extension point for the later approval seed.
- `src/visual/diff.rs` implements `VisualDiffReport`: write `givn/changes/<id>/visual-diff.md` fresh on every `givn check review --change`, with a deterministic table of new, changed, and removed entries using canonical project-relative paths and evidence paths relative to the change (`evidence/visual/screens/...`); overwrite stale content before returning findings.
- `src/visual/image.rs` reads PNG signature+IHDR and SVG width/height or viewBox dimensions; `src/visual/paths.rs` owns canonical path parsing and mapping; `src/integrity_hook.rs` dispatches declared projects to the new gate and keeps the legacy `parse_visual_contract`, `scenario_slug`, evidence layout, and checks unchanged.
- `src/cli/check.rs` preserves the existing review gate order and adds the generated diff report for declared projects; legacy projects create no declared diff.
- Component interfaces: `VisualReviewGate`, `VisualDiffReport`, `VisualReferenceSteps`, `VisualDesignContract`, `VisualTokens`, `ScreenDescriptions`, `UserInterfaceDeclaration`.

- [x] **Scenario: The cli declaration keeps the transcript contract**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: Declared `cli` with `Interface: cli` requires a transcript at the legacy `evidence/visual/<scenario-slug>/transcript.txt` path, `VISUAL-REVIEW: PASS`, and a confirmed Persona; `givn check review` exits 0. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: The visual diff report lists a new reference with no canonical before**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A canonical path absent before the change is marked `new` in `visual-diff.md`. Component `VisualDiffReport`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: The visual diff report lists a removed reference**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A listed removed reference is marked `removed` in `visual-diff.md`. Component `VisualDiffReport`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: The visual diff report is generated fresh on each review check**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A stale `visual-diff.md` is overwritten; `STALE MARKER` is absent and the canonical path is present. Component `VisualDiffReport`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: A removed reference listed in the change must be a canonical existing reference**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Review refuses a listed removed path that does not exist, naming it. Component `VisualDesignContract` + `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: An unlisted removed canonical reference is refused as an orphan**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `givn lint --change` refuses an existing canonical file dropped from its screen description without a removed listing, naming the project path. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: A declared visual change with complete screen references passes review**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A declared web change with complete reference steps, valid evidence for both sizes, `VISUAL-REVIEW: PASS`, a confirmed Persona, and a complete run declaration exits 0 from `givn check review`. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: A declared visual change with missing screen reference evidence is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Missing desktop evidence refuses naming `reader` and `1920x1080`. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: An empty screen reference evidence file is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Zero-byte evidence refuses naming `1920x1080`. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: Screen reference evidence with an invalid image header is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A non-PNG evidence file refuses naming `reader/1920x1080--toc-open.png`. Component `VisualReviewGate` + image helper. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: Screen reference evidence with mismatched dimensions is refused**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: Evidence dimensions `100x100` against declared `1920x1080` refuse naming `1920x1080`. Component `VisualReviewGate` + image helper. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: A terminal screen reference SVG must match the terminal size**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A terminal SVG with dimensions `80x24` against declared `120x40` refuses naming `120x40`. Component `VisualReviewGate` + image helper. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: A declared project change still requires the visual verdict**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A declared visual change without `VISUAL-REVIEW: PASS` refuses naming `VISUAL-REVIEW`. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: An unverified visual verdict cannot pass a declared visual change**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `VISUAL-REVIEW: UNVERIFIED` refuses naming `human sign-off`. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: A declared visual change requires a confirmed Persona**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `PERSONAS: none` refuses with `confirmed Persona` in stderr. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


- [x] **Scenario: A backend-only declared change passes review without visual evidence**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: A declared web change with `Visual change: none` and reason needs no visual evidence or verdict; `givn check review` exits 0. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: 698e5a294d0c2e85716f9518af7beb62d4d65d34 -- Batch: review-gate-and-diff


## Batch: rebuild-visuals

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/rebuild-in-working-tree/usecase.md`.

**Design constraints (shared by the batch)**

- `src/visual/rebuild.rs` implements `RebuildVisuals`: detect a rebuild from `Rebuild scope/access/outcome` or `Rebuild decision: rebuild`; enumerate every canonical reference under `docs/design/screens/`; require fresh evidence for every canonical target even with `Behavior change: none`; refuse missing targets (naming `docs/design/screens/...`), extra targets (naming the relative path), and invalid dimensions (naming `<size>`); compare evidence bytes to canonical bytes; require a `Rebuild finding:` line with one of `spec gap`, `implementation bug`, `e2e test bug`, or `irrelevant deviation` when bytes differ; canonical references stay frozen.
- `src/visual/review.rs` delegates rebuild completeness to `RebuildVisuals`; `src/visual/diff.rs` lists every canonical reference for a rebuild; `src/visual/contract.rs` refuses `Visual change: none` on a rebuild.
- `src/cli/check.rs` treats declared web/tui rebuilds through the same gate even when the proposal declares `Behavior change: none`.
- Component interfaces: `RebuildVisuals`, `VisualReviewGate`, `VisualDiffReport`, `VisualDesignContract`.

- [x] **Scenario: A declared web or tui rebuild carries the Visual Design Contract**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: A declared web rebuild whose design omits the Visual Design Contract refuses naming `Visual Design Contract`. Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/ise-rebuild-decision.feature`.

  - [x] COMMIT: 5c223eeb316f8d55bd41e64321568d85b8f4a1a5 -- Batch: rebuild-visuals


- [x] **Scenario: A pure rebuild with Behavior change none still requires every canonical reference**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: A rebuild declaring `Behavior change: none` still needs fresh evidence for every canonical reference; a missing one refuses naming `docs/design/screens/reader/1920x1080--default.png`. Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 5c223eeb316f8d55bd41e64321568d85b8f4a1a5 -- Batch: rebuild-visuals


- [x] **Scenario: An extra fresh rebuild reference with no canonical target is refused**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: An extra fresh reference refuses naming `reader/1920x1080--extra.png`. Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 5c223eeb316f8d55bd41e64321568d85b8f4a1a5 -- Batch: rebuild-visuals


- [x] **Scenario: A fresh rebuild reference with invalid dimensions is refused**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: A rebuild reference with invalid dimensions refuses naming `1920x1080`. Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 5c223eeb316f8d55bd41e64321568d85b8f4a1a5 -- Batch: rebuild-visuals


- [x] **Scenario: The rebuild visual diff compares every frozen canonical reference**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: `visual-diff.md` lists every canonical path and its evidence path for a rebuild. Component `RebuildVisuals` + `VisualDiffReport`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 5c223eeb316f8d55bd41e64321568d85b8f4a1a5 -- Batch: rebuild-visuals


- [x] **Scenario: A differing rebuild reference requires a Rebuild finding outcome**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: A byte difference without a `Rebuild finding:` line refuses naming `Rebuild finding`. Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 5c223eeb316f8d55bd41e64321568d85b8f4a1a5 -- Batch: rebuild-visuals


- [x] **Scenario: A recorded Rebuild finding outcome classifies a differing rebuild reference**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: A recorded `Rebuild finding: implementation bug` classifies the difference and review exits 0. Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 5c223eeb316f8d55bd41e64321568d85b8f4a1a5 -- Batch: rebuild-visuals


## Batch: archive-promotion

Owning use cases: `givn/specs/archive-change/usecase.md`.

**Design constraints (shared by the batch)**

- `src/visual/archive.rs` implements `ScreenReferencePromotion`: compute a deterministic `VisualArchivePlan` from the change reference steps and design `Removed references:`; refuse an orphan, a non-canonical removed path, a missing removed file, or a missing promotion source before mutation; for a non-rebuild declared visual change promote evidence bytes to canonical paths, remove listed canonical files, and prune empty screen directories; for a rebuild keep the plan empty and canonical references frozen; revalidate the resulting durable contract.
- `src/cli/archive.rs` computes the plan before the fresh move/receipt, applies it idempotently after the merge, adds the planned visual paths to the resume `ensure_clean_allowed` list, and includes dirty `docs/design` paths in `publish_candidate`; finalization evidence paths remain unchanged.
- `src/visual/review.rs` and `src/visual/contract.rs` run the declared visual gate before archive mutation; a declared `none` project archives with no promotion and a legacy project keeps the legacy evidence layout.
- Component interfaces: `ScreenReferencePromotion`, `VisualReviewGate`, `VisualDesignContract`, `ScreenDescriptions`, `UserInterfaceDeclaration`.

- [x] **Scenario: Archive refuses a declared visual change whose visual review gate fails**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: `givn archive` refuses a declared visual change with no visual verdict naming `VISUAL-REVIEW` and leaves the change under `givn/changes/`. Component `VisualReviewGate` in static review gates. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive accepts a declared visual change with a passing verdict and no approval receipt**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A declared visual change with complete evidence, `VISUAL-REVIEW: PASS`, and no approval receipt archives with exit 0. Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/archive-proof.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive promotes a new canonical screen reference**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A new canonical target is created from change evidence on archive. Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive replaces a changed canonical screen reference**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: An existing canonical target is replaced with change evidence bytes on archive. Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive removes canonical references listed as removed**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A listed canonical file is deleted on archive. Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: A renamed screen reference is removed and its replacement promoted**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A rename removes the old canonical file and promotes the new target in one archive. Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive refuses an unembedded canonical reference left as an orphan**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: An orphan canonical file refuses archive before mutation and the file remains. Component `ScreenDescriptions` + `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive refuses a removed reference that is not a canonical path**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A non-canonical removed path refuses archive naming the path. Component `VisualDesignContract` + `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive refuses a removed reference that does not exist**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A missing removed canonical path refuses archive naming the path. Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: Archive keeps canonical references frozen for an ISE rebuild**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A rebuild archive leaves the canonical reference bytes unchanged and keeps fresh rebuild evidence in the archive. Component `RebuildVisuals` + `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: A declared none project archives without visual promotion**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: A declared `none` project archives with exit 0 and no `docs/design` directory. Component `UserInterfaceDeclaration` dispatch. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


- [x] **Scenario: A legacy project archive leaves the legacy evidence layout untouched**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: An undeclared legacy archive keeps the legacy evidence layout and creates no canonical files from it. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 8fc9f0a45963c27f2fbcc1214df0f2d4ca31fc17 -- Batch: archive-promotion


## Batch: e2e-declaration-and-screens

Owning use cases: `givn/specs/create-change/usecase.md`, `givn/specs/declare-user-interfaces/usecase.md`, `givn/specs/describe-screens/usecase.md`.

**Design constraints (shared by the batch)**

- Add the four `@e2e` step files from the design Step Definitions table: `e2e/tests/steps/user_interface_declaration_e2e_steps.rs`, `e2e/tests/steps/visual_tokens_e2e_steps.rs`, `e2e/tests/steps/screen_descriptions_e2e_steps.rs`, `e2e/tests/steps/visual_reference_step_e2e_steps.rs`, plus `e2e/tests/steps/visual_contract_support.rs`.
- The `e2e` package spawns the compiled `givn` binary via `GIVN_BIN` in a temporary project root; each Then asserts the CLI exit status and stdout/stderr or a written project file as the primary visible result. No `@e2e` step imports product code.
- Each scenario uses a fresh declared-project fixture; the `@e2e` tag stays on every scenario, no tag is removed.

- [x] **Task: E2E infrastructure and strict-mode proof**

  - Confirm the local environment needs no server or digital twin; `./run-tests.sh --e2e` builds and drives `GIVN_BIN` in temporary project roots.

  - Prove the E2E runner fails an undefined step: create a temporary `@e2e` probe scenario with an undefined step, run `./run-tests.sh --e2e` under that scoped feature, confirm non-zero with `Step doesn't match any function`, remove the probe, and return the baseline to exit 0.

  - Confirm the runner reaches the built binary before writing scenario steps.

  **Strict-mode proof.** No server or digital twin is needed; `./run-tests.sh --e2e` builds `target/debug/givn` and drives it through `GIVN_BIN` in temporary project roots. Probe `/tmp/givn-e2e-strict-probe/probe.feature` held `@e2e` `Scenario: Strict mode probe scenario` with `Given an undefined e2e step probe`. Command `GIVN_FEATURES=/tmp/givn-e2e-strict-probe ./run-tests.sh --e2e` output `1 scenario (1 failed)` / `1 step (1 failed)` / `Step doesn't match any function`, exit 1. Probe removed. Baseline `GIVN_FEATURES=givn/specs/verify-change/check-specification-health.feature GIVN_RESULT_FILE=/tmp/givn-e2e-baseline-result.json ./run-tests.sh --e2e` exited 0 with 1 passed scenario and the result file named product `/home/buster/projects/givn/target/debug/givn`. The four scoped batch runs `GIVN_FEATURES=givn/changes/visual-interface-contract/specs GIVN_CUCUMBER_TAGS='@e2e and @<capability>' ./run-tests.sh --e2e` for `user-interface-declaration`, `visual-reference-step`, `screen-descriptions`, and `visual-tokens` each exited 0. Test-level evidence on the same `GIVN_FEATURES=givn/changes/visual-interface-contract/specs` path: `GIVN_RESULT_FILE=/tmp/delta-non-e2e-result.json ./run-tests.sh --non-e2e` exited 0 with `total=131, passed=131, failed=0, skipped=0`; `GIVN_RESULT_FILE=/tmp/delta-e2e-result.json ./run-tests.sh --e2e` exited 0 with `total=7, passed=7, failed=0, skipped=0`.


- [x] **Scenario: Consumer records a visual reference step and validates its canonical path**

  Owning use case: `givn/specs/create-change/usecase.md`.

  Design constraints: `@e2e`: run `givn check design --change ref-change` on a declared web fixture whose `@e2e` delta has `record visual reference` steps for `reader` state `toc-open` at both web sizes; assert exit 0. Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: 79e044fb1dc0f1c87ba45d2dbe545d08d996887f -- Batch: e2e-declaration-and-screens


- [x] **Scenario: Consumer declares user interfaces and the visual contract gates become active**

  Owning use case: `givn/specs/declare-user-interfaces/usecase.md`.

  Design constraints: `@e2e`: built `givn` binary; write `user-interfaces: [web]` to `givn/config.yaml`, run `givn check design --change web-change`; assert non-zero and `Visual Design Contract` in stderr. Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: 79e044fb1dc0f1c87ba45d2dbe545d08d996887f -- Batch: e2e-declaration-and-screens


- [x] **Scenario: Consumer validates the screen description and embedded references**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: `@e2e`: run `givn lint` in a declared web fixture with a valid screen description and embedded references; assert exit 0. Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: 79e044fb1dc0f1c87ba45d2dbe545d08d996887f -- Batch: e2e-declaration-and-screens


- [x] **Scenario: Consumer validates the design system token set**

  Owning use case: `givn/specs/describe-screens/usecase.md`.

  Design constraints: `@e2e`: run `givn lint` in a declared web fixture with a complete valid `docs/design/` set; assert exit 0 and no visual contract finding. Component `VisualTokens`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: 79e044fb1dc0f1c87ba45d2dbe545d08d996887f -- Batch: e2e-declaration-and-screens


## Batch: e2e-review-and-archive

Owning use cases: `givn/specs/archive-change/usecase.md`, `givn/specs/rebuild-in-working-tree/usecase.md`, `givn/specs/verify-change/usecase.md`.

**Design constraints (shared by the batch)**

- Add the three `@e2e` step files from the design Step Definitions table: `e2e/tests/steps/visual_diff_report_e2e_steps.rs`, `e2e/tests/steps/screen_reference_promotion_e2e_steps.rs`, `e2e/tests/steps/verify_rebuild_visuals_e2e_steps.rs`, plus the shared `e2e/tests/steps/visual_contract_support.rs` fixtures.
- The `e2e` package drives the compiled `givn` binary via `GIVN_BIN`; the scenarios assert exit status, the generated `visual-diff.md`, and the promoted canonical file bytes against the change evidence.
- These scenarios exercise the real CLI review and archive actions, not internal library calls; the `@e2e` tag stays on every scenario.

- [x] **Task: E2E infrastructure and strict-mode proof**

  - Confirm the local environment needs no server or digital twin; `./run-tests.sh --e2e` builds and drives `GIVN_BIN` in temporary project roots.

  - Prove the E2E runner fails an undefined step: create a temporary `@e2e` probe scenario with an undefined step, run `./run-tests.sh --e2e` under that scoped feature, confirm non-zero with `Step doesn't match any function`, remove the probe, and return the baseline to exit 0.

  - Confirm the runner reaches the built binary before writing scenario steps.

  **Strict-mode proof.** No server or digital twin is needed; `./run-tests.sh --e2e` builds `target/debug/givn` and drives it through `GIVN_BIN` in temporary project roots. Probe `/tmp/givn-e2e-strict-probe/probe.feature` held `@e2e` `Scenario: Strict mode probe scenario` with `Given an undefined e2e step probe`. Command `GIVN_FEATURES=/tmp/givn-e2e-strict-probe ./run-tests.sh --e2e` output `1 scenario (1 failed)` / `1 step (1 failed)` / `Step doesn't match any function`, exit 1. Probe removed. Baseline `GIVN_FEATURES=givn/specs/verify-change/check-specification-health.feature GIVN_RESULT_FILE=/tmp/givn-e2e-baseline-result.json ./run-tests.sh --e2e` exited 0 with 1 passed scenario and the result file named product `/home/buster/projects/givn/target/debug/givn`. The three scoped batch runs `GIVN_FEATURES=givn/changes/visual-interface-contract/specs GIVN_CUCUMBER_TAGS='@e2e and @<capability>' ./run-tests.sh --e2e` for `visual-diff-report`, `verify-rebuild-visuals`, and `screen-reference-promotion` each exited 0. Test-level evidence on the same `GIVN_FEATURES=givn/changes/visual-interface-contract/specs` path: `GIVN_RESULT_FILE=/tmp/delta-non-e2e-result.json ./run-tests.sh --non-e2e` exited 0 with `total=131, passed=131, failed=0, skipped=0`; `GIVN_RESULT_FILE=/tmp/delta-e2e-result.json ./run-tests.sh --e2e` exited 0 with `total=7, passed=7, failed=0, skipped=0`.


- [x] **Scenario: Consumer archives a visual change and the approved references are promoted**

  Owning use case: `givn/specs/archive-change/usecase.md`.

  Design constraints: `@e2e`: run `givn archive --change visual-ready`; assert exit 0, canonical file equals change evidence, archived evidence remains. Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: 5adc773c0735e6f6b29add19b802d13daf826b1f -- Batch: e2e-review-and-archive


- [x] **Scenario: Consumer rebuilds a declared screen and every canonical reference is re-recorded and compared**

  Owning use case: `givn/specs/rebuild-in-working-tree/usecase.md`.

  Design constraints: `@e2e`: built `givn` binary; declared `ise`-effective rebuild fixture with canonical references and fresh matching evidence, run `givn check review --change visual-rebuild`; assert exit 0 and generated `visual-diff.md` lists every canonical reference. Components `RebuildVisuals`, `VisualReviewGate`, `VisualDiffReport`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: 5adc773c0735e6f6b29add19b802d13daf826b1f -- Batch: e2e-review-and-archive


- [x] **Scenario: Consumer reads the generated visual diff report for an affected screen state**

  Owning use case: `givn/specs/verify-change/usecase.md`.

  Design constraints: `@e2e`: run `givn check review --change diff-change`; assert exit 0 and read generated `visual-diff.md` containing the canonical and evidence paths. Component `VisualDiffReport`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: 5adc773c0735e6f6b29add19b802d13daf826b1f -- Batch: e2e-review-and-archive


## Batch: review-closure-tests

Owning use cases: the owning use cases of the changed capabilities.

**Design constraints (shared by the batch)**

- Cover the validation and refusal branches uncovered by the review coverage measurement; the changes preserve observable behavior and Component interfaces.
- Each scenario records the review-closure batch revision and remains a regular scenario variant, not a new interaction inventory entry.

- [x] **Scenario: Archive accepts a backend-only declared change without promotion**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `screen-reference-promotion`; Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Archive promotes a TUI screen reference**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `screen-reference-promotion`; Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Archive refuses a promoted screen reference with missing evidence**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `screen-reference-promotion`; Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Archive refuses a promotion whose reference is not embedded**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `screen-reference-promotion`; Component `ScreenReferencePromotion`. Scenario file: `givn/changes/visual-interface-contract/specs/archive-change/screen-reference-promotion.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared web change is accepted while docs/design is retained in keep**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `ise-config`; Component `VisualRetention`. Scenario file: `givn/changes/visual-interface-contract/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared web change is refused while givn/ise.yaml is absent**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `ise-config`; Component `VisualRetention`. Scenario file: `givn/changes/visual-interface-contract/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared web change is refused while givn/ise.yaml is unreadable**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `ise-config`; Component `VisualRetention`. Scenario file: `givn/changes/visual-interface-contract/specs/configure-ise/ise-config.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared web change with an unknown Interface value is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-design-contract`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared web change without an Interface line is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-design-contract`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A malformed Screens line is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-design-contract`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A trailing comma in a Screens line is accepted**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-design-contract`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Project lint ignores a change with a frozen declaration after the project key is removed**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-design-contract`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Project lint reports the migration advisory for an active legacy change**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-design-contract`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-design-contract.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A TUI visual reference step names the canonical SVG path**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-reference-step`; Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: An affected screen without a screen description is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-reference-step`; Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Visual change none requires a visual reference step in the durable structure**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-reference-step`; Component `VisualReferenceSteps`. Scenario file: `givn/changes/visual-interface-contract/specs/create-change/visual-reference-step.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A cli change recording Visual change none passes review**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A cli change requires a confirmed Persona**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A cli change still requires the visual verdict**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A cli change with an invalid contract is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A cli change without its transcript is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A cli declaration passes check design with a cli contract**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A cli declaration without a visual contract passes review**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A hybrid cli change passes check design with the cli transcript contract**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A hybrid cli change uses the transcript contract**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Status json reports declared interfaces with multiple active changes**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Status without givn/config.yaml reports the legacy path**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `user-interface-declaration`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/declare-user-interfaces/user-interface-declaration.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared web or tui project requires at least one screen description**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `screen-descriptions`; Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A screen description with an unterminated reference link is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `screen-descriptions`; Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A screen reference using an undeclared screen capture size is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `screen-descriptions`; Component `ScreenDescriptions`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/screen-descriptions.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared web project with no docs/design directory fails lint naming each artifact**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-tokens`; Component `VisualTokens`. Scenario file: `givn/changes/visual-interface-contract/specs/describe-screens/visual-tokens.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Interactive init leaves the declaration unset on a blank interface answer**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `initialize-a-project`; Component `UserInterfaceDeclaration`. Scenario file: `givn/changes/visual-interface-contract/specs/initialize-project/initialize-a-project.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A rebuild with a malformed extra evidence file is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `verify-rebuild-visuals`; Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A rebuild with an empty fresh evidence file is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `verify-rebuild-visuals`; Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A rebuild with invalid image evidence is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `verify-rebuild-visuals`; Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A rebuild with no fresh evidence is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `verify-rebuild-visuals`; Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: An extra rebuild reference step with no canonical target is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `verify-rebuild-visuals`; Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: An unrecognized Rebuild finding outcome is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `verify-rebuild-visuals`; Component `RebuildVisuals`. Scenario file: `givn/changes/visual-interface-contract/specs/rebuild-in-working-tree/verify-rebuild-visuals.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Change-scoped lint refuses a removed reference that is not canonical**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-diff-report`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: Change-scoped lint refuses a removed reference that is still embedded**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-diff-report`; Component `VisualDesignContract`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-diff-report.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared visual change omitting the Visual Design Contract fails review**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared visual change without a design document fails review**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A declared visual change without an Interface line fails review**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A duplicate reference step is refused at review**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A removed reference that is still embedded is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A review carrying both visual verdicts is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A screen reference image with invalid PNG content is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A terminal screen reference image with invalid SVG content is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: A web reference using the SVG extension is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests


- [x] **Scenario: An unknown persona disposition is refused**

  Owning use case: `givn/specs/specs/usecase.md`.

  Design constraints: review-closure coverage scenario for `visual-review-gate`; Component `VisualReviewGate`. Scenario file: `givn/changes/visual-interface-contract/specs/verify-change/visual-review-gate.feature`.

  - [x] COMMIT: b2faa039940f8c2ff6ea032b3864cfc7fdd197a4 -- Batch: review-closure-tests

## Batch: documentation-and-templates

Owning use cases: all eight owning use cases above.

- [x] **Task: update the reference, configuration template, and rendered templates**

  **Design constraints**

  - Update `assets/config.yaml.tmpl` to document the top-level `user-interfaces` key, scalar/list grammar, values, and legacy absence.

  - Update `docs/reference.md` with `givn init --user-interfaces`, the `user-interfaces` config and lock field, the lint/design/review/archive surfaces, the three `docs/design/` artifacts, canonical reference paths, and `visual-diff.md`.

  - Confirm `docs/glossary.md`, `docs/domain-model.md`, `docs/arc42/**`, and `givn/changes/visual-interface-contract/arc42.md` match the implementation; the planning pass already updated the glossary, domain model, and arc42 chapters.

  - [x] COMMIT: f79c76b9637a417db98366744560dd7486476208 -- Batch: documentation-and-templates


---

**Done when:** every scenario box is checked with its batch commit, the setup and e2e strictness proofs are pasted, both `./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` exit 0 on the full suite, and the full interaction matrix remains covered.

