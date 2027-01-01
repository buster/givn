use crate::steps::{GivnWorld, stderr, stdout};
use cucumber::{given, then, when};

#[given("a givn project with a failing coverage merge command")]
fn project_with_failing_merge(world: &mut GivnWorld) {
    world.env = Some(crate::common::make_init_root());
    let env = world.env.as_ref().expect("environment is set");
    crate::steps::archive_proof_support::write_result_runner(env, "pass");
    write_measure_script(env);
    std::fs::write(
        env.path("merge-coverages.sh"),
        "#!/bin/sh\nset -eu\nexit 7\n",
    )
    .expect("write failing merge script");
    make_executable(&env.path("merge-coverages.sh"));
    write_commands(env, "./measure-coverage.sh", "./merge-coverages.sh");
}

#[when("the user archives the change")]
fn archive_change(world: &mut GivnWorld) {
    let id = world
        .last_change_id
        .clone()
        .expect("a completed change is required");
    let env = world.env.as_ref().expect("environment is set");
    crate::common::commit_fixture(env);
    crate::steps::archive_proof_support::refresh_change_receipt(world, &id);
    world.last_output = Some(crate::common::run_givn(env, &["archive", "--change", &id]));
}

fn write_commands(env: &crate::common::TestEnv, measure: &str, merge: &str) {
    let yaml = format!(
        "verify:\n  command: \"./emit-result.sh regular\"\n  e2e_command: \"\"\ncoverage:\n  measure_command: \"{measure}\"\n  merge_command: \"{merge}\"\n  non_e2e_path: \"coverage/non-e2e-cobertura.xml\"\n  e2e_path: \"coverage/e2e-cobertura.xml\"\n  output_path: \"coverage/cobertura-coverage.xml\"\n"
    );
    crate::common::write_commands_yaml(&env.path("givn/commands.yaml"), &yaml);
    crate::common::replace_config_addons(env, "addons:\n  readme: true\n  coverage: true\n");
}

fn write_measure_script(env: &crate::common::TestEnv) {
    let script = r##"#!/bin/sh
set -eu
mkdir -p "$(dirname "$GIVN_COVERAGE_NON_E2E_PATH")" "$(dirname "$GIVN_COVERAGE_E2E_PATH")"
printf '%s\n' '<?xml version="1.0"?><coverage line-rate="0.5" branch-rate="0.5" lines-covered="50" lines-valid="100" branches-covered="10" branches-valid="20"><packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages></coverage>' > "$GIVN_COVERAGE_NON_E2E_PATH"
printf '%s\n' '<?xml version="1.0"?><coverage line-rate="0.6" branch-rate="0.6" lines-covered="60" lines-valid="100" branches-covered="12" branches-valid="20"><packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages></coverage>' > "$GIVN_COVERAGE_E2E_PATH"
"##;
    std::fs::write(env.path("measure-coverage.sh"), script).expect("write measure script");
    make_executable(&env.path("measure-coverage.sh"));
}

fn make_executable(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .expect("make script executable");
}

#[then("the archive fails because coverage merging failed")]
fn archive_fails_at_merge(world: &mut GivnWorld) {
    assert!(!crate::steps::output(world).status.success());
    let combined = format!("{}{}", stdout(world), stderr(world));
    assert!(
        combined.contains("coverage merge command failed"),
        "archive output did not identify merge failure: {combined}"
    );
}

const STUB_CARGO: &str = r#"#!/bin/sh
set -eu
printf 'cargo %s\n' "$*" >> invocations.log
case "$1" in
    llvm-cov)
        case "$2" in
            run)
                mkdir -p target/llvm-cov-target/debug
                printf '#!/bin/sh\nexit 0\n' > target/llvm-cov-target/debug/givn
                chmod +x target/llvm-cov-target/debug/givn
                ;;
            report)
                path=
                previous=
                for arg in "$@"; do
                    if [ "$previous" = --output-path ]; then
                        path=$arg
                    fi
                    previous=$arg
                done
                mkdir -p "$(dirname "$path")"
                printf '%s\n' '<?xml version="1.0"?><coverage line-rate="0.5" branch-rate="0" lines-covered="1" lines-valid="2" branches-covered="0" branches-valid="0" timestamp="0" version="1"><packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages></coverage>' > "$path"
                ;;
        esac
        ;;
    test)
        mkdir -p target/debug/deps
        executable="$PWD/target/debug/deps/ready_fixture-1"
        printf '#!/bin/sh\nexit 0\n' > "$executable"
        chmod +x "$executable"
        printf '{"reason":"compiler-artifact","executable":"%s"}\n' "$executable"
        ;;
esac
"#;

const STUB_PYTHON3: &str = "#!/bin/sh\nprintf 'python3 %s\\n' \"$*\" >> invocations.log\nexit 0\n";

const STUB_RUN_TESTS: &str =
    "#!/bin/sh\nprintf 'run-tests.sh %s\\n' \"$*\" >> invocations.log\nexit 0\n";

#[given("the repository coverage script")]
fn repository_coverage_script(world: &mut GivnWorld) {
    let env = crate::common::make_bare_root();
    let script = crate::common::repo_path("measure-coverage.sh");
    let content = std::fs::read_to_string(&script).expect("read repository measure-coverage.sh");
    let destination = env.path("measure-coverage.sh");
    std::fs::write(&destination, content).expect("copy measure-coverage.sh");
    make_executable(&destination);
    for (name, content) in [
        ("cargo", STUB_CARGO),
        ("python3", STUB_PYTHON3),
        ("run-tests.sh", STUB_RUN_TESTS),
    ] {
        let path = env.path(name);
        std::fs::write(&path, content).expect("write script stub");
        make_executable(&path);
    }
    world.env = Some(env);
}

fn run_repository_script(world: &mut GivnWorld, level: Option<&str>) {
    let env = world
        .env
        .as_ref()
        .expect("the repository coverage script is set");
    let root = env.root();
    let log = env.path("invocations.log");
    let _ = std::fs::write(&log, "");
    let mut command = std::process::Command::new("./measure-coverage.sh");
    command.current_dir(&root);
    command.env(
        "PATH",
        format!(
            "{}:{}",
            root.display(),
            std::env::var("PATH").unwrap_or_default()
        ),
    );
    command.env_remove("GIVN_FEATURES");
    command.env_remove("GIVN_TEST_RUNNER");
    command.env_remove("GIVN_CUCUMBER_TAGS");
    command.env(
        "GIVN_COVERAGE_NON_E2E_PATH",
        env.path("coverage/non-e2e-cobertura.xml"),
    );
    command.env(
        "GIVN_COVERAGE_E2E_PATH",
        env.path("coverage/e2e-cobertura.xml"),
    );
    command.env(
        "GIVN_COVERAGE_OUTPUT_PATH",
        env.path("coverage/cobertura-coverage.xml"),
    );
    match level {
        Some(level) => {
            command.env("GIVN_COVERAGE_LEVELS", level);
        }
        None => {
            command.env_remove("GIVN_COVERAGE_LEVELS");
        }
    }
    let output = command.output().expect("run measure-coverage.sh");
    world.set_last_output(output);
}

fn script_log(world: &GivnWorld) -> String {
    let env = world
        .env
        .as_ref()
        .expect("the repository coverage script is set");
    std::fs::read_to_string(env.path("invocations.log")).unwrap_or_default()
}

fn report_exists(world: &GivnWorld, name: &str) -> bool {
    let env = world
        .env
        .as_ref()
        .expect("the repository coverage script is set");
    env.path(&format!("coverage/{name}")).is_file()
}

#[when(regex = r#"^the script runs with `GIVN_COVERAGE_LEVELS` set to "([^"]+)"$"#)]
fn script_runs_with_level(world: &mut GivnWorld, level: String) {
    run_repository_script(world, Some(&level));
}

#[when("the script runs without `GIVN_COVERAGE_LEVELS`")]
fn script_runs_without_level(world: &mut GivnWorld) {
    run_repository_script(world, None);
}

#[then(regex = r"^the script measures only the (.+) test level$")]
fn script_measures_only_level(world: &mut GivnWorld, level: String) {
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "measure-coverage.sh failed: {}",
        stderr(world)
    );
    let log = script_log(world);
    match level.as_str() {
        "non-e2e" => {
            assert!(
                log.lines().any(|line| line.contains("features_runner")),
                "non-e2e run did not invoke features_runner: {log}"
            );
            assert!(
                !log.contains("llvm-cov run"),
                "non-e2e run built the instrumented binary: {log}"
            );
            assert!(
                !log.lines().any(|line| line.starts_with("run-tests.sh")),
                "non-e2e run invoked the e2e group: {log}"
            );
            assert!(
                report_exists(world, "non-e2e-cobertura.xml"),
                "non-e2e run did not write the non-e2e report: {log}"
            );
            assert!(
                !report_exists(world, "e2e-cobertura.xml"),
                "non-e2e run wrote the e2e report: {log}"
            );
            assert!(
                !report_exists(world, "cobertura-coverage.xml"),
                "non-e2e run wrote the merged report: {log}"
            );
        }
        "e2e" => {
            assert!(
                log.contains("llvm-cov run"),
                "e2e run did not build the instrumented binary: {log}"
            );
            assert!(
                log.lines()
                    .any(|line| line.starts_with("run-tests.sh") && line.contains("--e2e")),
                "e2e run did not invoke ./run-tests.sh --e2e: {log}"
            );
            assert!(
                !log.lines().any(|line| line.contains("features_runner")),
                "e2e run invoked the regular group: {log}"
            );
            assert!(
                report_exists(world, "e2e-cobertura.xml"),
                "e2e run did not write the e2e report: {log}"
            );
            assert!(
                !report_exists(world, "non-e2e-cobertura.xml"),
                "e2e run wrote the non-e2e report: {log}"
            );
        }
        other => panic!("unknown test level {other:?}"),
    }
}

#[then("the script measures the non-e2e and e2e test levels")]
fn script_measures_both_levels(world: &mut GivnWorld) {
    let output = crate::steps::output(world);
    assert!(
        output.status.success(),
        "measure-coverage.sh failed: {}",
        stderr(world)
    );
    let log = script_log(world);
    assert!(
        log.contains("llvm-cov run"),
        "default run did not build the instrumented binary: {log}"
    );
    assert!(
        log.lines().any(|line| line.contains("features_runner")),
        "default run did not invoke features_runner: {log}"
    );
    assert!(
        log.lines()
            .any(|line| line.starts_with("run-tests.sh") && line.contains("--e2e")),
        "default run did not invoke ./run-tests.sh --e2e: {log}"
    );
    assert!(
        report_exists(world, "non-e2e-cobertura.xml"),
        "default run did not write the non-e2e report: {log}"
    );
    assert!(
        report_exists(world, "e2e-cobertura.xml"),
        "default run did not write the e2e report: {log}"
    );
}
