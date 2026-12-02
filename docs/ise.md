# Ise addon

**TL;DR:** The `ise` addon applies [The Ise Principle](https://iseprinciple.org) to a Givn project. The Source code of a component or the system is deleted from the working tree and rebuilt from the Specification. `givn ise clean` deletes that code, and `givn ise check --since <revision> [<path>...]` confirms the Specification and End-to-end tests did not change and reports changes outside the rebuild scope. Version control protects the previous state, so no external rebuild directory or record exists. `ise` is opt-in: run `givn addons enable ise`. It depends on no other addon; the architecture-principles guidance is built-in core behavior.

In practice, a rebuild deletes the Source code that `givn/ise.yaml` marks as replaceable. The builder writes that code again from the Specification and the retained tests, without copying the previous implementation. The test commands check the result, and `givn ise check` confirms that neither the Specification nor the End-to-end tests moved.

The canonical rules are served by `givn instructions ise`. This page is the entry point: the model, a compact Rust example, a Java/Maven structure sketch, and the rebuild commands.

## When `ise` pays off

`ise` pays off for a small Component with a clear Component interface, behavior rules recorded in the Specification, and executable checks that cover that behavior. Rebuild it on a routine schedule to find gaps before a replacement is needed. For ordinary test-driven development (TDD), `ise` adds nothing: the tests already drive the code in place, and no rebuild is planned.

## The model

`givn/ise.yaml` splits the project into two parts:

```text
keep: + e2e: + givn/ise.yaml   retained, read only
source:                         deleted by givn ise clean and rebuilt
```

The Specification is exactly `keep:` + `e2e:` + `givn/ise.yaml`; `keep:` stays
the declaration for retained files. `givn/ise.yaml` is an implicit
Specification entry, so a clean never removes it. At least one `keep:` or
`e2e:` entry must be declared before a clean, and the `e2e:` entries stay
disjoint from `source:`. A file the rebuild needs that the configuration leaves
undeclared is a `missing ise.yaml entry`, not a `spec gap`; `spec gap` is only a
`Rebuild finding` outcome. A declared retained path must survive `givn archive`:
name the archived path or another durable path. The key shapes and loader rules
are in [the reference](reference.md#givniseyaml).

## Configured rebuild guidance

`givn/ise.yaml` accepts an optional `guidance:` mapping. The values are advisory
input to the `Ise rebuild decision` a change records: `givn instructions design`
and `givn instructions ise` append them under `## Configured Ise guidance`,
`givn instructions steps` appends the fresh-subagent instruction only, and no
gate enforces them. The term is defined in [the glossary](glossary.md).

| Key | Default | Supported values |
| --- | --- | --- |
| `scope` | `component` | `component`, `system` |
| `access` | `working-tree` | `working-tree` |
| `outcome` | `adopt` | `adopt` |
| `fresh_subagent` | `false` | `true`, `false` |
| `default_rebuild` | `false` | `true`, `false` |

An absent section, an absent key, and a `null` section resolve to the defaults.
`design` and `ise` list the three axis values and the `Default rebuild` line;
`steps` carries only the fresh-subagent instruction, and only when the value is
`true`. A `true` `fresh_subagent` value also tells the rebuild to run in a fresh
subagent with no prior implementation context, so the rebuild relies on the
frozen Specification and tests. `default_rebuild: false` states that a new
change rebuilds only when it explicitly records a rebuild decision;
`default_rebuild: true` states that a new change is expected to rebuild by
default.

The loader refuses an unsupported value by naming the field and the supported
values, and leaves the file bytes unchanged:

- `access: clean-room` and `outcome: discard` are unsupported.
- An unknown `scope` value such as `module` is unsupported.
- An unknown nested key such as `mode` is refused by the strict schema.
- A non-boolean `fresh_subagent` such as `"yes"` is unsupported.
- A non-boolean `default_rebuild` such as `"yes"` is unsupported.

`clean-room` is a valid design value that receives a warning, not a valid
guidance value; see [Clean-room audit](#clean-room-audit).

`givn addons enable ise` writes `givn/ise.yaml` from the scaffold, including
this block, when the file is absent, and an existing file is preserved.
While `ise` is effective, `givn upgrade` backfills the setting once in two
shapes. A file without a top-level `guidance:` key receives the whole block:
the existing `keep:`, `e2e:`, and `source:` entries and comments stay
byte-for-byte, the block follows one blank line, and the file joins the managed
revision. A block-style `guidance:` block without `default_rebuild` receives
the comment and the `default_rebuild: false` line inside the block, after the
last declared guidance key, with every other byte preserved. A `guidance:`
block that already declares `default_rebuild`, a flow-style `guidance:` block,
a flow-style top-level mapping, and an unparsable document stay byte-for-byte,
are reported project-owned, and are not staged. With `ise` disabled,
`givn upgrade` reads and writes nothing.

## Rebuild execution

A rebuilding change whose served guidance requires a fresh context
(`guidance.fresh_subagent: true`) records one `Rebuild execution` value of
`fresh context`, or `same context` with the reason, inside its
`Ise rebuild decision` entry and beside the three axis lines:

| Value | Meaning |
| --- | --- |
| `fresh context` | The rebuild runs in a context that holds no prior implementation detail. The first task of the rebuild batch starts that context with the handover rule below. |
| `same context` | The harness cannot start a fresh context. The entry records the reason and the rebuild continues in the authoring context. |

`Rebuild execution` is not a rebuild axis, and no gate reads it. A change that
does not rebuild records no `Rebuild execution` value.

The fresh context receives only the change id, the Specification paths, the
test commands, and the reference to `givn instructions ise`. It receives
neither the deleted code, nor design notes about the previous implementation,
nor the producing conversation. The sequence in `givn instructions ise` names
this step before the rebuild step.

Design review reports a missing `Rebuild execution` value as a finding while
the served guidance requires a fresh context. Review reports a claim of
`fresh context` without a fresh-context start task as a finding.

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

Keep the product in a normal Maven layout and give the End-to-end tests their
own Maven project. The `e2e/` module depends on no product artifact and asserts
only the published CLI output.

```yaml
# givn/ise.yaml
keep: ["givn/specs/**", "docs/glossary.md", "pom.xml"]
e2e: ["e2e"]
source: ["src/main/java/**", "src/test/java/**"]
```

`verify.command` runs `mvn test` with the Cucumber features and glue, filters
`not @e2e`, and reconciles the JSON report through
`givn test-result --cucumber-json`. `verify.e2e_command` builds the product
with `-DskipTests package` and runs the separate `e2e/pom.xml` project with
`@e2e`. Add `target/` to `.gitignore`. The complete Maven configuration is in
the [Java/Maven quick start](java-quickstart.md); the test-level contract is in
[the reference](reference.md#testrunner-protocol).

Remove one Component, rebuild it, then confirm the Specification is unchanged:

```sh
givn ise clean src/main/java/com/example/pricing src/test/java/com/example/pricing
givn ise check --since <base-revision> src/main/java/com/example/pricing src/test/java/com/example/pricing
```

The component command executes the retained Gherkin corpus. A green End-to-end
suite never substitutes for the component corpus.

## Changed outside scope and the SCM view

`givn ise check` reads the selected backend's content paths: tracked files plus
untracked, non-ignored files. Ignored files are invisible to the check until
they stop being ignored. `Changed outside scope` is advisory and exits 0;
Specification or End-to-end drift exits non-zero. The full output contract is in
[the reference](reference.md#ise-rebuild-commands).

## Clean-room audit

A clean-room rebuild removes the previous implementation from the rebuild
environment: export a revision into a fresh temporary directory, delete the
declared source roots there, and rebuild by hand. The export has no `.git` or
`.fslckout`, so Givn's commands cannot run inside it. A design that records
`Rebuild access: clean-room` gets a stderr warning: Givn does not automate or
verify clean-room isolation yet.

```sh
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
git archive <base-revision> | tar -x -C "$workdir"
rm -rf "$workdir/src/main/java" "$workdir/src/test/java"
```

The Fossil equivalent uses `fossil tarball <base-revision> "$workdir/base.tar"`.
A clean-room rebuild proves the Specification was sufficient for the cases the
checks cover, not every case; Givn writes no record. Because `tests/**` sits
under `source:` and is rewritten, only the frozen `e2e:` suite protects against
weakened assertions in the rewritten Component tests.

## Routine rebuild

Givn runs no scheduler: the rebuild cadence belongs to the team or CI calendar.
A routine rebuild without a Specification delta either discards the replacement
(`Rebuild outcome: discard`; a finding opens a follow-up change) or adopts it as
`Behavior change: none` with `.givn-skip` for `specs`. `Strangler Ise` starts
with `givn-reverse-engineer`: characterize the existing Component's behavior,
review it as domain behavior, then rebuild it with `givn ise clean <path>`.
The served procedure is in `givn instructions ise`.

## References

- Served rules: `givn instructions ise`
- Ise configuration: [`givn/ise.yaml`](../givn/ise.yaml)
- Worktree rebuild decision: [`docs/arc42/adr/ADR-081-worktree-first-ise-rebuild.md`](arc42/adr/ADR-081-worktree-first-ise-rebuild.md)
- Rebuild scenarios: [`givn/specs/rebuild-in-working-tree/`](../givn/specs/rebuild-in-working-tree/)
- Command reference: [`docs/reference.md`](reference.md#ise-rebuild-commands)
- Reverse engineering entry: `givn-reverse-engineer`

*[Documentation index](INDEX.md)*
