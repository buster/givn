//! Step definitions for the `screen-reference-promotion` capability and the
//! declared visual archive fixtures.

use std::path::{Path, PathBuf};

use cucumber::{given, then};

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
        .expect("a change fixture must exist first")
}

// ─── Shared fixture builders ───────────────────────────────────────────────

fn prepare_archive_environment(env: &common::TestEnv) {
    archive_proof_support::disable_coverage(env);
    archive_proof_support::write_result_runner(env, "pass");
    archive_proof_support::configure_commands(env);
}

/// Start a change through `givn new` and write the completed workflow
/// artifacts every archive fixture needs.
fn start_completed_change(env: &common::TestEnv, id: &str) -> PathBuf {
    let change = support::start_change(env, id);
    std::fs::write(change.join("design-review.md"), "DESIGN-REVIEW: PASS\n")
        .expect("write design-review.md");
    std::fs::write(
        change.join("tasks.md"),
        "- [x] COMMIT: a1b2c3d4 -- fixture\n",
    )
    .expect("write tasks.md");
    std::fs::write(
        change.join("review.md"),
        "# Review: fixture\n\nREADME-IMPACT: none\n\nREVIEW: PASS\n",
    )
    .expect("write review.md");
    std::fs::write(change.join("arc42.md"), "## Status\n\nSTATUS: DONE\n").expect("write arc42.md");
    change
}

fn remember_change(world: &mut GivnWorld, id: &str) {
    world.last_change_id = Some(id.to_string());
    world.visual_contract.last_change_id = Some(id.to_string());
}

fn default_size_entries(interface: &str) -> Vec<(&'static str, &'static str)> {
    match interface {
        "tui" => vec![("80x24", "svg"), ("120x40", "svg")],
        _ => vec![("360x780", "png"), ("1920x1080", "png")],
    }
}

/// Parse `<screen> (<state>[, <state>...])[, ...]` entries from a `Screens:`
/// line.
fn parse_screen_states(screens: &str) -> Vec<(String, Vec<String>)> {
    let mut entries = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    for character in screens.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                current.push(character);
            }
            ',' if depth == 0 => {
                entries.push(std::mem::take(&mut current));
            }
            _ => current.push(character),
        }
    }
    entries.push(current);
    let mut parsed = Vec::new();
    for entry in entries {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let (screen, states_text) = entry
            .split_once('(')
            .unwrap_or_else(|| panic!("screens entry '{entry}' must be '<screen> (<state>, ...)'"));
        let states_text = states_text
            .trim()
            .strip_suffix(')')
            .unwrap_or_else(|| panic!("screens entry '{entry}' must close its state list"));
        let states: Vec<String> = states_text
            .split(',')
            .map(str::trim)
            .filter(|state| !state.is_empty())
            .map(str::to_string)
            .collect();
        parsed.push((screen.trim().to_string(), states));
    }
    parsed
}

fn design_with_contract(interface: &str, screens: &str, removed: Option<&str>) -> String {
    let mut design = format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: {interface}\n- Screens: {screens}\n"
    );
    if let Some(removed) = removed {
        design.push_str(&format!("- Removed references: {removed}\n"));
    }
    design.push_str("\nFixture contract.\n\n## Notes\n\nFollow-up context.\n");
    design
}

fn write_screen_reference_fixtures(
    env: &common::TestEnv,
    change: &Path,
    interface: &str,
    screens: &str,
    removed_paths: &[String],
) {
    let sizes = default_size_entries(interface);
    let screen_states = parse_screen_states(screens);
    let mut feature = String::from("@givn.delta @visual-fixture\nFeature: Visual fixture\n");
    for (screen, states) in &screen_states {
        for state in states {
            feature.push_str(&format!(
                "\n  @givn.added @e2e\n  Scenario: Consumer records the {screen} {state} visual reference\n    Given a fixture screen state\n"
            ));
            for (size, extension) in &sizes {
                let relative = format!("{screen}/{size}--{state}.{extension}");
                support::embed_reference_in_screen_description(&env.root(), screen, &relative);
                support::write_evidence_for_size(change, &relative);
                feature.push_str(&format!(
                    "    Then record visual reference \"docs/design/screens/{relative}\"\n"
                ));
            }
        }
    }
    support::write_delta_feature(change, "visual-fixture", &feature);
    for removed in removed_paths {
        let Some(relative) = removed.strip_prefix("docs/design/screens/") else {
            continue;
        };
        let Some((screen, _)) = relative.split_once('/') else {
            continue;
        };
        support::drop_reference_from_screen_description(&env.root(), screen, relative);
    }
    let id = change
        .file_name()
        .and_then(|name| name.to_str())
        .expect("change directory name");
    common::clear_no_behavior_fixture(env, id);
    common::declare_fixture_routing(env, id);
}

fn build_declared_change(
    world: &mut GivnWorld,
    id: &str,
    interface: &str,
    screens: &str,
    removed: Option<&str>,
) {
    let env = support::env(world);
    prepare_archive_environment(env);
    let change = start_completed_change(env, id);
    let design = design_with_contract(interface, screens, removed);
    support::write_design(&change, &design);
    let removed_paths: Vec<String> = removed
        .map(|path| vec![path.to_string()])
        .unwrap_or_default();
    write_screen_reference_fixtures(env, &change, interface, screens, &removed_paths);
    remember_change(world, id);
}

// ─── Completed declared changes ────────────────────────────────────────────

#[given(
    regex = r#"^a completed change "([^"]+)" whose design declares `Interface: ([^`]+)` and `Screens: ([^`]+)`$"#
)]
fn completed_change_declares_interface_and_screens(
    world: &mut GivnWorld,
    id: String,
    interface: String,
    screens: String,
) {
    build_declared_change(world, &id, &interface, &screens, None);
}

#[given(
    regex = r#"^a completed change "([^"]+)" whose design declares `Interface: web` and lists removed reference "([^"]+)"$"#
)]
fn completed_change_declares_interface_and_removed(
    world: &mut GivnWorld,
    id: String,
    removed: String,
) {
    build_declared_change(world, &id, "web", "reader (default)", Some(&removed));
}

#[given(
    regex = r#"^a completed change "([^"]+)" whose design declares `Interface: web`, `Screens: ([^`]+)`, and lists removed reference "([^"]+)"$"#
)]
fn completed_change_declares_screens_and_removed(
    world: &mut GivnWorld,
    id: String,
    screens: String,
    removed: String,
) {
    build_declared_change(world, &id, "web", &screens, Some(&removed));
}

#[given(regex = r#"^a completed change "([^"]+)" whose design lists removed reference "([^"]+)"$"#)]
fn completed_change_lists_removed(world: &mut GivnWorld, id: String, removed: String) {
    build_declared_change(world, &id, "web", "reader (default)", Some(&removed));
}

#[given(
    regex = r#"^a completed change "([^"]+)" whose design records `Visual change: none` with reason "([^"]+)"$"#
)]
fn completed_change_visual_change_none(world: &mut GivnWorld, id: String, reason: String) {
    let env = support::env(world);
    prepare_archive_environment(env);
    let change = start_completed_change(env, &id);
    let design = format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Visual change: none\n- Visual change reason: {reason}\n"
    );
    support::write_design(&change, &design);
    let proposal_path = change.join("proposal.md");
    let mut proposal = std::fs::read_to_string(&proposal_path).unwrap_or_default();
    if !proposal.ends_with('\n') {
        proposal.push('\n');
    }
    if !proposal.contains("Behavior change:") {
        proposal.push_str("\nBehavior change: none\n");
    }
    std::fs::write(&proposal_path, proposal).expect("write proposal.md");
    std::fs::write(change.join(".givn-skip"), "specs\n").expect("write .givn-skip");
    remember_change(world, &id);
}

#[given(
    regex = r#"^the change has no visual reference step or evidence for `([^`]+)` state `([^`]+)`$"#
)]
fn change_has_no_visual_reference_for_state(world: &mut GivnWorld, screen: String, state: String) {
    let env = support::env(world);
    let id = current_change_id(world);
    let change = support::change_dir(env, &id);
    let evidence_dir = change.join("evidence/visual/screens").join(&screen);
    if let Ok(entries) = std::fs::read_dir(&evidence_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.contains(&format!("--{state}.")) {
                std::fs::remove_file(entry.path()).expect("remove state evidence");
            }
        }
    }
    let specs = change.join("specs");
    let Ok(entries) = std::fs::read_dir(&specs) else {
        return;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let Ok(features) = std::fs::read_dir(&dir) else {
            continue;
        };
        for feature in features.flatten() {
            if feature
                .path()
                .extension()
                .is_none_or(|ext| ext != "feature")
            {
                continue;
            }
            let content = std::fs::read_to_string(feature.path()).expect("read delta feature");
            let needle = format!("--{state}.");
            let blocks: Vec<&str> = content
                .split("\n\n")
                .filter(|block| !block.contains(&needle))
                .collect();
            std::fs::write(feature.path(), blocks.join("\n\n")).expect("rewrite delta feature");
        }
    }
}

#[given(
    regex = r#"^a completed change "([^"]+)" whose screen description drops `([^`]+)` without listing it as removed$"#
)]
fn completed_change_drops_screen_reference(world: &mut GivnWorld, id: String, dropped: String) {
    build_declared_change(world, &id, "web", "reader (default)", None);
    let relative = dropped
        .strip_prefix("docs/design/screens/")
        .unwrap_or(&dropped);
    if let Some((screen, _)) = relative.split_once('/') {
        support::drop_reference_from_screen_description(&project_root(world), screen, relative);
    }
}

fn completed_rebuild_change(world: &mut GivnWorld, id: &str, outcome: &str) {
    let env = support::env(world);
    prepare_archive_environment(env);
    let change = start_completed_change(env, id);
    let design = format!(
        "# Design: fixture\n\n## Decisions\n\n- Rebuild scope: component\n- Rebuild access: working-tree\n- Rebuild outcome: {outcome}\n\n## Visual Design Contract\n\n- Interface: web\n- Screens: reader (default)\n"
    );
    support::write_design(&change, &design);
    write_screen_reference_fixtures(env, &change, "web", "reader (default)", &[]);
    let root = env.root();
    for relative in support::canonical_relative_references(&root) {
        let canonical = root.join("docs/design/screens").join(&relative);
        let mut bytes = std::fs::read(&canonical).expect("read canonical screen reference");
        bytes.extend_from_slice(b"rebuild-diff");
        support::write_evidence(&change, &relative, &bytes);
    }
    let canonical_path = "docs/design/screens/reader/1920x1080--default.png";
    let canonical_bytes =
        std::fs::read(root.join(canonical_path)).expect("read frozen canonical reference");
    world.visual_contract.recorded_canonical = Some((canonical_path.to_string(), canonical_bytes));
    let fresh_relative = "reader/1920x1080--default.png";
    let fresh_bytes = std::fs::read(change.join("evidence/visual/screens").join(fresh_relative))
        .expect("read fresh rebuild evidence");
    world.visual_contract.recorded_fresh_evidence = Some((fresh_relative.to_string(), fresh_bytes));
    remember_change(world, id);
}

#[given(
    regex = r#"^a completed rebuild change "([^"]+)" with canonical references and fresh differing rebuild evidence$"#
)]
fn completed_rebuild_change_with_fresh_evidence(world: &mut GivnWorld, id: String) {
    completed_rebuild_change(world, &id, "adopt");
}

#[given(
    regex = r#"^a completed rebuild change "([^"]+)" with a discarded outcome and fresh differing rebuild evidence$"#
)]
fn completed_discarded_rebuild_change_with_fresh_evidence(world: &mut GivnWorld, id: String) {
    completed_rebuild_change(world, &id, "discard");
}

#[given(regex = r#"^a proven legacy archive change "([^"]+)" with legacy visual evidence$"#)]
fn proven_legacy_archive_change(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    let archive = env.path(&format!("givn/archive/{id}"));
    std::fs::create_dir_all(&archive).expect("create legacy archive directory");
    std::fs::write(archive.join("proposal.md"), "# Proposal: legacy\n")
        .expect("write archived legacy proposal");
    let evidence = archive.join("evidence/visual/reader-default/desktop.png");
    std::fs::create_dir_all(evidence.parent().expect("legacy evidence parent"))
        .expect("create legacy evidence directory");
    std::fs::write(&evidence, b"legacy archived screenshot bytes")
        .expect("write archived legacy evidence");
    let receipt = serde_json::json!({
        "schema": 4,
        "change": id,
        "status": "proven",
        "candidate_revision": "fixture-legacy-revision",
        "tested_revision": "fixture-legacy-revision",
        "test_levels": {
            "non_e2e": {
                "status": "passed",
                "total": 1,
                "passed": 1,
                "failed": 0,
                "skipped": 0,
                "seconds": 0.0
            }
        },
        "merge_completed": true
    });
    std::fs::write(
        archive.join("verification.json"),
        format!("{receipt}\n"),
    )
    .expect("write proven legacy archive receipt");
    remember_change(world, &id);
}

#[given("the archived legacy evidence bytes are recorded")]
fn archived_legacy_evidence_recorded(world: &mut GivnWorld) {
    let id = current_change_id(world);
    let archive = project_root(world).join(format!("givn/archive/{id}"));
    let evidence_root = archive.join("evidence/visual");
    let mut files = Vec::new();
    collect_relative_files(&archive, &evidence_root, &mut files);
    assert!(
        !files.is_empty(),
        "the legacy archive fixture has no evidence under {}",
        evidence_root.display()
    );
    let recorded: Vec<(String, Vec<u8>)> = files
        .into_iter()
        .map(|relative| {
            let bytes = std::fs::read(archive.join(&relative))
                .unwrap_or_else(|error| panic!("read archived legacy evidence {relative}: {error}"));
            (relative, bytes)
        })
        .collect();
    world.visual_contract.recorded_legacy_evidence = recorded;
}

#[then("the archived legacy evidence bytes are equal to the recorded bytes")]
fn archived_legacy_evidence_equal(world: &mut GivnWorld) {
    let id = current_change_id(world);
    let archive = project_root(world).join(format!("givn/archive/{id}"));
    let recorded = world.visual_contract.recorded_legacy_evidence.clone();
    assert!(
        !recorded.is_empty(),
        "no archived legacy evidence bytes were recorded"
    );
    for (relative, expected) in recorded {
        let actual = std::fs::read(archive.join(&relative)).unwrap_or_else(|error| {
            panic!("read archived legacy evidence {relative}: {error}")
        });
        assert_eq!(
            actual, expected,
            "archived legacy evidence {relative} changed"
        );
    }
}

#[given(regex = r#"^an unproven archive candidate "([^"]+)" with legacy visual evidence$"#)]
fn unproven_archive_candidate_with_legacy_evidence(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    let archive = env.path(&format!("givn/archive/{id}"));
    std::fs::create_dir_all(&archive).expect("create pending legacy candidate directory");
    std::fs::write(archive.join("proposal.md"), "# Proposal: legacy\n")
        .expect("write pending legacy proposal");
    for name in ["mobile.png", "desktop.png"] {
        let evidence = archive.join(format!("evidence/visual/reader-default/{name}"));
        std::fs::create_dir_all(evidence.parent().expect("legacy evidence parent"))
            .expect("create legacy evidence directory");
        std::fs::write(&evidence, b"legacy pending screenshot bytes")
            .expect("write pending legacy evidence");
    }
    archive_proof_support::write_pending_receipt(&archive, &id, true, &[], None, &[], &[]);
    remember_change(world, &id);
}

#[then(regex = r#"^the change "([^"]+)" remains active$"#)]
fn change_remains_active(world: &mut GivnWorld, id: String) {
    let change = project_root(world).join(format!("givn/changes/{id}"));
    assert!(
        change.is_dir(),
        "change {id} is no longer active at {}",
        change.display()
    );
}

#[then(regex = r#"^the archive candidate "([^"]+)" remains unproven$"#)]
fn archive_candidate_remains_unproven(world: &mut GivnWorld, id: String) {
    let archive = project_root(world).join(format!("givn/archive/{id}"));
    assert!(
        archive.is_dir(),
        "archive candidate {id} disappeared from {}",
        archive.display()
    );
    assert_eq!(
        archive_proof_support::receipt_status(world, &id),
        "pending",
        "archive candidate {id} is no longer unproven"
    );
    assert!(
        !project_root(world)
            .join(format!("givn/changes/{id}"))
            .exists(),
        "archive candidate {id} was moved back to active changes"
    );
}

#[given(regex = r#"^a completed change "([^"]+)" with legacy visual evidence$"#)]
fn completed_change_with_legacy_evidence(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    prepare_archive_environment(env);
    let change = start_completed_change(env, &id);
    let design = "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile, desktop\n";
    support::write_design(&change, design);
    let title = "Consumer opens the legacy screen";
    let feature = format!(
        "@givn.delta @legacy-fixture\nFeature: Legacy fixture\n\n  @givn.added @e2e\n  Scenario: {title}\n    Given a fixture screen state\n    Then the legacy screen is observed\n"
    );
    support::write_delta_feature(&change, "legacy-fixture", &feature);
    common::clear_no_behavior_fixture(env, &id);
    common::declare_fixture_routing(env, &id);
    let slug = givn::integrity_hook::scenario_slug(title);
    for viewport in ["mobile", "desktop"] {
        let path = change
            .join("evidence/visual")
            .join(&slug)
            .join(format!("{viewport}.png"));
        std::fs::create_dir_all(path.parent().expect("legacy evidence parent"))
            .expect("create legacy evidence directory");
        std::fs::write(&path, b"legacy screenshot bytes").expect("write legacy evidence");
    }
    remember_change(world, &id);
}

// ─── Canonical screen reference preconditions and assertions ───────────────

fn canonical_relative(canonical: &str) -> &str {
    canonical
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"))
}

#[given(regex = r#"^the canonical file "([^"]+)" does not exist$"#)]
fn canonical_file_absent(world: &mut GivnWorld, canonical: String) {
    let path = support::env(world).path(&canonical);
    if path.exists() {
        std::fs::remove_file(&path).expect("remove canonical screen reference");
    }
    assert!(
        !path.exists(),
        "canonical file {canonical:?} unexpectedly exists"
    );
}

#[given(regex = r#"^the canonical file "([^"]+)" exists$"#)]
fn canonical_file_exists_given(world: &mut GivnWorld, canonical: String) {
    let root = project_root(world);
    support::write_canonical_for_size(&root, canonical_relative(&canonical));
    assert!(
        root.join(&canonical).is_file(),
        "canonical file {canonical:?} was not created"
    );
}

#[given(regex = r#"^the canonical file "([^"]+)" holds previous bytes$"#)]
fn canonical_file_holds_previous_bytes(world: &mut GivnWorld, canonical: String) {
    let path = support::env(world).path(&canonical);
    std::fs::create_dir_all(path.parent().expect("canonical reference parent"))
        .expect("create canonical reference directory");
    std::fs::write(&path, b"previous canonical screen reference bytes\n")
        .expect("write previous canonical bytes");
}

#[then(regex = r#"^the canonical file "([^"]+)" exists$"#)]
fn canonical_file_exists_then(world: &mut GivnWorld, canonical: String) {
    let path = support::env(world).path(&canonical);
    assert!(
        path.is_file(),
        "expected canonical file {canonical:?} to exist"
    );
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

#[then(regex = r#"^the canonical file "([^"]+)" equals the change visual evidence$"#)]
fn canonical_file_equals_evidence(world: &mut GivnWorld, canonical: String) {
    let id = current_change_id(world);
    let change = archived_or_active_change_dir(world, &id);
    let evidence = change
        .join("evidence/visual/screens")
        .join(canonical_relative(&canonical));
    let canonical_path = project_root(world).join(&canonical);
    let canonical_bytes =
        std::fs::read(&canonical_path).unwrap_or_else(|error| panic!("read {canonical}: {error}"));
    let evidence_bytes = std::fs::read(&evidence)
        .unwrap_or_else(|error| panic!("read visual evidence {}: {error}", evidence.display()));
    assert_eq!(
        canonical_bytes, evidence_bytes,
        "canonical file {canonical} does not equal the change visual evidence"
    );
    world.visual_contract.last_canonical_checked = Some(canonical);
}

#[then(regex = r#"^the canonical file "([^"]+)" is unchanged$"#)]
fn canonical_file_is_unchanged(world: &mut GivnWorld, canonical: String) {
    let (recorded_path, recorded_bytes) = world
        .visual_contract
        .recorded_canonical
        .clone()
        .expect("no canonical file bytes were recorded");
    assert_eq!(
        recorded_path, canonical,
        "the recorded canonical file does not match {canonical:?}"
    );
    let actual = std::fs::read(project_root(world).join(&canonical))
        .unwrap_or_else(|error| panic!("read {canonical}: {error}"));
    assert_eq!(
        actual, recorded_bytes,
        "canonical file {canonical} changed during archive"
    );
}

fn collect_relative_files(root: &Path, directory: &Path, files: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_relative_files(root, &path, files);
        } else if path.is_file()
            && let Ok(relative) = path.strip_prefix(root)
        {
            files.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[then("the archived change keeps the visual evidence file")]
fn archived_change_keeps_visual_evidence(world: &mut GivnWorld) {
    let id = current_change_id(world);
    let archived = project_root(world).join(format!("givn/archive/{id}"));
    let evidence_root = archived.join("evidence/visual/screens");
    let mut files = Vec::new();
    collect_relative_files(&evidence_root, &evidence_root, &mut files);
    assert!(
        !files.is_empty(),
        "archived change {id} kept no visual evidence under {}",
        evidence_root.display()
    );
    if let Some(canonical) = world.visual_contract.last_canonical_checked.clone() {
        let retained = evidence_root.join(canonical_relative(&canonical));
        assert!(
            retained
                .metadata()
                .map(|metadata| metadata.is_file() && metadata.len() > 0)
                .unwrap_or(false),
            "archived change {id} did not keep visual evidence {}",
            retained.display()
        );
    }
}

#[then("the archived change keeps the fresh rebuild evidence")]
fn archived_change_keeps_fresh_rebuild_evidence(world: &mut GivnWorld) {
    let id = current_change_id(world);
    let archived = project_root(world).join(format!("givn/archive/{id}"));
    let (relative, expected) = world
        .visual_contract
        .recorded_fresh_evidence
        .clone()
        .expect("no fresh rebuild evidence bytes were recorded");
    let archived_evidence = archived.join("evidence/visual/screens").join(&relative);
    let bytes = std::fs::read(&archived_evidence).unwrap_or_else(|error| {
        panic!(
            "read archived rebuild evidence {}: {error}",
            archived_evidence.display()
        )
    });
    assert!(
        !bytes.is_empty(),
        "archived rebuild evidence is empty: {}",
        archived_evidence.display()
    );
    assert_eq!(
        bytes,
        expected,
        "archived rebuild evidence changed; fresh evidence was lost: {}",
        archived_evidence.display()
    );
}

#[then(regex = r#"^the directory "([^"]+)" does not contain files from the legacy evidence$"#)]
fn directory_does_not_contain_legacy_evidence(world: &mut GivnWorld, directory: String) {
    let id = current_change_id(world);
    let root = project_root(world);
    let change = archived_or_active_change_dir(world, &id);
    let legacy_root = change.join("evidence/visual");
    let mut legacy_files = Vec::new();
    collect_relative_files(&legacy_root, &legacy_root, &mut legacy_files);
    assert!(
        !legacy_files.is_empty(),
        "the legacy fixture has no evidence under {}",
        legacy_root.display()
    );
    let legacy_bytes: Vec<Vec<u8>> = legacy_files
        .iter()
        .filter_map(|relative| std::fs::read(legacy_root.join(relative)).ok())
        .collect();
    let screens = root.join(&directory);
    let mut screen_files = Vec::new();
    collect_relative_files(&screens, &screens, &mut screen_files);
    for relative in &screen_files {
        for legacy in &legacy_files {
            assert!(
                !relative.ends_with(legacy),
                "directory {directory} contains legacy evidence {legacy}: {relative}"
            );
        }
        let bytes = std::fs::read(screens.join(relative)).expect("read screen directory file");
        assert!(
            !legacy_bytes.contains(&bytes),
            "{directory} contains the bytes of a legacy evidence file: {relative}"
        );
    }
}
