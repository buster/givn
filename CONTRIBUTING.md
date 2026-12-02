# Contributing to Givn

Givn is a Rust CLI. `AGENTS.md` owns the agent quick start and code
conventions; this page owns the acceptance package, development scripts, and
self-dogfood sequence.

## Development scripts

```sh
cargo check
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
./run-tests.sh --non-e2e     # this repository's verify.command test level
./run-tests.sh --e2e         # this repository's verify.e2e_command test level
./measure-coverage.sh        # non-E2E and E2E Cobertura reports
./merge-coverages.sh         # merged report used by README badges/blocks
```

## Repository acceptance package

The `@e2e` level runs from the standalone `e2e` package. `e2e/Cargo.toml`
declares its own `[workspace]`, `publish = false`, and no dependency on the
`givn` crate; the root package excludes `e2e/**`. The package holds the runner,
every `@e2e` step definition, the fixtures, and the browser driver assets under
`e2e/browser/`. Feature files stay in `givn/specs/`.

| Script | Contract | Fails when |
|---|---|---|
| `./run-tests.sh --e2e` | Canonicalizes `GIVN_FEATURES`, `GIVN_RESULT_FILE`, and the binary directory to absolute paths, builds `givn` and `ready_fixture` unless `GIVN_BIN` names an executable, exports them as `GIVN_BIN` and `GIVN_READY_FIXTURE`, then runs `cargo test --locked --manifest-path e2e/Cargo.toml --test e2e_runner` with `e2e/` as the working directory. The package runner filters `@e2e`, excludes `@givn.removed`, fails on a skipped step, and writes the four-count result. | `e2e/Cargo.lock` names `givn`, `givn-config`, or `givn-core`; a step is skipped; `GIVN_BIN` is missing or not executable (exit 2 before any scenario) |
| `./measure-coverage.sh` | Builds the instrumented binary with `cargo llvm-cov run --no-report --locked --bin givn -- --version`, sets `LLVM_PROFILE_FILE`, and calls the same runner without rebuilding. Starts from a full coverage clean, so deleted or renamed sources cannot survive in the report. | A Cobertura report names a missing `src/` file |
| `scripts/qualify-givn-e2e.sh` | Copies the project working tree to a scratch directory, runs the suite green, applies one seeded product defect, requires failure, reverts, and requires green again. The working tree under test is never modified. | `cargo tree --manifest-path e2e/Cargo.toml` names a product crate, or any phase does not match |

`./run-tests.sh --e2e` names this repository's `e2e` test level; Givn does not
inspect the package shape. The package reads its parent directory as the project
root for read-only files a scenario asserts; `GIVN_ROOT` overrides it. The
archive coverage gate exports
`GIVN_COVERAGE_NON_E2E_PATH`, `GIVN_COVERAGE_E2E_PATH`, and
`GIVN_COVERAGE_OUTPUT_PATH` to the measure and merge scripts; both scripts fall
back to `coverage/*.xml` when run by hand.

## Self-dogfood after a change

After archiving a change and before starting the next one, update the local
tool from this checkout and regenerate the agent integrations:

```sh
cargo install --path . --locked --force
givn skills sync
givn instructions
./run-tests.sh --non-e2e
./run-tests.sh --e2e
```

The installed `$HOME/.cargo/bin/givn` must be the current checkout's binary.
Do not start the next change with stale Givn skills or a stale local binary.
