# Internals Glossary

Technical reference for Givn's CLI, configuration, harness, file-format, and report vocabulary. Domain terms live in [the glossary](glossary.md); behaviour lives in the use-case contracts and specifications.

## Change, archive, and verification

| Term | Definition |
|---|---|
| **Artifact** | A lifecycle document or generated path in the effective manifest; it may declare `requires`, `optional`, and `post` hooks. |
| **Archive candidate** | A change moved to its archive location and prepared for proof: merged and published, not yet verified. Anti-terms: pending change, merged change. |
| **Interrupted archive transition** | An archive attempt stopped after the change left its active location but before proof; only a byte-identical candidate is recoverable. Anti-terms: partial archive, half-archive. |
| **Proven archive** | An archive candidate whose full suite and coverage passed for its tested revision. Anti-term: finished archive. |
| **Legacy archive** | An archive directory without a verification receipt, produced before the receipt format; never re-published. Anti-term: unproven archive. |
| **Forward repair** | Repairing a failed archive in place and rerunning it against the new published state; the failed candidate is kept. Anti-terms: rollback, restore. |
| **Merge progress** | The pending receipt's merge recovery record: `merge_completed`, `merged_deltas`, `merge_in_progress`; a resume skips completed files. Anti-terms: merge marker, merge flag. |
| **Feature subject** | The feature target one `givn check tasks` run executes: the change delta, or the retained corpus for an adopted rebuild. Anti-terms: change-scope subject, test target. |
| **Input fingerprint** | The inputs compared before and after a run: revision, feature, command, and content digests, plus test level; a change leaves no green receipt. Anti-term: verification witness. |
| **Documentation-only revision** | A committed revision with an unchanged tested-content digest and an available tested revision; it proves content equality, not the diff. Anti-term: docs commit. |
| **Tested content** | Every non-ignored path outside the documentation allowlist, hashed with its executable marker and bytes. |
| **Runner result** | The total, passed, failed, and skipped counts written to `GIVN_RESULT_FILE`; missing, malformed, non-reconciling, zero, failed, or skipped blocks proof. Anti-term: test summary. |
| **Test level** | One runner execution's boundary, `non_e2e` or `e2e`, each reporting its own counts. Anti-term: feature subject. |
| **Fingerprint** | A deterministic masked assertion sequence plus exit code, `contains` polarity, table values, `[DONE]`, and TTY mention. |
| **Checksum** | The SHA-256 of one path's identity (path, kind, executable marker, content) or of a sorted rollup. Anti-terms: fingerprint, hash. |
| **Candidate revision** | The revision publishing the merged archive before verification, recorded unbound in the pending receipt. |
| **Tested revision** | The revision against which every test level passed, recorded in the proven receipt. |
| **Revision binding** | The receipt property that the tested revision is the published candidate revision. |
| **Witness-bounded publication** | The rule: resolve publication paths, validate the exact dirty set, record only that set. |
| **Unpublished candidate** | A pending candidate whose publication a backend hook rejected: the receipt is on disk but absent from the revision, so a rerun publishes again. |
| **Selected-path commit** | A `givn commit` revision recording exactly the named paths and preserving unrelated staged and working-tree changes. Anti-term: stage-all commit. |

## Addons, configuration, and generated files

| Term | Definition |
|---|---|
| **Addon** | Embedded behavior toggled through `addons.<name>`; every addon except an Opt-in addon is on by default, and only explicit `false` disables one. |
| **Addon default** | The default posture a registered addon declares in the embedded manifest, serde defaults, and registry. Anti-term: opt-in default. |
| **Addon materialization** | The filesystem effect an addon declares: documentation paths, and a skill directory per selected agent target. Anti-term: installation. |
| **Materialization state** | The observed counterpart: `present`, `missing`, or `partial`, separate from the stored `enabled`/`disabled` setting. |
| **Addon-aware generation** | Generation including only template sections whose addon condition matches the effective addon set. |
| **Opt-in addon** | A registered addon defaulting to `false`, requiring explicit enablement until promoted. Anti-terms: Default-off addon, Experimental addon. |
| **`clean-trunk` addon** | The default-enabled addon that keeps unarchived changes off the default branch so the permanent specification corpus stays tested and measured together: `givn new` creates `givn/<slug>` from a clean default branch with no unarchived change, and `givn archive` accepts only that change branch. Anti-terms: branch policy, git-flow. |
| **arc42-docs** | The lifecycle artifact added by the Arc42 addon; marker `arc42.md`, chapters at `docs/arc42/`. |
| **AGENTS.md ownership** | Givn owns only content between its named fences; all other `AGENTS.md` content is user-owned. |
| **Agent target** | A generated skill destination: `opencode`, `agents`, `claude`, `omp`, or `maki`. No target receives commands. |
| **Agent file** | A file Givn generates into an agent target, chiefly a skill; a tool integration is the separate plumbing sense. |
| **Tool integration** | A generated plugin, hook, reporter, or attribution script connecting a harness to Givn. Anti-term: agent file. |
| **Tool-integration policy** | The `rules:` scalar: `local-only` keeps generated files out of the repository, `versioned` makes them content. The key stays `rules:` for compatibility. |
| **Local-only agent file** | A generated agent file or tool integration that is never tracked or staged. |
| **Versioned agent file** | A generated agent file or tool integration that is repository content, committed like source. |
| **Local-only transition** | Making a tracked agent file local-only: the file stays, the path leaves the revision (`git rm --cached`; `fossil rm --soft`). |
| **Ignore block** | Givn's owned entry region in an ignore file: the `# givn:begin:rules` fence plus the record's block; surrounding content is untouched. Anti-terms: ignore file, fence markers. |
| **Clean history** | No reachable revision contains a strict agent file; occurrences are reported, never blocking. Unreachable objects and remotes are outside it. |
| **Cascade** | Project-overrides-first lookup for an individual asset, with embedded content as fallback. |
| **Conditional section** | A marked template region kept only when its addon condition matches the effective set. |
| **Template** | A source asset, embedded or project override, rendered into a generated skill or artifact; skill templates carry `.tmpl`. |
| **Facet** | An independently resolvable asset unit such as a template or instruction. |
| **Eject** | Materializing an embedded default into a project-owned `givn/` override. |
| **Generated guidance** | The skills and instruction text Givn writes or prints for authoring agents; rendered output, not templates. |
| **Generated skill** | A skill file written from a template into an agent target by `givn skills sync`. |
| **Skill** | A generated `<target>/skills/<name>/SKILL.md` carrying trigger metadata and a pointer to `givn instructions <id>`; the only invocation surface. Anti-term: slash command. |
| **Skills-only** | The contract: skills are installed, no command files are generated, old recognizable Givn commands are removed, custom files preserved. |
| **Documentation scaffold** | The embedded template materialized only when the destination is absent; existing content is preserved. |
| **Consumer project** | A project using Givn for its lifecycle, as opposed to the repository that builds the tool. Anti-term: downstream project. |
| **Givn configuration** | The effective artifact rules: embedded lifecycle graph and policy patched by `givn/config.yaml`. Not the Ise configuration. |
| **Givn configuration file** | The tracked `givn/config.yaml`, the only generic overlay; `givn/commands.yaml` has a dedicated executable schema. |
| **Configuration version marker** | The active, uncommented `givn_config_version` line in `givn/config.yaml` naming the Givn release that owns the managed scaffold; commented scaffold examples are ignored. Anti-term: config header. |
| **Version gate** | The pre-dispatch check comparing the configuration version with the installed Givn release: global commands are exempt, `givn upgrade` may proceed for an older or unreadable marker, every other project command refuses a mismatch, and a newer configuration refuses every command including upgrade. |
| **Configuration authority** | Each setting has one owner: `config.yaml` owns policy and graph, `commands.yaml` owns executable settings; cross-owned keys are refused. |
| **Operator override** | The interactive `--operator --reason` path recording a deliberate add-on change in the active change lock; not an ordinary agent command. |
| **Communication policy** | The optional `communication_policy` addon and its managed `AGENTS.md` block. Disabling it leaves the dialog obligation. Anti-term: dialog policy. |
| **Dialog policy** | The effective `dialog` instruction for user-facing questions and decision records, with a `dialog-examples` companion; mandatory guidance, not interception. Anti-term: communication style. |
| **Question record** | The entry for an actual decision: title, status, blocker, context, question, options with gain and cost, and a resolution naming chosen and rejected alternatives. |
| **Hook (`post`)** | A configurable post-artifact command: `lint`, `integrity`, or a shell command; retired `verify` names are refused, and built-in hooks cannot weaken mandatory semantics. |
| **Mandatory check** | Binary-owned behavior run by `givn check tasks` or `givn check review`, independent of `post`. |
| **Managed upgrade path** | The machine-safe migration portion: config scaffold and generated integrations refreshed under an SCM allowlist. |
| **Migration catalog** | Embedded release policy at `assets/migrations/catalog.yaml` declaring bundle edges and their order. |
| **Migration bundle** | A release-owned Proposal/Design pair describing one migration phase. |
| **Managed upgrade** | A migration-free upgrade that synchronizes Givn-owned files and creates one allowlist-only commit when needed. |
| **1.0 migration baseline** | The boundary: the catalog is empty, no pre-1.0 route or key alias is accepted, and a pre-1.0 project transitions manually. |

## Review, lint, and documentation gates

| Term | Definition |
|---|---|
| **Root diagnostic** | A finding about identity or Level: title not exactly `# Use case: <kebab-case-id>`, or `## Level` not `!`/`+`. It precedes dependents. Anti-term: primary error. |
| **Dependent diagnostic** | A finding depending on a valid root: missing heading, empty section, leaf capability, or routing complaint; withheld while the root is invalid. Anti-term: cascading error. |
| **Title line** | The first `# Use case: <kebab-case-id>` heading. A case-mismatched valid identifier is recoverable; a human-readable remainder is a root diagnostic. |
| **Section schema** | The required `##` headings for a use case and recognised fragment headings. Missing ones are dependent; unknown ones are independent findings. |
| **Net-delta receipt** | The Added, Modified, and Removed scenario counts printed by the overlap gate. |
| **Exact duplicate** | Two permanent scenarios with the same canonical behavior body, including backgrounds, steps, tables, docstrings, and examples, regardless of title or path. |
| **Structural overlap** | Equal masked assertion shape or a strict assertion-subset relation, with Fingerprint facts; Given/When action structure is excluded. |
| **Scenario identity** | A project-relative forward-slash feature file plus scenario title. |
| **Project-relative path identity** | The normalized project-relative forward-slash path used to compare permanent and delta scenarios. |
| **Permanent duplicate audit** | `givn spec duplicates`: an advisory scan of `givn/specs/` excluding active changes and archive. |
| **Finding severity** | A lint finding's `advisory`, `finding`, or `blocking` class from one mapping table; descriptive, while exit codes still decide. |
| **Route confidence** | The `signal` or `no signal` verdict of `givn spec route`; ties and below-threshold overlap report no signal and omit the ranking. |
| **ADR qualification** | Three questions applied once: architectural commitment, real alternatives, durable consequence. The existing-decision search routes afterward. |
| **Open-question qualifier** | The `(open: Q<N>)` marker on a rule or guarantee whose prerequisite is unresolved; removed in the same edit that closes it. |
| **Decision ledger** | The `Decides D<n>` record naming a decision and where it is realized, mapping every proposal question ID to its resolution or an owner. |
| **Cheaper-home challenge** | Every `NEW_ADR` must name the canonical artifact that would own the rationale instead; a missing challenge is a finding. |
| **ADR route** | The single `NEW_ADR`, `AMEND_ADR`, `SUPERSEDE_ADR`, or `CANONICAL_ARTIFACT` chosen after qualification. |
| **Canonical artifact** | The one authoritative location: Gherkin spec, design/code, Arc42 chapter, process guidance, or project documentation. |
| **Supporting-only evidence** | Evidence that informs a qualification but cannot make it pass; `Must be shared` has this role. |
| **ADR** | Architecture Decision Record; active records in `adr/`, retired identifiers recorded in the register. |
| **Current architecture contract** | An ADR with `status: accepted` and no supersession; proposed records do not bind. |
| **ADR candidate** | A proposed choice evaluated for architectural significance before an ADR file exists. |
| **ADR amendment** | A rationale or scope change to an existing decision with no independent boundary; routed `AMEND_ADR`. |
| **ADR supersession** | A qualified replacement that records the old decision as superseded and keeps its identifier; routed `SUPERSEDE_ADR`. |
| **ADR routing** | The single `NEW_ADR`, `AMEND_ADR`, `SUPERSEDE_ADR`, or `CANONICAL_ARTIFACT` outcome after qualification and duplicate checks. |
| **Single-source architecture documentation** | Facts, behavior, implementation, process, and decision rationale each have one authoritative home. |
| **Arc42 implementation conformance** | Human review of durable Arc42 chapters and the change assessment against design, tasks, and implementation, plus affected-file integrity checks. |
| **Lint (`givn lint`)** | Static feature, use-case, overlap, seed, and persona checks plus the projected inventory for `--change`; it runs no project tests. |
| **Coverage gate** | Optional archive-level validation of measurement and merge commands and Cobertura output; the coverage command contract also carries `GIVN_COVERAGE_LEVELS` and temporary report paths for `givn coverage`; operational governance, not an ADR. |
| **Coverage level** | The `GIVN_COVERAGE_LEVELS` value of a measurement: `non-e2e`, `e2e`, or `both`, derived from the selected scenarios' inherited `@e2e` tag. |
| **Filtered feature corpus** | The temporary `GIVN_FEATURES` tree holding only the selected scenarios: feature tags, header, description, `Background:`, and matched scenario blocks with `Examples`; unmatched features and scenarios are absent. |
| **Touched file** | A source file in the measured Cobertura report with at least one covered line; rendered with its covered/valid line counts and compact `L<a>-<b>` line ranges, sorted by covered lines descending then path. |
| **Knowledge selector** | The repeatable `--knowledge <ID>` option of `givn coverage`: requires the knowledge addon, resolves each requested `knowledge/` record through the canonical relations to sorted unique `AC-*` IDs, and matches scenarios whose inherited tags carry a resolved `@AC-*` ID. |
| **Knowledge trace** | The `Knowledge trace: <records> -> <acceptance criteria>` text line and JSON `knowledge` object (`records`, `acceptance_criteria`) listing requested record IDs in first-request order and resolved `AC-*` IDs sorted ascending; omitted when no knowledge selector is used. |
| **Managed block** | A README region Givn rewrites wholesale between fenced markers; outside content is untouched. |
| **Open placeholder** | A `givn:todo` request-for-content left by scaffolding; a README without them is complete. Anti-term: todo comment. |
| **README check** | `givn readme check`: a deterministic report of open placeholders and damaged markers; non-zero while any remain, never rewrites. |
| **README completeness gate** | Archive-level blocking validation that the README has no placeholders and intact managed blocks, enabled by the readme addon. |
| **README impact decision** | The review line recording `none` or the updated sections. Anti-term: docs impact. |
| **README migration** | One-time agent rewrite of a legacy or hand-written README into marked form, preserving real content. Anti-term: rescaffold. |
| **Test runner** | The `verify.command` that executes feature scenarios, from `givn/commands.yaml` in this checkout. |
| **`verify.command`** | The effective test-runner command; the embedded fallback is `givn missing-testrunner`. |
| **`verify.e2e_command`** | The E2E command; the embedded unconfigured value is `givn missing-e2e-runner`. |
| **Existing behavior protected** | A regression test that passes immediately because the requirement is already satisfied, with no production edit; recorded honestly, not as fabricated RED. |

## Visual review

| Term | Definition |
|---|---|
| **Visual Design Contract** | The style contract a design records, including `Interface: none`: tokens, states, viewports, and the design system. Anti-terms: mockup, pixel spec. |
| **`visual-migration.yaml`** | The prepared visual migration change metadata written by `givn upgrade` below Givn 1.1.0: schema version 1, `kind: visual-contract`, source/target/tool versions, and the actual managed upgrade revision. Distinct from release `migration.yaml`. |
| **Design system** | The durable style source under `docs/design/` that visual contracts reference and improve. Anti-term: style guide. |
| **Visual approval digest** | Version 1 SHA-256 over a canonical length-delimited stream covering `visual-diff.md`, `docs/design/design-system.md`, and `docs/design/screens/**/*.md`; excludes screenshot binaries, `tokens.json`, source, tests, `review.md`, `design.md`, verification files, and commit hashes. Anti-term: approval hash. |
| **Visual approval request** | `verification/visual-approval-request.json`: schema, change, request id, `pending` status, digest version and algorithm, digest, and request timestamp. |
| **Visual approval receipt** | `verification/visual-approval-receipt.json`: schema, change, decision, digest version and algorithm, digest, request id, timestamp, `approval_channel` (`agent-mediated` or `tty`), and optional note. |
| **Approval channel** | `agent-mediated` by default for the harness-neutral human question; `tty` only when a human terminal command has an interactive terminal. |

## Ise rebuild internals

| Term | Definition |
|---|---|
| **Ise rebuild decision** | One `Decides D<n>` entry in a rebuilding change: one value per axis (`Rebuild scope`, `Rebuild access`, `Rebuild outcome`), affected consumers, persisted state, and boundary. It is distinct from the enforced `Rebuild decision`; a change that does not rebuild records no Ise rebuild decision. Anti-terms: Change strategy, Ise Strategy, Ise Pattern. |
| **Rebuild decision** | The enforced record when `ise` is effective and `guidance.default_rebuild` is true: `Rebuild decision: rebuild` with `Rebuild targets` and `Rebuild execution`, or `Rebuild decision: skip` with `Rebuild skip reason`. A rebuild also records the three-axis `Ise rebuild decision`; a skip records no axis. |
| **Rebuild skip confirmed** | The reviewed exception for a skipped rebuild: a non-empty `Rebuild skip confirmed: <reason>` in `design-review.md` and `review.md` matching the design's `Rebuild skip reason`. It is not a `Rebuild finding` outcome. |
| **Change-instance token** | The random token file under an active change that binds targeted clean/check evidence to one change instance. It is created only for active enforcement and prevents an archived change id from certifying a new change. Anti-term: change-record hash. |
| **Single-component rebuild** | `Rebuild scope: component`: one Component's Source code and coupled tests are removed and rebuilt behind its unchanged interface. Anti-term: Constant Ise. |
| **Whole-system rebuild** | `Rebuild scope: system`: every `source:` entry is replaced behind external interfaces, while Specification, data, and contracts stay. Anti-terms: Full rebuild, Full replacement. |
| **Clean-room rebuild** | Rebuilding without the previous implementation, from the Specification alone; under `ise` a manual audit. Antonym: Working-tree rebuild. |
| **Working-tree rebuild** | The default: `givn ise clean` deletes replaceable source, history keeps the prior implementation, and `givn ise check` proves the Specification and E2E tests did not move. |
| **Strangler Ise** | The incremental path: characterize a Component with `givn-reverse-engineer`, review the Specification, then rebuild. Anti-term: Rewrite. |
| **Frozen Specification check** | The read-only `givn ise check --since` comparison: retained files and E2E tests keep bytes, executable bit, or symlink target, with no new file under `keep:` or `e2e:`; it also reports `Changed outside scope`. |
| **Rebuild review** | The human review of one rebuild: what access proves and the `Changed outside scope` line and paths. A review question, not a gate. Anti-term: trial review. |
| **Execution unit** | One executable scenario: a plain scenario, or one Scenario Outline row, matching the runner's expanded count. Anti-term: scenario heading. |
| **Component test level** | The retained corpus run under `verify.features_path`, one of two test levels beside `e2e`. Anti-term: architectural layer. |
| **Component evidence** | The corpus result bound by an `adopt` rebuild: exactly the declared units executed with none failed or skipped. |
| **Specification drift** | A base Specification or E2E path reported as `changed`, `missing`, or `added`; drift is a defect, while a change under scope is expected. |
| **Outside-scope change** | A changed, missing, or added path outside `keep:`, `e2e:`, and the rebuild scope; advisory, exit 0. |
| **Ise configuration** | The tracked `givn/ise.yaml` naming `keep:`, `e2e:`, and `source:`. `clean` reads the working copy, `check` the base revision; it is implicitly retained. |
| **Content path** | A backend-reported project-relative path: tracked plus untracked, non-ignored; ignored files are not members. Anti-term: filesystem walk. |
| **Interaction inventory** | The table mapping each consumer action to exactly one matching `@e2e` scenario; an undeclared feature is a blocking mismatch. Anti-terms: E2E list, interaction matrix. |
| **Undeclared capability** | A `.feature` file whose capability is absent from `## Capabilities`, including a directory with no document; blocking. Anti-term: orphan feature. |
| **Projected interaction inventory** | The inventory and feature set a change would leave after its delta is accepted; review, lint, and archive evaluate it before mutation. Anti-term: merged inventory. |

## Version control

| Term | Definition |
|---|---|
| **SCM backend** | The concrete version-control system: Git or Fossil, selected per project, never per command. Anti-terms: provider, driver. |
| **Revision** | One immutable recorded state: a Git commit or a Fossil check-in. |
| **Project working tree** | The project's current files, including relevant local changes; a working-tree rebuild happens here. |
| **Checkout** | A specific SCM's working directory form, a Git worktree or Fossil checkout; never the project's files. |
| **Clean state** | The backend reports no changes outside the resolved evidence paths; untracked and Fossil `EXTRA` files count as dirty. |
| **Marker** | The project-root backend marker: `.git`, or `.fslckout`/`_FOSSIL_`. |
| **Named refusal** | A failure naming the reason, root, and missing prerequisite, non-zero, mutating nothing. Anti-term: generic error. |
| **Version-controlled project** | A project with a recognized marker and available executable; without one it is refused by name. |

## Attribution, harness, and reporters

| Term | Definition |
|---|---|
| **Harness** | The agent runtime executing commands, such as OpenCode, Claude Code, omp, or Maki. Anti-term: agent target. |
| **Backgrounded call** | A harness call moved to the background; the record marks it unknown and never records the later result. |
| **Session point entry** | A durationless entry naming a session's title so the report can label its lane. Anti-term: session span. |
| **Subagent lane** | The lane grouping entries a subagent's own session produced, named by the span's agent or title. |
| **Reported cost** | A usage value carrying the host's dollar cost for a subagent, never inferred from tokens. |
| **Session read grant** | Maki's `session_read` permission gating the live transcript, event content, and chat input. |
| **Maki attribution grant** | Maki's `session_write` permission required to rewrite a Bash command's input; granted for attribution, which never writes content. Anti-term: session write access. |
| **Focused session** | The Maki session whose chat is on screen; its model and thinking level attribute a subagent command. Anti-term: current session. |
| **Attribution context** | The facts available while one commit is created: LLM, reasoning mode, harness, and Givn version; missing facts stay unknown. |
| **Model identity** | The provider and model pair for the current attribution context. Anti-terms: model name, model label. |
| **Commit attribution** | The best-effort LLM and harness identification in a revision's committer identity and message trailers. |
| **Reasoning mode** | The harness-reported effort or thinking variant active when a commit is created. |
| **Issuing session** | The session whose shell request created a command; attribution uses that session's remembered model. |
| **Attribution trailer** | The managed `Co-Authored-By` trailer carrying attribution; a commit message on Git, a check-in comment on Fossil. |
| **Managed co-author attribution** | The Givn-owned trailer `<model>/<reasoning>@<harness> with Givn <version>`; human co-author trailers stay user-owned. |
| **Committer identity** | The Git name and email of the commit creator; Fossil has its own user and no override. |
| **Commit-attribution hook** | The checked-in Git `commit-msg` hook appending trailers without blocking. Anti-term: post-artifact hook. |
| **Hook activation launcher** | The machine-local Git hook preserving an existing `commit-msg` and delegating to the checked-in one. |
| **Attribution retrofit** | Refreshing attribution files in an existing project during `givn upgrade`, including shared-behavior files. |
| **Agent reporter** | The generated integration for one harness (omp, opencode, Claude Code, Maki) delivering activity through the intake; it never writes the record. Anti-terms: agent monitor, telemetry agent. |
| **Folder trust** | Maki's gate on shared project configuration: an untrusted folder loads nothing from `.maki/`, so the reporter is inactive; Givn reports no error. |

## Development record and report

| Term | Definition |
|---|---|
| **Development record** | The append-only local journal of Givn and agent activity: one entry per command, phase, hook, step, revision, or reported activity, with duration and outcome. Anti-terms: log file, event store. |
| **Record entry** | One line: id, timestamp, exactly one scope, kind, bounded label, optional duration, outcome, optional parent. Anti-term: event. |
| **Development scope** | The entry's owner: one change, one topic, or the project; resolution order is change, topic, project. |
| **Intake** | `givn history ingest`: the one contract handing reported harness activity to Givn; it validates, stores accepted events, names rejected ones, and is the only writer. Anti-term: ingest endpoint. |
| **Pending state** | The per-session file process-per-hook harnesses need for start timestamps: call id, start, kind, bounded label; no payload. Anti-term: checkpoint. |
| **Metadata bound** | The non-content limits: label 120, text metadata 240, error text 1,000, question text 4,000; applied by intake, never gated. Anti-term: truncation policy. |
| **Full content** | Complete LLM-facing content stored only in `full` mode, capped at 64 KiB per field and 256 KiB per entry. Anti-terms: raw log, transcript dump. |
| **Record mode** | `record.mode: on \| off \| full`: `off` absolute, `on` metadata and question text, `full` adds content. Anti-terms: switch, log level. |
| **Bounded label** | The ≤ 120-character subject label kept instead of the full subject; a label bound, not a privacy boundary. Anti-term: redaction. |
| **Record gap** | A shortfall the report shows: dropped events, a failed flush, or an unwritable store. |
| **Development report** | The self-contained `givn timeline` file: phases with current state, lane timelines, ranked steps, question waits, and subagent fan-out. Anti-terms: dashboard, log viewer. |
| **Band** | One project-report row: the spans of one scope window, or the project's own entries; a change report replaces it with the workflow stack. |
| **Workflow phase** | One change-workflow step (`propose` through `archive`) with status, wall/active/waiting time, and counts; expanding opens lanes. |
| **Lane** | One session's column in an expanded phase, named by a matching subagent span, else title, else short id. |
| **Lane log** | The selected lane's entries: tool calls, turns, revisions, questions, and the subagent span, with facts and bounded content. |
| **Ideation phase** | One ideation step (`frame` through `handoff`), starting at its first topic marker. Anti-term: change phase. |
| **Linked ideation** | The labeled group above a change report when a proposal or seed names a topic; it keeps its own phases, lanes, log, and totals. Anti-term: merged timeline. |
| **Repeated-step group** | A phase's entries of one kind and normalized label, grouped at five or more, naming count and combined duration; it never hides an entry. Anti-term: loop. |
| **Current state** | The embedded change state: stage, current phase, next artifact, task progress; absent for a topic, archived change, or project report. Anti-term: live status. |
| **Question wait** | The span between a question and the answer resuming work, recorded as its own entry. |
| **Aggregate marker** | One tick standing for entries too short to draw, naming count and combined duration at every zoom. Anti-term: cluster. |
| **Subagent span** | The start and end of one delegated subagent execution, nested under the spawning turn. |

## Outline

| Term | Definition |
|---|---|
| **Advisory outline** | The `outline` addon's report and its REFACTOR and review use: structural evidence confirmed against source, not a verdict or gate. |
| **Outline report** | The deterministic human or JSON snapshot of production units: call tree, metrics, and one classification as hints; no verdict, no baseline. |
| **Call shape** | How a call is written: a free function with optional qualifier, or a method with `self`/`cls`, a named owner, or unknown receiver. It decides acceptable owners. Anti-term: callee name. |
| **Call resolution** | How far a target is evidenced: `same_file`, `project_other_file`, `name_only`, `ambiguous`, `dynamic`, or `external`; `name_only` never nests. Anti-term: resolved call. |
| **Python analyzer** | The `ast` adapter: a `python3` subprocess started only when a `.py` file is in scope, parsing without importing or executing project code. Anti-term: Python runtime dependency. |
| **Metric hint** | A non-`within-limits` unit labelled `HINT` with its classification; it never blocks. Anti-term: recommendation. |
| **Hint** | A report metric hint: a non-`within-limits` unit with classification, metrics, and evidence; never a verdict. Anti-term: violation. |
| **Source unit** | One type aggregated across declaration and impls, or one module file; physical lines are the union of its own spans. Anti-term: file finding. |
| **Production source** | Supported source outside test and tooling roots; `tests/`, `benches/`, `examples/`, `target/`, test modules, and `#[cfg(test)]` are excluded. Anti-term: all source. |
| **Outline classification** | The one label per unit: `god-type`, `interface`, `multi-type-module`, `module`, `data-only`, `cohesive-large-type`, `method-length`, or `within-limits`. Anti-term: score. |
| **Readable size** | The 500-code-line type threshold and lower module boundary; 500 is within limits, 501 a finding. Anti-term: soft limit. |
| **Plan limit** | The 1,000-code-line module boundary; a module there is a `module` finding because that class starts at 500. Anti-term: exception limit. |
| **Inspect band** | The historical 500-1,000 module range: `multi-type-module` or `module` there, a type `cohesive-large-type`. Anti-term: watch band. |
| **Outline** | The unit summary: method and trait-method signatures with visibility and source order, plus member types, as a call tree. Anti-term: flat method list. |
| **Call tree** | The rendering: unit root, method branches, nested same-unit calls, other-component calls as tagged leaves; forward-only, not a call graph. |
| **LCOM4** | Connected components among a type's methods and fields, using method-field and resolved same-unit method-method edges; no methods scores 0. |
| **TCC/LCC** | Tight and loose class cohesion over methods accessing a field: directly connected pairs (TCC), transitive pairs (LCC), as integer permille. |
| **Tree-sitter language adapter** | The Java, TypeScript/TSX, and JavaScript outline adapter; Rust and Python keep their adapters. |
| **Tree-sitter evaluation** | The test-only differential comparison of Tree-sitter Rust and Python against current adapters; 0.9.14 kept them, and it is not a parity claim. |

## Run declaration

| Term | Definition |
|---|---|
| **Run declaration** | The `run:` block in `givn/commands.yaml`: product type, start command, one port source, readiness path, timeout. Anti-terms: start config, launch config. |
| **Product type** | `server`, `cli`, or `library`; it drives applicable fields and README rendering. Anti-term: product kind. |
| **Start command** | The declared command starting the built product. Anti-terms: entrypoint, launch command. |
| **Sentinel start command** | `givn missing-run-command`: the unconfigured placeholder, a hidden subcommand printing guidance and exiting 1. Anti-term: default command. |
| **Run finding** | A labeled validation result: `UNCF`, `MISS`, `FORB`, or `NOOP`, from R1-R10. Anti-term: warning. |
| **Run gate** | The blocking run-declaration check in `check review` and `archive`, independent of the readme addon. Anti-terms: start gate, run-block gate. |
| **Run managed block** | The README region between the `run` fences, rendered from the run declaration. Anti-terms: quick start section, run todo. |
| **Port hand-off** | `port_env` passes the port through an environment variable; the alternative is a fixed `port`. Anti-terms: port injection, port mapping. |
| **Ephemeral port** | A kernel-assigned port from binding `127.0.0.1:0`, reading it, and dropping the listener. Anti-term: dynamic port. |
| **Readiness path** | The declared HTTP path answering 2xx once ready. Anti-terms: health endpoint, health URL. |
| **Readiness probe** | The blocking HTTP/1.0 poll: 2xx accepts, everything else retries until `ready_timeout_s`. Anti-terms: health check, ping. |
| **Readiness timeout** | `ready_timeout_s`; elapsed without 2xx, `givn run` exits 2. Anti-term: grace period. |
| **Ready line** | `givn run: ready at http://127.0.0.1:<port><ready_path>`, emitted once after the first 2xx. Anti-terms: banner, status output. |
| **Start plan** | The printable run declaration from `givn run --print`: one sh-eval-able line. Anti-term: run config. |
| **Backfill scaffold** | The managed-upgrade append of the run scaffold when `run:` is absent; idempotent. Anti-term: migration. |
| **Executor** | The `givn run` subsystem resolving the plan, spawning, probing, forwarding exit codes and unix signals. Anti-terms: supervisor, daemon. |

## Release and migration

| Term | Definition |
|---|---|
| **Changelog** | The durable `CHANGELOG.md` listing each release's user-visible changes, one entry per change. Anti-terms: release history, commit log. |
| **Release section** | One `## [x.y.z] - date` block from revisions since the last tag, carrying user-visible groups; no group stops the release. Anti-terms: release block, release notes file. |
| **Release base tag** | The annotated tag matching the manifest version; the range starts there. Anti-term: last tag. |
| **Release revision** | The revision carrying the version bump and release section; the tag points at it. Anti-term: version commit. |
| **Seed status** | The first line after a seed title: `ready`, `proposed by <id>`, `implemented in <id>`, `superseded by <ref>`, or `withdrawn`. |
| **E2E package** | The `e2e:` paths holding the E2E runner and step definitions, linking no production source; target of `verify.e2e_command`. Anti-terms: test harness, Black-box verifier. |
| **Step phrase** | The literal bound by a step binding, whitespace-normalized; archive compares it between delta and permanent trees. Anti-term: step body. |
| **Stack instruction** | A served `<id>-<stack>` instruction carrying one runner's mechanics while core carries universal rules; served without a change context. Anti-term: Stack recipe. |
