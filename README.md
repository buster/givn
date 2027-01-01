<!-- givn:begin:coverage-badge -->
[![Line Coverage: 86%](https://img.shields.io/badge/line%20coverage-86%25-brightgreen)](coverage/cobertura-coverage.xml)
[![Branch Coverage: n/a](https://img.shields.io/badge/branch%20coverage-n--a-brightgreen)](coverage/cobertura-coverage.xml)
<!-- givn:end:coverage-badge -->

```text
  ________  .__
 /  _____/  |__|__  __ ____
/   \  ___  |  \  \/ //    \
\    \_\  \ |  |\   /|   |  \
 \______  / |__| \_/ |___|  /
        \/                \/

  from Given to done.
```

[![Crates.io Version](https://img.shields.io/crates/v/givn)](https://crates.io/crates/givn)

[Documentation](docs/INDEX.md) · [Changelog](CHANGELOG.md) · [License](LICENSE)

**Givn is a spec-driven development tool for AI coding agents.** It helps you explore requirements, model your domain and develop software against executable specifications.

You and your agent agree on the expected behavior through examples. Those examples become automated tests and stay in your repository as a specification for future changes.

## From idea to working software

![From a business rule to an executable Gherkin scenario, then RED, GREEN and a permanent specification.](docs/readme-specification-flow.svg)

Givn turns business rules into executable Gherkin scenarios. A domain expert can review the same scenario that your test runner executes. The scenario fails before implementation, passes after the change, and stays in the repository as a regression test.

Start with a vague idea, a concrete requirement or an existing application. If the domain or rules are unclear, begin with ideation and domain modelling. When the scope is clear, go directly to a proposal.

**[Explore the detailed workflow diagram](docs/workflow.svg)** · [Checks and recovery](docs/workflow.md) · [Requirements and domain modelling](docs/requirements.md)

## What you can do with Givn

| Capability                                                            | What it helps you do                                                      |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| [Requirements and ideation](docs/requirements.md#explore-the-idea)    | Clarify business rules and define use cases before implementation.        |
| [Domain modelling](docs/requirements.md#model-the-work)                | Agree on terminology and describe how concepts relate.                    |
| [Shared Kokomo knowledge base](docs/reference.md#addons)              | Explore requirements and domain knowledge with Kokomo skills in a vaultdb vault. |
| [Executable specifications](docs/workflow.md)                         | Run examples of expected behavior as automated tests.                     |
| [Test-driven development](docs/workflow.md#behavior-batches)          | Implement and verify one small group of scenarios at a time.              |
| [Architecture](docs/reference.md#addons)                              | Update architecture documents and decision records alongside code.        |
| [Review and verification](docs/workflow.md#gates)                     | Check test results, scenario commits and specification consistency.       |
| [Visual verification](docs/reference.md#visual-interface-contract)    | Compare screens with references, with optional human approval.            |
| [Existing applications](docs/workflow.md#reverse-engineering)         | Capture current behavior incrementally without rewriting the application. |
| [Custom rules](docs/requirements.md#apply-your-own-rules)             | Add your team's practices to the agent's instructions.                    |

## What Givn does and does not do

| Responsibility                                        | Owner                             |
| ----------------------------------------------------- | --------------------------------- |
| Decide what the software should do                    | You                               |
| Write specifications, designs, tests and code         | Your coding agent                 |
| Execute automated tests                               | Your project's test runner        |
| Check workflow requirements and verification evidence | Givn                              |
| Enforce merge policies                                | Your CI and version control setup |

Givn is a command-line tool, not an AI model or coding agent. Its state lives in your repository. No external database or Givn server is required.

**Passing checks cannot prove that your requirements are complete or that the tests check the right behavior.** [Enforcement and limitations](docs/workflow.md#what-the-gates-do-not-check)

## Getting started

You'll need [stable Rust](https://rustup.rs/), Git or Fossil, and a compatible coding agent for the guided workflow. In your project repository, run:

```sh
cargo install givn
givn init
```

Choose your agent and application interface (`none` for an API or library). Your first change includes setting up the test runner.

| Coding agent          | How to start                                                                  |
| --------------------- | ----------------------------------------------------------------------------- |
| Claude Code, OpenCode | `/givn-start`                                                                 |
| Oh My Pi              | `/skill:givn-start`                                                           |
| Maki                  | Ask to use `givn-start`                                                       |
| Other agents          | [Compatibility and setup](docs/getting-started.md#start-in-your-coding-agent) |

Then describe what you want:

> Help me explore the requirements for the change I have in mind. Ask about the domain rules and show me the expected examples before implementation.

## Documentation

| I want to…                              | Start here                                                                                            |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Explore requirements and model a domain | [Requirements engineering](docs/requirements.md)                                                      |
| Develop my first feature                | [Getting started](docs/getting-started.md) · [Java and Maven](docs/java-quickstart.md)                |
| Understand the development process      | [Workflow diagram](docs/workflow.svg) · [Workflow guide](docs/workflow.md)                            |
| Adopt Givn across a team                | [Team setup and CI](docs/getting-started.md#share-and-enforce-the-change)                             |
| Adapt Givn to my own practices          | [Custom instructions](docs/requirements.md#apply-your-own-rules) · [Addons](docs/reference.md#addons) |
| Explore advanced capabilities           | [Documentation index](docs/INDEX.md)                                                                  |
| Look up commands or configuration       | [Reference](docs/reference.md)                                                                        |

## Projects using Givn

[duty2cal](https://github.com/duty2cal/duty2cal) · [passuff](https://github.com/buster/passuff) · [watn](https://github.com/buster/watn)

Givn itself is developed using Givn. Explore its [specifications](givn/specs/), [architecture](docs/arc42/README.md) and [completed changes](givn/archive/).

[Contributing](CONTRIBUTING.md) · [Upgrading](docs/migrations/README.md)

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

As a special exception under section 7 of the GNU General Public License, version 3, text that `givn` generates, writes, or emits (the managed blocks it maintains in files such as `AGENTS.md` and `README.md`, the generated skills, integrations, and hooks, the instruction text it prints, and the scaffolds it instantiates such as `commands.yaml` and the `run` block) is not subject to the conditions of this license. You may use, modify, and distribute that text under terms of your choice, and it does not affect the license of the project it appears in. The exception covers `givn`'s output, not `givn` itself. It does not apply when that text, or a modified version of it, is used as the rules, skills, or instructions of another spec-driven workflow tool; in that use, the text remains subject to the conditions of this license.

<!-- givn:begin:coverage -->
## Coverage

Merged report: [coverage/cobertura-coverage.xml](coverage/cobertura-coverage.xml)

Line coverage: 86% (29068/33641)
Branch coverage: n/a (0/0)

Reproduce the result:

```sh
./measure-coverage.sh
./merge-coverages.sh
```
<!-- givn:end:coverage -->
