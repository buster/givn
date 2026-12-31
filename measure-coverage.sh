#!/bin/sh
# Instrumented coverage over the verification scopes. The archive gate requires
# the two reports to differ — duplicated output is rejected — so the regular
# and the @e2e group run as separate instrumented passes with their own profraw
# sets.
#
# `GIVN_COVERAGE_LEVELS` selects the measured levels: `non-e2e` runs only the
# regular group and writes GIVN_COVERAGE_NON_E2E_PATH, `e2e` runs only the
# @e2e group and writes GIVN_COVERAGE_E2E_PATH, and `both` (the default) runs
# both. `givn coverage` sets the variable for selected scenarios; the archive
# gate leaves it unset.
#
# The @e2e group is the standalone package: it links no product crate, so the
# instrumented artifact is the built `givn` binary and the profile comes from
# the scenarios that execute it. This script builds that binary and hands the
# path to the package through `GIVN_BIN`; it never lets the runner rebuild it.
#
# Test runner: cargo-nextest by default; GIVN_TEST_RUNNER=cargo falls back to
# plain `cargo test`. Mirrors ./run-tests.sh.
set -eu
runner=${GIVN_TEST_RUNNER:-nextest}

levels=${GIVN_COVERAGE_LEVELS:-both}
case "$levels" in
    non-e2e|e2e|both) ;;
    *)
        printf 'measure-coverage.sh: unknown GIVN_COVERAGE_LEVELS value: %s\n' "$levels" >&2
        exit 2
        ;;
esac

non_e2e_path=${GIVN_COVERAGE_NON_E2E_PATH:-coverage/non-e2e-cobertura.xml}
e2e_path=${GIVN_COVERAGE_E2E_PATH:-coverage/e2e-cobertura.xml}
features_path=${GIVN_FEATURES:-givn/specs}

if [ "$runner" = nextest ]; then
    cov() {
        GIVN_FEATURES="$features_path" GIVN_CUCUMBER_TAGS="$1" \
            cargo llvm-cov nextest --no-report --no-tests=warn --locked --test features_runner
    }
else
    cov() {
        GIVN_FEATURES="$features_path" \
            cargo llvm-cov --no-report --locked --test features_runner -- --tags "$1"
    }
fi

check_report_paths() {
    python3 - "$1" <<'PY'
import pathlib
import sys
import xml.etree.ElementTree as ET

report = pathlib.Path(sys.argv[1])
root = ET.parse(report).getroot()
missing = sorted(
    {
        filename
        for cls in root.findall("./packages/package/classes/class")
        if (filename := cls.attrib.get("filename", "")).startswith("src/")
        and not pathlib.Path(filename).is_file()
    }
)
if missing:
    print(f"{report}: coverage report names missing source files:", file=sys.stderr)
    for filename in missing:
        print(f"  {filename}", file=sys.stderr)
    sys.exit(2)
PY
}

PROFILE_DIR="$PWD/target/llvm-cov-target"

# Build the instrumented product before either replay when the e2e group runs.
# `cargo llvm-cov run` is the supported entry point that builds a binary target
# under instrumentation; `--no-report` keeps this step out of the report path.
# `--no-run --no-report` is refused by cargo-llvm-cov 0.9.1.
if [ "$levels" != non-e2e ]; then
    # Remove instrumented objects from earlier source trees. A profraw-only
    # clean keeps their coverage mappings, so deleted files remain in the
    # report at 0%.
    cargo llvm-cov clean
    cargo llvm-cov run --no-report --locked --bin givn -- --version
    INSTRUMENTED_BIN="$PROFILE_DIR/debug/givn"
    [ -x "$INSTRUMENTED_BIN" ] || {
        printf 'measure-coverage.sh: the instrumented givn binary is missing at %s\n' "$INSTRUMENTED_BIN" >&2
        exit 2
    }
    # Resolve the plain ready-fixture executable the e2e package runs; it links
    # no product code and is independent of the instrumented givn binary.
    READY_FIXTURE=$(cargo test --locked --no-run --test ready_fixture --message-format json 2>/dev/null |
        sed -n 's/.*"executable":"\([^"]*ready_fixture[^"]*\)".*/\1/p' | tail -1)
    [ -n "$READY_FIXTURE" ] || {
        printf 'measure-coverage.sh: could not resolve the ready fixture executable\n' >&2
        exit 2
    }
fi

# --- regular group ----------------------------------------------------------
if [ "$levels" != e2e ]; then
    if [ "$levels" = non-e2e ]; then
        cargo llvm-cov clean
    fi
    mkdir -p "$(dirname "$non_e2e_path")"
    cargo llvm-cov clean --profraw-only

    cov 'not @e2e and not @givn.removed'

    cargo llvm-cov report --cobertura --output-path "$non_e2e_path"
    check_report_paths "$non_e2e_path"
fi

# --- e2e group --------------------------------------------------------------
# The package runs the instrumented binary in child processes, so the profile
# file pattern is exported for them; the harness forwards it through
# `env_clear()` on purpose.
if [ "$levels" != non-e2e ]; then
    cargo llvm-cov clean --profraw-only
    GIVN_BIN="$INSTRUMENTED_BIN" GIVN_READY_FIXTURE="$READY_FIXTURE" \
        LLVM_PROFILE_FILE="$PROFILE_DIR/givn-%p-%m.profraw" \
        ./run-tests.sh --e2e

    mkdir -p "$(dirname "$e2e_path")"
    cargo llvm-cov report --cobertura --output-path "$e2e_path"
    check_report_paths "$e2e_path"
fi
