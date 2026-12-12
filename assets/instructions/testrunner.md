# Instruction: testrunner

The offline contract for the project's Gherkin test runner. Givn invokes the
commands configured in `givn/commands.yaml`; the runner executes the selected
`.feature` files and reports actual scenario counts. This instruction is
embedded in the binary and needs no network access.

## Environment

| Variable | Meaning |
|---|---|
| `GIVN_FEATURES` | Absolute path to the selected feature corpus. `givn check tasks` passes the change delta; `givn archive` passes the merged permanent corpus. |
| `GIVN_RESULT_FILE` | Absolute path the runner must create or overwrite on every invocation. Givn removes the previous file before launch. |

`verify.command` runs the `non_e2e` test level: scenarios not tagged `@e2e`.
`verify.e2e_command` runs only `@e2e` scenarios. Both receive the same
`GIVN_FEATURES` path, so each command selects its test level with its own tag filter.
Givn does not infer the test level from a command's name. Keep both commands in
`givn/commands.yaml`.

## Result file

Write one JSON object with four integer counts:

```json
{"total": 3, "passed": 3, "failed": 0, "skipped": 0}
```

The counts must reconcile: `passed + failed + skipped == total`. Unknown fields
are ignored. The file must describe the current invocation, not a previous run.

`givn test-result --total N --passed N --failed N --skipped N` writes this JSON
to `GIVN_RESULT_FILE` and refuses counts that do not reconcile. It does not
execute features or prove the counts.

`givn test-result --cucumber-json <path>` reads a standard Cucumber JSON report
and writes the same four counts to `GIVN_RESULT_FILE`. It ignores `background`
elements. A scenario counts as failed when any step, `before` hook, or `after`
hook reports `failed`, `undefined`, `pending`, or `ambiguous`; it counts as
skipped when a step reports `skipped`; otherwise it counts as passed. The two
input forms are mutually exclusive.

## Failure rule

Exit non-zero when any scenario is failed, undefined, pending, ambiguous, or
skipped. Exit non-zero for runner setup failures. A zero exit code with a
missing, unreadable, malformed, non-reconciling, zero-scenario, failed, or
skipped result blocks Givn. A command that exits 0 without a valid result is not
a passing run.

## Coverage

The archive coverage gate sets these variables for the configured coverage
commands:

| Variable | Meaning |
|---|---|
| `GIVN_COVERAGE_NON_E2E_PATH` | Path for the `non_e2e` test-level Cobertura report. |
| `GIVN_COVERAGE_E2E_PATH` | Path for the `e2e` test-level Cobertura report. |
| `GIVN_COVERAGE_OUTPUT_PATH` | Path for the merged Cobertura report. |

The measure command writes distinct `non_e2e` and `e2e` reports. The merge command
writes the output report. Copying one report to another path does not satisfy
the gate.
