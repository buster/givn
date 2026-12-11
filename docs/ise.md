# Ise addon

**TL;DR:** The `ise` addon applies [The Ise Principle](https://iseprinciple.org) to a Givn project: the Source code of a component or the system is deleted from the working tree and rebuilt from the Specification. `givn ise clean` deletes that code; `givn ise check --since <revision> [<path>...]` confirms the Specification and End-to-end tests did not change and reports changes outside the rebuild scope. Version control keeps the previous state, so no external rebuild directory or record exists. `ise` is opt-in (`givn addons enable ise`), depends on no other addon, and the architecture-principles guidance is built-in core behavior.

A rebuild deletes the Source code that `givn/ise.yaml` marks replaceable. The builder writes that code again from the Specification and the retained tests, without copying the previous implementation. The test commands check the result, and `givn ise check` confirms that neither the Specification nor the End-to-end tests moved.

The canonical rules are served by `givn instructions ise`. This page is the entry point: the model, a compact Rust example, a Java/Maven sketch, and the rebuild commands.

## When `ise` pays off

`ise` pays off for a small Component with a clear Component interface, behavior rules recorded in the Specification, and executable checks that cover that behavior. Rebuild it on a routine schedule to find gaps before a replacement is needed. For ordinary test-driven development (TDD), `ise` adds nothing: the tests already drive the code in place, and no rebuild is planned.

## The model

`givn/ise.yaml` splits the project into two parts:

```text
keep: + e2e: + givn/ise.yaml   retained, read only
source:                         deleted by givn ise clean, then rebuilt
```

The Specification is exactly `keep:` + `e2e:` + `givn/ise.yaml`. `givn/ise.yaml` is an implicit Specification entry, so a clean never removes it; at least one `keep:` or `e2e:` entry is required before a clean, and `e2e:` stays disjoint from `source:`. A file the rebuild needs but the configuration leaves undeclared is a `missing ise.yaml entry`, not a `spec gap`: `spec gap` is only a `Rebuild finding` outcome. A declared retained path must survive `givn archive`, so name the archived path or another durable path. Key shapes, loader rules, and refusal cases are in [the reference](reference.md#givniseyaml).

The first effective enable of `ise`, and a managed upgrade that finds `ise` effective without the file, writes `keep:` with the durable Specification paths that already exist: behavior specifications, personas, domain vocabulary, reference documentation, architecture constraints, the context and scope, the design system, and the command and configuration contracts. An absent durable path is not named, generated and historical paths are never named, and `e2e:` and `source:` stay empty for the project to declare. The seed is a starting point; the project may edit the list.

## Maintaining the replaceable source

Inspect the project layout against `source:` before the first rebuild and in
every change. When a change adds, moves, or reveals a path inside a clearly
evidenced replaceable boundary, update `source:` in `givn/ise.yaml` in the same
change; reporting the gap is not maintenance. Givn never infers a `source:`
entry. A destructive root that the project and the change do not clearly
evidence needs human confirmation, and an existing `keep:` or `e2e:` entry
stays unchanged. An empty or stale `source:` is not a skip reason.
`guidance.default_rebuild` is a project setting, not a per-change skip switch;
editing it to avoid a rebuild decision is a design review finding. The
canonical rule is in `givn instructions ise`.

## Configured rebuild guidance

`givn/ise.yaml` accepts an optional `guidance:` mapping. The `scope`, `access`, and `outcome` values are advisory input to the `Ise rebuild decision` a change records. `givn instructions design`, `design-review`, `tasks`, and `review` append the resolved values and the enforced `Rebuild decision` fields under `## Configured Ise guidance` only when the project is on, the change lock is not false, and `default_rebuild: true` is active; the `ise` instruction documents the enforcement when active; `givn instructions steps` keeps its default and override rule without the axes. The appended enforcement prose is served only by that active section; the instruction assets carry active and inactive branches, and an inactive setting receives the prior text plus the source-maintenance rule. No gate enforces the three axes; the enforced gate reads `default_rebuild` and the rebuild evidence described below.

| Key | Default | Supported values |
| --- | --- | --- |
| `scope` | `component` | `component`, `system` |
| `access` | `working-tree` | `working-tree` |
| `outcome` | `adopt` | `adopt` |
| `fresh_subagent` | `false` | `true`, `false` |
| `default_rebuild` | `false` | `true`, `false` |

An absent section, an absent key, and a `null` section resolve to the defaults. `fresh_subagent` is the default rebuild context: `false` rebuilds in the current context, `true` starts a fresh subagent with no prior implementation context, and an explicit human request overrides either default without editing `givn/ise.yaml`. `default_rebuild` is a project setting, not a per-change skip switch: `false` means a new change rebuilds only when it explicitly records a rebuild decision; `true` activates the enforced `Rebuild decision` only when the project has `ise` enabled and the change lock does not record `ise:false`, so every opt-in change records a rebuild decision and its applicable evidence or reviewed skip confirmation. A project-wide off dominates the lock: a project-off lock-true change keeps every Ise function and the new enforcement off; a project-on lock-false change also keeps both off. `access: clean-room` and `outcome: discard` are unsupported guidance values, and the loader refuses them by naming the field and the supported values. `clean-room` is a valid design value that warns; see [Clean-room audit](#clean-room-audit). Defaults, refusal cases, and the `givn upgrade` backfill are in [the reference](reference.md#givniseyaml).

## Rebuild execution

A rebuilding change records `Rebuild execution: fresh context` or `same context`, with the reason when a requested fresh context cannot start, inside its `Ise rebuild decision`. The value follows the configured `guidance.fresh_subagent` default unless the human explicitly requests the other context; an explicit request overrides the default and never edits `givn/ise.yaml`. `Rebuild execution` is not a rebuild axis. In the active enforcement path, the served design text states that the `Rebuild execution:` marker is part of the enforced `Rebuild decision` data in `## Decisions`; the parser reads valid marker lines in that section and imposes no separate placement rule. The three-axis execution note stays advisory. When `default_rebuild: true` is enforced, the gate requires the same value in `review.md` and a change-scoped recorded session title or subagent name for a `fresh context` claim; a name-only session entry or a same-named entry from another change does not match. a change that does not rebuild records none. The fresh context receives only the change id, the Specification paths, the test commands, and the `ise` instruction reference: no deleted code, no design notes about the previous implementation, no producing conversation. Design review reports a missing value, an edit to the configured default for a one-off request, or a `fresh context` claim without a fresh-context start task, as a finding. See [the glossary](glossary.md).

## What the evidence proves

The gate selects the latest executed clean for the change instance and requires a later `givn ise check --since` against that clean's base. Each targeted entry must have a successful Givn command entry with the same process-local `invocation`, and the check entry's declared targets must equal the latest clean's declared targets; an empty check set cannot cover a non-empty clean. A later clean with new removals and no later check blocks even when an earlier clean/check pair was valid. The evidence proves a non-empty clean at the recorded base revision, a matching removed path for every declared target, the removed count, and the later frozen-set match. It does not prove implementation provenance, that the replacement was written from the Specification, that the old implementation was not restored, that the declared targets were actually rebuilt, or that the tests passed. The verification receipt and review cover tested behavior. A fresh-context session or subagent record is a recorded reference; it does not prove that the rebuild ran in that context or that the context was uncontaminated.

## Rebuild and confirm

1. Commit the Specification or delta, including `givn/ise.yaml`, and use that revision as `<base-revision>`. `givn ise clean` reads the current revision's `givn/ise.yaml` and refuses when the working copy is absent from or differs from that revision.
2. Run `givn ise clean [<path>...]` to remove the replaceable source.
3. Rebuild from the Specification without reading branch, tag, stash, reflog, or remote history.
4. Run `verify.command` and `verify.e2e_command`, then run `givn ise check --since <base-revision> [<path>...]`.
5. Adopt the result through the change, or discard it. Read the discard warning in `givn instructions ise` before running any restore command.

## Declare the Specification: Rust

Every entry is a project-relative path or glob.

```yaml
keep:
  - "givn/specs/**"
  - "docs/glossary.md"
  - "assets/templates/**"
  - "Cargo.toml"
  - "Cargo.lock"
  - "rust-toolchain.toml"
e2e:
  - "e2e"
source:
  - "src/**"
  - "tests/**"
```

Remove one Component, rebuild it, then confirm the Specification is unchanged:

```sh
givn ise clean src/parser tests/parser
givn ise check --since <base-revision> src/parser tests/parser
```

The runner writes the four counts to `GIVN_RESULT_FILE` for the feature path in `GIVN_FEATURES`; see [Testrunner protocol](reference.md#testrunner-protocol).

## Declare the Specification: Java with Maven

Keep the product in a normal Maven layout and give the End-to-end tests their own Maven project. The `e2e/` module depends on no product artifact and asserts only the published CLI output.

```yaml
# givn/ise.yaml
keep: ["givn/specs/**", "docs/glossary.md", "pom.xml"]
e2e: ["e2e"]
source: ["src/main/java/**", "src/test/java/**"]
```

`verify.command` runs `mvn test` with the Cucumber features and glue, filters `not @e2e`, and reconciles the JSON report through `givn test-result --cucumber-json`. `verify.e2e_command` builds the product with `-DskipTests package` and runs the separate `e2e/pom.xml` project with `@e2e`. Add `target/` to `.gitignore`. The complete Maven configuration is in the [Java/Maven quick start](java-quickstart.md); the test-level contract is in [the reference](reference.md#testrunner-protocol).

Remove one Component, rebuild it, then confirm the Specification is unchanged:

```sh
givn ise clean src/main/java/com/example/pricing src/test/java/com/example/pricing
givn ise check --since <base-revision> src/main/java/com/example/pricing src/test/java/com/example/pricing
```

The component command executes the retained Gherkin corpus. A green End-to-end suite never substitutes for the component corpus.

## Changed outside scope

`givn ise check` reads the selected backend's content paths (tracked files plus untracked, non-ignored files); `Changed outside scope` is advisory and exits 0, while Specification or End-to-end drift exits non-zero. The full output contract is in [the reference](reference.md#ise-rebuild-commands).

## Clean-room audit

A clean-room rebuild removes the previous implementation from the rebuild environment: export a revision into a fresh temporary directory, delete the declared source roots there, and rebuild by hand. The export has no `.git` or `.fslckout`, so Givn's commands cannot run inside it. A design that records `Rebuild access: clean-room` gets a stderr warning: Givn does not automate or verify clean-room isolation yet.

```sh
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
git archive <base-revision> | tar -x -C "$workdir"
rm -rf "$workdir/src/main/java" "$workdir/src/test/java"
```

The Fossil equivalent uses `fossil tarball <base-revision> "$workdir/base.tar"`. A clean-room rebuild proves the Specification was sufficient for the cases the checks cover, not every case, and Givn writes no record. Because `tests/**` sits under `source:` and is rewritten, only the frozen `e2e:` suite protects against weakened assertions in the rewritten Component tests.

## Routine rebuild

Givn runs no scheduler: the rebuild cadence belongs to the team or CI calendar. A routine rebuild without a Specification delta either discards the replacement (`Rebuild outcome: discard`) or adopts it as `Behavior change: none` with `.givn-skip` for `specs`. `Strangler Ise` starts with `givn-reverse-engineer`: characterize the existing Component's behavior, review it as domain behavior, then rebuild it with `givn ise clean <path>`. The served procedure is in `givn instructions ise`.

## References

- Served rules: `givn instructions ise`
- Ise configuration: [`givn/ise.yaml`](../givn/ise.yaml)
- Worktree rebuild decision: [`docs/arc42/adr/ADR-081-worktree-first-ise-rebuild.md`](arc42/adr/ADR-081-worktree-first-ise-rebuild.md)
- Rebuild scenarios: [`givn/specs/rebuild-in-working-tree/`](../givn/specs/rebuild-in-working-tree/)
- Command reference: [`docs/reference.md`](reference.md#ise-rebuild-commands)
- Reverse engineering entry: `givn-reverse-engineer`

*[Documentation index](INDEX.md)*
