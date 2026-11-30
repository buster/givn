# Ise addon

**TL;DR:** The `ise` addon applies [The Ise Principle](https://iseprinciple.org) to a Givn project. The Specification stays declared while the code under `source:` is replaceable in the working tree. `givn ise clean` removes that code, and `givn ise check --since <revision> [<path>...]` confirms the Specification and End-to-end tests stayed frozen and reports changes outside the rebuild scope. Version control protects the previous state, so no external rebuild directory or record exists. `ise` is opt-in: run `givn addons enable ise`. It depends on no other addon; the architecture-principles guidance is built-in core behavior.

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

The Specification is exactly `keep:` + `e2e:` + `givn/ise.yaml`. The `keep:` key stays the declaration for retained files; it is not renamed.

| Key | Holds |
|---|---|
| `keep` | The retained files: behavior specifications including the `@e2e` scenarios, served instruction text, vocabulary and structural model, templates and static assets, build manifests and contracts, and technical limits |
| `e2e` | The End-to-end (E2E) package: runner and every `@e2e` step definition |
| `source` | The replaceable roots |

`givn/ise.yaml` itself is an implicit Specification entry, so a clean never removes it. At least one `keep:` or `e2e:` entry must be declared before a clean, and the `e2e:` entries stay disjoint from `source:`. A file the rebuild needs that the configuration leaves undeclared is a `missing ise.yaml entry`, not a `spec gap`; `spec gap` is only a `Rebuild finding` outcome. A declared entry must survive `givn archive`: name the archived path or another durable path.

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

Remove one Component, rebuild it, then confirm the freeze:

```sh
givn ise clean src/parser tests/parser
givn ise check --since <base-revision> src/parser tests/parser
```

The runner writes the four counts to `GIVN_RESULT_FILE` for the feature path in `GIVN_FEATURES`; see [Testrunner protocol](reference.md#testrunner-protocol).

## Declare the Specification: Java with Maven

Keep the product in a normal Maven layout and give the End-to-end tests their own Maven project. The `e2e/` module depends on no product artifact and asserts only the published CLI output.

```text
price-calculator/
├── .gitignore                  # target/
├── pom.xml                     # product build and component tests
├── givn/ise.yaml
├── givn/commands.yaml
├── givn/specs/                 # retained Gherkin corpus
├── src/main/java/com/example/pricing/PriceCalculator.java
├── src/test/java/com/example/pricing/PriceCalculatorTest.java
└── e2e/
    ├── pom.xml                 # own Maven project, no product dependency
    └── src/test/java/com/example/pricing/e2e/PriceCalculatorE2eTest.java
```

```yaml
# givn/ise.yaml
keep: ["givn/specs/**", "docs/glossary.md", "pom.xml"]
e2e: ["e2e"]
source: ["src/main/java/**", "src/test/java/**"]
```

```yaml
# givn/commands.yaml
verify:
  command: >-
    mvn -q test
    -Dcucumber.features="$GIVN_FEATURES"
    -Dcucumber.glue="com.example.pricing.steps"
    -Dcucumber.filter.tags="not @e2e"
    -Dcucumber.plugin="json:target/cucumber.json"
    -Dsurefire.includeJUnit5Engines=cucumber;
    status=$?;
    givn test-result --cucumber-json target/cucumber.json || status=$?;
    exit $status
  e2e_command: >-
    mvn -q -DskipTests package &&
    mvn -q -f e2e/pom.xml test
    -Dcucumber.features="$GIVN_FEATURES"
    -Dcucumber.glue="com.example.pricing.e2e.steps"
    -Dcucumber.filter.tags="@e2e"
    -Dcucumber.plugin="json:e2e/target/cucumber.json"
    -Dsurefire.includeJUnit5Engines=cucumber;
    status=$?;
    givn test-result --cucumber-json e2e/target/cucumber.json || status=$?;
    exit $status
```

Add `target/` to `.gitignore`, so build output never enters the content-path view. `verify.e2e_command` builds the product before the End-to-end module runs, so the suite tests a fresh JAR rather than a stale one. Both commands read `GIVN_FEATURES`, select their test level with the tag filter, and reconcile the Cucumber JSON report into `GIVN_RESULT_FILE` through `givn test-result --cucumber-json`. The component command and the `@e2e` step definitions follow the [Testrunner protocol](reference.md#testrunner-protocol); the `non_e2e` and `e2e` test levels stay separate. The full Maven setup is in the [Java/Maven quick start](java-quickstart.md).

Remove one Component, rebuild it, then confirm the freeze:

```sh
givn ise clean src/main/java/com/example/pricing src/test/java/com/example/pricing
givn ise check --since <base-revision> src/main/java/com/example/pricing src/test/java/com/example/pricing
```

The component command executes the retained Gherkin corpus. A green End-to-end suite never substitutes for the component corpus.

## Changed outside scope and the SCM view

`givn ise check` reads the selected backend's content paths: tracked files plus untracked, non-ignored files. Ignored files are not part of that view. A changed ignored file therefore never appears under `Changed outside scope`, and an ignored Specification input is invisible to the check until it stops being ignored. `Changed outside scope` is advisory and exits 0; Specification or End-to-end drift exits non-zero.

## Clean-room audit

A clean-room rebuild removes the previous implementation from the rebuild environment. Export a revision into a fresh temporary directory, delete the declared source roots there, and rebuild by hand. The export has no `.git` or `.fslckout`, so Givn's commands cannot run inside it. A design that records `Rebuild access: clean-room` gets a stderr warning: Givn does not automate or verify clean-room isolation yet.

```sh
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
git archive <base-revision> | tar -x -C "$workdir"
rm -rf "$workdir/src/main/java" "$workdir/src/test/java"
```

The Fossil equivalent:

```sh
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
fossil tarball <base-revision> "$workdir/base.tar"
tar -xf "$workdir/base.tar" -C "$workdir"
rm -rf "$workdir/src/main/java" "$workdir/src/test/java"
```

A clean-room rebuild proves the Specification was sufficient for the cases the checks cover, not for every case. Givn writes no record for it.

Because `tests/**` sits under `source:` and is rewritten during the rebuild, only the frozen `e2e:` suite protects against weakened assertions in the rewritten Component tests. A green Component suite is not independent evidence that its own assertions still match the original intent.

## Routine rebuild

Givn runs no scheduler: the rebuild cadence belongs to the team or CI calendar. A routine rebuild without a Specification delta runs in one of two ways:

- **Discard.** Run the rebuild as `Rebuild outcome: discard`. Nothing enters the project; a finding opens a follow-up change that records a `Rebuild finding`.
- **Adopt.** Run it as `Behavior change: none` with `.givn-skip` for `specs`. The replacement enters through the normal change checks.

`Strangler Ise` starts with `givn-reverse-engineer`: characterize the existing Component's behavior, review it as domain behavior, then rebuild it with `givn ise clean <path>`.

## References

- Served rules: `givn instructions ise`
- Ise configuration: [`givn/ise.yaml`](../givn/ise.yaml)
- Worktree rebuild decision: [`docs/arc42/adr/ADR-081-worktree-first-ise-rebuild.md`](arc42/adr/ADR-081-worktree-first-ise-rebuild.md)
- Rebuild scenarios: [`givn/specs/rebuild-in-working-tree/`](../givn/specs/rebuild-in-working-tree/)
- Command reference: [`docs/reference.md`](reference.md#ise-rebuild-commands)
- Reverse engineering entry: `givn-reverse-engineer`

*[Documentation index](INDEX.md)*
