# Reference

Authoritative operational reference for the project: CLI commands,
agent skills and targets, addons, configuration authority, the runner and
receipt contracts, generated project layout, and repository development
scripts. Workflow orientation is in [workflow.md](workflow.md); step
obligations are owned by the served instructions (`givn instructions <id>`).

## CLI commands

| Command | Purpose |
| --- | --- |
| `givn init [--force] [--no-addons] [--agents <list>]` | Scaffold `givn/{specs,changes,archive}`, write `givn/config.yaml` and `givn/commands.yaml`, install selected addons, and generate skills. Every addon whose declared default is on is enabled; `ise` is opt-in and omitted by a fresh init; `--no-addons` writes explicit `false` for all seven. `--agents` accepts `opencode`, `agents`, `claude`, `omp`, `maki`, or `all`. |
| `givn new <id> [--skip a,b]` | Create a change directory and record the effective add-on configuration in `config-lock.yaml`. `--skip` writes `.givn-skip` and marks artifacts as intentionally not produced. |
| `givn instructions [<id>] [--change <id>] [--json]` | No id: project state and request routing; no-active text recommends `givn-start` and names `givn new` as the direct alternative, and JSON carries `next_command`, `next_skill`, and `overview`. While `givn/config.yaml` still declares a built-in-core addon key, the text report carries a text-only 1.0 transition advisory. With an artifact id: its rendered instruction. With a policy or step id (`start`, `dialog`, `dialog-examples`, `challenge`, `dev-principles`, `domain-modeling`, `architecture-principles`, `ise`, `review-reverse`, `specs-reverse`, `tasks-reverse`, `testrunner`, or a stack instruction id `steps-rust`, `steps-python`, `steps-node`, `steps-java`, `steps-go`, `steps-ruby`): the same cascade without a lifecycle stage, so a stack instruction resolves with no change context and a project may override it per id. Artifact JSON carries `id`, `generates`, `requires`, `instruction`, and, while domain modeling applies, `skill_to_load`. `explore` is retired and refused. |
| `givn lint [--change <id>] [paths...] [--json]` | Static feature and use-case analysis, including the projected interaction inventory for `--change`; runs no project tests. It reports missing or unlisted E2E interactions, undeclared capabilities, and unplaceable delta capabilities. Exit codes: `0` clean, `1` parse error, invalid use-case document, interaction mismatch, undeclared capability, unplaceable delta capability, or malformed or absent Ise configuration (`ise_config`), `2` `@wip`/`PENDING`, `3` duplicate title or empty feature. Precedence is `1 > 3 > 2 > 0`. |
| `givn check` | Prints guidance and executes nothing. |
| `givn check <artifact> [--change <id>]` | Runs the artifact's mandatory checks and then its configured `post` hooks. `tasks` runs WIP protection and change verification; `review` runs integrity, the run declaration, change-scoped lint (including the projected interaction inventory), overlap, retirement, routing, receipt, and scenario-commit checks. `givn check rules` reports generated agent-file cleanliness (the command name is retained; the `rules:` configuration key controls generated agent files and never this command). |
| `givn status [--change <id>] [--json]` | Filesystem-derived state: `SCM: git` / `fossil` / `none`, stage, artifact checklist, task progress, pending task lines, next required/optional steps, and unproven archive candidates. Computes no tests. |
| `givn readme check` | Report open `givn:todo` placeholders, legacy scaffold remnants, damaged or ambiguous development/run managed markers, unmanaged README, or a missing README. Exits non-zero while findings remain; never rewrites the README. |
| `givn spec duplicates [--format text\|json]` | Advisory duplicate audit over permanent specs only. |
| `givn spec tree [--format text\|json]` | Group/Actor/Goal and per-capability scenario/E2E inventory. |
| `givn spec find <query>` | Lexical (not semantic) search over permanent scenario titles and steps. |
| `givn spec route [--change <id> \| --file <proposal>]` | Advisory capability-routing candidates with confidence; the proposal's recorded routing decision remains authoritative. |
| `givn history [--change <id> \| --topic <id>] [--json]` | Read the local development record. Reading never appends. |
| `givn history ingest [--with-full-content]` | The one agent intake: one reported JSON payload on stdin, per-event validation. Exit `0` when the payload was read; `2` when stdin is not readable JSON. `--with-full-content` raises this payload's mode unless `record.mode` is `off`. |
| `givn history harness-hook --harness claude` | Map one process-per-hook Claude payload into record entries. |
| `givn history settings [--json]` | Report `record.mode` and its source (`config` or `default`) without recording. |
| `givn timeline [--change <id> \| --topic <id>] [--out <path>]` | Render one change, topic, or the project into one self-contained HTML file; default `givn/history/reports/<change-or-topic-or-project>.html`. Opens nothing and records nothing. |
| `givn archive --change <id> [--verbose]` | Publish and verify a completed change forward-only on Git or Fossil. `--verbose` streams gate output with timestamps. Add-on drift from the change lock blocks archive. |
| `givn ise clean [<path>...] [--dry-run]` | Remove the replaceable source from the working tree: every tracked file under `source:` that no `keep:` or `e2e:` entry covers. Named files or directories remove one Component. `--dry-run` reports the count and deletes nothing. Requires `ise`; exits `0` on success, `1` on refusal, `2` on usage. |
| `givn ise check --since <revision> [<path>...]` | Read-only frozen-Specification check: compare the Specification (`keep:` + `e2e:` + `givn/ise.yaml`) from `<revision>` with the working tree and report paths changed outside the rebuild scope. Without paths the scope is `source:`; with paths it is those component paths. Exits `0` only when both frozen sets match; outside-scope changes alone are advisory. |
| `givn eject <target> [--force]` | Materialize an embedded facet for editing, for example `design:template`, `review:instruction`, `skill:givn-propose`, `manifest`, `readme:template`. |
| `givn addons list` / `enable <name>` / `disable <name>` | Show effective state and toggle one addon. `enable` scaffolds addon-owned files and resyncs; `disable` removes the workflow effect and leaves existing project files. While a locked change is active, mutation is refused; the operator path is `--operator --reason "<reason>"` on an interactive terminal, recorded in the change lock. |
| `givn skills sync` | Regenerate skills, reporters, managed `AGENTS.md` blocks, and ignore state for the persisted target selection. Recognizable old generated command files are removed; custom files are preserved with a manual notice. |
| `givn skills targets add <agent[,agent...]>` | Add targets to `skills.targets`, touching only that line, then sync. |
| `givn upgrade` | Refresh the managed config scaffold and generated guidance in a clean project working tree, preserving user-owned values. Refuses retired keys and executable settings misplaced in `config.yaml`. When the refreshed configuration still declares a built-in-core addon key, the report names each key as removable and names the two-level runner contract as unverifiable manual work. While `ise` is effective, an existing `givn/ise.yaml` without a top-level `guidance:` key receives the default block and comments once, and a block-style `guidance:` block without `default_rebuild` receives the missing line once; a flow-style, unparsable, or already-complete file stays project-owned. |
| `givn outline report [--json] [--out <path>] [--path <dir>...]` | Advisory structure report for Rust, Python, Java, TypeScript, and JavaScript. Defaults to `src/`; explicit `--path` roots are required when `src/` is absent. Schema version 5; metrics never change the exit code. |
| `givn run [--port <n>] [--print]` | Start the declared product. `--print` emits one sh-eval-able start line. Exit codes: `0` clean/library, `1` preflight finding, `2` readiness timeout, `130` SIGINT, `143` SIGTERM, otherwise the child's exit code. |
| `givn commit -m <message> <path...>` | Create one attributed revision through the selected backend. Explicit paths are required; unsafe, absolute, or escaping selections are refused. |
| `givn completions <bash\|zsh\|fish>` | Print a shell completion script. |
| `givn test-result --total <n> --passed <n> --failed <n> --skipped <n>` | Write the four-count runner result to `GIVN_RESULT_FILE`; a helper for simple runners. |
| `givn test-result --cucumber-json <path>` | Read a Cucumber JSON report and write its reconciled scenario counts to `GIVN_RESULT_FILE`; background elements are ignored. |

Hidden sentinels: `givn missing-testrunner` (default `verify.command`) and
`givn missing-run-command` (default `run.command`) are executable hidden
commands that print setup guidance and exit non-zero. `givn missing-e2e-runner`
is the default `verify.e2e_command` comparison value: the check and archive
gates treat it as unconfigured and never execute it as a command. They are
commands or comparison values, not generated scripts.

## Agent skills and targets

Skills are the only generated invocation surface. `givn skills sync` writes
`<target>/skills/<name>/SKILL.md` for each selected target:

| Target | Directory | Invocation |
|---|---|---|
| `opencode` | `.opencode/` | native skill slash (for example `/givn-propose`) |
| `claude` | `.claude/` | native skill slash |
| `omp` | `.omp/` | `/skill:<name>` |
| `maki` | `.maki/` | explicit request or agent-selected skill; no generated command |
| `agents` | `.agents/` | neutral skill discovery by name |

The selection is stored in `skills.targets`. An absent block or an empty/unknown
list falls back to `opencode` for `givn skills sync`; `givn init` itself requires
a selection. Givn generates no command files.

Choose the entry point:

- Start with `givn-start` for new or unclassified work. It investigates and
  recommends answer only, direct work without a Givn change, `givn-ideation`,
  or `givn-propose`. It produces no artifacts.
- Run `givn new <change-id>` directly when the change's goal and scope are
  already clear.
- Start with `givn-propose` when a formal change is already authorized.
- Start with `givn-ideation` when the domain needs event storming, use cases,
  personas, stable terms, or several future changes. Handoff produces change
  seeds, each an input to `givn-propose`, not a change.

| Skill | When to use it |
| --- | --- |
| `givn-start` | Investigate a problem, question, or improvement and recommend answer only, direct work, ideation, or a formal change; creates no artifacts. |
| `givn-ideation` | Turn a vague idea into change-ready use cases through event storming, personas, and change seeds; does not start a change. |
| `givn-propose` | Create the change and write the proposal: WHAT and WHY, release note, capability routing, open questions; the served propose step continues through specs and design. |
| `givn-spec` | Write Gherkin delta features with observable behavior and no implementation detail. |
| `givn-design` | Write the technical design: technology, step locations, decisions, interaction matrix, visual contract, local runnability. |
| `givn-design-review` | Stress-test the plan through design review, apply design updates, and sign off. |
| `givn-tasks` | Break implementation into behavior batches with scenario status and commit fields; RED/GREEN/REFACTOR mechanics are served by the `steps` instruction. |
| `givn-implement` | Execute the batch loop; the served `tasks`/`steps` instructions own the mechanics. |
| `givn-steps` | Shared step-writing mechanics: bindings, reuse, empty-step ban, RED/GREEN/REFACTOR. |
| `givn-review` | Complete the coverage review, implementation evidence check, gap classification, targeted closure, and sign-off. |
| `givn-archive` | Archive a completed change through the gate hooks, candidate publication, and verification. |
| `givn-reverse-engineer` | Discover an existing capability's black-box boundary and write descriptive baseline specs. |
| `givn-characterize` | Execute the characterization loop against existing behavior, with seams and a reverse review. |
| `givn-challenge` | Evidence-first examination of a proposal, test, spec, design, code, or whole change; no lifecycle gate. Always generated as built-in core. |
| `givn-domain-modeling` | Establish one domain vocabulary and structural model; maintain `docs/glossary.md` and `docs/domain-model.md`. Generated while `domain_modeling` is enabled, independent of arc42. |
| `givn-dev-principles` | Apply the team's engineering principles while code is read or written. Always generated as built-in core. |

## Addons

Each addon declares its own default. Every addon except an Opt-in addon is
enabled by default, so a missing key in a partial `addons:` block resolves that
addon's declared default; only an explicit `false` disables a default-on addon.
`ise` is the one Opt-in addon: its declared default is `false`, and a fresh
`givn init` omits its key. `absolute_mode` is refused with a manual replacement
(`communication_policy`); `grill_me` and `grill_with_docs` are refused because
their challenge behavior is built-in core. No alias is accepted.

| Addon | Effect |
| --- | --- |
| `arc42` | Adds the `arc42-docs` artifact after `design`, gates archive on it, scaffolds missing chapters at the fixed `docs/arc42/` path, and creates a missing `docs/glossary.md`. |
| `communication_policy` | Manages the `communication-policy` fenced block in `AGENTS.md`. The dialog obligation is independent and always applies. |
| `readme` | Scaffolds an initial README when none exists and enables the deterministic README completeness check and archive gate. |
| `coverage` | Archive-level gate: runs project measurement and merge commands, validates Cobertura output, and updates managed README blocks. |
| `domain_modeling` | Generates the `givn-domain-modeling` skill and creates missing `docs/glossary.md` and `docs/domain-model.md`; does not require arc42. |
| `outline` | Enables `givn outline report` and its advisory evidence in steps and review; that guidance renders only when the addon is enabled. No gate, verdict, waiver, or stored baseline. |
| `ise` | Opt-in and independent of other addons. Serves `givn instructions ise`, adds the `Ise rebuild decision` to design guidance and the `Rebuild finding` to proposal guidance, and scaffolds `givn/ise.yaml` when it becomes effective. A rebuilding change whose served design guidance requires a fresh context records a `Rebuild execution` value of `fresh context`, or `same context` with the reason; the value is not a rebuild axis and no gate reads it. Design review reports a missing value as a finding, and review reports a `fresh context` claim without a start task as a finding. The architecture-principles guidance is built-in core behavior. |

### `givn/ise.yaml`

| Key | Shape | Meaning |
|---|---|---|
| `keep` | list of project-relative path globs | Retained Specification entries |
| `e2e` | list of project-relative path globs | End-to-end package: runner and every `@e2e` step definition; disjoint from `source` |
| `source` | list of project-relative path globs | Replaceable roots |
| `guidance` | optional mapping of advisory values | Rebuild guidance served with `givn instructions design`, `givn instructions ise`, and `givn instructions steps`; no gate reads it |

The `guidance` keys and their defaults:

| Key | Default | Supported values |
|---|---|---|
| `scope` | `component` | `component`, `system` |
| `access` | `working-tree` | `working-tree` |
| `outcome` | `adopt` | `adopt` |
| `fresh_subagent` | `false` | `true`, `false` |
| `default_rebuild` | `false` | `true`, `false` |

| Rule | Effect |
|---|---|
| Loader | Refuses an unknown, repeated, or omitted key, a non-list value, an unreadable file, or a path that leaves the project; an empty list is valid. `givn/ise.yaml` is an implicit `keep` entry. |
| Guidance resolution | An absent `guidance:` section, an absent key, and a `null` section resolve to the defaults. `design` and `ise` list the three axis values and the `Default rebuild` line; `steps` carries the fresh-subagent instruction only when `fresh_subagent` is `true` and carries no `Default rebuild` line. `default_rebuild: false` states that a new change rebuilds only when it explicitly records a rebuild decision; `true` states that a new change is expected to rebuild by default. |
| Guidance refusal | Refuses `clean-room`, `discard`, an unknown `scope` value, an unknown nested key, a non-boolean `fresh_subagent`, and a non-boolean `default_rebuild` by naming the field and the supported values. The file bytes stay unchanged and `givn lint` reports the refusal as `ise_config`. |
| Guidance serving | Appends `## Configured Ise guidance` only while `ise` is effective. A malformed file warns on stderr, and `givn instructions` appends the section with the defaults, exits 0, and writes nothing. |
| Clean precondition | `givn ise clean` refuses a configuration with no `keep:` or `e2e:` entry. A project with `ise` off never reads the file. |
| Lint | Reports three advisory findings: a declared entry missing from the tree, a `.feature` file outside the `keep:` globs, and an `e2e:` entry overlapping `source:`. A malformed or absent file is the blocking `ise_config` error instead. |
| Change checks | With `ise` effective in the change lock, `givn check tasks` and `givn check review` load the configuration and refuse an `e2e:`/`source:` overlap before a no-behavior-change result. |
| Archive | Refuses before mutation a missing or unreadable file, an `e2e:`/`source:` overlap, or a `keep:`/`e2e:` entry that the move from `givn/changes/<id>/` to `givn/archive/<id>/` would isolate. |

## Configuration authority

`givn/config.yaml` owns policy and structure:
`givn_config_version`, `artifacts:`/`apply:` graph patches, artifact `post:`
hooks, `addons:`, `skills: targets:`, `rules:`, `record.mode`, `extensions:`,
and the managed documentation scaffold. Commented lines are refreshed by
`givn upgrade`; uncommented key/value lines are user-owned and preserved.

`givn/commands.yaml` owns executable settings only: `verify`, `coverage`, and
`run`. It is parsed with a dedicated schema, not the generic manifest overlay.
Policy keys in this file, and `verify`/`coverage`/`run` in `config.yaml`, are
refused by name before any write. A malformed or unsupported YAML presentation
for an edited `skills:` or addon block is refused with manual-edit instructions
rather than rewritten unsafely.

### `givn/commands.yaml`

- `verify.command`: the Gherkin runner. The default is
  `givn missing-testrunner`.
- `verify.e2e_command`: the E2E runner. The default comparison value is
  `givn missing-e2e-runner`; an `@e2e` scenario in scope without a configured
  runner blocks `givn check tasks` and `givn archive`, while a scope with no
  `@e2e` scenario is `not_applicable`.
- `verify.features_path`: where the runner reads features (default
  `givn/specs`).
- `coverage.measure_command`, `coverage.merge_command`, `coverage.non_e2e_path`,
  `coverage.e2e_path`, and `coverage.output_path` cover the archive coverage gate.
- `run.command`, `run.product_type` (`server`/`cli`/`library`), exactly one of
  `run.port` or `run.port_env` for servers, `run.ready_path`, and
  `run.ready_timeout_s` (default 60). The block replaces whole, like `verify`.
  Validation rules R1–R10 block review and archive. `givn run` executes it.

No key is specific to the `ise` addon.

### `givn/config.yaml` keys

- `artifacts:`: patch the embedded graph. Existing ids merge field by field;
  new ids append; `remove: true` removes; `apply.requires` selects archive
  gates; `optional: true` makes an artifact skippable.
- `post:`: additive hooks per artifact. Built-ins are `lint` and `integrity`;
  arbitrary shell commands are allowed. Built-in names cannot be made
  `allow_failure`. The retired `verify` and `verify-e2e` hook names are refused
  with a migration message: `givn check tasks` and `givn archive` run
  `verify.command` and `verify.e2e_command` directly.
- `extensions:`: project additions appended to a served instruction under a
  marked `## Project extension` section. Unknown ids and malformed entries warn
  and are skipped; the built-in instruction is served alone.
- `addons:`: see the addon table.
- `skills.targets:`: persisted generated-skill destinations.
- `rules:`: the tool-integration policy: `local-only` (default) or
  `versioned`.
- `record.mode:`: `on` (default), `off`, or `full`; see the development
  record.
- `givn_config_version`: the managed scaffold version, not proof that project
  migration work is complete.

## Verification and recovery

### Testrunner protocol

A minimal `givn/commands.yaml`:

```yaml
verify:
  command: "./run-tests.sh --non-e2e"
  e2e_command: "./run-tests.sh --e2e"

# Optional: archive coverage gate.
coverage:
  measure_command: "./measure-coverage.sh"
  merge_command: "./merge-coverages.sh"
  non_e2e_path: "coverage/non-e2e-cobertura.xml"
  e2e_path: "coverage/e2e-cobertura.xml"
  output_path: "coverage/cobertura-coverage.xml"
```

The runner receives exactly two variables:

| Variable | Meaning |
|---|---|
| `GIVN_FEATURES` | Absolute path to the selected feature corpus: the change delta for `givn check tasks`, the permanent corpus for `givn archive`. |
| `GIVN_RESULT_FILE` | Absolute path the runner must create or overwrite with a fresh JSON result. Givn removes any previous file before launch. |

The result is `{"total": n, "passed": n, "failed": n, "skipped": n}`.
Unknown fields are ignored, including the `scope` field older runners wrote. A
missing, unreadable, malformed, non-reconciling (`passed + failed + skipped !=
total`), zero-scenario, failed, or skipped result blocks. Givn's own E2E package
also reads `GIVN_BIN` (the built product binary, required) and
`GIVN_READY_FIXTURE` (the built ready fixture, required by run-execution
scenarios); `./run-tests.sh --e2e` exports both. The harness reads
the package's parent directory as the project root for the read-only repository
files a scenario asserts; `GIVN_ROOT` overrides it when the package is not
inside the project it tests.

### Two test levels

`verify.command` always runs the `non_e2e` test level and must exclude `@e2e`
scenarios. `verify.e2e_command` always runs only `@e2e` scenarios. Both receive
the same `GIVN_FEATURES` path; the tag filter belongs to each command.

`givn check tasks --change <id>` reads the delta statically:

| Delta contains | Command | Result file | Missing test level |
|---|---|---|---|
| non-`@e2e` scenarios | `verify.command` | `givn/changes/<id>/verification/regular-result.json` | none |
| `@e2e` scenarios | `verify.e2e_command` | `givn/changes/<id>/verification/e2e-result.json` | none |
| no non-`@e2e` scenarios | not run | none | receipt test level `non_e2e: not_applicable` |
| no `@e2e` scenarios | not run | none | receipt test level `e2e: not_applicable` |

`givn archive --change <id>` applies the same two test levels against the merged
permanent corpus. It runs `verify.command` for the `non_e2e` test level only when
the merged corpus has a non-`@e2e` scenario, and `verify.e2e_command` only when
it has an `@e2e` scenario. The archive receipt records `non_e2e` and `e2e` under
`test_levels` and `test_level_evidence`; a test level absent from the merged
corpus is `not_applicable`.

A command that exits 0 without a valid result is not a passing test level. An
`@e2e` scenario in scope with `verify.e2e_command` still at
`givn missing-e2e-runner` is a configuration gap, not an optional skip. The
component corpus test level described below belongs only to an adopted rebuild.

### Bootstrap the project runner

During the first useful product change, adapt or create the project's
Gherkin/Cucumber runner rather than copying a generic command line. It must:

1. Execute exactly the selected feature path from `GIVN_FEATURES`.
2. Keep two commands: `verify.command` runs non-`@e2e` scenarios only (exclude
   `@e2e`); `verify.e2e_command` runs only `@e2e`. Both receive the same path.
3. Remove and write `GIVN_RESULT_FILE` on every invocation with actual scenario
   totals and outcomes. Write four counts; a `scope` field is unnecessary.
4. Exit non-zero for runner failures, including failed, undefined, pending,
   ambiguous, or skipped scenarios.
5. Be validated before behavior-batch RED/GREEN work begins. A missing binding,
   dependency, fixture, or result file is bootstrap failure, not assertion RED.

Use the project runner's own framework and scripts. Givn's own
[`run-tests.sh`](../run-tests.sh) is a tested reference adapter for this
contract, not a generic script to copy into another project. `givn test-result`
can write the required four-count result from explicit counts or a Cucumber JSON
report, but does not execute features or prove the counts. Coverage is
separate: when enabled, its commands must produce distinct non_e2e and e2e
Cobertura reports. Meaningful E2E
tests exercise the product's public boundary: a CLI process, service protocol,
or library public API, as appropriate. The archive `e2e` test level remains
mechanically not applicable when the merged corpus has no `@e2e` scenario;
bootstrap and review guidance, not a new archive gate, establish the method's
E2E expectation.

### Change verification

`givn check tasks --change <id>` detects the delta's test levels and runs each
applicable command against the delta. It writes
`givn/changes/<id>/verification/tasks-verification.json` (schema 4). The
receipt carries:
- top-level summary fields (`features_path`, `features_digest`, `command`,
  `result`, `tested_content_digest`, `content_scope: "change-proof/v1"`);
- `test_levels` with `non_e2e` and `e2e` outcomes (`passed` or
  `not_applicable`);
- `test_level_evidence` with the captured `VerificationInputs` and result
  digest for each executed test level;
- a `component` record only when an adopted rebuild requires the retained
  corpus.

Before launch the check captures the tested-content digest and each test
level's revision, feature digest, command digest, and name. After all runs it
recaptures them and requires equality; then it writes the receipt. Any launch,
result, or stability failure leaves no green receipt.

A design that names any of `Rebuild scope:`, `Rebuild access:`, or
`Rebuild outcome:` must name all three with a valid value; a typo or a missing
axis refuses the check instead of reading as no rebuild. A design that names
none of the three records no rebuild.

When the change lock has `ise` effective and the design records
`Rebuild outcome: adopt` while the configured feature corpus declares at least
one component execution unit, the check also executes the retained component
corpus into `verification/component-result.json`. The component result must
execute exactly the declared units (plain scenarios plus Scenario Outline
example rows, excluding `@e2e`) with zero failed and zero skipped; a missing or
short result refuses as `component_executed=<executed>/<declared>`. A change
with no delta records both delta test levels as `not_applicable` and only the
component record is green. `component` is never a substitute for a delta test
level.

When the change lock has `ise` effective, the check first verifies that
`givn/ise.yaml` loads and that `e2e:` is disjoint from `source:`. It runs no
separate Ise execution; the `@e2e` delta test level is the configured
`verify.e2e_command`.

A change declaring `Behavior change: none` with the specs artifact skipped and
no delta feature files reports changed-scenario verification as not applicable,
unless it is an adopted rebuild with a declared component corpus: then the
retained corpus is required and a green component record is required. The check
still verifies identity and scenario commits, and it stores applicability
without a fabricated runner result only when no component test level is
required. Contradictory declarations and a missing skip refuse.

`givn check review` runs no tests. It validates every applicable test level in
the receipt:
- `non_e2e` when the delta has a scenario not tagged `@e2e`;
- `e2e` when the delta has an `@e2e` scenario;
- each applicable test level must be `passed`, green, and bound to a current
  `test_level_evidence` entry whose revision, feature digest, command digest,
  content digest, and result-file digest match the current tree;
- `not_applicable` is accepted only when the test level has no scenario;
- when the design records `Rebuild outcome: adopt` and a component unit is
  declared, the component corpus result is present, green, counts the declared
  units, and binds the current `verify.features_path` digest. `givn archive`
  applies the same receipt rule before any mutation.

A documentation/evidence-only revision with equal tested content reuses the
proof. Schema 1 and 2 receipts keep their strict legacy rule. A schema-3 receipt
is read through its `scopes`, `scope_evidence`, and `regular` aliases and keeps
its test-level rule. A receipt without a known content scope or with an unknown
schema is refused. A failure reports every independent stale reason and routes
to `givn check tasks`. Projects migrating a 0.x runner follow [the v1.0 runner migration notes](migrations/README.md#v10-runner-migration).

### Ise rebuild commands

`givn ise clean` and `givn ise check --since <revision> [<path>...]` are the
addon's whole command surface. Both require the `ise` add-on; with it off they refuse by name
before reading the Ise configuration. Both use the selected Git or Fossil backend through one
SCM seam; no Git-only path exists. A declared `.` covers the whole project in
both commands.

| Command | Effect | Exit codes |
|---|---|---|
| `givn ise clean [<path>...] [--dry-run]` | Remove the replaceable source from the working tree. Without a path, remove every tracked file under a `source:` root that no `keep:` or `e2e:` entry covers. With paths, remove only the named files and the tracked files beneath named directories. | `0` success, `1` refusal, `2` usage |
| `givn ise check --since <revision> [<path>...]` | Compare the Specification (`keep:` + `e2e:` + `givn/ise.yaml`) from `<revision>` with the working tree, then report changes outside the rebuild scope. Without paths, the rebuild scope is the declared `source:`; with paths, it is those component paths. Read-only; runs no test command and writes no file. | `0` both frozen sets match, `1` frozen-set drift or refusal, `2` usage |

**`givn ise clean`.** The command requires a clean working tree and names every
dirty path when it is not. It reads `givn/ise.yaml` at the current revision and
refuses when the working copy is absent from that revision or differs from it;
commit the Ise configuration before cleaning. A missing or malformed working
copy refuses by path and loader reason, and a configuration with no `keep:` or
`e2e:` entry refuses before any deletion. It reads the tracked paths at the
current revision and refuses a configuration whose `e2e:` entries overlap a
`source:` entry in either direction.

Without a path, the removal set is every tracked file under a `source:` entry
that no `keep:` or `e2e:` entry covers. A `source:` entry of `.` covers every
project path; a `keep:` entry of `.` retains every project path. With paths, each value is a tracked file
or a directory: a file contributes itself, a directory contributes every tracked
file beneath it, a value that resolves to no tracked file removes nothing, and a
glob is never expanded. Several paths may be named in one invocation. The whole
named set is checked before the first deletion: a path outside every `source:`
entry, a submodule, a canonical path that is `givn/ise.yaml`, or a path matched
by a `keep:` or `e2e:` entry refuses. Empty parent directories are
pruned up to the project root.

```text
Backend: git
Base revision: 8c1f2ab7d4c0e1f2a3b4c5d6e7f8091a2b3c4d5e
Removed: 12
Kept specification: 48
Next: rebuild from the Specification, then run `givn ise check --since 8c1f2ab7d4c0e1f2a3b4c5d6e7f8091a2b3c4d5e`
```

`Base revision` is the current revision the removal set was read from.
`Kept specification` is the size of the union of the `keep:` and `e2e:` entries
and `givn/ise.yaml`. `--dry-run` prints `Would remove: <n>` instead of
`Removed: <n>` and deletes nothing. A refusal exits `1` and leaves the working
tree unchanged.

**`givn ise check --since <revision> [<path>...]`.** The command requires the base revision
to exist and loads its `givn/ise.yaml` and tracked paths. The Specification is
`keep:` + `e2e:` + `givn/ise.yaml`, and `keep:` stays the declaration for
retained files. The retained set is the `keep:` entries plus `givn/ise.yaml`;
the `e2e:` entries form the separate End-to-end set, and a path matched by both
belongs to `e2e`. The `Specification:` line combines both sets.

Each base path is compared with disk. Presence is proven with
`std::fs::symlink_metadata`, so a file deleted only on disk is `missing` even
while the Git index still lists it. Different bytes or executable bit, or a
different symlink target, is `changed`. A working-tree content path the base
revision does not list that a current `keep:` or `e2e:` entry matches is
`added`. Changes inside the declared rebuild scope are expected and produce no
line: without paths that scope is every `source:` path; with paths it is each
named path and its descendants.

```text
Specification: match
  Retained files (keep): match
  End-to-end tests (e2e): match
Changed outside scope: 0
```

A drift names its counts in the order `changed`, `missing`, `added`, with one
`- <path>` line per changed or missing path and one `+ <path>` line per added
path. Drift path lines are indented under their test level:

```text
Specification: 1 changed
  Retained files (keep): 1 changed
  - givn/specs/demo.feature
  End-to-end tests (e2e): match
Changed outside scope: 1
- README.md
```

The `Specification:` line combines the counts of both sets. The last line
reports changed, missing, and added paths outside the rebuild scope, with one
`- <path>` or `+ <path>` line per path. It is advisory: exit `0` still means
both frozen sets match even when `Changed outside scope` is non-zero. Exit `1`
means frozen-set drift, a refusal, or a read failure; `2` is a clap usage
error. The command writes no record.

The rebuild sequence, the discard duty, and the whole-checkout data-loss warning live in `givn instructions ise`. `<revision>` is the committed base the rebuild starts from.

### Archive verification and recovery

Archive publishes the merged candidate, then runs the non_e2e test level and the
e2e test level (when the merged corpus has `@e2e`) once against that candidate.
Each successful test level is persisted immediately with its inputs, command
digest, result-file digest/status, and tested revision. On resume:

- A test level whose relevant inputs and result are unchanged is reused.
- Any source, spec, helper, coverage, or runtime-settings change invalidates
  both test levels.
- A change confined to `verify.e2e_command` invalidates only the `e2e` test
  level; a change confined to `verify.command` invalidates only the `non_e2e`
  test level.
- Formatting-only settings changes preserve canonical equality.

With `ise` effective, the fresh move also refuses before any mutation when a
`keep:` or `e2e:` entry in `givn/ise.yaml` matches a content path under
`givn/changes/<id>/` and survives neither through a content path outside the
move nor through the `givn/archive/<id>/` form of the content path it matches.
The refusal names the key, the entry, the moved path, and the archived path to
declare instead; a literal entry is answered with its archived literal path and
a wildcard entry with the same pattern under `givn/archive`. An entry such as
`givn/**` that still resolves after the move is unaffected, and a project with
`ise` off reads no Ise configuration.

A failed or incomplete candidate remains in `givn/archive/<id>/` with a pending
receipt. Repair the committed state and rerun archive; the merge is idempotent
and finalized test levels are not re-run. There is no rollback or history rewrite.
Finalization writes the proven receipt only when `HEAD` is the tested revision
and every dirty path is a declared evidence path, then publishes the
evidence-only finalization revision. An already proven archive is refused.

### Upgrade recovery

`givn upgrade` requires a clean project working tree in the selected backend and captures a
checkpoint revision before writing. It stages only the calculated managed
allowlist. On failure it reports the checkpoint, completed writes, revisions
actually published, best-effort restoration, remaining partial state, and
pending work. Givn performs no reset, clean, or history rewrite and promises no
complete rollback; restore from the checkpoint manually or fix forward.

While `ise` is effective, the upgrade rewrites an existing `givn/ise.yaml` once
in two shapes. A file without a top-level `guidance:` key receives the default
`guidance:` block and its comments: the existing entries and comments stay
byte-for-byte, the block follows one blank line, the file is staged, and the
report reads `givn/ise.yaml (updated with default guidance)`. A block-style
`guidance:` block without `default_rebuild` receives the comment and
`  default_rebuild: false` immediately after the last declared `scope`,
`access`, `outcome`, or `fresh_subagent` line; every other byte stays, the file
is staged, and the report names the file as updated with default guidance. A
`guidance:` block that already declares `default_rebuild`, a flow-style
`guidance:` block, a document whose first meaningful line starts a top-level
flow mapping, an unparsable document, and a block without a locatable guidance
key stay byte-for-byte, are reported as project-owned, and are not staged.
With `ise` disabled the file is not read or written. The backfill is not gated
on a version bump: an up-to-date project performs it on its next upgrade, and a
second upgrade stages nothing.

At the 1.0 migration baseline the shipped migration catalog is empty. A pre-1.0
project gets the managed refresh only when its configuration is current-format;
retired configuration is refused with a manual-transition message. Future
migration routes are resolved by the same catalog contract and are exercised by
synthetic fixtures. See [the manual 1.0 transition](migrations/README.md).

## Generated project layout

```text
givn/
├── config.yaml                 # policy, graph, addons, targets, extensions, record mode
├── commands.yaml               # verify, coverage, run
├── ise.yaml                    # keep, e2e, and source entries (ise)
├── history/                    # ignored local runtime state: events.jsonl, pending/, reports/
├── specs/<usecase>/usecase.md  # permanent use-case contract
├── specs/<usecase>/<cap>.feature
├── specs/fragments/fragment.md # typed fragment document
├── specs/fragments/*.feature
├── changes/<id>/               # active change
│   ├── proposal.md
│   ├── config-lock.yaml        # effective add-on values for the change
│   ├── specs/<usecase>/<cap>.feature
│   ├── design.md  design-review.md  tasks.md  review.md
│   ├── arc42.md                # when arc42 is enabled
│   ├── evidence/  verification/  results/
│   └── .givn-skip
├── archive/<id>/               # archived change + verification.json + results/
├── artifacts/<id>/             # ejected templates/instructions
├── personas/<id>.md
└── ideation/<topic>/           # optional ideation state

docs/arc42/                     # fixed durable architecture path (arc42 addon)
AGENTS.md                       # user-owned except managed fenced blocks
```

The durable use-case model (identity, scoping rules, and review rejection
criteria) is documented in [use-case-model.md](use-case-model.md).

Selected targets receive:

| Target | Generated content |
|---|---|
| `.opencode/` | `skills/<name>/SKILL.md`, `plugins/givn-attribution.js`, `plugins/givn-timeline.js` |
| `.claude/` | `skills/<name>/SKILL.md`, `hooks/givn-attribution.sh`, `hooks/givn-timeline.sh`, merged `settings.local.json` |
| `.omp/` | `skills/<name>/SKILL.md`, `hooks/pre/givn-attribution.js`, `hooks/pre/givn-timeline.js` |
| `.maki/` | `skills/<name>/SKILL.md`, `lua/givn-attribution.lua`, `lua/givn-timeline.lua`, merged `plugin.toml` grants and `init.lua` fence |
| `.agents/` | `skills/<name>/SKILL.md` only; no harness runtime |

`AGENTS.md` managed blocks are `givn-project` (always) and
`communication-policy` (when that addon is enabled). The retired
`absolute-mode` block is removed during sync while surrounding content is
preserved.

### Initialization, ownership, and regeneration

`givn init` writes `givn/config.yaml`, `givn/commands.yaml`, and the `givn/`
scaffolding; initializes enabled addon-owned paths; persists selected targets;
and runs skill synchronization. The commands file is project-owned executable
configuration. Un-commented configuration values are project-owned and preserved
by upgrade; generated skills, tool integrations, and managed fenced blocks are
refreshed by `givn skills sync`.

Synchronization writes the target content in the table above, installs the
Git attribution hook where applicable, refreshes the managed `AGENTS.md`
blocks, and merges the documented Claude and Maki registration files. Generated
agent files and tool integrations are overwritten on synchronization; managed
blocks preserve surrounding user text. Custom legacy command files are preserved and reported,
not removed automatically.

The default `rules: local-only` writes ignore entries for generated agent files
and tool integrations and removes matching tracked paths from the backend index
while leaving their working files in place. Set `rules: versioned` when those
files must remain versioned. This policy covers generated skills, target
integrations, and `.githooks/commit-msg`; it does not make user-owned merged
Maki files into generated agent files. Disabling an addon removes its workflow
effect but leaves existing project files for an explicit project decision.

Recording defaults to `record.mode: on` and writes `givn/history/`. It is
ignored by default, not private: existing tracked or historical recordings are
not removed. Set `record.mode: off` to stop new recording; it does not purge
entries or uninstall reporters. The [development record](development-report.md#settings)
documents captured data, sensitivity, and retention limits.

## Contributing to Givn's own repository

The repository acceptance package, development scripts, and self-dogfood
sequence are contributor material. See [CONTRIBUTING.md](../CONTRIBUTING.md).

*[Documentation index](INDEX.md)*
