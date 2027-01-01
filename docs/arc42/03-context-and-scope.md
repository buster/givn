# 3. Context and Scope

## 3.1 Business Context

`givn` sits between a developer or AI coding agent and a project filesystem. It
manages Gherkin specifications, change artifacts, generated guidance, local
review evidence, and an advisory structure report.

```mermaid
flowchart LR
    user[Developer or agent] --> cli[givn CLI]
    cli --> project[Project files<br/>givn/, specs, docs, AGENTS.md]
    cli --> defaults[Embedded defaults]
    cli --> targets[Selected agent targets<br/>skills and integrations]
    cli --> scm[Git or Fossil CLI]
    cli -->|configured gate command| runner[Test runner]
    cli -->|GIVN_FEATURES| runner
    runner -->|GIVN_RESULT_FILE| cli
    cli -->|declared start command| product[Started product]
    harness[Coding-agent harness] -->|givn history ingest| cli
```

`AGENTS.md` is user-owned except for named givn fenced blocks. Givn may create
or replace content between matching markers such as
`<!-- givn:begin:givn-project -->` and `<!-- givn:end:givn-project -->`; all
other content stays untouched. The retired `absolute-mode` block is removed
during sync; the current optional presentation block is `communication-policy`.

## 3.2 Technical Context: Interfaces

| Interface | Direction | Contract | Owner doc |
|---|---|---|---|
| CLI arguments and exit status | in | `clap` subcommands, options, and documented exit codes, including the enforced `givn check design` when the project is on, the change lock is not false, and opt-in is active, and the opt-in-only `givn instructions implement` id, and the `givn coverage [PATH...] [--tags <EXPR>] [--title <TEXT>...] [--knowledge <ID>...] [--json] [--dry-run]` scenario coverage command. A project that disables `ise` omits the `ise` command from help and treats the word as an unrecognized subcommand; `givn instructions ise` is unknown and no enable tip is printed. While the kokomo addon is enabled, `givn kokomo status [--json]` reports discovery progress, `givn kokomo check` validates the vault, `givn instructions` and `givn status` add knowledge-mode discovery guidance, `givn new` refuses an invalid vault, and `givn addons enable kokomo` creates no `kokomo/state` directory. While the addon is disabled the `kokomo` command is absent from the command tree, so its name reads as an unrecognized subcommand; `givn coverage --knowledge <ID>` keeps its flag name and is refused with a message naming the `kokomo` addon. | [Reference](../reference.md) |
| Project configuration (`givn/config.yaml`, `givn/commands.yaml`, `givn/ise.yaml`) | in/out | Policy and graph, executable settings, the declared `user-interfaces` interface declaration, the `clean-trunk` addon setting, the configuration version, and the declared Specification. Strict schemas refuse misplaced or unknown keys by name; the bare `interfaces` key and invalid declaration values are refused without rewriting the file. A readable `givn_config_version` must match the installed Givn release before a project command runs; an older or unreadable marker permits only `givn upgrade`, and a newer configuration refuses every command. In Givn 1.1.0 the legacy visual path is rejected and upgrade prepares a visual migration change for projects below 1.1.0. `guidance.default_rebuild: true` activates the rebuild-decision gate while `ise` is effective. | [Reference](../reference.md) |
| Project files and agent targets (`givn/**`, `docs/arc42/`, `docs/design/`, `AGENTS.md`, target skill dirs) | in/out | Managed fenced blocks and selected-target skills only; durable `docs/design/` contract artifacts and canonical screen references are project-owned and validated by the visual contract. No target receives generated command files. | [Chapter 8](08-crosscutting-concepts.md) |
| Runner contract (`GIVN_FEATURES`, `GIVN_RESULT_FILE`) | in/out | Feature path into the command; fail-closed four-count result back. Two commands partition the `non_e2e` and `e2e` test levels. | [Reference](../reference.md) |
| Coverage command contract (`GIVN_FEATURES`, `GIVN_COVERAGE_LEVELS`, `GIVN_COVERAGE_*_PATH`) | in/out | `givn coverage` passes a temporary filtered feature corpus and the detected level to `coverage.measure_command` and temporary report paths; single-level runs skip `coverage.merge_command`, `both` runs it. The archive gate keeps the configured project paths. | [Reference](../reference.md) |
| SCM backend (Git or Fossil) | in/out | Selection from root markers; revision identity, clean-state witness, revision content, selected-path publication, and default/current/change branch operations for clean-trunk. | [Chapter 8](08-crosscutting-concepts.md) |
| Harness integrations | in | opencode, Claude, omp, and Maki reporters deliver activity JSON to `givn history ingest`; rejected events are named on stderr and the command exits 0. | [Chapter 8](08-crosscutting-concepts.md) |
| Started product and automation caller | in/out | `givn run` executes the declaration, probes readiness, prints one ready line, forwards the exit code, and forwards SIGINT/SIGTERM on unix. | [Chapter 8](08-crosscutting-concepts.md) |
| Independent verifier | out | `givn ise check --since <revision>` compares the frozen Specification and End-to-end tests; it exits 0 only on a match, runs no test, and writes no record. | [Chapter 8](08-crosscutting-concepts.md) |

## 3.3 Scope

In scope:

- Gherkin-first change lifecycle, delta merge, filesystem-derived state, and
  visible skip markers.
- YAML manifest overlay, per-facet cascade, and the dedicated `commands.yaml`
  schema.
- Static lint, explicit runner commands, mandatory task/review checks, and
  additive post hooks.
- Scenario coverage: `givn coverage` selection by path, tag expression, title,
  or knowledge record resolved through the vault link graph to linked `@AC-*`
  acceptance criteria from its declared relation fields,
  temporary filtered feature corpus, level-aware Cobertura report collection,
  and knowledge-trace plus touched-file text/JSON output;
  `GIVN_COVERAGE_LEVELS` on the coverage measurement contract.
- Run declaration: scaffold, backfill, deterministic validation, README block,
  archive gate, and `givn run`.
- Addon management, fixed-path Arc42 scaffolding, README enforcement, and the
  advisory outline report.
- User interface declaration, durable `docs/design/` contract, visual reference
  steps, generated visual diff report with embedded screenshots, archive
  promotion and removal, rebuild visual verification and adopted-rebuild
  promotion, and the configurable harness-neutral `visual-approval` policy and
  digest-bound approval receipt; Givn 1.1.0 prepares a normal visual migration
  change during upgrade and rejects the undeclared legacy path while keeping
  historical archives readable.
- Skills-only guidance for the selected targets, including the dialog and
  challenge instructions.
- Explicit-path commit publication on Git and Fossil with optional attribution.
- Deterministic specification queries, pre-proposal start guidance, and
  ideation.
- Working-tree rebuild on Git and Fossil: `givn ise clean` and
  `givn ise check --since`, with the optional `guidance:` defaults. When the project is on, the change lock is not `ise:false`, and
  `guidance.default_rebuild` is true, the change must record a `Rebuild decision`; a rebuild records clean/check evidence, while a skip
  records the two reviewed confirmations. With the project off, the Ise command, instruction, checks, and drift report are absent and the change lock cannot re-enable them; with the change lock false the new code reads no Ise file;
  with the guards passed and `default_rebuild` false, absent, missing, or
  invalid, the surfaces and history keep their current behavior. The model and
  examples live in [ise.md](../ise.md).
- ADR qualification guidance and canonical architecture routing.
- Development record and report, plus release metadata and the empty 1.0
  migration baseline with its future-route resolver contract.
- Knowledge-mode discovery flow: vault-derived discovery steps 3 through 8,
  `givn kokomo status`, knowledge-mode `givn instructions` and `givn status`,
  the `givn new` vault gate, planning fields in the vault schema, and the four
  hard gates. With the kokomo addon disabled no discovery output appears.

Out of scope (limits and deferred work: [chapter 11](11-risks-and-technical-debt.md)):

- Automatic pre-1.0 migration routes or retired-key aliases.
- Deriving run-declaration content from repository sources, health monitoring
  beyond the declared readiness probe, and a daemon mode for `givn run`.
- A configurable Arc42 output directory or chapter-selection cascade.
- An outline baseline, watchlist, feedback ledger, review gate, or language
  adapters beyond the supported set.
- General knowledge-graph queries beyond acceptance-criterion resolution for
  coverage, runner-specific filter adapters, and coverage percentage
  thresholds.
- Recording redaction, encryption, retention, or a privacy-filtering guarantee.
- Multi-repository workflow coordination.
- Release binaries, Homebrew, and shell-installer infrastructure before it is
  implemented.
- Legacy migration or upgrade advisories (the `migrate-visual-contract` seed).

## Bounded contexts

The kokomo addon is disabled in this checkout, so the shared vault under
`knowledge/` is not present. The bounded contexts below are the model carried
from the vault contract in [chapter 8.32](08-crosscutting-concepts.md#832-the-shared-knowledge-vault-contract);
this section is a summary view, not a second editable model.

| ID | Name | Kind | Subdomain | Responsibility |
|---|---|---|---|---|
| BC-001 | Terminverwaltung | internal | `SD-001` Terminbuchung (`core`) | Termine reservieren und verwalten |
| BC-090 | Zahlungsanbieter | external | none | Zahlungen ausführen |

```mermaid
flowchart LR
  BC001["BC-001 Terminverwaltung (internal)"]
  BC090["BC-090 Zahlungsanbieter (external)"]
  BC001 -->|CM-001 open_host_service| BC090
  BC001 -.->|IF-001 async: Zahlungsstatus| BC090
```

When the kokomo addon is enabled, context relationships are recorded in the
vault as `CM-*` records and interfaces as `IF-*` records; `givn kokomo check`
reports a missing bounded-context reference when this section omits a vault
record.

*[Architecture documentation index](README.md)*
