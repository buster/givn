# Design: simplify-e2e-runner-command

Behavior change: none

## Technical decision

Keep the existing POSIX shell runner and two-tier contract. Remove only the
`--package` branch and the bare-`--e2e` refusal from `run-tests.sh`.

The parser becomes:

```text
scope=all
while [ "$#" -gt 0 ]; do
    case "$1" in
        --e2e|--non-e2e) scope=${1#--} ;;
        *) usage ;;
    esac
    shift
done
```

`--e2e` sets `scope=e2e`; the existing `run_e2e` function hardcodes
`e2e/Cargo.toml`, `target/e2e-package`, and `e2e_runner`. No value is selected
by a package flag because the repository has one E2E root.

The usage string becomes `[--e2e|--non-e2e]`. The header documents default,
regular-only, and E2E-only scopes.

## Architecture impact

The change removes a dead input from the repository's verification adapter. It
does not alter the product binary, the `e2e` package, the Cargo workspace
boundary, feature selection, environment variables, or the result contract.

Affected live surfaces:

| Surface | Change |
|---|---|
| `run-tests.sh` | Remove `package` variable, `--package` case, value validation, and bare-`--e2e` refusal. |
| `givn/commands.yaml` | `e2e_command` becomes `./run-tests.sh --e2e`. |
| CI and release | Use the canonical command. |
| Coverage measurement | Use the canonical command. |
| Maintainer qualification script | Use the canonical command. |
| Agent self-dogfood | Use the canonical command. |
| Reference and arc42 docs | Remove the old command and the retired runner-target rationale. |
| E2E harness messages | Print the canonical command. |

No Component interface is introduced or changed. The repository script is an
adapter around two existing test commands; it owns no product capability.

## Data model

None.

## Test runner

The retained component corpus runs with `./run-tests.sh --non-e2e`. The
standalone acceptance package runs with `./run-tests.sh --e2e`. Both commands
keep the existing strict nextest/Cucumber configuration and the same
`GIVN_FEATURES` and `GIVN_RESULT_FILE` handling.

No delta scenario exists because this is a maintenance change with `specs`
skipped. The retention check is the repository corpus itself: a full
`./run-tests.sh --non-e2e` and `./run-tests.sh --e2e` must pass after the edit.

## Decisions

The proposal records no open questions. No Ise rebuild decision applies.

## Use-case traceability

No product use case or Persona is touched. The repository runner is not a
product capability.

## Risks

| Risk | Mitigation |
|---|---|
| A live reference keeps the old command and teaches the rejected form. | `rg -n -- '--package e2e'` must return only historical records after the edit. |
| Changing `verify.e2e_command` invalidates an active receipt. | Check `givn/changes/` before editing; the change itself is the only active change. |
| A caller depends on the removed form. | The script is repository-local and excluded from the published crate; update every live caller in the same batch. |
| The two tiers accidentally change selection. | Keep `run_e2e`, `regular_tags`, and both commands unchanged; verify both tiers run. |
| GitHub CI does not run on `1.0.0rc1`. | Validate locally; CI still triggers from `main` until the branch merges. |
