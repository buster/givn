# 1. Introduction and Goals

## 1.1 What is givn?

`givn` is a Rust, Gherkin-first workflow CLI. A `.feature` file is the behavior
specification, the executable test input, and, after archive, the permanent
record. There is no parallel `spec.md` format.

The binary derives state from project files. Embedded assets provide defaults;
project files under `givn/` override them. `givn init` writes `givn/config.yaml`
and `givn/commands.yaml`, enables every addon whose declared default is on
unless `--no-addons` is given, and keeps `ise` opt-in. The lifecycle graph,
gates, and batch flow are owned by [workflow.md](../workflow.md).

## 1.2 Capabilities

| Group | Capability |
|---|---|
| Scaffold and upgrade | `givn init`, the versioned `givn/config.yaml` scaffold, `givn upgrade` with preserved project values, and `givn eject` for embedded defaults. |
| Change lifecycle | Proposal, specs, design, design-review, tasks, review, archive. State is derived from files; the artifact graph is configurable through overlay. |
| Specification | `.feature` deltas (`@givn.delta`, `@givn.added`, `@givn.modified`, `@givn.removed`) merged into permanent specs on archive, with `@givn.*` tags stripped. |
| Static checks | Gherkin, use-case, overlap, seed, persona, and Ise-configuration checks with distinct outcomes. `givn lint` runs no tests. |
| Visual interface contract | Declared `user-interfaces` select the durable `docs/design/` contract, visual reference steps, generated diff report with embedded screenshots, archive promotion, rebuild visual verification and adopted-rebuild promotion, and the configurable harness-neutral `visual-approval` policy with digest-bound approval receipts; Givn 1.1.0 prepares a normal visual migration change for projects below 1.1.0 and rejects the undeclared legacy path, with historical archives remaining readable. |
| Instructions and guidance | Resolved instructions in text and JSON; skills-only generation for five targets; one served dialog policy and one challenge instruction; project extensions appended at request time. |
| Verification and archive | Explicit runner commands, a change receipt binding stable inputs, forward-only publication on Git or Fossil, and per-test-level recovery evidence. |
| Scenario coverage | `givn coverage [PATH...] [--tags <EXPR>] [--title <TEXT>...] [--knowledge <ID>...] [--json] [--dry-run]` selects scenarios by path, boolean tag expression, case-insensitive title substring, and knowledge records resolved through relation fields to linked `@AC-*` acceptance criteria, measures them through the configured coverage commands against a temporary filtered feature corpus with level-specific reports, and lists the knowledge trace, selected scenarios, and touched files with covered/valid counts and compact line ranges. |
| Run contract | One author-owned `run:` declaration validated deterministically. `givn run` starts it, probes readiness, prints one ready line, and forwards the exit code and unix signals. |
| Working-tree rebuild | `givn ise clean` removes replaceable source no `keep:` or `e2e:` entry covers. `givn ise check --since <revision>` proves the Specification and End-to-end tests did not move. With the project on, the change lock not `ise:false`, and `guidance.default_rebuild: true`, every change records a `Rebuild decision`; a rebuild records clean/check evidence, while a skip records the two reviewed confirmations. With `ise` off or an inactive setting, no new behavior is added. |
| Record and reports | Best-effort local development record, one self-contained HTML report, and an advisory outline over Rust, Python, Java, TypeScript, and JavaScript. |
| Commit publication | `givn commit` publishes explicit paths on Git or Fossil; attribution is optional and non-blocking. |

Non-functional boundaries: one native binary with no npm, root, or language
runtime; embedded defaults that never overwrite project files; visible state
under `givn/`; fail-closed verification; generated guidance that names only
resolvable files and instruction ids; managed revisions that are narrowly
scoped and never mix uncommitted user work; best-effort recording and analysis
that cannot block the primary work.

## 1.3 Quality Goals

| Priority | Quality goal | What it buys |
|---|---|---|
| 1 | Configurability without forking | Overlays and facet overrides change workflow behavior without a rebuild. |
| 2 | Installability | One native executable with embedded defaults. |
| 3 | Upgradeability | Project values survive scaffold refresh and stay reviewable. |
| 4 | Reliable evidence | Verification, archive recovery, and analysis state what was tested or measured. |
| 5 | Architecture contract clarity | One durable owner per decision; the active ADR register holds only independent architecture decisions. |

Secondary goals: merge correctness, agent ergonomics, interface fidelity in E2E
evidence, and non-redundant documentation. Measurable scenarios and verification
commands live in [chapter 10](10-quality-requirements.md).

The outline addon serves structural comprehension: a reader should state a
unit's responsibility and call order from its outline. It is advisory evidence,
not a quality score, and it changes no gate.

## 1.4 Stakeholders

| Stakeholder | Interest |
|---|---|
| Tool maintainers | Own the CLI, embedded assets, release path, and architecture. |
| OSS developers | Need a usable local workflow and project-owned customization. |
| AI coding agents | Consume instructions, skills, and architecture evidence. |
| Contributors | Need stable Rust modules, contracts, and review gates. |
| CI systems | Need deterministic lint, runner, and archive outcomes. |
| Consumer repositories | Use Givn's workflow but do not host Givn's own acceptance fixtures. |
| Migrating maintainers | Need a manual 1.0 transition and honest recovery reporting. |
| Automation callers | Consume the run declaration and `givn run` machine contract without guessing. |

## 1.5 Acceptance Ownership

Givn's review, archive, and upgrade behavior is accepted in this repository
through temporary-project fixtures that invoke the compiled CLI. Consumer
repositories retain their own domain specifications; they are not the hidden
acceptance host for Givn's product contract.

*[Architecture documentation index](README.md)*
