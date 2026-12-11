# Instruction: ise

The `ise` addon applies [The Ise Principle](https://iseprinciple.org) to a Givn project: the `Source code` of a component or the system is deleted and rebuilt from the `Specification`. The principle is technology-agnostic: a Rust, Python, TypeScript, Go, Java, C#, Ruby, or mixed project follows the same rules. This instruction is the canonical source for every `ise` obligation and adds no language binding.

**Opt-in.** This instruction applies while `addons.ise` is enabled in `givn/config.yaml`. It depends on no other addon. The architecture-principles guidance and the challenge instruction are built-in core behavior, not prerequisites.

**Terms.** A **Component** is the replaceable unit behind one Component interface: one named responsibility whose Source code can be replaced without changing its consumers. A **Component interface** is the narrow callable surface through which a consumer uses a Component. **Source code** is the application code and internal structure behind a System's external interfaces (private modules, internal patterns, directory layout), the part a rebuild deletes and generates again. An **external contract** is an external interface agreement such as an OpenAPI document, schema, or protocol.

## The Ise configuration

`givn/ise.yaml` declares the retained Specification with `keep:` and `e2e:`, and the replaceable roots with `source:`. The Specification is exactly `keep:` + `e2e:` + `givn/ise.yaml`. The `keep:` key stays the declaration for retained files; it is not renamed. Every entry is a project-relative path or glob.

| Key | Holds |
|---|---|
| `keep` | The retained files: behaviour specifications including the `@e2e` scenarios, served instruction text, vocabulary and structural model, templates and static assets, build manifests and contracts, and technical limits |
| `e2e` | The End-to-end (E2E) package: runner and every `@e2e` step definition |
| `source` | The replaceable roots |

`source:` names the replaceable roots. `givn/ise.yaml` itself is an implicit Specification entry; `givn ise clean` never removes it. At least one `keep:` or `e2e:` entry must be declared before a clean. A file the rebuild needs that the Ise configuration leaves undeclared is a `missing ise.yaml entry`, not a `spec gap`; `spec gap` is only a `Rebuild finding` outcome. A declared `keep:` or `e2e:` entry must survive `givn archive`: a change's artifacts move from `givn/changes/<id>/` to `givn/archive/<id>/`, so name the archived path or another durable path. `givn archive` refuses such an entry before moving the change.

{{#if ise.default_rebuild}}
**Source before the first rebuild decision.** With `default_rebuild: true`, declare at least one `source:` entry before the first `Rebuild decision`. A new change must record `rebuild` or `skip`: a rebuild needs targets under `source:`, and a skip is only valid against a declared replaceable boundary. The change preflight refuses either `Rebuild decision` shape while `source:` is empty and runs on `givn check design`, `givn check tasks`, `givn check review`, and a fresh `givn archive`; declaring `source:` only before the rebuild starts is too late. This refusal is a declaration check only: the skip source rule below remains a manual path review.
{{else}}
**Source before the first rebuild.** Declare the replaceable roots in `source:` before the first rebuild. A rebuild replaces only code under a declared `source:` entry, and `givn ise clean` refuses a named path outside every `source:` entry.
{{/if}}

**Advisory guidance.** `guidance:` is optional and is not part of the Specification set. It states the `Rebuild scope`, `Rebuild access`, and `Rebuild outcome` a new change should prefer, the default rebuild context, and whether a new change rebuilds without an explicit decision (`default_rebuild: false` by default). `givn instructions design` and `givn instructions ise` append the resolved values under `## Configured Ise guidance`;
{{#if ise.default_rebuild}}
the enforced `Rebuild decision` gate reads `default_rebuild`; the three axes remain advisory.
{{else}}
no gate reads them.
{{/if}}
The strict schema refuses an unsupported value by naming the field, the value, and the supported values.

{{#if addons.ise}}
## Maintaining the replaceable source

Inspect the project layout against `source:` before the first rebuild and in every change. When a change adds, moves, or reveals a path inside a replaceable boundary that the project or the change makes clear, update `source:` in `givn/ise.yaml` in the same change. Reporting the gap without the entry is not maintenance, and Givn never infers a `source:` entry.

A destructive root that the project and the change do not clearly evidence needs human confirmation before you add it. Never widen `source:` so that a retained path becomes replaceable, keep the existing `keep:` and `e2e:` entries, and keep `e2e:` disjoint from `source:`.

An empty or stale `source:` is not a `skip` reason, and `guidance.default_rebuild` is a project setting, not a per-change `skip` switch. Never edit `default_rebuild` to avoid a `Rebuild decision`.
{{/if}}

**Two-layer test boundary.** The `@e2e` scenarios stay in the Specification under `keep:` with their exact titles and run from the declared `e2e` package, which holds the runner and every `@e2e` step definition. Component scenarios stay in the Specification unchanged; only their step definitions and fakes are implementation. The `e2e:` entries stay disjoint from `source:`.

## The Ise rebuild decision

A change that rebuilds records exactly one **Ise rebuild decision** as a
`Decides D<n>` entry in the design's `## Decisions` ledger. A change that does
not rebuild records no Ise rebuild decision and no rebuild axis.

The decision chooses one value on each independent axis:

| Axis | Values | Meaning |
|---|---|---|
| `Rebuild scope` | `component` or `system` | How much Source code the rebuild replaces: one Component behind its Component interface (a single-component rebuild), or every declared `source:` entry behind the System's external interfaces (a whole-system rebuild). |
| `Rebuild access` | `working-tree` or `clean-room` | Whether the rebuild runs in the current project working tree with the previous implementation reachable in history, or starts outside the project without it. |
| `Rebuild outcome` | `adopt` or `discard` | Whether the verified replacement enters the change, or the rebuild only produces evidence about the Specification. |

Record the three axes as plain lines beside the decision, for example:

```text
Rebuild scope: component
Rebuild access: working-tree
Rebuild outcome: adopt
```

The entry also names the affected consumers, the persisted state the rebuild
must carry, and the rebuild boundary. Prose says **single-component rebuild**
or **whole-system rebuild**; the axis line carries `component` or `system`.

## The working-tree rebuild

A rebuild with `Rebuild access: working-tree` runs in the current project working tree. Version control protects the previous state; no external rebuild directory, lockfile, or verification record exists. Git and Fossil follow the same sequence:

1. **Commit the base.** Finalize and commit the Specification or delta. The resulting revision is the `<base-revision>`.
2. **Remove the replaceable source.** Run `givn ise clean` for a whole-system rebuild, or `givn ise clean <path>...` for one Component. Several paths may be named, including coupled unit tests, for example `givn ise clean src/parser tests/parser`. The command requires a clean working tree, a valid `givn/ise.yaml` that declares at least one `keep:` or `e2e:` entry, and an `e2e:`/`source:` disjointness check. It refuses a submodule before deleting anything. `--dry-run` reports the count and deletes nothing.
3. **Choose the rebuild context.** `guidance.fresh_subagent` sets the default: `false` rebuilds in the current context, while `true` starts a fresh subagent that holds no prior implementation detail. An explicit human request always overrides the default in either direction: start a fresh subagent only when the human explicitly requests one, even while the default is `false`, and rebuild in the current context when the human explicitly requests that, even while the default is `true`. Never edit `givn/ise.yaml` to carry a one-off request. Pass the fresh subagent only the change id, the Specification paths, the test commands, and the reference to `givn instructions ise`; pass neither the deleted code, nor design notes about the previous implementation, nor the producing conversation. A harness that cannot start a requested fresh context records `Rebuild execution: same context` with the reason and continues.
4. **Rebuild from the Specification.** Rebuild without consulting version-control history. Read no previous implementation from a branch, tag, stash, reflog, or remote.
5. **Run both test levels.** Run the component command (`verify.command`) and the End-to-end command (`verify.e2e_command`). A green End-to-end suite or a coverage number never substitutes for the component corpus. A component result that executes fewer than the declared units refuses as `component_executed=<executed>/<declared>`.
6. **Confirm the Specification stayed frozen.** Run `givn ise check --since <base-revision>`. It is read-only and names every changed, missing, or added Specification file and End-to-end test. Any drift is a rebuild defect, not a Specification edit. The same report adds `Changed outside scope` with one path line per change outside the declared rebuild scope; that line is advisory and never changes the exit code. The active delta and its evidence use the normal change checks: `givn check tasks --change <id>` executes the delta and the required component corpus, and `givn check review --change <id>` checks the receipt and static gates without rerunning a suite.
7. **Adopt or discard.** For `Rebuild outcome: adopt`, commit the replacement and archive normally. For `Rebuild outcome: discard`, first read the warning, then run the matching restore and clean commands.

   **Warning: whole-checkout data loss.** The discard commands below remove every uncommitted change and every untracked file in the entire checkout, not only the rebuilt Component. Run a `discard` rebuild only in a dedicated, otherwise clean worktree, or restrict the commands to the rebuilt paths (`git restore --staged --worktree -- <path>... && git clean -fd -- <path>...`). `fossil revert . && fossil clean` has the same whole-checkout scope.

   Under Git run `git restore --staged --worktree -- . && git clean -fd`; under Fossil run `fossil revert . && fossil clean`.

   Without the clean step, untracked files block the next `givn ise clean`. Then classify every finding as a `Rebuild finding` before the next attempt. A `discard` rebuild does not adopt the rebuilt Source code into the project.

If the Specification or the E2E suite changes after the rebuild starts, record a new frozen revision and rerun the relevant verification. Never move the acceptance target so the rebuilt code passes.

A passing working-tree verification proves the replacement's tested behaviour, not that the Specification alone was sufficient, because the previous implementation stays accessible in history. The working-tree rebuild makes no clean-room claim: it is a working-tree rebuild, not a clean-room rebuild.

## The routine rebuild

Givn runs no scheduler: the rebuild cadence belongs to the team or CI calendar. A routine rebuild without a Specification delta runs either as `Rebuild outcome: discard`, where nothing enters the project and a finding opens a follow-up change that records one `Rebuild finding`, or as `Behavior change: none` with `.givn-skip` for `specs` when the result is adopted with `Rebuild outcome: adopt`.

`Strangler Ise` starts with `givn-reverse-engineer`: characterize the existing Component's behaviour, review it as domain behaviour, then rebuild it with `givn ise clean <path>`.

## Reports and refusals

`givn ise clean` prints `Backend`, `Base revision`, `Removed` or `Would remove`, `Kept specification`, and `Next`. `givn ise check --since <revision> [<path>...]` prints `Specification`, `Retained files (keep)`, and `End-to-end tests (e2e)`, each `match` or its changed, missing, and added counts with one `-` or `+` path line per drift, then `Changed outside scope` with its count and the same path markers. A refusal exits non-zero and leaves the working tree unchanged. Specification or End-to-end drift and a refusal exit non-zero; outside-scope changes alone exit 0.

## Obligations

- **Specification completeness.** Every behaviour, contract, limit, acceptance test, and file the rebuild needs is declared in `givn/ise.yaml` and reachable from the matched files.
- **Persisted-state continuity.** A replacement preserves persisted state and public contracts; a required manual migration is a blocked rebuild.
- **Implementation freedom.** Source code layout may change while declared behaviour, Component interfaces, persisted-state obligations, and technical limits stay satisfied.
- **Rebuild finding classification.** A corrective change records exactly one `Rebuild finding` outcome before any fix and names the artifact that is wrong.

## Optional manual clean-room audit

A **clean-room rebuild** is one rebuild execution without access to the
previous implementation: a rebuild deletes the replaceable `source:` code and
writes it again, and the Specification and black-box End-to-end tests are not
modified. A working-tree rebuild is not a clean-room rebuild, because the
previous implementation stays accessible in history. When the Specification's
fit for the checked cases must be proved, export the base revision with
`git archive <base-revision> | tar -x -C <dir>` or
`fossil tarball <base-revision> <file>`, delete the exported `source:` paths,
and rebuild there by hand without `.git` or `.fslckout`; this optional manual
audit outside Givn's commands proves the checked cases only, and Givn writes no
record and enforces nothing. A design that records `Rebuild access: clean-room`
gets a stderr warning saying that Givn does not automate or verify clean-room
isolation yet.

## The two records

| Record | Home | Content |
|---|---|---|
| `Ise rebuild decision` | the design's `## Decisions` ledger | one `Decides D<n>` entry naming the three axes (`Rebuild scope`, `Rebuild access`, `Rebuild outcome`) plus the affected consumers, persisted state, and rebuild boundary |
| `Rebuild finding` | the corrective change's proposal | exactly one outcome before any fix: `spec gap`, `implementation bug`, `e2e test bug`, or `irrelevant deviation`; it names the wrong artifact, not who found it |

Only `spec gap` is a gap in the Specification; an `e2e test bug` is a gap in the test, an `implementation bug` is a gap in the build, and an `irrelevant deviation` is no gap at all. A change that does not rebuild records no Ise rebuild decision.

{{#if ise.default_rebuild}}
## The skip source rule

A skip is valid only when the change has no planned and no actual path under `source:`. Inspect the planned paths in `proposal.md` and `design.md` and the actual change paths: committed, pending, and untracked changes; added, edited, and deleted paths; and both the old and the new path of a rename. A path is under `source:` when the existing `source:` matching in `givn/ise.yaml` covers it. The path name, the file extension, and the way the path is presented do not decide, and this rule adds no exception to that matching. An empty diff before implementation is no evidence, and a previous rebuild, green tests, or a rationale is not an exception. A concrete hit names the hit and forbids the skip. Unclear or contradictory evidence names the missing evidence and forbids the skip. Only a traceable no-hit finding permits the reviewed skip confirmation. Record the inspected paths and the concrete hit or the missing evidence in `design-review.md` as prose on a line separate from the exact `Rebuild skip confirmed: <reason>` marker line, and record the path finding in `design.md` under the enforced `Rebuild decision` record as prose separate from the `Rebuild skip reason:` line. Design review does not write `DESIGN-REVIEW: PASS` while the rule is open.
{{/if}}

`givn instructions steps` maps the runner to its stack instruction; `steps-rust` is one worked id.

The record rules are served by `givn instructions design --change <id>` and `givn instructions proposal --change <id>`; this instruction names the obligation, not a second copy.
