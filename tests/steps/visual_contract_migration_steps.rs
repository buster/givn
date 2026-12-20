//! Step definitions for the `visual-contract-migration` capability.

use std::path::{Path, PathBuf};

use cucumber::{given, then, when};

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::archive_proof_support;
use crate::steps::visual_contract_support as support;

fn project_root(world: &GivnWorld) -> PathBuf {
    support::env(world).root()
}

fn current_change_id(world: &GivnWorld) -> String {
    world
        .visual_contract
        .last_change_id
        .clone()
        .or_else(|| world.last_change_id.clone())
        .expect("a migration change fixture must exist first")
}

fn remember_change(world: &mut GivnWorld, id: &str) {
    world.last_change_id = Some(id.to_string());
    world.visual_contract.last_change_id = Some(id.to_string());
}

fn change_dir(world: &GivnWorld, id: &str) -> PathBuf {
    project_root(world).join(format!("givn/changes/{id}"))
}

fn archived_or_active_change_dir(world: &GivnWorld, id: &str) -> PathBuf {
    let root = project_root(world);
    let archived = root.join(format!("givn/archive/{id}"));
    if archived.is_dir() {
        archived
    } else {
        root.join(format!("givn/changes/{id}"))
    }
}

fn set_config_version(env: &common::TestEnv, version: &str) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let updated = common::replace_top_level_key(
        &content,
        "givn_config_version",
        &format!("givn_config_version: \"{version}\""),
    );
    std::fs::write(&path, updated).expect("write givn/config.yaml");
}

fn ensure_prepared_migration_change(env: &common::TestEnv) -> PathBuf {
    let dir = support::change_dir(env, support::VISUAL_MIGRATION_CHANGE_ID);
    if !dir.join("visual-migration.yaml").is_file() {
        support::write_prepared_visual_migration_change(
            env,
            support::VISUAL_MIGRATION_CHANGE_ID,
            "1.0.0",
            "1.1.0",
            "fixture-upgrade-commit",
        );
    }
    dir
}

fn write_legacy_evidence(world: &mut GivnWorld, change: &Path, relative: &str, bytes: &[u8]) {
    let path = change.join(relative);
    std::fs::create_dir_all(path.parent().expect("legacy evidence parent"))
        .expect("create legacy evidence directory");
    std::fs::write(&path, bytes).expect("write legacy evidence");
    world
        .visual_contract
        .recorded_legacy_evidence
        .push((relative.to_string(), bytes.to_vec()));
}

fn write_legacy_project_root() -> common::TestEnv {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "# no user interface declaration");
    // The prepared migration change carries source version 1.0.0; after the
    // upgrade the project configuration records the installed version.
    set_config_version(&env, env!("CARGO_PKG_VERSION"));
    env
}

fn configure_archive_fixture_commands(env: &common::TestEnv) {
    let path = env.path("givn/config.yaml");
    let config = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    std::fs::write(&path, config.replace("coverage: true", "coverage: false"))
        .expect("disable fixture coverage without dropping change locks");
    archive_proof_support::write_result_runner(env, "pass");
    archive_proof_support::configure_commands(env);
}

fn collect_files(root: &Path, directory: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_files(root, &path, files);
        } else if path.is_file() && path.starts_with(root) {
            files.push(path);
        }
    }
}

#[given(regex = r#"^a prepared visual migration change "([^"]+)"$"#)]
fn prepared_visual_migration_change_named(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    support::write_prepared_visual_migration_change(
        env,
        &id,
        "1.0.0",
        "1.1.0",
        "fixture-upgrade-commit",
    );
    remember_change(world, &id);
}

#[given("a prepared visual migration change")]
fn prepared_visual_migration_change(world: &mut GivnWorld) {
    let env = support::env(world);
    ensure_prepared_migration_change(env);
    remember_change(world, support::VISUAL_MIGRATION_CHANGE_ID);
}

#[given(
    regex = r#"^a legacy (web|library|CLI) project below Givn 1\.1\.0 with a prepared visual migration change$"#
)]
fn legacy_project_with_prepared_migration_change(world: &mut GivnWorld, kind: String) {
    let env = write_legacy_project_root();
    world.env = Some(env);
    let env = support::env(world);
    let change = ensure_prepared_migration_change(env);
    if kind == "web" {
        write_legacy_evidence(
            world,
            &change,
            "evidence/visual/reader-default/desktop.png",
            b"legacy screenshot bytes",
        );
    }
    remember_change(world, support::VISUAL_MIGRATION_CHANGE_ID);
}

#[given(
    regex = r#"^a legacy web project below Givn 1\.1\.0 with a legacy screenshot under `([^`]+)`$"#
)]
fn legacy_web_project_with_screenshot(world: &mut GivnWorld, directory: String) {
    let env = write_legacy_project_root();
    world.env = Some(env);
    let env = support::env(world);
    let change = ensure_prepared_migration_change(env);
    let relative = format!("{}/desktop.png", directory.trim_end_matches('/'));
    write_legacy_evidence(world, &change, &relative, b"legacy screenshot bytes");
    remember_change(world, support::VISUAL_MIGRATION_CHANGE_ID);
}

#[given(regex = r#"^a declared web migration project with a legacy screenshot under `([^`]+)`$"#)]
fn declared_web_migration_project_with_screenshot(world: &mut GivnWorld, directory: String) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "user-interfaces: [web]");
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let references = [
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ];
    support::write_screen_description(
        &env.root(),
        "reader",
        &support::screen_description("reader", &references),
    );
    let relative = format!("{}/desktop.png", directory.trim_end_matches('/'));
    let path = env.path(&relative);
    std::fs::create_dir_all(path.parent().expect("legacy screenshot parent"))
        .expect("create legacy screenshot directory");
    std::fs::write(&path, b"legacy screenshot bytes").expect("write legacy screenshot");
    world.visual_contract.recorded_legacy_evidence =
        vec![(relative, b"legacy screenshot bytes".to_vec())];
    world.env = Some(env);
}

#[given(
    regex = r#"^a migration change "([^"]+)" whose design names screen `([^`]+)` state `([^`]+)`$"#
)]
fn migration_change_design_names_screen(
    world: &mut GivnWorld,
    id: String,
    screen: String,
    state: String,
) {
    let env = support::env(world);
    let change = support::start_change(env, &id);
    let design = format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: web\n- Screens: {screen} ({state})\n\nFixture contract.\n"
    );
    support::write_design(&change, &design);
    let feature = format!(
        "@givn.delta @visual-fixture\nFeature: Migration fixture\n\n  @givn.added @e2e\n  Scenario: Consumer views the {screen} screen\n    Given a fixture screen state\n    Then the {screen} is visible\n"
    );
    support::write_delta_feature(&change, "visual-fixture", &feature);
    common::clear_no_behavior_fixture(env, &id);
    common::declare_fixture_routing(env, &id);
    remember_change(world, &id);
}

#[given("the migration change has no visual reference step and no screen reference evidence")]
fn migration_change_has_no_reference_step_or_evidence(world: &mut GivnWorld) {
    let id = current_change_id(world);
    let change = change_dir(world, &id);
    let specs = change.join("specs");
    let mut features = Vec::new();
    collect_files(&specs, &specs, &mut features);
    for feature in &features {
        let content = std::fs::read_to_string(feature).expect("read delta feature");
        assert!(
            !content.contains("record visual reference"),
            "migration fixture unexpectedly has a visual reference step in {}",
            feature.display()
        );
    }
    let evidence = change.join("evidence/visual/screens");
    let mut files = Vec::new();
    collect_files(&evidence, &evidence, &mut files);
    assert!(
        files.is_empty(),
        "migration fixture unexpectedly has screen reference evidence under {}",
        evidence.display()
    );
}

#[given(
    regex = r#"^a migration change "([^"]+)" whose design records `Visual change: none` with reason "([^"]+)"$"#
)]
fn migration_change_records_visual_change_none(world: &mut GivnWorld, id: String, reason: String) {
    let env = support::env(world);
    let change = support::start_change(env, &id);
    let design = format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Visual change: none\n- Visual change reason: {reason}\n\nFixture contract.\n"
    );
    support::write_design(&change, &design);
    remember_change(world, &id);
}

#[given(regex = r#"^a migration change "([^"]+)" whose design declares `Interface: ([^`]+)`$"#)]
fn migration_change_declares_interface(world: &mut GivnWorld, id: String, interface: String) {
    let env = support::env(world);
    let change = support::start_change(env, &id);
    let design = format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: {interface}\n\nFixture contract.\n"
    );
    support::write_design(&change, &design);
    remember_change(world, &id);
}

#[given(regex = r#"^the migration change's review\.md contains "([^"]+)"$"#)]
fn migration_review_contains(world: &mut GivnWorld, text: String) {
    crate::steps::visual_review_gate_steps::review_md_contains(world, text);
}

#[when(regex = r#"^the project declares `(user-interfaces: \[[^\]]+\])`$"#)]
fn project_declares_user_interfaces(world: &mut GivnWorld, declaration: String) {
    let env = support::env(world);
    support::replace_config_declaration(env, &declaration);
    assert!(
        support::declared_interfaces(env).is_some(),
        "the declaration `{declaration}` did not parse"
    );
}

#[then("the project's old legacy evidence files remain byte-for-byte unchanged")]
fn old_legacy_evidence_unchanged(world: &mut GivnWorld) {
    let id = current_change_id(world);
    let change = archived_or_active_change_dir(world, &id);
    let recorded = world.visual_contract.recorded_legacy_evidence.clone();
    assert!(
        !recorded.is_empty(),
        "the legacy project fixture recorded no old evidence files"
    );
    for (relative, expected) in recorded {
        let path = change.join(&relative);
        let actual = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("read legacy evidence {}: {error}", path.display()));
        assert_eq!(
            actual, expected,
            "legacy evidence {relative} changed during the unfinished migration"
        );
    }
}

#[when(
    regex = r#"^the consumer completes the migration change with fresh visual reference evidence for screen `([^`]+)` state `([^`]+)`$"#
)]
fn complete_migration_change_with_fresh_evidence(
    world: &mut GivnWorld,
    screen: String,
    state: String,
) {
    let id = current_change_id(world);
    let env = support::env(world);
    let change = change_dir(world, &id);
    let root = env.root();

    support::replace_config_declaration(env, "user-interfaces: [web]");
    support::write_tokens(&root, &support::tokens_document(true, false));
    support::write_design_system(&root);
    let references = [
        format!("{screen}/360x780--{state}.png"),
        format!("{screen}/1920x1080--{state}.png"),
    ];
    let reference_refs: Vec<&str> = references.iter().map(String::as_str).collect();
    support::write_screen_description(
        &root,
        &screen,
        &support::screen_description(&screen, &reference_refs),
    );
    for relative in &references {
        support::write_evidence_for_size(&change, relative);
    }
    support::ensure_fixture_persona(&root);
    support::write_design(
        &change,
        &support::design_with_contract("web", &format!("{screen} ({state})")),
    );
    let steps: String = references
        .iter()
        .map(|relative| {
            format!("    Then record visual reference \"docs/design/screens/{relative}\"\n")
        })
        .collect();
    let feature = format!(
        "@givn.delta @visual-fixture\nFeature: Migration fixture\n\n  @givn.added @e2e\n  Scenario: Consumer records the {screen} {state} visual reference\n    Given a fixture screen state\n{steps}"
    );
    support::write_delta_feature(&change, "visual-fixture", &feature);
    common::clear_no_behavior_fixture(env, &id);
    common::declare_fixture_routing(env, &id);
    std::fs::write(change.join("design-review.md"), "DESIGN-REVIEW: PASS\n")
        .expect("write design-review.md");
    std::fs::write(
        change.join("tasks.md"),
        "- [x] COMMIT: a1b2c3d4 -- fixture\n",
    )
    .expect("write tasks.md");
    std::fs::write(
        change.join("review.md"),
        "# Review: fixture\n\nREADME-IMPACT: none\n\nPERSONAS: fixture-persona\n\nVISUAL-REVIEW: PASS\n\nREVIEW: PASS\n",
    )
    .expect("write review.md");
    std::fs::write(change.join("arc42.md"), "## Status\n\nSTATUS: DONE\n").expect("write arc42.md");

    configure_archive_fixture_commands(env);
    common::commit_fixture(env);
    archive_proof_support::refresh_change_receipt(world, &id);
    let out = common::run_givn(env, &["archive", "--change", &id]);
    assert!(
        out.status.success(),
        "fixture archive failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    world.last_output = Some(out);
}

#[then(regex = r#"^the canonical file "([^"]+)" equals the fresh evidence$"#)]
fn canonical_file_equals_fresh_evidence(world: &mut GivnWorld, canonical: String) {
    let id = current_change_id(world);
    let change = archived_or_active_change_dir(world, &id);
    let relative = canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
    let evidence = change.join("evidence/visual/screens").join(relative);
    let canonical_path = project_root(world).join(&canonical);
    let canonical_bytes =
        std::fs::read(&canonical_path).unwrap_or_else(|error| panic!("read {canonical}: {error}"));
    let evidence_bytes = std::fs::read(&evidence)
        .unwrap_or_else(|error| panic!("read fresh evidence {}: {error}", evidence.display()));
    assert_eq!(
        canonical_bytes, evidence_bytes,
        "canonical file {canonical} does not equal the fresh migration evidence"
    );
}

#[then(regex = r#"^the directory "([^"]+)" contains no file copied from the legacy screenshot$"#)]
fn directory_contains_no_copied_legacy_screenshot(world: &mut GivnWorld, directory: String) {
    let recorded = world.visual_contract.recorded_legacy_evidence.clone();
    assert!(
        !recorded.is_empty(),
        "the migration fixture recorded no legacy screenshot"
    );
    let legacy_bytes: Vec<Vec<u8>> = recorded.iter().map(|(_, bytes)| bytes.clone()).collect();
    let target = project_root(world).join(&directory);
    let mut files = Vec::new();
    collect_files(&target, &target, &mut files);
    for file in files {
        let bytes = std::fs::read(&file).expect("read directory file");
        assert!(
            !legacy_bytes.contains(&bytes),
            "{} contains a copy of the legacy screenshot",
            file.display()
        );
    }
}

#[then("the legacy screenshot remains under the archived change's legacy evidence directory")]
fn legacy_screenshot_remains_in_archive(world: &mut GivnWorld) {
    let id = current_change_id(world);
    let change = archived_or_active_change_dir(world, &id);
    assert!(
        project_root(world)
            .join(format!("givn/archive/{id}"))
            .is_dir(),
        "migration change {id} was not archived"
    );
    let recorded = world.visual_contract.recorded_legacy_evidence.clone();
    let mut checked = 0usize;
    for (relative, expected) in recorded {
        if !relative.starts_with("evidence/visual/") {
            continue;
        }
        let path = change.join(&relative);
        let actual = std::fs::read(&path).unwrap_or_else(|error| {
            panic!(
                "read archived legacy screenshot {}: {error}",
                path.display()
            )
        });
        assert_eq!(
            actual, expected,
            "archived legacy screenshot {relative} changed"
        );
        checked += 1;
    }
    assert!(
        checked > 0,
        "no legacy screenshot was recorded under the change's legacy evidence directory"
    );
}

#[then(regex = r#"^the directory "([^"]+)" contains no promoted file$"#)]
fn directory_contains_no_promoted_file(world: &mut GivnWorld, directory: String) {
    let recorded = world.visual_contract.recorded_legacy_evidence.clone();
    let legacy_bytes: Vec<Vec<u8>> = recorded.iter().map(|(_, bytes)| bytes.clone()).collect();
    let target = project_root(world).join(&directory);
    let mut files = Vec::new();
    collect_files(&target, &target, &mut files);
    for file in files {
        let name = file
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let is_promoted = name.ends_with(".png");
        assert!(
            !is_promoted,
            "directory {directory} contains promoted file {}",
            file.display()
        );
        let bytes = std::fs::read(&file).expect("read directory file");
        assert!(
            !legacy_bytes.contains(&bytes),
            "directory {directory} contains legacy screenshot bytes in {}",
            file.display()
        );
    }
}
