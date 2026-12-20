<!-- givn:begin:coverage-badge -->
[![Line Coverage: 87%](https://img.shields.io/badge/line%20coverage-87%25-brightgreen)](coverage/cobertura-coverage.xml)
[![Branch Coverage: n/a](https://img.shields.io/badge/branch%20coverage-n--a-brightgreen)](coverage/cobertura-coverage.xml)
<!-- givn:end:coverage-badge -->

[![Crates.io Version](https://img.shields.io/crates/v/givn)](https://crates.io/crates/givn)

```text
  ________  .__
 /  _____/  |__|__  __ ____
/   \  ___  |  \  \/ //    \
\    \_\  \ |  |\   /|   |  \
 \______  / |__| \_/ |___|  /
        \/                \/

  from Given to done.
```

**Givn** is an spec driven workflow tool that ensures your specs are actually implemented by making them executable Gherkin-based scenarios.

## What Givn does

You discuss and describe the behavior you want. Givn turns those requirements into executable scenarios that fail first, then guides the agent until the code passes. Hard checks at each step make sure that the agent follows the workflow.

```gherkin
Scenario: Reject a row with a missing amount
  Given a CSV file with a row that has no amount
  When the validator runs
  Then the row is reported as invalid
```

Instead of letting agents jump straight from a prompt to unverified code, Givn structures every change into a gated workflow (`propose` → `spec` → `design` → `design-review` → `tasks` → `implement` → `review` → `archive`) backed by executable `.feature` files and hard CLI checks.

## Why Givn?

- **Specs are executable tests, not dead docs.** Changes are defined as Gherkin `.feature` deltas. Your test runner executes them directly, and `givn archive` merges passing deltas into your permanent specification under `givn/specs/`.
- **Enforced Red-Green-Refactor.** Agents implement behavior in small batches: observe a failing test (RED), write minimal code to pass (GREEN), refactor, and commit via `givn commit` with explicit file paths.
- **Hard CLI gates.** Agents cannot mark work done on their own. `givn check tasks`, `givn check review`, and `givn archive` verify test receipts, scenario coverage, and review sign-off before a change can land.
- **File-based state.** Workflow state lives entirely in plain files inside your repository (Git or Fossil), with no external database or daemon.
- **Thin agent skills.** `givn skills sync` generates skills for Claude Code, OpenCode, OMP, Maki, or generic `AGENTS.md` setups. Rules are served dynamically via `givn instructions <id>` and customized in `givn/config.yaml`.
- **Clear tool/agent boundary.** The agent authors the `.feature` specs, design, and code. Givn enforces local CLI gates and writes receipts for verification, review, and archive. CI runs `givn check` and `givn lint` on the merged tree to block merges.
- **Built-in architecture & code health addons:**
  - `arc42`: Keeps architecture docs (`docs/arc42/`) and ADRs in sync with design changes.
  - `domain_modeling`: Maintains the standalone `docs/glossary.md` and `docs/domain-model.md`; independent of arc42.
  - `outline`: Generates advisory call-tree and coupling/cohesion reports for Rust, Python, Java, TypeScript, and JavaScript that make changed units readable from their declarations, names, and call order, so REFACTOR and review judge comprehension rather than only metrics.
  - `clean-trunk`: Helps keep a Givn project clean and consistent by refusing to start a new change while an unarchived change is present. Start each change on its own branch (`givn new` creates `givn/<slug>`), develop and archive there, then rebase on the default branch and fast-forward merge the archived result. This keeps the permanent specification corpus tested and measured together: an unarchived change can conflict with permanent specs that rely on implemented-but-not-archived behavior.

## Install

Requires a stable Rust toolchain (installs to `~/.cargo/bin`):

```sh
cargo install givn
```

To install the current checkout:

```sh
git clone https://github.com/buster/givn.git
cd givn
cargo install --path . --locked
```

Before `givn init`, install Rust with [rustup](https://rustup.rs) if `cargo` is missing, and initialize version control in the project with `git init` (or `fossil init`).

## Quick Start

### 1. Initialize your repository

```sh
givn init
```

`givn init` creates `givn/config.yaml` and `givn/commands.yaml`, generates skills for your chosen coding agent, sets up doc scaffolds, installs commit-attribution hooks, and enables the seven default addons. `ise` is the one opt-in addon and stays off unless you enable it. To opt out of every addon, use `givn init --no-addons`; it writes an explicit `false` for all eight addons. The default-enabled `clean-trunk` addon helps keep the default branch clean by refusing `givn new` while an unarchived change is present, creating `givn/<slug>` from a clean default branch, and requiring `givn archive` to run on that change branch before the agent or developer rebases and fast-forward merges it. This keeps the permanent specification corpus tested and measured together, because unarchived changes can conflict with permanent specs that rely on implemented-but-not-archived behavior. Disable it with `givn addons disable clean-trunk`. (To disable local activity logging in `givn/history/`, set `record.mode: off` in `givn/config.yaml`.) Pass `--user-interfaces web` (or `tui`, `cli`, `none`, or a comma-separated hybrid) to record the project interface declaration. `web` and `tui` enable the visual reference and evidence feature (the durable `docs/design/` contract, explicit `record visual reference` captures, generated `visual-diff.md`, and visual review gates); `none` turns it off with no screenshots or visual gates; `cli` keeps terminal transcript evidence. With `web` or `tui`, visual evidence is reviewed by default and `visual-approval` defaults to `optional` (no human approval receipt required); set `visual-approval: required` to opt into human approval. Without a declaration, `givn init` warns that Givn 1.1.0 rejects the legacy visual path; `givn upgrade` prepares the normal visual migration change `migrate-visual-contract-1-1-0` for a project below 1.1.0.

### 2. Start a change from your agent

Everyday work starts with the start skill: Givn installs 16 skills so the agent can follow each step, and `/givn-start` chooses the right one for your task. Invoke it in your coding agent and describe the problem, question, or improvement:

| Agent Harness | Command |
|---|---|
| Claude Code, OpenCode | `/givn-start` |
| OMP | `/skill:givn-start` |
| Maki | Ask to run the `givn-start` skill |
| Generic `agents` target | Skill discovery by name |

> **Example:** *"I want a CLI that validates CSV files and reports invalid rows."*

- **`givn-start`** investigates without writing files and recommends a proportionate outcome: answer and stop, direct work without a Givn change, **ideation** for durable domain work, or **`givn-propose`** for a formal change.
- For a change whose goal and scope are already clear, run `givn new <change-id>` directly.
- **`givn-propose`** scaffolds the change and guides the agent through writing `.feature` specs, design, tasks, and TDD implementation batches.
- On your first change, the agent wires up your project's Gherkin test runner and coverage commands in `givn/commands.yaml` (see `givn instructions testrunner` for the contract).

### Adopting Givn in an existing codebase

You don't need to write tests for every legacy feature up front. Run an initial change to wire up your test runner in `givn/commands.yaml`, migrate existing architecture notes into `docs/arc42/`, and set up one working E2E test boundary. See the [adoption guide](docs/workflow.md#initial-adoption-and-artifact-ownership) for details.

## Visual evidence and review

Visual references and visual evidence are a project-level feature controlled by `user-interfaces` in `givn/config.yaml`. The declaration is required in Givn 1.1.0 and frozen in each change's `config-lock.yaml` when the change starts.

| Declaration | Effect |
|---|---|
| `web` | Enables the visual contract: `docs/design/` tokens, design system, and screen descriptions with canonical PNG screen references; `@e2e` `record visual reference` steps capture change evidence under `evidence/visual/screens/`; review generates `visual-diff.md` and checks completeness, dimensions, the `VISUAL-REVIEW: PASS` verdict, and a confirmed Persona. |
| `tui` | Enables the same contract for terminal screens, mapping `cells` (for example `80x24`) to declared PNG `pixels` (for example `800x480`). |
| `cli` | Keeps the terminal transcript contract under `evidence/visual/<scenario-slug>/transcript.txt`; no screenshots or `docs/design/` contract. |
| `none` | Disables the visual feature: no tokens, screen descriptions, screenshots, visual evidence, or visual gates. Use it for libraries, APIs, and machine-only tools. |
| hybrid (for example `[cli, web]`) | Enables each declared interface's obligations; `none` cannot be combined with another value. |

When `web` or `tui` is enabled, visual evidence is produced and reviewed by default. Human approval is opt-in: `visual-approval` defaults to `optional`, so review checks the evidence and `visual-diff.md` without a human approval receipt. Set `visual-approval: required` to require `givn visual request --change <id>`, a human decision, and `givn visual approve` or `givn visual reject` with a digest-bound receipt before review and archive pass. Each change freezes its policy in `config-lock.yaml`, so a mid-change edit applies to later changes only. `givn status` reports the effective interfaces and policy for the project and the frozen policy for a named change. See [the visual interface contract reference](docs/reference.md#visual-interface-contract) for artifact and command details.

## Projects using Givn

- [`duty2cal`](https://github.com/duty2cal/duty2cal): Converts a crew duty plan PDF into a calendar file.
- [`passuff`](https://github.com/buster/passuff): Multi-account GitHub PR inbox and desktop notifier for the terminal.
- [`watn`](https://github.com/buster/watn): Turns plain-language questions into shell commands or text.

## Configuration

| File / Command | Purpose |
|---|---|
| `givn/config.yaml` | Toggle addons (`false` to opt out), configure agent targets, extend agent instructions, declare `user-interfaces` (`web`, `tui`, `cli`, `none`, or a hybrid list; required in Givn 1.1.0, while an undeclared project is refused by the visual gates; `web` and `tui` enable visual references and evidence, `none` disables them, `cli` keeps transcripts), and set `visual-approval` (`required` or `optional`; absent is `optional`, so visual evidence is reviewed without human approval; `required` opts into the approval receipt, frozen per change in `config-lock.yaml`; `givn status` reports the effective project policy or the frozen policy for a named change). |
| `givn upgrade` | After installing a newer Givn, run `givn upgrade`; other project commands refuse a configuration version that does not match the installed binary. On a project below Givn 1.1.0, it prepares `migrate-visual-contract-1-1-0` with `visual-migration.yaml`, an honest proposal, and a config lock in a separate commit, and prints the action-required hint; existing changes and release migrations are preserved. |
| `givn/commands.yaml` | Define project-specific test runner, coverage, and startup commands. |
| `givn visual request\|approve\|reject --change <id>` | Refresh `visual-diff.md`, write the pending visual approval request, and record the human approval or rejection receipt under the change `verification/` directory. |
| `givn skills sync` | Regenerate agent skill files after changing config. |
| `givn commit -m "<msg>" <paths...>` | Commit explicit paths for a behavior batch without sweeping in unrelated working-tree edits. |

### Opt-in addons

Ise Addon
: Adds support for guided rebuilding of code to harden the spec, see the [Ise addon guide](docs/ise.md).

## Documentation

- [`docs/INDEX.md`](docs/INDEX.md): Full documentation index
- [`docs/workflow.md`](docs/workflow.md): Lifecycle phases and blocking gates
- [`docs/reference.md`](docs/reference.md): CLI commands, configuration, and the testrunner protocol
- [`docs/java-quickstart.md`](docs/java-quickstart.md): Cucumber-JVM, Maven, `givn test-result`, and JaCoCo coverage
- [`docs/ise.md`](docs/ise.md): The Ise Principle, the declared Specification, and worktree rebuilds; setup starts with `givn instructions ise`
- [`docs/outline.md`](docs/outline.md): Static code structure reports (Rust, Python, Java, TypeScript, JavaScript)
- [`docs/development-report.md`](docs/development-report.md): Local activity recording and HTML timelines
- [`docs/use-case-model.md`](docs/use-case-model.md): Use-case scoping and review criteria
- [`docs/arc42/README.md`](docs/arc42/README.md): Givn's own architecture and ADR log
- [`CONTRIBUTING.md`](CONTRIBUTING.md): Repository acceptance package, development scripts, and self-dogfood
- [`CHANGELOG.md`](CHANGELOG.md) · [`docs/migrations/README.md`](docs/migrations/README.md): Release history and migration guides

### Workflow Overview

![Givn change lifecycle: start to archive](docs/workflow.svg)

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

As a special exception under section 7 of the GNU General Public License, version 3, text that `givn` generates, writes, or emits (the managed blocks it maintains in files such as `AGENTS.md` and `README.md`, the generated skills, integrations, and hooks, the instruction text it prints, and the scaffolds it instantiates such as `commands.yaml` and the `run` block) is not subject to the conditions of this license. You may use, modify, and distribute that text under terms of your choice, and it does not affect the license of the project it appears in. The exception covers `givn`'s output, not `givn` itself. It does not apply when that text, or a modified version of it, is used as the rules, skills, or instructions of another spec-driven workflow tool; in that use, the text remains subject to the conditions of this license.

<!-- givn:begin:coverage -->
## Coverage

Merged report: [coverage/cobertura-coverage.xml](coverage/cobertura-coverage.xml)

Line coverage: 87% (26022/30023)
Branch coverage: n/a (0/0)

Reproduce the result:

```sh
./measure-coverage.sh
./merge-coverages.sh
```
<!-- givn:end:coverage -->
