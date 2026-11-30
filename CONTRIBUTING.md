# Contributing to Givn

Givn is a Rust CLI. `AGENTS.md` carries the agent-facing quick start and code
conventions; this page owns the repository's acceptance package, development
scripts, and self-dogfood sequence.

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

`measure-coverage.sh` starts with a full coverage clean, so deleted or renamed
sources cannot survive in the report. It rejects a Cobertura report that names
a missing `src/` file.

## Repository acceptance package

Givn's own `@e2e` test level is the standalone `e2e` package. `e2e/Cargo.toml`
declares its own `[workspace]`, `publish = false`, and no dependency on the
`givn` crate; the root package `exclude` list holds `e2e/**`. The package holds
the runner, every `@e2e` step definition, the fixtures, and the browser driver
assets under `e2e/browser/`. Feature files stay in `givn/specs/`.

`./run-tests.sh --e2e` canonicalizes `GIVN_FEATURES`,
`GIVN_RESULT_FILE`, and the binary directory to absolute paths, builds `givn`
and `ready_fixture` unless `GIVN_BIN` already names an executable, exports both
paths, and runs `cargo test --locked --manifest-path e2e/Cargo.toml --test
e2e_runner` in one process with `e2e/` as the working directory. The command
names the `e2e` test level for this repository's script; Givn does not inspect
its shape. The package runner first reads `e2e/Cargo.lock` and exits 2 when a
`[[package]]` named `givn`, `givn-config`, or `givn-core` appears, then filters
`@e2e`, excludes `@givn.removed`, fails on a skipped step, and writes the
four-count result. A missing or non-executable `GIVN_BIN` exits 2 before any
scenario runs.

`measure-coverage.sh` exports the instrumented binary it builds with
`cargo llvm-cov run --no-report --locked --bin givn -- --version`, sets
`LLVM_PROFILE_FILE`, and calls the same runner; the runner does not rebuild.

`scripts/qualify-givn-e2e.sh` copies the project working tree to a scratch
directory, requires `cargo tree --manifest-path e2e/Cargo.toml` to name no
product crate, runs the suite green, applies one seeded product defect,
requires the suite to fail, reverts the defect, and requires the suite to pass
again. The project working tree under test is never modified.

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
