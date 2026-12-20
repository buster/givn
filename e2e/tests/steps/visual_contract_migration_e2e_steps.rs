//! E2E step definitions for the `visual-contract-migration` capability.

use std::fs;

use cucumber::{given, then, when};

use crate::harness as common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn current_change_id(world: &GivnWorld) -> String {
    support::current_change_id(world)
}

fn set_config_version(env: &common::TestEnv, version: &str) {
    let path = env.path("givn/config.yaml");
    let content = fs::read_to_string(&path).expect("read givn/config.yaml");
    let updated = common::replace_top_level_key(
        &content,
        "givn_config_version",
        &format!("givn_config_version: \"{version}\""),
    );
    fs::write(&path, updated).expect("write givn/config.yaml");
}

fn write_permanent_reader_capability(env: &common::TestEnv) {
    let dir = env.path("givn/specs/reader");
    fs::create_dir_all(&dir).expect("create permanent reader capability directory");
    fs::write(
        dir.join("reader.feature"),
        "Feature: Reader\n\n  @e2e\n  Scenario: Consumer views the reader screen\n    Given a reader screen state\n    Then the reader screen is visible\n",
    )
    .expect("write permanent reader feature");
    let usecase = common::usecase_md_template()
        .replace("<usecase-id>", "reader")
        .replace("<capability-id>", "reader")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the reader visual contract.")
        .replace("<consumer action>", "view the reader screen")
        .replace("<scenario title>", "Consumer views the reader screen");
    fs::write(dir.join("usecase.md"), usecase).expect("write permanent reader usecase");
}

#[given("a legacy web project below Givn 1.1.0 with a prepared visual migration change")]
fn legacy_web_project_with_prepared_visual_migration_change(world: &mut GivnWorld) {
    let env = common::make_init_root_without_git();
    // The prepared migration change carries source version 1.0.0; after the
    // upgrade the project configuration records the installed version.
    set_config_version(&env, &common::binary::product_version());
    let config = fs::read_to_string(env.path("givn/config.yaml")).expect("read givn/config.yaml");
    assert!(
        !config
            .lines()
            .any(|line| line.trim_start().starts_with("user-interfaces:")),
        "the legacy fixture must carry no user-interfaces key"
    );
    support::write_prepared_visual_migration_change(
        &env,
        support::VISUAL_MIGRATION_CHANGE_ID,
        "1.0.0",
        &common::binary::product_version(),
        "fixture-upgrade-commit",
    );
    world.last_change_id = Some(support::VISUAL_MIGRATION_CHANGE_ID.to_string());
    world.env = Some(env);
}

#[given(
    regex = r#"^the project's existing @e2e scenario records screen `([^`]+)` state `([^`]+)` with visual reference steps at both default web sizes$"#
)]
fn existing_e2e_scenario_records_screen_state(
    world: &mut GivnWorld,
    screen: String,
    state: String,
) {
    let env = support::env(world);
    let id = current_change_id(world);
    let change = support::change_dir(env, &id);
    write_permanent_reader_capability(env);
    let feature = format!(
        "@givn.delta @reader\nFeature: Reader\n\n  @givn.modified @e2e\n  Scenario: Consumer views the reader screen\n    Given a reader screen state\n    Then the reader screen is visible\n    And record visual reference \"docs/design/screens/{screen}/360x780--{state}.png\"\n    And record visual reference \"docs/design/screens/{screen}/1920x1080--{state}.png\"\n"
    );
    support::write_delta_feature(&change, "reader", &feature);
    common::clear_no_behavior_fixture(env, &id);
    common::declare_fixture_routing(env, &id);
}

#[given(regex = r#"^the migration change declares `(user-interfaces: \[[^\]]+\])`$"#)]
fn migration_change_declares_user_interfaces(world: &mut GivnWorld, declaration: String) {
    let env = support::env(world);
    support::replace_config_declaration(env, &declaration);
}

#[given(
    "the migration change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/reader.md`"
)]
fn migration_change_adds_visual_artifacts(world: &mut GivnWorld) {
    let env = support::env(world);
    let root = env.root();
    support::write_tokens(&root, &support::tokens_document(true, false));
    support::write_design_system(&root);
    let references = [
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ];
    support::write_screen_description(
        &root,
        "reader",
        &support::screen_description("reader", &references),
    );
}

#[given(regex = r#"^the migration change's design names screen `([^`]+)` state `([^`]+)`$"#)]
fn migration_change_design_names_screen(world: &mut GivnWorld, screen: String, state: String) {
    let env = support::env(world);
    let id = current_change_id(world);
    let change = support::change_dir(env, &id);
    support::write_design(
        &change,
        &support::design_with_contract("web", &format!("{screen} ({state})")),
    );
}

#[given(
    regex = r#"^the migration change has valid screen reference evidence for `([^`]+)` state `([^`]+)` at both default web sizes$"#
)]
fn migration_change_has_valid_web_evidence(world: &mut GivnWorld, screen: String, state: String) {
    let env = support::env(world);
    let id = current_change_id(world);
    let change = support::change_dir(env, &id);
    support::write_screen_state_evidence(&change, "web", &screen, &state);
    for size in ["360x780", "1920x1080"] {
        support::embed_reference_in_screen_description(
            &env.root(),
            &screen,
            &format!("{screen}/{size}--{state}.png"),
        );
    }
}

#[given("the migration change's review and archive gates pass")]
fn migration_change_review_and_archive_gates_pass(world: &mut GivnWorld) {
    let env = support::env(world);
    let id = current_change_id(world);
    let change = support::change_dir(env, &id);
    support::ensure_fixture_persona(&env.root());
    fs::write(change.join("design-review.md"), "DESIGN-REVIEW: PASS\n")
        .expect("write design-review.md");
    fs::write(
        change.join("tasks.md"),
        "# Tasks\n\n- [x] COMMIT: a1b2c3d4 -- fixture\n",
    )
    .expect("write tasks.md");
    fs::write(
        change.join("review.md"),
        "# Review: fixture\n\nREADME-IMPACT: none\n\nPERSONAS: fixture-persona\n\nVISUAL-REVIEW: PASS\n\nREVIEW: PASS\n",
    )
    .expect("write review.md");
    fs::write(change.join("arc42.md"), "## Status\n\nSTATUS: DONE\n").expect("write arc42.md");
    support::prepare_archive_environment(env);
    common::git_init(env);
    let tasks = common::run_givn(env, &["check", "tasks", "--change", &id]);
    assert!(
        tasks.status.success(),
        "givn check tasks --change {id} failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&tasks.stdout),
        String::from_utf8_lossy(&tasks.stderr)
    );
    let review = common::run_givn(env, &["check", "review", "--change", &id]);
    assert!(
        review.status.success(),
        "givn check review --change {id} failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&review.stdout),
        String::from_utf8_lossy(&review.stderr)
    );
    common::commit_fixture(env);
}

#[when("the consumer archives the prepared migration change")]
fn consumer_archives_prepared_migration_change(world: &mut GivnWorld) {
    let env = support::env(world);
    let id = current_change_id(world);
    let output = common::run_givn(env, &["archive", "--change", &id]);
    world.last_output = Some(output);
}

#[then(regex = r#"^the project declares `(user-interfaces: \[[^\]]+\])`$"#)]
fn project_declares_user_interfaces(world: &mut GivnWorld, declaration: String) {
    let env = support::env(world);
    let config = fs::read_to_string(env.path("givn/config.yaml")).expect("read givn/config.yaml");
    let actual: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&config).expect("parse givn/config.yaml");
    let expected: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&declaration).expect("parse declared user-interfaces");
    assert_eq!(
        actual
            .as_mapping()
            .and_then(|doc| doc.get("user-interfaces")),
        expected
            .as_mapping()
            .and_then(|doc| doc.get("user-interfaces")),
        "the project declaration does not equal `{declaration}`:\n{config}"
    );
}

#[then(regex = r#"^the canonical file "([^"]+)" equals the migration evidence$"#)]
fn canonical_file_equals_migration_evidence(world: &mut GivnWorld, canonical: String) {
    let env = support::env(world);
    let id = current_change_id(world);
    let relative = canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
    let canonical_bytes =
        fs::read(env.path(&canonical)).unwrap_or_else(|error| panic!("read {canonical}: {error}"));
    let archived = env.path(&format!(
        "givn/archive/{id}/evidence/visual/screens/{relative}"
    ));
    let active = support::change_dir(env, &id)
        .join("evidence/visual/screens")
        .join(relative);
    let evidence = if archived.is_file() { archived } else { active };
    let evidence_bytes = fs::read(&evidence)
        .unwrap_or_else(|error| panic!("read migration evidence {}: {error}", evidence.display()));
    assert_eq!(
        canonical_bytes, evidence_bytes,
        "canonical file {canonical} does not equal the migration evidence"
    );
}

#[then("the migration evidence stays in the archive")]
fn migration_evidence_stays_in_the_archive(world: &mut GivnWorld) {
    let env = support::env(world);
    let id = current_change_id(world);
    let archived = env.path(&format!("givn/archive/{id}"));
    assert!(
        archived.is_dir(),
        "migration change {id} is not archived at {}",
        archived.display()
    );
    assert!(
        !support::change_dir(env, &id).exists(),
        "the archived migration change still exists as an active change"
    );
    for size in ["360x780", "1920x1080"] {
        let evidence = archived.join(format!(
            "evidence/visual/screens/reader/{size}--default.png"
        ));
        let bytes = fs::metadata(&evidence)
            .unwrap_or_else(|error| {
                panic!(
                    "read archived migration evidence {}: {error}",
                    evidence.display()
                )
            })
            .len();
        assert!(
            bytes > 0,
            "archived migration evidence is empty: {}",
            evidence.display()
        );
    }
}
