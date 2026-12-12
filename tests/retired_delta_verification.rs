//! Black-box coverage for a retirement-only delta: `givn check tasks` must
//! record both test levels as `not_applicable` instead of failing
//! because the delta executes no scenario.

#[allow(dead_code)]
mod common;

use serde_json::Value;
use std::fs;

#[test]
fn check_tasks_records_both_test_levels_not_applicable_for_a_retirement_only_delta() {
    let env = common::make_init_root();

    let out = common::run_givn(&env, &["new", "retire-demo"]);
    assert!(
        out.status.success(),
        "givn new failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let specs = env.path("givn/changes/retire-demo/specs/dead-cap");
    fs::create_dir_all(&specs).expect("create the retirement delta directory");
    fs::write(
        specs.join("dead-cap.feature"),
        "@givn.delta @givn.retired @dead-cap\nFeature: Dead capability\n",
    )
    .expect("write the retirement delta");
    common::commit_fixture(&env);

    let out = common::run_givn(&env, &["check", "tasks", "--change", "retire-demo"]);
    assert!(
        out.status.success(),
        "check tasks failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let receipt_path = env.path("givn/changes/retire-demo/verification/tasks-verification.json");
    let receipt: Value =
        serde_json::from_str(&fs::read_to_string(&receipt_path).expect("read the receipt"))
            .expect("the receipt is valid JSON");
    assert_eq!(receipt["schema"], 4);
    assert_eq!(receipt["status"], "passed");
    assert_eq!(
        receipt["test_levels"]["non_e2e"]["status"],
        "not_applicable"
    );
    assert_eq!(receipt["test_levels"]["e2e"]["status"], "not_applicable");
    assert!(
        receipt["tested_content_digest"]
            .as_str()
            .is_some_and(|digest| !digest.is_empty()),
        "{receipt}"
    );
    assert_eq!(receipt["content_scope"], "change-proof/v1");
}

#[test]
fn bare_check_tasks_runs_only_the_applicable_e2e_tier() {
    let env = common::make_init_root();
    common::write_commands_yaml(
        &env.path("givn/commands.yaml"),
        "verify:\n  command: \"./regular-should-not-run.sh\"\n  e2e_command: \"./e2e-runner.sh\"\n",
    );
    let specs = env.path("givn/specs/only-e2e");
    fs::create_dir_all(&specs).expect("create the permanent e2e spec directory");
    fs::write(
        specs.join("only-e2e.feature"),
        "Feature: Only E2E\n\n  @e2e\n  Scenario: Browser\n    Given a browser\n",
    )
    .expect("write the e2e-only specification");

    let regular = env.path("regular-should-not-run.sh");
    fs::write(
        &regular,
        "#!/bin/sh\nprintf 'regular tier ran\\n' > regular-ran.txt\nexit 1\n",
    )
    .expect("write the regular sentinel");
    let e2e = env.path("e2e-runner.sh");
    fs::write(
        &e2e,
        "#!/bin/sh\nprintf '%s\\n' \"$GIVN_FEATURES\" > e2e-features.txt\n\
         printf '{\"total\":1,\"passed\":1,\"failed\":0,\"skipped\":0}\\n' > \"$GIVN_RESULT_FILE\"\n",
    )
    .expect("write the e2e runner");
    for path in [&regular, &e2e] {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path).expect("stat the script").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).expect("make the script executable");
    }

    let out = common::run_givn(&env, &["check", "tasks"]);
    assert!(
        out.status.success(),
        "bare check tasks failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !env.path("regular-ran.txt").exists(),
        "the non_e2e test level must not run for an e2e-only corpus"
    );
    let features = fs::read_to_string(env.path("e2e-features.txt"))
        .expect("the e2e runner recorded GIVN_FEATURES");
    assert!(
        std::path::Path::new(features.trim()).is_absolute(),
        "GIVN_FEATURES must be an absolute path, got {features:?}"
    );
}
