# Givn workflow

Givn is a spec-driven workflow: the `.feature` file is the executable
specification, its owning use case supplies the domain contract, and state is
derived from files on disk. Contracts live in [the reference](reference.md);
step obligations are served by `givn instructions <id>`.

![Givn change lifecycle from givn-start to archive](workflow.svg)

```mermaid
flowchart LR
    start[givn-start] -->|answer or direct work| stop[stop]
    start -->|formal change| propose
    start -->|domain discovery| ideation[givn-ideation] --> propose
    propose --> specs --> design --> arc42[arc42-docs] --> dr[design-review] --> tasks --> implement --> review --> archive
```

`arc42-docs` appears when the arc42 addon is enabled (the default); the graph is
configurable in `givn/config.yaml`. Skills are target-specific (see
[Agent skills and targets](reference.md#agent-skills-and-targets)). Start with
`givn-start` for new work; it may stop with an answer or direct work, or route to
`givn new <change-id>`, `givn-propose`, or `givn-ideation`. Ideation produces use
cases and change seeds under `givn/ideation/<topic>/` and has no gate.
`givn-challenge` examines any artifact with evidence and is not a gate.

## Clean trunk and change branches

The default-enabled `clean-trunk` addon keeps the default branch free of
unarchived changes. This helps prevent a common failure mode: starting a new
change while an earlier change is still unarchived, or working directly on the
default branch. Unarchived changes can conflict with permanent specs that rely
on implemented-but-not-archived behavior and break the tested, measured
specification corpus.

1. Start on a clean default branch (`main`/`master` for Git, `trunk` for
   Fossil) with no active change or unproven archive candidate.
2. Run `givn new <slug>`; Givn creates and switches to `givn/<slug>`.
3. Develop and archive the change on `givn/<slug>`.
4. Rebase on the default branch and fast-forward merge the archived result.

`givn new` and `givn archive` refuse with the blocking condition, offending
change or branch, and next action when this sequence cannot run. Disable the
addon with `givn addons disable clean-trunk`; disabled, new-change and archive
behavior are unchanged.

## Initial adoption and artifact ownership

For a fresh project, start with `givn-start`. The first product change wires the
runner, coverage commands, and run declaration. Setup failures such as a missing
binding, dependency, or result file are not the observed RED: make the adapter
execute the selected features and write valid results, then observe the behavior
assertion fail.

For an existing project, an initial formal change inventories architecture,
domain, and persona material, maps it to the owners below, reconciles
contradictions, and records unknowns. Public-boundary E2E testing is required;
full legacy characterization is not.

| Artifact | Owns | Must not become |
| --- | --- | --- |
| Proposal | Problem, intended outcome, scope, rationale | A second technical design |
| Use case | Actor goal, boundaries, system guarantees | Implementation details or copied scenarios |
| Feature | Executable examples of observable behavior | An implementation plan |
| Change design | Implementation approach, alternatives, consequential decisions | A copy of the architecture manual |
| Arc42 and ADRs | Durable architecture and lasting decisions | A chronological log of every change |
| Persona | Relevant user context, needs, goals, constraints | Another behavior specification |
| Tasks | Batches, execution evidence, revision references | A rewritten proposal or design |
| Review | Findings, overlap classifications, evidence references, verdict | A transcript or copy of every result |

An affected/unaffected Arc42 assessment owns architecture impact; design and
review link to it. Vocabulary lives in `docs/glossary.md`; structure in
`docs/domain-model.md`; use-case identity and review criteria in
[use-case-model.md](use-case-model.md).

## Behavior batches

Related scenarios form one batch with one test, implementation, and refactor
phase, then one commit. Record an observed RED before a production edit: failure
on the assertion, not on a missing binding, fixture, import, or environment. A
test that passes immediately only protects an already-satisfied requirement.
Never reconstruct RED or rewrite history. Commit explicit paths; tick a scenario
box when tests pass and the batch commit is recorded. Mechanics:
`givn instructions steps` and `givn instructions tasks`.

## Gates

Three lifecycle gates stop progress and write or validate receipts:

| Gate | Command | Blocks |
|---|---|---|
| Change verification | `givn check tasks --change <id>` | non-removed `@wip`, missing or unreachable scenario commits, a dirty tree, a failing delta suite; writes the receipt |
| Review | `givn check review --change <id>` | integrity failures, an unconfigured run declaration, change-scoped lint failures, undisclosed retirement, invalid capability placement, unresolved overlap classifications, a stale receipt, missing scenario commits |
| Archive | `givn archive --change <id>` | incomplete tasks, review, or arc42-docs; unsigned design-review; unbound delta steps; failed hooks; unconfigured run declaration; incomplete README; invalid use-case or delta documents; interaction-inventory mismatch; missing E2E runner when `@e2e` is in scope; merge conflicts or stale narrative bases; red test levels; failing coverage gate; a tested tree that moved |

Other commands fail closed on their own input without advancing lifecycle state:
`givn lint` reports static findings and exits non-zero (review runs its
change-scoped form); `givn commit` refuses an empty selection or an outside path;
`givn readme check` reports placeholders and damaged managed blocks. A
configured `post` hook adds checks but cannot weaken a mandatory one.

## Verification and recovery

`givn check tasks` runs each applicable delta level (`verify.command` for
non-`@e2e`, `verify.e2e_command` for `@e2e`). Each runner receives
`GIVN_FEATURES` and `GIVN_RESULT_FILE` and writes a fresh, reconciling four-count
result; the receipt binds revision, features, commands, and content. Review
validates the receipt without tests. Archive runs the levels once against the
merged candidate and is forward-only: a failure leaves an unproven candidate,
repair and rerun, completed levels may be reused. See [Verification and recovery](reference.md#verification-and-recovery) and `givn instructions testrunner`.

`givn status` reports that change receipt as a `Changed-scenario verification`
block with `Receipt:` and `Required by:`. Before the `tasks` artifact is
complete the receipt is `not created yet (first required in tasks)`; `Required
by:` names `givn check review` and `givn archive`, the commands that reject a
missing or stale receipt later. Valid receipts say they are valid for the current
inputs, or only documentation changed since the test; invalid receipts say
missing, stale, cannot be read, or cannot be checked, and stale or missing
states include the `givn check tasks --change <id>` rerun command. A
no-behavior-change change says not required. Status runs no verification and
mutates nothing.

## Reverse engineering

Without baseline specs: `givn-reverse-engineer` → `givn-characterize` → archive.
Scaffold with `givn new <id> --skip proposal,design,design-review` and put the
interface strategy in `tasks.md`. Characterization corrects the spec, never the
code; suspected bugs carry a `TODO: REVERSE-ENGINEERING NOTE:` marker.

## What the gates do not check

- Design review, Persona judgment, and planning completeness are self-reported; status treats an existing file as done.
- The task gate checks revision identity and reachability, not the diff; the strict-mode proof covers undefined and pending steps only, and review checks implementation evidence.
- A runner honors `GIVN_FEATURES`; the project owns that contract.

## Where to go next

- [Reference](reference.md): CLI, configuration, skills, addons, runner and receipt formats.
- [Use-case model](use-case-model.md), [outline](outline.md), [development record](development-report.md), [architecture](arc42/README.md), [manual 1.0 transition](migrations/README.md).

*[Documentation index](INDEX.md)*
