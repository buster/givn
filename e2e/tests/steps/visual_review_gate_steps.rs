use cucumber::given;
use std::path::PathBuf;

use crate::steps::GivnWorld;

fn project_root(world: &GivnWorld) -> PathBuf {
    world
        .env
        .as_ref()
        .map(|env| env.path(""))
        .expect("a project root is required first")
}

fn change_dir(world: &GivnWorld) -> PathBuf {
    let id = world
        .last_change_id
        .clone()
        .expect("a change id is required");
    project_root(world).join(format!("givn/changes/{id}"))
}

fn write_visual_contract(world: &GivnWorld, interface: &str, viewports: Option<&str>) {
    let mut contract =
        format!("# Design: fixture\n\n## Visual Design Contract\n\n- Interface: {interface}\n");
    if let Some(viewports) = viewports {
        contract.push_str(&format!("- Viewports: {viewports}\n"));
    }
    contract.push_str("- Design system: docs/design/design-system.md\n\nFixture contract.\n");
    std::fs::write(change_dir(world).join("design.md"), contract).expect("write design.md");
    ensure_fixture_delta(world);
}

/// The review gate requires an explicit behavior artifact: a delta feature or
/// a no-behavior-change declaration. A visual contract scenario without its
/// own delta models one added scenario and refreshes the receipt to match.
fn ensure_fixture_delta(world: &GivnWorld) {
    let env = world.env.as_ref().expect("a fixture project is required");
    let id = world
        .last_change_id
        .clone()
        .expect("a change id is required");
    let specs = env.path(&format!("givn/changes/{id}/specs"));
    let has_delta = std::fs::read_dir(&specs)
        .map(|entries| {
            entries.flatten().any(|entry| {
                entry.path().is_dir()
                    && std::fs::read_dir(entry.path())
                        .map(|nested| {
                            nested.flatten().any(|file| {
                                file.path().extension().is_some_and(|ext| ext == "feature")
                            })
                        })
                        .unwrap_or(false)
            })
        })
        .unwrap_or(false);
    if !has_delta {
        crate::harness::write_fixture_delta(env, &id, "visual-fixture", "Visual fixture behavior");
        crate::steps::archive_proof_support::refresh_change_receipt(world, &id);
    }
}

#[given(
    regex = r##"^the change's design\.md declares a visual design contract naming viewports "([^"]+)" and "([^"]+)"$"##
)]
fn design_declares_contract(world: &mut GivnWorld, first: String, second: String) {
    write_visual_contract(
        world,
        "web",
        Some(&format!("{first} (360x780), {second} (1920x1080)")),
    );
}

#[given("the change's design.md declares a visual design contract for the terminal interface")]
fn design_declares_terminal_contract(world: &mut GivnWorld) {
    write_visual_contract(world, "terminal", None);
}

#[given("the change's design.md declares no visual design contract")]
fn design_declares_no_contract(world: &mut GivnWorld) {
    let design = "# Design: fixture\n\nNo visual contract in this design.\n";
    std::fs::write(change_dir(world).join("design.md"), design).expect("write design.md");
    ensure_fixture_delta(world);
}

#[given(regex = r##"^the change's design\.md declares the visual interface "([^"]+)"$"##)]
fn design_declares_interface(world: &mut GivnWorld, kind: String) {
    write_visual_contract(world, &kind, None);
}

#[given("the change's design.md declares a web visual contract without viewports")]
fn design_declares_web_without_viewports(world: &mut GivnWorld) {
    write_visual_contract(world, "web", None);
}

#[given(regex = r##"^the change's delta spec contains an @e2e scenario "([^"]+)"$"##)]
fn delta_spec_contains_e2e(world: &mut GivnWorld, title: String) {
    let dir = change_dir(world).join("specs/fixture");
    std::fs::create_dir_all(&dir).expect("create delta specs dir");
    let feature = format!(
        "@givn.delta @fixture-capability\n\nFeature: Fixture capability\n\n  @givn.added @e2e\n  Scenario: {title}\n    Given the fixture universe is ready\n    When the fixture observer looks\n    Then the fixture records a unique observation\n"
    );
    std::fs::write(dir.join("fixture-capability.feature"), feature).expect("write delta feature");
    let id = world
        .last_change_id
        .clone()
        .expect("a change id is required");
    let env = world.env.as_ref().expect("a fixture project is required");
    crate::harness::clear_no_behavior_fixture(env, &id);
    crate::harness::declare_fixture_routing(env, &id);
    crate::steps::archive_proof_support::refresh_change_receipt(world, &id);
}

fn evidence_path(world: &GivnWorld, title: &str, file: &str) -> PathBuf {
    change_dir(world)
        .join("evidence/visual")
        .join(crate::harness::timing::scenario_slug(title))
        .join(file)
}

#[given(
    regex = r##"^the change has a final-state screenshot for "([^"]+)" at viewport "([^"]+)"$"##
)]
fn has_final_state_screenshot(world: &mut GivnWorld, title: String, viewport: String) {
    let path = evidence_path(world, &title, &format!("{viewport}.png"));
    std::fs::create_dir_all(path.parent().unwrap()).expect("create evidence dir");
    std::fs::write(&path, b"final-state screenshot bytes").expect("write screenshot");
}

#[given(
    regex = r##"^the change has an empty screenshot file for "([^"]+)" at viewport "([^"]+)"$"##
)]
fn has_empty_screenshot(world: &mut GivnWorld, title: String, viewport: String) {
    let path = evidence_path(world, &title, &format!("{viewport}.png"));
    std::fs::create_dir_all(path.parent().unwrap()).expect("create evidence dir");
    std::fs::write(&path, b"").expect("write empty screenshot");
}

#[given(regex = r##"^the change has a captured transcript for "([^"]+)"$"##)]
fn has_captured_transcript(world: &mut GivnWorld, title: String) {
    let path = evidence_path(world, &title, "transcript.txt");
    std::fs::create_dir_all(path.parent().unwrap()).expect("create evidence dir");
    std::fs::write(&path, b"$ givn export\nok\n").expect("write transcript");
}

fn review_line_key(line: &str) -> Option<&str> {
    let line = line
        .trim()
        .trim_start_matches(['-', '*', ' '])
        .trim_matches(['*', '`', '_']);
    let (key, _) = line.split_once(':')?;
    Some(key.trim())
}

fn verdict_index(lines: &[String]) -> Option<usize> {
    lines.iter().position(|line| {
        let trimmed = line.trim().trim_matches(['*', '`', '_']);
        trimmed.starts_with("REVIEW:") || trimmed.starts_with("VERDICT:")
    })
}

#[given(regex = r##"^the change's review\.md contains "([^"]+)"$"##)]
fn review_md_contains(world: &mut GivnWorld, text: String) {
    let env = world.env.as_ref().expect("a fixture project is required");
    crate::steps::visual_contract_support::ensure_fixture_persona(&env.root());
    let path = change_dir(world).join("review.md");
    let base =
        "# Review: fixture\n\nREADME-IMPACT: none\n\nPERSONAS: fixture-persona\n\nREVIEW: PASS\n";
    let existing = std::fs::read_to_string(&path).unwrap_or_else(|_| base.to_string());
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    let target_key = review_line_key(&text).map(str::to_string);
    if target_key.as_deref() != Some("PERSONAS")
        && !lines
            .iter()
            .any(|line| review_line_key(line) == Some("PERSONAS"))
    {
        let insert_at = verdict_index(&lines).unwrap_or(lines.len());
        lines.insert(insert_at, "PERSONAS: fixture-persona".to_string());
    }
    let mut replaced = false;
    if let Some(key) = &target_key {
        for line in &mut lines {
            if review_line_key(line) == Some(key.as_str()) {
                *line = text.clone();
                replaced = true;
                break;
            }
        }
    }
    if !replaced {
        match verdict_index(&lines) {
            Some(index) => lines.insert(index, text),
            None => lines.push(text),
        }
    }
    let mut review = lines.join("\n");
    review.push('\n');
    std::fs::write(&path, review).expect("write review.md");
}

#[given("the change's review.md contains no visual verdict")]
fn review_md_no_verdict(world: &mut GivnWorld) {
    let review = "# Review: fixture\n\nREADME-IMPACT: none\n\nREVIEW: PASS\n";
    std::fs::write(change_dir(world).join("review.md"), review).expect("write review.md");
}

#[given(regex = r##"^the change's design\.md declares the UI states "([^"]+)"$"##)]
fn design_declares_ui_states(world: &mut GivnWorld, states: String) {
    let path = change_dir(world).join("design.md");
    let mut design = std::fs::read_to_string(&path).expect("read design.md");
    design.push_str(&format!("- States: {states}\n"));
    std::fs::write(&path, design).expect("write design.md");
}

#[given(regex = r##"^the change has final-state screenshots for "([^"]+)" at both viewports$"##)]
fn has_final_state_screenshots_both(world: &mut GivnWorld, title: String) {
    for viewport in ["mobile", "desktop"] {
        let path = evidence_path(world, &title, &format!("{viewport}.png"));
        std::fs::create_dir_all(path.parent().unwrap()).expect("create evidence dir");
        std::fs::write(&path, b"final-state screenshot bytes").expect("write screenshot");
    }
}

#[given(
    regex = r##"^the change has state screenshots for "([^"]+)" at both viewports for states "([^"]+)"$"##
)]
fn has_state_screenshots_both(world: &mut GivnWorld, title: String, states: String) {
    for viewport in ["mobile", "desktop"] {
        for state in states
            .split(',')
            .map(str::trim)
            .filter(|state| !state.is_empty())
        {
            let path = evidence_path(world, &title, &format!("{viewport}--{state}.png"));
            std::fs::create_dir_all(path.parent().unwrap()).expect("create evidence dir");
            std::fs::write(&path, b"state screenshot bytes").expect("write screenshot");
        }
    }
}

#[given(
    regex = r##"^the change has a state screenshot for "([^"]+)" at viewport "([^"]+)" in state "([^"]+)"$"##
)]
fn has_state_screenshot(world: &mut GivnWorld, title: String, viewport: String, state: String) {
    let path = evidence_path(world, &title, &format!("{viewport}--{state}.png"));
    std::fs::create_dir_all(path.parent().unwrap()).expect("create evidence dir");
    std::fs::write(&path, b"state screenshot bytes").expect("write screenshot");
}

#[given(
    regex = r##"^the change has an empty state screenshot for "([^"]+)" at viewport "([^"]+)" in state "([^"]+)"$"##
)]
fn has_empty_state_screenshot(
    world: &mut GivnWorld,
    title: String,
    viewport: String,
    state: String,
) {
    let path = evidence_path(world, &title, &format!("{viewport}--{state}.png"));
    std::fs::create_dir_all(path.parent().unwrap()).expect("create evidence dir");
    std::fs::write(&path, b"").expect("write empty state screenshot");
}

#[given(regex = r##"^the change's review\.md declares the persona disposition "(.*)"$"##)]
fn review_md_persona_disposition(world: &mut GivnWorld, value: String) {
    let review = format!(
        "# Review: fixture\n\nREADME-IMPACT: none\n\nREVIEW: PASS\n\nVISUAL-REVIEW: PASS\n\nPERSONAS: {value}\n"
    );
    std::fs::write(change_dir(world).join("review.md"), review).expect("write review.md");
}

#[given("the change's review.md declares no persona disposition")]
fn review_md_no_persona_disposition(world: &mut GivnWorld) {
    let review =
        "# Review: fixture\n\nREADME-IMPACT: none\n\nREVIEW: PASS\n\nVISUAL-REVIEW: PASS\n";
    std::fs::write(change_dir(world).join("review.md"), review).expect("write review.md");
}

#[given(regex = r##"^the change's review\.md also contains "([^"]+)"$"##)]
fn review_md_also_contains(world: &mut GivnWorld, text: String) {
    let path = change_dir(world).join("review.md");
    let mut review = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        "# Review: fixture\n\nREADME-IMPACT: none\n\nREVIEW: PASS\n".to_string()
    });
    review.push_str(&format!("\n{text}\n"));
    std::fs::write(&path, review).expect("write review.md");
}
