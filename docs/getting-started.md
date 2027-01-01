# Getting started with Givn

Start with one behavior you want to change. You don't need to describe the entire existing application first.

## Initialize once at the project root

Install Givn with stable Rust and Cargo. Start in a Git worktree or an open Fossil checkout. For a new Git project, run `git init -b main` first.

```sh
cargo install givn
givn init --agents agents --user-interfaces cli
givn status
```

This example selects portable skills for a command-line application. Run `givn init` without flags to choose interactively:

- **Coding agents:** select at least one. For scripts, pass comma-separated targets such as `--agents claude,omp` or use `--agents all`.
- **Product interfaces:** select `web` or `tui` for visual evidence, `cli` for transcripts, or `none` for an API or library. Combine interfaces with commas, except `none`. A blank answer leaves the declaration unset and blocks visual checks.
- **Addons:** seven are enabled by default; `ise` and `kokomo` are opt-in. Pass `--no-addons` to disable all nine. Enable the shared Kokomo/Givn knowledge base with `givn addons enable kokomo`, then run `givn kokomo check` or `givn kokomo status`.

Init writes project policy to `givn/config.yaml`, executable settings to `givn/commands.yaml`, and creates `givn/specs/`, `givn/changes/` and `givn/archive/`. It also generates skills, installs integrations such as the Git commit attribution hook, and scaffolds enabled addon files such as `docs/arc42/`. Avoid `--force` unless you intend to overwrite existing settings.

Review the diff **and staged changes** before committing the setup. The default `rules: local-only` ignores generated agent files and can remove previously tracked copies from the Git index without deleting them from disk. Choose `rules: versioned` if the team wants to track them.

## Start in your coding agent

| Init target | How to start |
| --- | --- |
| `opencode` or `claude` | Invoke `/givn-start` in OpenCode or Claude Code. |
| `omp` | Invoke `/skill:givn-start`. |
| `maki` | Ask Maki to use `givn-start`. |
| `agents` | Ask the agent to load `.agents/skills/givn-start/SKILL.md`. |

GitHub Copilot, Continue and Roo Code have no dedicated Givn targets. Try `agents` if your client supports project skills, or point it at the file explicitly. Don't assume automatic discovery, slash commands or native integrations. Run the CLI checks yourself if the client can't execute them.

## Try your first change

Give the agent a concrete request:

> Help me explore the requirements for the change I have in mind. Ask about the domain rules and show me the expected examples before changing the code.

`givn-start` recommends a next step; it doesn't create a change. For a formal change, have the agent follow the [workflow](workflow.md). If starting it yourself, run `givn new <change-id>` once. With the default `clean-trunk` addon, start on a clean default branch with no active change. Givn creates `givn/<change-id>`.

**Connect the tests.** Init doesn't supply your project's test runner. In `givn/commands.yaml`, replace `verify.command` with a runner that excludes `@e2e` and configure `verify.e2e_command` for end-to-end scenarios. Follow the [runner and result contract](reference.md#testrunner-protocol) or the [Java example](java-quickstart.md).

Ask the agent to [show the failing example](workflow.md#behavior-batches) before changing behavior. Review the passing result before review.

## Share and enforce the change

Commit the project configuration, runner scripts, specs and change records alongside the code. Teammates should install the matching Givn release and run `givn skills sync` in each checkout rather than initializing again.

Follow the [three checks](workflow.md#gates) on the change branch before merging. After archive the active change checks no longer apply.

In CI, run `givn lint` and the project's regular and end-to-end suites against the proposed merge result. Require those jobs in your repository settings. **Lint runs no tests, and bare `givn check` only prints guidance.** Neither command enforces a merge policy or decides whether the examples capture the right business rule.
