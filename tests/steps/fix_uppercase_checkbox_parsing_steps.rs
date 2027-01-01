use crate::common;
use crate::steps::GivnWorld;
use cucumber::given;

#[given(regex = r#"^a change "([^"]+)" exists with artifact "([^"]+)" containing "([^"]*)"$"#)]
fn change_with_artifact_containing(
    world: &mut GivnWorld,
    id: String,
    artifact: String,
    content: String,
) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let change_dir = env.path(&format!("givn/changes/{}", id));
    if !change_dir.exists() {
        let out = crate::common::run_givn(env, &["new", &id]);
        assert!(
            out.status.success(),
            "givn new {} failed: {}",
            id,
            String::from_utf8_lossy(&out.stderr),
        );
    }
    world.last_change_id = Some(id.clone());

    if artifact == "tasks.md" {
        // Detect "N done, M total" progress pattern and expand to checkbox lines.
        if let Some((done_str, rest2)) = content.split_once(" done, ")
            && let Some(total_str) = rest2.strip_suffix(" total")
            && let (Ok(done), Ok(total)) = (done_str.parse::<usize>(), total_str.parse::<usize>())
        {
            // Write proposal.md (empty) and tasks.md with checkboxes.
            std::fs::write(change_dir.join("proposal.md"), "").unwrap();
            let mut tasks = String::new();
            for _ in 0..done {
                tasks.push_str("- [x] task\n");
            }
            for _ in 0..(total - done) {
                tasks.push_str("- [ ] task\n");
            }
            std::fs::write(change_dir.join("tasks.md"), tasks).expect("write tasks.md");
            return;
        }
    }

    let content = content.replace("\\n", "\n");
    std::fs::write(change_dir.join(&artifact), content).expect("write artifact file");
}

#[given(
    regex = r#"^a change "([^"]+)" exists with all required artifacts complete and tasks\.md containing "([^"]*)" with a valid COMMIT hash$"#
)]
fn change_all_complete_with_tasks_content(
    world: &mut GivnWorld,
    id: String,
    tasks_content: String,
) {
    use std::io::Write;
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_change_id = Some(id.clone());
    let change_dir = env.path(&format!("givn/changes/{}", id));
    if !change_dir.exists() {
        let out = crate::common::run_givn(env, &["new", &id]);
        assert!(
            out.status.success(),
            "givn new {} failed: {}",
            id,
            String::from_utf8_lossy(&out.stderr),
        );
    }
    // Write all required artifacts with proper completion markers.
    for file in &[
        "proposal.md",
        "design.md",
        "design-review.md",
        "tasks.md",
        "review.md",
    ] {
        if *file == "proposal.md" {
            std::fs::write(
                change_dir.join(file),
                crate::steps::fixture_routing_proposal("example"),
            )
            .expect("write proposal");
            continue;
        }
        let mut f = std::fs::File::create(change_dir.join(file)).expect("create artifact");
        if *file == "design-review.md" {
            writeln!(f, "DESIGN-REVIEW: PASS").ok();
        } else if *file == "review.md" {
            writeln!(f, "README-IMPACT: none\n\nREVIEW: PASS").ok();
        } else if *file == "tasks.md" {
            let content = tasks_content.replace("\\n", "\n");
            writeln!(f, "{content}").ok();
            writeln!(f, "- [x] COMMIT: a1b2c3d4 -- fixture").ok();
        }
    }
    // Create specs dir with a valid @givn.delta-tagged feature file.
    let permanent = env.path("givn/specs/example");
    std::fs::create_dir_all(&permanent).expect("create permanent usecase dir");
    std::fs::write(
        permanent.join("example.feature"),
        "Feature: example\n  Scenario: Existing behavior\n    Given a placeholder step\n",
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
    std::fs::write(permanent.join("usecase.md"), document).expect("write permanent usecase");
    let specs_dir = change_dir.join("specs").join("example");
    std::fs::create_dir_all(&specs_dir).expect("create specs dir");
    std::fs::write(
        specs_dir.join("example.feature"),
        "@givn.delta\nFeature: example\n",
    )
    .unwrap();
    crate::common::declare_fixture_routing(env, &id);
    // Write STATUS: DONE marker for arc42-docs gate.
    std::fs::write(change_dir.join("arc42.md"), "## Status\n\nSTATUS: DONE\n").unwrap();
    // Override commands.yaml so verify and coverage gates pass in test environment.
    // The temp project root has no Rust project or coverage tooling, so we set
    // everything to simple `true` commands and write dummy Cobertura XML files.
    crate::steps::archive_proof_support::write_result_runner(env, "pass");
    let commands_path = env.path("givn/commands.yaml");
    let commands_yaml = "\
verify:
  command: \"./emit-result.sh regular\"
  e2e_command: \"\"
coverage:
  measure_command: \"./measure-coverage.sh\"
  merge_command: \"cp coverage/non-e2e-cobertura.xml coverage/cobertura-coverage.xml\"
  non_e2e_path: \"coverage/non-e2e-cobertura.xml\"
  e2e_path: \"coverage/e2e-cobertura.xml\"
";
    std::fs::write(&commands_path, commands_yaml).expect("write patched commands.yaml");
    // Addon policy lives in givn/config.yaml; the coverage gate removes stale
    // reports before measuring, so the measure command writes fresh ones.
    common::replace_config_addons(
        env,
        "addons:\n  arc42: true\n  readme: true\n  coverage: true\n  domain_modeling: true\n",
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

// --- e2e steps ---

#[given(
    regex = r#"^a givn project with a change "([^"]+)" containing tasks\.md with content "([^"]*)"$"#
)]
fn e2e_given_change_with_tasks(world: &mut GivnWorld, id: String, content: String) {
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
    let content = content.replace("\\n", "\n");
    std::fs::write(change_dir.join("tasks.md"), content).expect("write tasks.md");
    world.last_change_id = Some(id);
}
