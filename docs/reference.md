# Reference

Authoritative operational reference: CLI commands, agent skills and targets,
addons, configuration authority, the runner and receipt contracts, and the
generated project layout. Workflow orientation is in [workflow.md](workflow.md);
step obligations are owned by the served instructions (`givn instructions <id>`).

## CLI commands

| Command | Purpose |
| --- | --- |
| `givn init [--force] [--no-addons] [--agents <list>] [--user-interfaces <list>]` | Scaffold `givn/{specs,changes,archive}`, write `config.yaml` and `commands.yaml`, install enabled addons, and generate skills. `--agents` accepts comma-separated `opencode\|agents\|claude\|omp\|maki\|all` (`all` selects every target). `--user-interfaces` accepts comma-separated `web\|tui\|cli\|none`, is validated before the first write, and skips the interface prompt; `web` and `tui` enable visual references and evidence, `none` disables them, and `cli` keeps transcripts; an unset flag with a blank answer leaves the declaration absent. `ise` and `kokomo` are opt-in; `--no-addons` writes explicit `false` for all nine. |
| `givn new <id> [--skip a,b]` | Create a change directory and record the effective addon values and frozen `user-interfaces` and `visual-approval` policies in `config-lock.yaml`; `--skip` writes `.givn-skip`. A refused `visual-approval` value aborts before the change directory is created. While `clean-trunk` is enabled, requires a Git or Fossil checkout on the default branch with a clean worktree and no unarchived change, creates and switches to `givn/<id>`, and refuses with names and next steps otherwise. |
| `givn instructions [<id>] [--change <id>] [--json]` | No id: project state and routing, with `next_command` and `next_skill` in JSON. With an artifact, policy, or step id: its rendered instruction. `implement` is served only while the project has `ise` enabled, the change lock does not record `ise: false`, and `default_rebuild: true`; otherwise it keeps the pre-change unknown-artifact output. A project-wide off keeps this id and every Ise function off even when the lock records true, treats `ise` as an unknown instruction id, and omits it from the known-id list; a project-on lock-false change keeps both off. A report still naming a built-in-core addon key carries a text-only 1.0 advisory. |
| `givn lint [--change <id>] [paths...] [--json]` | Static feature, use-case, and declared visual contract analysis; runs no project tests. Exit `0` clean, `1` parse, use-case, interaction, capability, Ise-config, or visual contract error, `2` `@wip`/`PENDING`, `3` duplicate title or empty feature; precedence `1 > 3 > 2 > 0`. |
| `givn check` | Prints guidance and executes nothing. |
| `givn check <artifact> [--change <id>]` | Runs the artifact's mandatory checks and configured `post` hooks. `design` validates the declared Visual Design Contract and affected-state reference steps; `tasks` runs WIP protection and change verification; `review` runs integrity including the declared visual review gate and required `Visual approval receipt` check, writes `visual-diff.md` with before/after embeds, and checks the run declaration, change-scoped lint, overlap, retirement, routing, receipt, and scenario commits. |
| `givn visual request --change <id>` | Refreshes the deterministic `visual-diff.md`, computes the version 1 visual approval digest, and writes the pending `verification/visual-approval-request.json`; refuses legacy, `none`, `cli`, and `Visual change: none` changes. |
| `givn visual approve\|reject --change <id> [--channel agent-mediated\|tty] [--note <text>]` | Validates the pending request and current digest, enforces an interactive terminal for `tty`, and writes `verification/visual-approval-receipt.json` with decision, digest, request id, timestamp, `approval_channel`, and optional note. |
| `givn coverage [PATH...] [--tags <EXPR>] [--title <TEXT>...] [--knowledge <ID>...] [--json] [--dry-run]` | Select Gherkin scenarios by path, boolean tag expression (`and`, `or`, `not`, parentheses, feature plus scenario tags), case-insensitive title substring, and repeatable `--knowledge <ID>` resolving knowledge records through the canonical relations to `@AC-*` acceptance criteria; `--knowledge` requires the kokomo addon, and an unknown record, a record with no linked acceptance criteria, or a knowledge selection matching no scenario exits non-zero naming the record or AC ID. Same-kind selectors combine with OR and different kinds with AND; at least one selector is required and zero matches exit non-zero naming the selectors. Materializes a temporary filtered feature corpus, runs `coverage.measure_command` with `GIVN_FEATURES`, `GIVN_COVERAGE_LEVELS`, and temporary report paths, parses the level-appropriate Cobertura report(s), and skips `coverage.merge_command` for a single level; `--dry-run` resolves and prints without invoking a command; `--json` prints `level`, `scenarios`, `files` (`path`, `covered`, `valid`, `covered_lines`, `line_ranges`) when measured, and a `knowledge` object (`records`, `acceptance_criteria`) only when `--knowledge` is used. Text prints `Knowledge trace: <records> -> <acceptance criteria>` before selected scenarios when knowledge selection is used, then the selected scenarios and touched files sorted by covered lines descending then path, omitting zero-hit files, with compact line ranges (`L45-62, L118-130`); archive coverage files and `README.md` are never written. |
| `givn check rules` | Reports generated agent-file cleanliness; exits non-zero while tracked or reachable-history files violate `rules:`. |
| `givn status [--change <id>] [--json]` | Filesystem-derived SCM, stage, checklist, task progress, next steps, effective user interfaces and `visual-approval` policy, the `Changed-scenario verification` block or `changed_scenario_verification` JSON object, the legacy-path rejection and any pending visual migration change, and unproven archive candidates; a named change reports its frozen policy and JSON carries `visual_approval`; computes no tests. With `kokomo` enabled, every non-archived text view adds the compact `Discovery` block and JSON adds the `discovery` object; disabled emits neither. |
| `givn readme check` | Reports placeholders, scaffold remnants, and damaged managed markers; exits non-zero while findings remain and never rewrites the README. |
| `givn spec duplicates\|tree [--format text\|json]` | Advisory permanent-spec analysis: duplicate audit, or Group/Actor/Goal and per-capability scenario/E2E inventory. |
| `givn spec find <query>` / `route [--change <id> \| --file <proposal>]` | Lexical search over permanent scenarios, or advisory capability-routing candidates; the recorded routing decision stays authoritative. |
| `givn history [--change <id> \| --topic <id>] [--json]` | Read the local development record; reading never appends. |
| `givn history ingest [--with-full-content]` | The one agent intake: one JSON payload on stdin with per-event validation; exit `2` when stdin is not readable JSON. |
| `givn history harness-hook --harness claude` | Map one process-per-hook Claude payload into record entries. |
| `givn history settings [--json]` | Report `record.mode` and its source without recording. |
| `givn timeline [--change <id> \| --topic <id>] [--out <path>]` | Render one self-contained HTML file; default `givn/history/reports/<id>.html`. Opens and records nothing. |
| `givn archive --change <id> [--verbose]` | Publish and verify a completed change forward-only on Git or Fossil; add-on drift from the change lock blocks it. While `clean-trunk` is enabled, archive runs only on the change branch `givn/<id>` and refuses before mutation on the default branch or another branch. A declared visual change passes the visual review gate and any required `Visual approval receipt` on fresh archive and resume, promotes evidence to canonical screen references (including an adopted ISE rebuild while leaving a discarded rebuild unchanged), and removes listed canonical references. While the `kokomo` addon is enabled, a fresh archive runs the knowledge check before mutation and every resume runs it against the merged permanent corpus; the check never scans `givn/archive/`. |
| `givn ise clean [<path>...] [--dry-run]` | Remove replaceable source not covered by `keep:` or `e2e:`; named paths remove one Component. Exit `0` success, `1` refusal, `2` usage. Unrecognized while the project disables `ise`. |
| `givn ise check --since <revision> [<path>...]` | Read-only frozen-Specification comparison; exits `0` only when both frozen sets match. Unrecognized while the project disables `ise`. |
| `givn eject <target> [--force]` | Materialize an embedded facet for editing, for example `design:template` or `manifest`. |
| `givn addons list` / `enable <name>` / `disable <name>` | Show effective state and toggle one addon. Mutation is refused while a change is locked; the operator path is `--operator --reason "<reason>"` on a terminal. |
| `givn kokomo check [--json]` | Validate `knowledge/` frontmatter against the embedded schema (required fields, allowed fields, enums), IDs, filename slugs, collection folders (including `acceptance-criteria`, `epics`, `stories`, and `milestones`; no `definitions` and no `usecases` collection), relation targets (including `ContextInterface.relationship`, `Command/Policy/Event.process`, `Rule.constrains` with Policy, `Feedback.targets` limited to Kokomo and shared domain records, and `Term.see_also` limited to `Term`), canonical relation direction, ownership (`Term` and `Persona` are shared; `Change` and `Feedback` are Givn-owned) and link direction, required confidence and description, placeholder descriptions, typed wikilink-list relations (Evidence `supports`, Event `data`/`next` with `Term`-only `data`, Policy `trigger`/`result`, Process `trigger`, Story `processes`/`rules`), forbidden path and reverse fields, Story body hygiene (no wikilinks, no copied foreign text), Story planning consistency for `reviewed`/`approved` stories (rule equality and process inclusion), embedded schema/convention/template drift, Kokomo-suite and configured agent-target skill-copy drift, arc42 chapter-03 bounded-context references when the chapter has a `Bounded contexts` section and both `kokomo` and `arc42` are enabled, use-case contract consistency with Givn contracts and feature tags (including active change deltas and conflicts between multiple active changes), `@AC-*` tag resolution and change-scoped AcceptanceCriterion coverage, stable unique `change_id` values without requiring active or archive directories, and (when `vaultdb` is on PATH) the vaultdb schema and unresolved links. It also validates planning fields (`Process.backbone_order`/`Process.backbone_role`, `Story.order`/`Story.depends_on`, `Decision.affects`), rejects any `kokomo/state` path, gates `Change.implements` on approved Stories with approved AcceptanceCriteria and non-draft/non-deprecated upstream records, rejects reviewed/approved references to deprecated records and duplicate `Story.order` per milestone, and detects `Story.depends_on` cycles. `givn check <artifact>` and `givn archive` run the same check while the `kokomo` addon is enabled; `givn archive` checks the active delta before mutation and the merged permanent corpus after the merge, never scanning `givn/archive/`. Exits non-zero on findings. |
| `givn kokomo status [--json]` | Reports derived discovery progress for steps 3 through 8: step statuses, next step, next story, ready stories, open questions, open feedback, and draft records; `--json` prints the same state. The `kokomo` command is absent from the command tree while the `kokomo` addon is disabled, so `givn kokomo check`, `givn kokomo status`, and `givn kokomo --help` fail as an unrecognized subcommand; the library guard refuses with stderr `kokomo addon is disabled`. `givn kokomo sync` is not a subcommand and is refused while the addon is enabled. |
| `givn skills sync` / `targets add <agent[,agent...]>` | Regenerate skills, reporters, managed `AGENTS.md` blocks, and ignore state; `targets add` edits only `skills.targets`, then syncs. |
| `givn upgrade` | Refresh the managed config scaffold and generated guidance in a clean tree, preserving user values and refusing retired keys or misplaced executable settings. |
| `givn outline report [--json] [--out <path>] [--path <dir>...]` | Advisory structure report for Rust, Python, Java, TypeScript, and JavaScript; schema 5, and metrics never change the exit code. |
| `givn run [--port <n>] [--print]` | Start the declared product; `--print` emits one sh-eval-able start line. Exit `0` clean/library, `1` preflight finding, `2` readiness timeout, `130` SIGINT, `143` SIGTERM, otherwise the child's code. |
| `givn commit -m <message> <path...>` | Create one attributed revision through the selected backend; explicit paths are required. |
| `givn completions <bash\|zsh\|fish>` | Print a shell completion script. |
| `givn test-result (--total <n> --passed <n> --failed <n> --skipped <n> \| --cucumber-json <path>)` | Write a four-count result to `GIVN_RESULT_FILE` from explicit counts or a Cucumber JSON report; background elements are ignored. |

`givn missing-testrunner` (default `verify.command`) and
`givn missing-run-command` (default `run.command`) are hidden commands that
print setup guidance and exit non-zero. `givn missing-e2e-runner` is the default
`verify.e2e_command` comparison value: gates treat it as unconfigured and never
execute it. These are commands or comparison values, not generated scripts.

Before dispatch, `givn` compares the project's `givn_config_version` with the
installed release. Matching versions run normally. An older configuration or
missing/unreadable marker refuses every project command except `givn upgrade`,
which is allowed to advance the marker. A newer configuration refuses every
command including `givn upgrade`. Help, version, shell completions, and hidden
attribution helpers remain available. A refusal exits non-zero, names both
versions, and changes no project file or development record.

## Agent skills and targets

Skills are the only generated invocation surface. `givn skills sync` writes
`<target>/skills/<name>/SKILL.md`:

| Target | Directory | Invocation |
|---|---|---|
| `opencode` | `.opencode/` | native skill slash (for example `/givn-propose`) |
| `claude` | `.claude/` | native skill slash |
| `omp` | `.omp/` | `/skill:<name>` |
| `maki` | `.maki/` | explicit request or agent-selected skill |
| `agents` | `.agents/` | neutral skill discovery by name |

The selection is stored in `skills.targets`. An absent, empty, or unknown list falls back to `opencode` for `givn skills sync`; `givn init` requires a selection. Givn generates no command files.

Entry points: `givn-start` for new or unclassified work, `givn new <id>` when
goal and scope are clear, `givn-propose` when a change is authorized, and
`givn-ideation` for durable domain work. Ideation handoff produces change seeds,
inputs to `givn-propose`.

| Skill | When to use it |
| --- | --- |
| `givn-start` | Investigate a problem and recommend answer only, direct work, ideation, or a formal change; creates no artifacts. |
| `givn-ideation` | Turn a vague idea into change-ready use cases through event storming, personas, and change seeds. |
| `givn-propose` | Create the change and write the proposal: WHAT and WHY, release note, capability routing, open questions. |
| `givn-spec` | Write Gherkin delta features with observable behavior and no implementation detail. |
| `givn-design` | Write the technical design: technology, step locations, decisions, interaction matrix, visual contract, local runnability. |
| `givn-design-review` | Stress-test the plan and sign off. |
| `givn-tasks` | Break implementation into behavior batches with evidence and commit fields. |
| `givn-implement` | Execute the batch loop. |
| `givn-steps` | Bindings, reuse, empty-step ban, RED/GREEN/REFACTOR. |
| `givn-review` | Coverage review, implementation evidence, gap classification, and sign-off. |
| `givn-archive` | Archive through gate hooks, candidate publication, and verification. |
| `givn-reverse-engineer` | Discover a capability's black-box boundary and write descriptive baseline specs. |
| `givn-characterize` | Characterize existing behavior with boundary probes and a reverse review. |
| `givn-challenge` | Evidence-first examination of any artifact or whole change; no lifecycle gate. |
| `givn-domain-modeling` | Maintain one vocabulary and structural model; in knowledge-base mode in `knowledge/`, otherwise in `docs/glossary.md` and `docs/domain-model.md`. |
| `givn-kokomo` | Query and maintain the shared Kokomo/Givn knowledge base under `knowledge/` through vaultdb. |
| Kokomo discovery skills | `process-modelling`, `ubiquitous-language`, `context-mapping`, `feature-map`, `feature-story` from `kokomo/skills/`; installed when the `kokomo` addon is enabled. |

## Addons

Each addon declares its own default. Every addon except an Opt-in addon is
enabled by default; a missing key resolves that declared default, and only an
explicit `false` disables a default-on addon. `ise` and `kokomo` are the two Opt-in addons; `clean-trunk` is default enabled in 1.2.0.
`absolute_mode` is refused with a manual replacement (`communication_policy`);
`grill_me` and `grill_with_docs` are refused because challenge behavior is
built-in core, and `knowledge` is refused as a retired addon key naming
`kokomo` as its manual replacement. No alias is accepted.

`clean-trunk` is the default branch-discipline addon. It keeps the default
branch free of unarchived changes: `givn new` refuses on another branch, the
default branch with an active change or unproven archive candidate, a dirty
checkout, or an existing `givn/<slug>` branch, then creates `givn/<slug>`;
`givn archive` runs only on `givn/<slug>`. Archive on the change branch, rebase
on the default branch, and fast-forward merge the archived result. This keeps
the permanent specification corpus tested and measured together, because an
unarchived change can conflict with permanent specs that rely on
implemented-but-not-archived behavior.

| Addon | Effect |
| --- | --- |
| `arc42` | Adds the `arc42-docs` artifact after `design`, gates archive on it, scaffolds `docs/arc42/`, and creates a missing `docs/glossary.md`. |
| `communication_policy` | Manages the `communication-policy` fenced block in `AGENTS.md`; the dialog obligation always applies. |
| `readme` | Scaffolds a README when none exists and enables the completeness check and archive gate. |
| `coverage` | Archive gate: runs measurement and merge commands, validates Cobertura output, and updates managed README blocks. |
| `domain_modeling` | Generates `givn-domain-modeling` and creates missing `docs/glossary.md` and `docs/domain-model.md`; independent of arc42. |
| `outline` | Enables `givn outline report` and advisory evidence in steps and review; no gate, verdict, or stored baseline. |
| `clean-trunk` | Default enabled in 1.2.0 and materializes nothing. Helps keep the default branch clean by refusing a new change while an unarchived change is present. Start each change on its own branch (`givn new` creates `givn/<slug>` from a clean default branch: `main`/`master` for Git, `trunk` for Fossil), archive on that branch, then rebase on the default branch and fast-forward merge. This keeps the permanent specification corpus tested and measured together: unarchived changes can conflict with permanent specs that rely on implemented-but-not-archived behavior. `givn archive` refuses the default branch or another branch before mutation. Disabled, new-change and archive behavior are unchanged. |
| `ise` | Opt-in and independent. Serves `givn instructions ise`, scaffolds `givn/ise.yaml` when effective, and adds the enforced `Rebuild decision` only when the project is on, the change lock is not false, and `default_rebuild: true`. A rebuilding change records `Rebuild execution` (`fresh context`, or `same context` with a reason); design review and review report a missing or unsupported value. With the project off, every Ise function and the `ise` command and instruction are absent; with the lock false the new function and output stay unchanged while the project remains on. With `default_rebuild` false or absent the source-maintenance guidance is served without the enforced decision. A project-wide off keeps every Ise function off even when the change lock records true. |
| `kokomo` | Opt-in integration of Kokomo discovery and Givn through a shared vaultdb vault at `knowledge/`, serves `givn instructions kokomo`, installs `givn-kokomo`, scaffolds `kokomo/` and `knowledge/`, and copies Kokomo discovery skills. `givn kokomo check` validates the vault and `givn kokomo status [--json]` reports discovery progress from the vault; both are absent from the command tree while the addon is disabled, and `givn kokomo sync` is not a subcommand. `givn new` validates the vault before creating a change directory, and no `kokomo/state` directory is created; a leftover path fails the vault check. `givn skills sync` refreshes the schema, conventions, templates (creating a missing `.templates` directory), Kokomo suite, and configured agent-target copies, and removes the retired `givn-knowledge` skill from every selected target. `givn-ideation` is not offered while active. |

The checked-in `knowledge/` vault in the Givn repository is a minimal demo
fixture. It keeps the domain records, one demo Evidence record, and the
`CHG-001` Change index record for this repository's knowledge-model change;
there is no `usecases/` collection, and the `feedback/` directory is empty.

### `givn/ise.yaml`

| Key | Shape | Meaning |
|---|---|---|
| `keep` | list of project-relative globs | Retained Specification entries |
| `e2e` | list of project-relative globs | Runner and every `@e2e` step definition; disjoint from `source` |
| `source` | list of project-relative globs | Replaceable roots; keep them current as the project layout changes. An empty or stale list is not a skip reason. |
| `guidance` | optional mapping | Advisory `scope`/`access`/`outcome`; `fresh_subagent` and `default_rebuild` are project settings. `default_rebuild: true` activates the enforced `Rebuild decision` gate while `ise` is effective; it is not a per-change skip switch. |

| Guidance key | Default | Supported values |
|---|---|---|
| `scope` | `component` | `component`, `system` |
| `access` | `working-tree` | `working-tree` |
| `outcome` | `adopt` | `adopt` |
| `fresh_subagent` | `false` | `true`, `false` |
| `default_rebuild` | `false` | `true`, `false` |

| Rule | Effect |
|---|---|
| Loader | Refuses an unknown, repeated, or omitted key, a non-list value, an unreadable file, or a path that leaves the project; an empty list is valid. `givn/ise.yaml` is an implicit `keep` entry. |
| Scaffold | The first effective enable and a managed upgrade that find `ise` effective without the file write `keep:` with the durable Specification paths that already exist (specifications, personas, domain documents, commands, configuration, reference, architecture constraints and context, design system). Absent, generated, and historical paths are not named; `e2e:` and `source:` stay empty. An existing file is preserved byte for byte. |
| Guidance resolution | An absent section, absent key, or `null` resolves to defaults. `design` and `ise` list the three axes, the `Fresh subagent default` line, and the `Default rebuild` line; `steps` keeps the fresh-subagent default and override rule without the axes. When the project is on, the change lock is not false, and `default_rebuild: true` is active, `design`, `design-review`, `tasks`, `implement`, and `review` also carry the enforced `Rebuild decision` fields; when inactive they serve their current text. With the project off or the lock false no Ise file is read for the new section. An explicit human request overrides the fresh-context default without editing the file. |
| Guidance refusal | Refuses `clean-room`, `discard`, unknown values, unknown nested keys, and non-boolean `fresh_subagent`/`default_rebuild` by naming the field. Bytes stay unchanged; `givn lint` reports `ise_config`. |
| Guidance serving | Appends `## Configured Ise guidance` only while `ise` is effective. The enforced section is appended only when the resolved `default_rebuild` is true; it is the only place the appended enforced prose is served. The `ise`, `design`, and `design-review` instructions carry the source-maintenance rule whenever `ise` is effective, independent of `default_rebuild`; the other instruction assets keep their active and inactive branches. With `ise` off no Ise file is read, and with a missing, invalid, false, or absent setting the current text plus the source-maintenance rule is served. A malformed file on the existing serving path warns and serves defaults with exit `0`. |
| Clean precondition | `givn ise clean` refuses a configuration with no `keep:` or `e2e:` entry. A project with `ise` off never reads the file. |
| Lint | Reports three advisory findings: a declared entry missing from the tree, a `.feature` outside `keep:`, and an `e2e:`/`source:` overlap. A malformed or absent file is the blocking `ise_config` error. |
| Change checks | The `check tasks`/`check review` preflight refuses an `e2e:`/`source:` overlap before a no-behavior-change result; a project-wide off wins over the change lock, so a lock-true change reads no Ise file. Its empty-`source:` refusal names that an empty or stale `source` is not a skip reason and that `default_rebuild` is a project setting. The new `Rebuild decision` gate runs only when the project is on, the change lock is not false, and `default_rebuild: true`; with the project off or the lock false no Ise file is read for the new gate, and with an inactive setting the existing errors and results are unchanged. |
| Archive | Refuses a missing or unreadable file, an `e2e:`/`source:` overlap, or a `keep:`/`e2e:` entry the move to `givn/archive/<id>/` would isolate. |

## Configuration authority

`givn/config.yaml` owns policy and structure: `givn_config_version`, graph
patches, artifact `post:` hooks, `addons:`, `skills: targets:`, `rules:`,
`record.mode`, `extensions:`, `user-interfaces:`, `visual-approval:`, and the
managed documentation scaffold. Commented lines are refreshed by `givn upgrade`;
uncommented keys are
user-owned.

`givn/commands.yaml` owns executable settings only: `verify`, `coverage`, and
`run`. It is parsed with a dedicated schema. Policy keys in this file, and
executable settings in `config.yaml`, are refused by name before any write. A
malformed or unsupported YAML shape for an edited `skills:` or addon block is
refused with manual-edit instructions.

### `givn/commands.yaml`

- `verify.command`: the Gherkin runner; default `givn missing-testrunner`.
- `verify.e2e_command`: the E2E runner; default `givn missing-e2e-runner`. An
  `@e2e` scenario in scope without a configured runner blocks `check tasks` and
  `archive`; a scope with no `@e2e` scenario is `not_applicable`.
- `verify.features_path`: where the runner reads features; default `givn/specs`.
- `coverage.measure_command`, `coverage.merge_command`,
  `coverage.non_e2e_path`, `coverage.e2e_path`, and `coverage.output_path`:
  the archive coverage gate.
- `run.command`, `run.product_type` (`server`/`cli`/`library`), exactly one of
  `run.port` or `run.port_env` for servers, `run.ready_path`, and
  `run.ready_timeout_s` (default 60). The block replaces whole. Validation
  refuses an unset command or type, a no-op command, a server without
  `ready_path` or a port source, server-only fields on a CLI or library, a zero
  timeout, and a relative ready path. `givn run` executes the block.

### `givn/config.yaml` keys

- `artifacts:`: patch the embedded graph. Existing ids merge field by field;
  new ids append; `remove: true` removes; `apply.requires` selects archive
  gates; `optional: true` makes an artifact skippable.
- `post:`: additive hooks per artifact. Built-ins are `lint` and `integrity`;
  arbitrary shell commands are allowed, but built-in names cannot be made
  `allow_failure`. The retired `verify` and `verify-e2e` hook names are refused
  with a migration message.
- `extensions:`: project additions appended to a served instruction under
  `## Project extension`. Unknown ids and malformed entries warn and are
  skipped.
- `addons:`: see the addon table.
- `skills.targets:`: persisted generated-skill destinations.
- `rules:`: `local-only` (default) or `versioned`.
- `record.mode:`: `on` (default), `off`, or `full`.
- `user-interfaces:`: top-level scalar or list of `web`, `tui`, `cli`, `none`.
  `web` and `tui` enable the visual reference and evidence feature: the durable
  `docs/design/` contract, explicit `record visual reference` steps, change
  evidence, `visual-diff.md`, and the visual gates. `none` disables the
  feature completely, with no tokens, screen descriptions, screenshots, visual
  evidence, or visual gates (for libraries, APIs, and machine-only tools);
  `cli` keeps the transcript contract without screenshots. `none` cannot be
  combined with another value; empty, duplicate, and unknown declarations and
  the bare `interfaces` key are refused by name without rewriting the file. In
  Givn 1.1.0 an absent key is the rejected legacy visual path: visual gates
  and checks refuse with the shared missing-declaration message, `givn status`
  reports the rejection, and `givn upgrade` prepares the normal visual
  migration change for a project below `1.1.0`. The declaration is frozen in
  `config-lock.yaml` as `user-interfaces`; a lock without the key follows the
  current project declaration.
- `visual-approval:`: top-level scalar `required` or `optional`; an absent key
  resolves `optional`. The default `optional` policy keeps visual evidence
  capture and review active, including the generated `visual-diff.md`,
  `VISUAL-REVIEW: PASS`, and a confirmed Persona, but requires no human
  approval receipt. `required` opts into the `givn visual request`,
  `givn visual approve`, and `givn visual reject` receipt gate for declared
  visual changes and adopted ISE rebuilds. An invalid scalar, empty value,
  null, list, or object is refused by name without rewriting the file. The key
  belongs only to `givn/config.yaml`: `givn/commands.yaml` refuses it as a
  misplaced policy key and the strict `givn/ise.yaml` loader refuses it as
  unknown. The resolved value is frozen in `config-lock.yaml` as
  `visual-approval` when a change starts, so a mid-change edit applies to later
  changes only; a lock without the field resolves `optional`. `givn status`
  reports the effective policy for the project and the frozen policy for a
  named change. The policy and generic approval mechanism are core visual
  contract and work without the `ise` addon.
- `givn_config_version`: the managed scaffold version, not proof that project
  migration work is complete. Project commands require it to match the
  installed Givn release; an older or unreadable marker allows only
  `givn upgrade`, and a newer configuration refuses every command.

`config-lock.yaml` records effective add-on values, the frozen `user-interfaces`
declaration, the frozen `visual-approval` policy, and operator overrides.
Review and archive fail on add-on drift; a `user-interfaces` or `visual-approval`
change is not add-on drift and applies to later changes only.

## Visual interface contract

Visual references and visual evidence are a project-level feature enabled or
disabled by `user-interfaces` in `givn/config.yaml`. `web` and `tui` enable the
feature; `none` disables it completely, with no tokens, screen descriptions,
screenshots, visual evidence, or visual gates; `cli` keeps the terminal
transcript contract; hybrids enable each selected interface. The declaration
is required in Givn 1.1.0 and frozen in each change's `config-lock.yaml`.

With `web` or `tui` enabled, visual evidence is produced and checked in review
by default. Human approval is opt-in: `visual-approval` defaults to `optional`,
so review checks evidence, `visual-diff.md`, the verdict, and Personas without
a human approval receipt. Set `visual-approval: required` to add the
request/approve/reject receipt gate described below.

A declared `web` or `tui` project carries exactly three durable artifacts under
`docs/design/`:

| Artifact | Shape |
|---|---|
| `docs/design/tokens.json` | Colors, spacing, typography, motion with `reduced_motion`, contrast pairs, and declared `screen_capture_sizes`: web viewport pixel strings and TUI `{ "cells": "<cols>x<rows>", "pixels": "<width>x<height>" }` entries |
| `docs/design/design-system.md` | Non-empty global design rules |
| `docs/design/screens/<screen>.md` | Required sections `Hierarchy`, `Layout`, `Overlays`, `Focus and keymap`, `Motion`, `References`, embedding its canonical screen references with a short visible description on each reference line |

Canonical screen references are PNG images at
`docs/design/screens/<screen>/<screen-capture-size>--<state>.png` for every
declared interface; SVG references are refused, and served visual guidance and
ejected templates prescribe `.png` only. The path key is the declared viewport
pixel size for web and the declared terminal cell grid for tui (`80x24`,
`120x40`). A TUI token entry pairs `cells` with `pixels`, for example
`{ "cells": "80x24", "pixels": "800x480" }`; the PNG image dimensions must
equal the declared `pixels` (`800x480`), not the cell count (`80x24`). Web
references and tokens use viewport pixel dimensions such as `360x780` and
`1920x1080`. References are embedded by their owning screen description, and
each reference line carries a short visible description of the depicted screen
state outside the image syntax, for example
`- Setup screen: ![inbox setup 80x24](inbox/80x24--setup.png)`; a line with
only the image and optional list or heading markers is refused. An
`@e2e` scenario records a visible state with the explicit step
`Then record visual reference "<canonical path>"`; change evidence lives at
`evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png` and the
canonical path is never written by the step.

| Surface | Declared visual behavior |
|---|---|
| `givn lint` | Validates tokens, screen descriptions, embedded and canonical references, reference descriptions, orphans, extra files, and removed references; refuses an undeclared legacy project with the shared missing-declaration message; change-scoped lint also validates reference-step syntax, duplicates, and `@e2e` membership. |
| `givn check design --change <id>` | Refuses a missing Visual Design Contract, `Interface: none`, an undeclared interface, a missing `Screens:` line, an incomplete first-change structure, missing affected-state or screen-capture-size reference steps, `Visual change: none` without a reason, and `Visual change: none` on an ISE rebuild; refuses an undeclared legacy project; validates the durable contract and Ise `keep:` retention. |
| `givn check review --change <id>` | Validates evidence completeness for every affected state and size, PNG headers and pixel dimensions against the declared pixel size (viewport pixels for web, mapped `pixels` for TUI `cells`), `VISUAL-REVIEW: PASS`, the confirmed Persona disposition, removed references, rebuild completeness, and, when the frozen `visual-approval` policy is `required` for a declared `web`/`tui` change or adopted ISE rebuild, an approved `Visual approval receipt` matching the version 1 digest; writes `givn/changes/<id>/visual-diff.md` fresh on every run with before/after screenshot embeds. |
| `givn archive --change <id>` | Runs the visual review gate and required approval gate before mutation on fresh archive and resume, refuses an undeclared legacy project before mutation, promotes evidence to canonical references, replaces changed canonical files, removes listed canonical references, and refuses orphans. An adopted ISE rebuild promotes its fresh rebuild evidence; a discarded ISE rebuild leaves canonical references unchanged and may proceed with the visual diff report. Declared `none` projects archive without promotion; historical legacy archives stay readable. |
| `givn visual request --change <id>` | Refreshes `visual-diff.md`, writes a pending `Visual approval request` under `verification/` with request id and version 1 digest, and refuses a legacy, `none`, `cli`, or `Visual change: none` change. |
| `givn visual approve\|reject --change <id>` | Records an approved or rejected `Visual approval receipt` bound to the pending request id and digest; `approval_channel` defaults to `agent-mediated` and `tty` requires an interactive terminal. A missing or stale request refuses and writes no receipt. |
| `givn upgrade` | On the migration-free managed upgrade path, a configuration version below `1.1.0` prepares `migrate-visual-contract-1-1-0` with `visual-migration.yaml`, an honest proposal, and `config-lock.yaml` in a separate commit and prints the strong action-required hint; release pending `migration.yaml` detection and catalog routes keep precedence; existing changes are preserved byte-for-byte; declared `web`/`tui` visual files stay byte-identical and missing `docs/design/**` retention or artifacts are advisory only. |
| Rebuild | A rebuild on a declared `web` or `tui` project re-records every canonical screen reference from the retained `@e2e` suite even with `Behavior change: none`; canonical references stay frozen during comparison; missing, extra, or dimension-invalid evidence refuses; a byte difference requires a `Rebuild finding:` outcome in `review.md` before any fix. On archive of an adopted rebuild, the approved fresh evidence is promoted to the new canonical references; a discarded rebuild leaves them unchanged. |

The undeclared legacy visual path is rejected in Givn 1.1.0. The declared
`cli` contract keeps the `evidence/visual/<scenario-slug>/transcript.txt`
terminal transcript layout; an undeclared project's old browser evidence
layout is historical only and is never accepted or imported.

### Visual approval

Approval is harness-neutral and agent-mediated. It is opt-in through
`visual-approval: required`; the default `optional` policy keeps visual
evidence and `visual-diff.md` review active without a human receipt. Request
and receipt files live under the change verification directory so writing them
never invalidates change verification:

```json
{
  "schema": 1,
  "change": "reader-change",
  "request_id": "va-0123456789abcdef",
  "status": "pending",
  "digest_version": 1,
  "digest_algorithm": "sha256",
  "digest": "<64 lowercase hex>",
  "requested_at": 1767225600
}
```

```json
{
  "schema": 1,
  "change": "reader-change",
  "decision": "approved",
  "digest_version": 1,
  "digest_algorithm": "sha256",
  "digest": "<64 lowercase hex>",
  "request_id": "va-0123456789abcdef",
  "timestamp": 1767225660,
  "approval_channel": "agent-mediated",
  "note": "optional"
}
```

Version 1 is SHA-256 over a canonical length-delimited stream with a version
prefix covering deterministic `visual-diff.md`, `docs/design/design-system.md`,
and sorted `docs/design/screens/**/*.md` path-and-content records. It excludes
screenshot binaries, `docs/design/tokens.json`, production source, tests,
`review.md`, `design.md`, verification files, and commit hashes, so an in-place
screenshot pixel change with unchanged visual Markdown does not invalidate a
version 1 receipt.

| Subject | Valid when | Refused when |
|---|---|---|
| `Visual approval request` | Parses, schema `1`, change matches, digest version `1`, algorithm `sha256`, and recomputed digest equals `digest` | Missing, malformed, change or version mismatch, unsupported algorithm, or recomputed digest differs (`stale`) |
| `Visual approval receipt` | Parses, schema `1`, change matches, decision `approved`, digest version `1`, algorithm `sha256`, accepted channel, request id and timestamp present, and recomputed digest equals `digest` | Missing, malformed, decision `rejected`, change or version mismatch, unsupported algorithm or channel, missing request id or timestamp, or recomputed digest differs (`stale`) |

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

The verify runners receive:

| Variable | Meaning |
|---|---|
| `GIVN_FEATURES` | Absolute path to the selected corpus: the change delta for `check tasks`, the merged corpus for `archive`. |
| `GIVN_RESULT_FILE` | Absolute path the runner creates or overwrites with a fresh JSON result. Givn removes any previous file before launch. |

The archive coverage gate passes `givn/specs` as a relative path and adds these
project-relative paths (no `..` allowed). `givn coverage` passes a temporary
filtered corpus and temporary report paths as absolute paths and adds
`GIVN_COVERAGE_LEVELS`:

| Variable | Meaning |
|---|---|
| `GIVN_COVERAGE_NON_E2E_PATH` | Non-E2E Cobertura report. |
| `GIVN_COVERAGE_E2E_PATH` | E2E Cobertura report. |
| `GIVN_COVERAGE_OUTPUT_PATH` | Merged Cobertura report. |
| `GIVN_COVERAGE_LEVELS` | `givn coverage` level: `non-e2e`, `e2e`, or `both`. A single level parses that report and skips `coverage.merge_command`; `both` parses both and runs the merge command. The repository coverage script defaults an absent value to `both`; the archive gate does not pass the variable. |

`givn coverage` selection rules: paths or directories (default `verify.features_path`), `--tags` boolean expression (`and`, `or`, `not`, parentheses, `@tag`; a feature tag applies to every scenario), repeatable case-insensitive `--title` substring, and repeatable `--knowledge <ID>`. `--knowledge` requires the kokomo addon before touching `knowledge/` and resolves each requested record's frontmatter through the canonical relations (acceptance criterion to itself; story through `story`; epic and milestone through the story link; rule through `verifies`; command, policy, read model, and context interface through `uses`; aggregate through rules that `constrains` it; process through story `processes` and command or policy `process`; change through `implements`; subdomain through its bounded contexts; bounded context through linked epics, rules, aggregates, processes, read models, and context interfaces) to sorted unique `AC-*` IDs; record types outside that table resolve to no criteria. A scenario matches a knowledge selector when one inherited tag equals a resolved `@AC-*` ID, and knowledge IDs combine with OR. Same-kind selectors combine with OR, different kinds with AND, and at least one selector is required; zero matches exit non-zero naming the selectors (and the requested records and resolved AC IDs for knowledge selection), and `@givn.removed` records are excluded. An unknown record, a record resolving to no acceptance criteria, or a disabled kokomo addon exits non-zero naming the record or addon and invokes no coverage command. The detected level is `non-e2e`, `e2e`, or `both`. The temporary corpus preserves feature tags, header, description, `Background:`, and matched `Scenario`/`Scenario Outline` blocks with `Examples`, docstrings, and data tables. Text output prints `Knowledge trace: <records> -> <acceptance criteria>` before the selected scenarios when knowledge selection is used, then the selected scenarios and the touched files sorted by covered lines descending then path with `covered/valid` counts and compact line ranges; files with zero covered lines are omitted. JSON output carries `level`, `scenarios` (`feature`, `title`, `level`), `files` (`path`, `covered`, `valid`, `covered_lines`, `line_ranges`), and a `knowledge` object (`records`, `acceptance_criteria`) only when `--knowledge` is used; `files` is omitted for `--dry-run`.

The result is `{"total": n, "passed": n, "failed": n, "skipped": n}`. Unknown
fields are ignored, including the retired `scope`. A missing, unreadable, malformed, non-reconciling (`passed + failed + skipped != total`), zero-scenario, failed, or skipped result blocks. The repository's own E2E package and its extra variables are documented in [CONTRIBUTING.md](../CONTRIBUTING.md).

### Two test levels

`verify.command` runs `non_e2e` and must exclude `@e2e`; `verify.e2e_command`
runs only `@e2e`. Both receive the same `GIVN_FEATURES`; each command owns its
tag filter.

`givn check tasks --change <id>` detects the delta's levels:

| Delta contains | Command | Result file |
|---|---|---|
| non-`@e2e` scenarios | `verify.command` | `verification/regular-result.json` |
| `@e2e` scenarios | `verify.e2e_command` | `verification/e2e-result.json` |
| no scenario for a level | not run | receipt level `not_applicable` |

`givn archive` applies the same levels to the merged corpus and records `test_levels` and `test_level_evidence`; an absent level is `not_applicable`.

A command that exits 0 without a valid result is not a passing level; an `@e2e`
scenario in scope with `verify.e2e_command` still at `givn missing-e2e-runner`
is a configuration gap, not an optional skip.

### Changed-scenario verification in status

`givn status` reports the change verification receipt as a labeled block in
detail text output and as a structured `changed_scenario_verification` object
in JSON output:

```text
Changed-scenario verification:
  Receipt:     valid for the current inputs (127 scenarios at 40fdc0d8)
  Required by: givn check review, givn archive
```

| Receipt | Meaning |
|---|---|
| `not created yet (first required in tasks)` | No receipt exists and the `tasks` artifact is not complete yet |
| `missing` | A required receipt is absent after `tasks`; the block names the rerun command |
| `cannot be read` | The receipt file cannot be parsed; `Detail:` carries the error; JSON state `unreadable` |
| `cannot be checked` | The receipt cannot be evaluated because the project root or SCM backend is unavailable; JSON state `unavailable` |
| `valid for the current inputs` | A green receipt matches current features, command, tested content, and revision; JSON state `valid` |
| `valid, only documentation changed since the test` | A green receipt is reusable across documentation-only revisions; tested and current revisions are reported; JSON state `documentation_only` |
| `stale` | Tested inputs or revision differ; `Reasons:` lists each reason and the block names the rerun command |
| `not required (Behavior change: none)` | The proposal declares `Behavior change: none`; `Required by: none`; JSON state `not_required` |

`Required by: givn check review, givn archive` names the commands that reject a
missing or stale receipt; `givn check tasks --change <id>` writes or refreshes
it. Status itself runs no verification. JSON fields: `state`, `required_by`,
`detail`, optional `scenarios`, `tested_revision`, `current_revision`, `error`,
and `stale_reasons`.

### Bootstrap the project runner

During the first product change, adapt the project's own runner:

1. Execute exactly the selected path from `GIVN_FEATURES`.
2. Keep two commands: `verify.command` excludes `@e2e`; `verify.e2e_command`
   runs only `@e2e`.
3. Write `GIVN_RESULT_FILE` with actual four counts on every invocation.
4. Exit non-zero for failed, undefined, pending, ambiguous, or skipped
   scenarios.
5. Validate the runner before RED/GREEN work. A missing binding, dependency,
   fixture, or result file is bootstrap failure, not assertion RED.

`givn test-result` writes the result but does not execute features or prove the
counts. Coverage must produce distinct non-E2E and E2E Cobertura reports. E2E
tests exercise the public boundary; the archive level stays not applicable when
the merged corpus has no `@e2e` scenario.

### Change verification

`givn check tasks --change <id>` runs each applicable level against the delta
and writes `givn/changes/<id>/verification/tasks-verification.json` (schema 4).
The receipt carries summary fields (`features_path`, `features_digest`,
`command`, `result`, `tested_content_digest`, `content_scope:
"change-proof/v1"`), `test_levels`, `test_level_evidence` per executed level,
and a `component` record only for an adopted rebuild. Before launch the check
captures the tested-content digest and each level's revision, feature, command,
and name digests; after all runs it requires equality before writing. A launch,
result, or stability failure leaves no green receipt.

A design naming any of `Rebuild scope:`, `Rebuild access:`, or
`Rebuild outcome:` must name all three with valid values; a typo refuses the
check. A design naming none records no rebuild.

When `ise` is effective, the design records `Rebuild outcome: adopt`, and the
corpus declares a component unit, the check executes the retained corpus into
`verification/component-result.json`. It must execute exactly the declared
units (plain scenarios plus Outline rows, excluding `@e2e`) with no failed or
skipped scenario; a short result refuses as
`component_executed=<executed>/<declared>`. Delta levels with no scenario are
`not_applicable`; `component` never substitutes for a delta level. The check
also verifies that `givn/ise.yaml` loads and that `e2e:` is disjoint from
`source:`.

A change declaring `Behavior change: none` with skipped specs and no delta
reports changed-scenario verification as not applicable, unless an adopted
rebuild declares a component corpus. Contradictory declarations and a missing
skip refuse.

`givn check review` validates every applicable level in the receipt:

- `non_e2e` when the delta has a non-`@e2e` scenario, `e2e` when it has an `@e2e` scenario.
- Each level must be `passed`, green, and bound to current `test_level_evidence` with matching revision, feature, command, content, and result-file digests.
- `not_applicable` is accepted only when the level has no scenario.
- An adopted component corpus must be present, green, count the declared units, and bind the current `verify.features_path` digest; archive applies the same rule before mutation.

Equal tested content reuses the proof. Schema 1 and 2 receipts keep their legacy rule; schema 3 is read through `scopes`, `scope_evidence`, and `regular` aliases. A receipt without a known content scope or with an unknown schema is refused; a failure reports every stale reason and routes to `givn check tasks`. Projects migrating a 0.x runner follow [the v1.0 runner migration notes](migrations/README.md#v10-runner-migration).

### Ise rebuild commands

`givn ise clean` and `givn ise check --since <revision> [<path>...]` are the
addon's whole command surface. Both require `ise`; with it off they refuse by
name. Both use the selected Git or Fossil backend through one SCM interface; no
Git-only path exists. A declared `.` covers every path; a `keep:` entry of `.` retains every path.

**`givn ise clean`.** Requires a clean working tree and refuses when the
working `givn/ise.yaml` is absent from the current revision, differs from it, is
malformed, or has no `keep:` or `e2e:` entry; commit the configuration before
cleaning. An `e2e:`/`source:` overlap in either direction refuses too.

Without a path, the removal set is every tracked file under a `source:` entry
not covered by `keep:` or `e2e:`. With paths, a file contributes itself and a
directory contributes every tracked file beneath it; a value resolving to no
tracked file removes nothing, and a glob is never expanded. The whole set is
checked before the first deletion: a path outside every `source:` entry, a
submodule, a canonical `givn/ise.yaml`, or a path matched by `keep:`/`e2e:`
refuses. Empty parent directories are pruned to the root.

The command reports the backend, base revision, removed count, and kept
specification count. `Base revision` is where the removal set was read; `Kept
specification` is the union of `keep:`, `e2e:`, and `givn/ise.yaml`.
`--dry-run` prints `Would remove: <n>` and deletes nothing. A refusal exits `1`
and leaves the tree unchanged. The clean-state check is read-only: Givn runs status with optional locks
disabled and compares revisions through a temporary index copy, so the real
`.git/index` is not refreshed or rewritten. A checkout whose index is not
writable can reach the report; archive staging and commit remain write
operations.

**`givn ise check`.** The base revision must exist; it loads that revision's
`givn/ise.yaml` and tracked paths. The Specification is `keep:` + `e2e:` +
`givn/ise.yaml`; the retained set is `keep:` plus the file, the e2e set is
`e2e:`, and a path matched by both belongs to `e2e`.

Each base path is compared with disk. Presence is checked on disk, not in the
index, so a file deleted only on disk is `missing` while the index still lists
it. Different bytes, executable bit, or symlink target is `changed`; an
unlisted working-tree content path matched by a current `keep:` or `e2e:` entry
is `added`. Changes inside the declared rebuild scope produce no line: without
paths that scope is every `source:` path; with paths it is each named path and
its descendants.

```text
Specification: 1 changed
  Retained files (keep): 1 changed
  - givn/specs/demo.feature
  End-to-end tests (e2e): match
Changed outside scope: 1
- README.md
```

A drift names counts in the order `changed`, `missing`, `added`, with `- <path>`
per changed or missing path and `+ <path>` per added path. `Changed outside
scope` is advisory: exit `0` still means both frozen sets match. Exit `1` means
frozen-set drift, refusal, or read failure; `2` is a clap usage error. The
command writes no record. The rebuild sequence, discard duty, and data-loss
warning live in `givn instructions ise`.

### Archive verification and recovery

Archive publishes the merged candidate, then runs the applicable levels once
against it. Each success is persisted with its inputs, command digest,
result-file digest and status, and tested revision. On resume:

- A level whose inputs and result are unchanged is reused.
- Any source, spec, helper, coverage, or runtime-settings change invalidates
  both levels.
- A change confined to `verify.e2e_command` invalidates only `e2e`; one confined
  to `verify.command` invalidates only `non_e2e`.
- Formatting-only settings changes preserve canonical equality.

With `ise` effective, the move refuses before mutation when a `keep:` or `e2e:`
entry matches a content path under `givn/changes/<id>/` and survives neither
outside the move nor through the `givn/archive/<id>/` form. The refusal names the
key, entry, moved path, and archived path to declare; a wildcard entry is
answered with the same pattern under `givn/archive`. An entry such as `givn/**`
that still resolves is unaffected.

A failed candidate stays in `givn/archive/<id>/` with a pending receipt. Repair
the committed state and rerun; the merge is idempotent and finalized levels are
not re-run. There is no rollback or history rewrite. Finalization writes the
proven receipt only when `HEAD` is the tested revision and every dirty path is
declared evidence, then publishes the evidence-only revision. An already proven
archive is refused.

### Upgrade recovery

`givn upgrade` requires a clean project tree and captures a checkpoint before
writing. It stages only the calculated managed allowlist. On failure it reports
the checkpoint, completed writes, published revisions, best-effort restoration,
remaining partial state, and pending work. It performs no reset, clean, or
history rewrite and promises no rollback; restore from the checkpoint or fix
forward.

While `ise` is effective, upgrade rewrites an existing `givn/ise.yaml` once. A
file without `guidance:` receives the default block and comments after one blank
line; a block-style `guidance:` without `default_rebuild` receives the comment
and `  default_rebuild: false` after the last axis line. Every other byte stays,
the file is staged, and the report names it updated. A flow-style block, an
unparsable document, or an already-complete block stays project-owned and is
not staged. With `ise` disabled the file is not read.

The shipped migration catalog is empty; a pre-1.0 project gets the managed
refresh only with current-format configuration. Retired configuration is
refused with a manual-transition message. See
[the manual 1.0 transition](migrations/README.md).

## Generated project layout

```text
givn/
├── config.yaml                 # policy, graph, addons, targets, extensions, record mode
├── commands.yaml               # verify, coverage, run
├── ise.yaml                    # keep, e2e, and source entries (ise)
├── history/                    # ignored state: events.jsonl, pending/, reports/
├── specs/<usecase>/usecase.md  # permanent use-case contract
├── specs/<usecase>/<cap>.feature
├── specs/fragments/fragment.md # typed fragment document
├── specs/fragments/*.feature
├── changes/<id>/               # active change
│   ├── proposal.md
│   ├── config-lock.yaml        # effective add-on values, user-interfaces, visual-approval
│   ├── visual-migration.yaml   # prepared visual migration metadata (upgrade below 1.1.0)
│   ├── specs/<usecase>/<cap>.feature
│   ├── design.md  design-review.md  tasks.md  review.md
│   ├── visual-diff.md          # generated by `givn check review` or `givn visual request`
│   ├── verification/visual-approval-request.json  # pending request and digest
│   ├── verification/visual-approval-receipt.json  # approved or rejected decision
│   ├── arc42.md                # when arc42 is enabled
│   ├── evidence/  verification/  results/
│   └── .givn-skip
├── archive/<id>/               # archived change + verification.json + results/
├── artifacts/<id>/             # ejected templates/instructions
├── personas/<id>.md          # ideation mode; knowledge mode uses knowledge/personas/
└── ideation/<topic>/           # optional ideation state

knowledge/                      # shared Kokomo/Givn vaultdb vault (kokomo addon)
kokomo/                         # Kokomo discovery suite and docs (kokomo addon)
docs/arc42/                     # durable architecture path (arc42 addon)
docs/design/                    # declared visual contract (web/tui)
├── tokens.json
├── design-system.md
└── screens/<screen>.md         # embeds canonical references under screens/<screen>/
AGENTS.md                       # user-owned except managed fenced blocks
```

The durable use-case model is documented in [use-case-model.md](use-case-model.md).

Selected targets receive:

| Target | Generated content |
|---|---|
| `.opencode/` | `skills/<name>/SKILL.md`, `plugins/givn-attribution.js`, `plugins/givn-timeline.js` |
| `.claude/` | `skills/<name>/SKILL.md`, `hooks/givn-attribution.sh`, `hooks/givn-timeline.sh`, merged `settings.json` under `rules: versioned` or `settings.local.json` under `rules: local-only` |
| `.omp/` | `skills/<name>/SKILL.md`, `hooks/pre/givn-attribution.js`, `hooks/pre/givn-timeline.js` |
| `.maki/` | `skills/<name>/SKILL.md`, `lua/givn-attribution.lua`, `lua/givn-timeline.lua`, merged `plugin.toml` grants and `init.lua` fence |
| `.agents/` | `skills/<name>/SKILL.md` only |

`AGENTS.md` managed blocks are `givn-project` (always) and
`communication-policy` (when enabled). The retired `absolute-mode` block is
removed during sync while surrounding content is preserved.

`givn init` writes the configuration, commands file, and `givn/` scaffolding;
initializes enabled addon paths; persists targets; and runs synchronization.
Uncommented configuration is project-owned and preserved by upgrade; generated
skills, integrations, and managed blocks are refreshed by `givn skills sync`.
Synchronization installs the Git attribution hook, merges the documented Claude
and Maki registration files, and preserves custom legacy command files with a
manual notice.

The default `rules: local-only` writes ignore entries for generated agent files
and integrations and removes matching tracked paths from the index while
leaving working files in place. `rules: versioned` keeps them versioned. The
policy does not make user-owned merged Maki files into generated files. The
Claude Code hook registrations follow the same policy: synchronization merges
them into `.claude/settings.json` under `versioned` and into
`.claude/settings.local.json` under `local-only`, leaving the other file
untouched; a managed upgrade stages the shared file under `versioned` and
never stages the local file.
Disabling an addon removes its workflow effect but leaves existing files for an
explicit project decision.

Recording defaults to `record.mode: on` and writes `givn/history/`, which is
ignored by default but not private: existing tracked or historical recordings
are not removed. `record.mode: off` stops new recording without purging entries
or uninstalling reporters. The
[development record](development-report.md#settings) documents data,
sensitivity, and retention.

*[Documentation index](INDEX.md)*
