use crate::common;
use crate::steps::GivnWorld;
use cucumber::given;

#[given(
    regex = r#"^a givn project with a change "([^"]+)" that has design\.md with a valid Step Definitions table and tasks\.md where every COMMIT hash is a valid 40-character hex string$"#
)]
fn e2e_given_change_with_design_and_valid_hashes(world: &mut GivnWorld, id: String) {
    world.env = Some(common::make_init_root());
    let env = world.env.as_ref().unwrap();
    let change_dir = env.path(&format!("givn/changes/{}", id));
    let out = crate::common::run_givn(env, &["new", &id]);
    assert!(
        out.status.success(),
        "givn new {} failed: {}",
        id,
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::write(
        change_dir.join("design.md"),
        "| Step | File |\n| --- | --- |\n| Given x | steps/x.rs |\n",
    )
    .expect("write design.md");
    std::fs::write(
        change_dir.join("tasks.md"),
        "- [x] task: `a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0`\n\
         - [x] COMMIT: `a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0`\n",
    )
    .expect("write tasks.md");
    // Override verify.command so the integrity hook passes.
    let commands_path = env.path("givn/commands.yaml");
    let yaml = "\
verify:
  command: \"true\"
  e2e_command: \"\"
coverage:
  measure_command: \"./measure-coverage.sh\"
  merge_command: \"cp coverage/non-e2e-cobertura.xml coverage/cobertura-coverage.xml\"
  non_e2e_path: \"coverage/non-e2e-cobertura.xml\"
  e2e_path: \"coverage/e2e-cobertura.xml\"
";
    std::fs::write(&commands_path, yaml).expect("write commands.yaml");
    configure_fixture_policy(env);
    write_permanent_example(env);
    common::write_fixture_delta(env, &id, "example", "Integrity fixture behavior");
    common::ensure_review_evidence(env, &id, true);
    world.last_change_id = Some(id.clone());
    let head = String::from_utf8_lossy(&common::git(env, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_string();
    let backend = givn::scm::select(&env.root()).expect("select backend for receipt");
    let manifest = givn::config::manifest::Manifest::load_embedded().expect("embedded manifest");
    let tested_content_digest =
        givn::proof::digest_tested_content(&env.root(), &backend, &id, &manifest)
            .expect("digest tested content");
    givn::proof::write_change_receipt(
        &env.root(),
        &change_dir,
        &id,
        &head,
        "true",
        "true",
        &tested_content_digest,
        givn::proof::ChangeVerification {
            non_e2e: Some(givn::proof::ChangeTestLevelResult {
                result: givn::proof::RunnerResult {
                    total: 2,
                    passed: 2,
                    failed: 0,
                    skipped: 0,
                },
                seconds: 0.0,
            }),
            e2e: None,
            component: None,
        },
        1,
    )
    .expect("write change receipt");
}

#[given(
    regex = r#"^a givn project with a change "([^"]+)" that has design\.md with a valid Step Definitions table and tasks\.md containing a placeholder COMMIT hash "([^"]+)"$"#
)]
fn e2e_given_change_with_placeholder_hash(world: &mut GivnWorld, id: String, hash: String) {
    world.env = Some(common::make_init_root());
    let env = world.env.as_ref().unwrap();
    let change_dir = env.path(&format!("givn/changes/{}", id));
    let out = crate::common::run_givn(env, &["new", &id]);
    assert!(
        out.status.success(),
        "givn new {} failed: {}",
        id,
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::write(
        change_dir.join("design.md"),
        "| Step | File |\n| --- | --- |\n| Given x | steps/x.rs |\n",
    )
    .expect("write design.md");
    std::fs::write(
        change_dir.join("tasks.md"),
        format!("- [x] COMMIT: `{}`\n", hash),
    )
    .expect("write tasks.md");
    // Override verify.command so the integrity hook runs.
    let commands_path = env.path("givn/commands.yaml");
    let yaml = "\
verify:
  command: \"true\"
  e2e_command: \"\"
coverage:
  measure_command: \"./measure-coverage.sh\"
  merge_command: \"cp coverage/non-e2e-cobertura.xml coverage/cobertura-coverage.xml\"
  non_e2e_path: \"coverage/non-e2e-cobertura.xml\"
  e2e_path: \"coverage/e2e-cobertura.xml\"
";
    std::fs::write(&commands_path, yaml).expect("write commands.yaml");
    configure_fixture_policy(env);
    world.last_change_id = Some(id);
}

#[given(regex = r#"^a change "([^"]+)" exists with specs under "([^"]+)"$"#)]
fn change_with_specs(world: &mut GivnWorld, id: String, specs_rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let specs_dir = env.path(&format!("givn/changes/{id}/{specs_rel}example"));
    std::fs::create_dir_all(&specs_dir).expect("create specs dir");
    std::fs::write(
        specs_dir.join("example.feature"),
        "@givn.delta\nFeature: example\n  Scenario: stub\n    Given a placeholder step\n",
    )
    .unwrap();
    common::ensure_review_evidence(env, &id, true);
    write_permanent_example(env);
    common::declare_fixture_routing(env, &id);
    world.last_change_id = Some(id);
}

#[given(
    regex = r#"^a change "([^"]+)" exists with design\.md containing a valid Step Definitions table$"#
)]
fn change_with_design_md(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let change_dir = env.path(&format!("givn/changes/{}", id));
    if !change_dir.exists() {
        let out = crate::common::run_givn(env, &["new", &id]);
        assert!(out.status.success(), "givn new {} failed", id);
    }
    std::fs::write(
        change_dir.join("design.md"),
        "| Step | File |\n| --- | --- |\n| Given x | steps/x.rs |\n",
    )
    .expect("write design.md");
    world.last_change_id = Some(id);
}

#[given(
    regex = r#"^a change "([^"]+)" exists with tasks\.md where every COMMIT hash is a valid 40-character hex string$"#
)]
fn change_with_valid_hashes(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let change_dir = env.path(&format!("givn/changes/{}", id));
    if !change_dir.exists() {
        let out = crate::common::run_givn(env, &["new", &id]);
        assert!(out.status.success(), "givn new {} failed", id);
    }
    std::fs::write(
        change_dir.join("tasks.md"),
        "- [x] task: `a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0`\n\
         - [x] COMMIT: `a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0`\n",
    )
    .expect("write tasks.md");
    world.last_change_id = Some(id);
}

#[given(
    regex = r#"^a change "([^"]+)" exists with specs under "([^"]+)" containing zero @e2e scenarios$"#
)]
fn change_with_specs_no_e2e(world: &mut GivnWorld, id: String, specs_rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let specs_dir = env.path(&format!("givn/changes/{id}/{specs_rel}example"));
    std::fs::create_dir_all(&specs_dir).expect("create specs dir");
    std::fs::write(
        specs_dir.join("example.feature"),
        "@givn.delta\nFeature: example\n  Scenario: stub\n    Given a placeholder step\n",
    )
    .unwrap();
    common::ensure_review_evidence(env, &id, true);
    write_permanent_example(env);
    common::declare_fixture_routing(env, &id);
    world.last_change_id = Some(id);
}

/// Addon policy belongs in `givn/config.yaml`; the coverage gate removes stale
/// reports before measuring, so the fixture measure command writes them.
fn configure_fixture_policy(env: &crate::common::TestEnv) {
    common::replace_config_addons(
        env,
        "addons:\n  arc42: true\n  readme: true\n  coverage: true\n  domain_modeling: true\n  outline: false\n",
    );
    common::write_fixture_coverage_measure(
        env,
        r#"<?xml version="1.0"?>
<coverage line-rate="0.85" branch-rate="0.72" lines-covered="340" lines-valid="400" branches-covered="36" branches-valid="50" timestamp="0" version="1">
  <packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages>
</coverage>"#,
        r#"<?xml version="1.0"?>
<coverage line-rate="0.9" branch-rate="0.8" lines-covered="90" lines-valid="100" branches-covered="16" branches-valid="20" timestamp="0" version="1">
  <packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages>
</coverage>"#,
    );
}

/// The delta extends an existing capability, so the fixture models a real
/// project with one permanent use case and its capability spec.
fn write_permanent_example(env: &crate::common::TestEnv) {
    let dir = env.path("givn/specs/example");
    std::fs::create_dir_all(&dir).expect("create permanent usecase dir");
    std::fs::write(
        dir.join("example.feature"),
        "Feature: Example\n\n  Scenario: Existing behavior\n    Given a fixture step\n",
    )
    .expect("write permanent feature");
    let document = givn::gherkin::usecase_md::usecase_md_template()
        .replace("<usecase-id>", "example")
        .replace("<capability-id>", "example")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the fixture behavior.")
        .replace("<consumer action>", "exercise the capability")
        .replace("<scenario title>", "No E2E interaction")
        .replace(
            "| Capability | Consumer action | E2E scenario |\n|---|---|---|\n| example | exercise the capability | No E2E interaction |\n",
            "- none\n",
        );
    std::fs::write(dir.join("usecase.md"), document).expect("write permanent usecase");
}
