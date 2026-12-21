# Givn · From Given to done

<!-- givn:begin:coverage-badge -->
[![Line Coverage: 87%](https://img.shields.io/badge/line%20coverage-87%25-brightgreen)](coverage/cobertura-coverage.xml)
[![Branch Coverage: n/a](https://img.shields.io/badge/branch%20coverage-n--a-brightgreen)](coverage/cobertura-coverage.xml)
<!-- givn:end:coverage-badge -->

[![Crates.io Version](https://img.shields.io/crates/v/givn)](https://crates.io/crates/givn)

**Givn is a command-line tool for developing software with an AI coding agent.**
You agree on behavior through examples. Your agent turns those examples into
executable specifications, and your project runs them as tests. The specifications
stay in your repository so the next change can be checked against earlier decisions.

**[Explore the workflow diagram](docs/workflow.svg)** · [First change](docs/getting-started.md) · [Requirements and domain modelling](docs/requirements.md) · [All docs](docs/INDEX.md)

## From a business rule to a regression test

> Reject transactions with missing amounts when importing a CSV file.

Is zero missing? Should one bad row stop the import? Suppose you decide to
reject only the affected row:

| Amount in the file | Expected result |
|---|---|
| Empty | Report the row as invalid and continue |
| `0` | Import the transaction |

Your agent writes these examples as Gherkin scenarios in a `.feature` file
and connects them to application code through test functions. If the importer
treats a blank amount as zero, the first test should fail **before** the agent changes the importer.

Givn runs the changed scenarios through your test runner. [Review](docs/workflow.md#gates)
checks the recorded results, scenario commits and specification consistency.
Archive combines the changes with the permanent specifications and tests the result.

**You decide whether the examples are right.** Passing checks cannot tell you
that a rule is missing or that a test checks the wrong thing.

## Quick start

With [stable Rust](https://rustup.rs/) and a [compatible coding agent](docs/reference.md#agent-skills-and-targets),
run these commands in a Git or Fossil checkout:

```sh
cargo install givn
givn init
```

Choose your agent and interface (`none` for an API or library). Initialization
adds project files, agent skills and hooks. The first change includes setting
up your test runner. [Setup and team adoption](docs/getting-started.md) · [Java and Maven](docs/java-quickstart.md)

In your coding agent, [invoke the `givn-start` skill](docs/getting-started.md#start-in-your-coding-agent) and describe the problem:

> Help me define the rules for importing CSV transactions. Ask about exceptions
> and show me the examples before writing code.

## Where to go next

| Goal | Guide |
|---|---|
| Bring your own terminology and review rules | [Requirements and domain modelling](docs/requirements.md) |
| Document an existing application | [Reverse engineering](docs/workflow.md#reverse-engineering) |
| Understand what blocks a change and how to resume | [Workflow and recovery](docs/workflow.md) |
| Compare screens with approved designs | [Visual evidence and optional human approval](docs/reference.md#visual-interface-contract) |
| Configure architecture docs, code analysis or other addons | [Addon reference](docs/reference.md#addons) |

Givn uses its own workflow. Browse the [current specifications](givn/specs/),
[archived changes](givn/archive/) or [architecture decisions](docs/arc42/adr/README.md).

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Upgrading](docs/migrations/README.md)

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
