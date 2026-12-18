use cucumber::given;
use std::path::PathBuf;

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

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
    if interface != "none" {
        if let Some(viewports) = viewports {
            contract.push_str(&format!("- Viewports: {viewports}\n"));
        }
        contract.push_str("- Design system: docs/design/design-system.md\n");
    }
    contract.push_str("\nFixture contract.\n");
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
        crate::common::write_fixture_delta(env, &id, "visual-fixture", "Visual fixture behavior");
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
    crate::common::clear_no_behavior_fixture(env, &id);
    crate::common::declare_fixture_routing(env, &id);
    crate::steps::archive_proof_support::refresh_change_receipt(world, &id);
}

fn evidence_path(world: &GivnWorld, title: &str, file: &str) -> PathBuf {
    change_dir(world)
        .join("evidence/visual")
        .join(givn::integrity_hook::scenario_slug(title))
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
pub(crate) fn review_md_contains(world: &mut GivnWorld, text: String) {
    let env = world.env.as_ref().expect("a fixture project is required");
    support::ensure_fixture_persona(&env.root());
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
            Some(index) => lines.insert(index, text.clone()),
            None => lines.push(text.clone()),
        }
    }
    let mut review = lines.join("\n");
    review.push('\n');
    std::fs::write(&path, review).expect("write review.md");
}

#[given("the change's review.md does not contain a `Rebuild finding:` line")]
fn review_md_without_rebuild_finding(world: &mut GivnWorld) {
    let path = change_dir(world).join("review.md");
    let existing = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        "# Review: fixture\n\nREADME-IMPACT: none\n\nPERSONAS: fixture-persona\n\nREVIEW: PASS\n"
            .to_string()
    });
    let filtered: Vec<&str> = existing
        .lines()
        .filter(|line| !line.contains("Rebuild finding:"))
        .collect();
    let mut review = filtered.join("\n");
    review.push('\n');
    std::fs::write(&path, review).expect("write review.md");
}

#[given("the change's review.md contains no visual verdict")]
fn review_md_no_verdict(world: &mut GivnWorld) {
    let review = "# Review: fixture\n\nREADME-IMPACT: none\n\nREVIEW: PASS\n";
    std::fs::write(change_dir(world).join("review.md"), review).expect("write review.md");
}

#[given(regex = r##"^the change's design declares `Interface: ([^`]+)` and `Screens: ([^`]+)`$"##)]
fn change_design_declares_interface_and_screens(
    world: &mut GivnWorld,
    interface: String,
    screens: String,
) {
    let design = support::design_with_contract(&interface, &screens);
    std::fs::write(change_dir(world).join("design.md"), design).expect("write design.md");
}

#[given("the change has no design.md")]
fn change_has_no_design(world: &mut GivnWorld) {
    let path = change_dir(world).join("design.md");
    if path.exists() {
        std::fs::remove_file(path).expect("remove design.md");
    }
}

#[given(regex = r##"^the change's design lists removed reference "([^"]+)"$"##)]
fn design_lists_removed_reference(world: &mut GivnWorld, removed: String) {
    let path = change_dir(world).join("design.md");
    let content = std::fs::read_to_string(&path).expect("read design.md");
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let index = lines
        .iter()
        .position(|line| line.trim_start().starts_with("- Screens:"))
        .unwrap_or_else(|| lines.len().saturating_sub(1));
    lines.insert(index + 1, format!("- Removed references: {removed}"));
    let mut updated = lines.join("\n");
    updated.push('\n');
    std::fs::write(&path, updated).expect("write design.md");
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

// --- Declared visual interface contract fixtures ----------------------------

fn current_change_id(world: &GivnWorld) -> String {
    world
        .visual_contract
        .last_change_id
        .clone()
        .or_else(|| world.last_change_id.clone())
        .expect("a change fixture must exist first")
}

fn write_reference_step_delta(
    world: &mut GivnWorld,
    screen: &str,
    state: &str,
    entries: &[(String, &str)],
) {
    let env = world.env.as_ref().expect("a fixture project is required");
    let id = current_change_id(world);
    let change_dir = support::change_dir(env, &id);
    let steps: String = entries
        .iter()
        .map(|(size, extension)| {
            format!(
                "    Then record visual reference \"docs/design/screens/{screen}/{size}--{state}.{extension}\"\n"
            )
        })
        .collect();
    let feature = format!(
        "@givn.delta @visual-fixture\nFeature: Visual fixture\n\n  @givn.added @e2e\n  Scenario: Consumer records the {screen} {state} visual reference\n    Given a fixture screen state\n{steps}"
    );
    support::write_delta_feature(&change_dir, "visual-fixture", &feature);
    for (size, extension) in entries {
        let relative = format!("{screen}/{size}--{state}.{extension}");
        support::embed_reference_in_screen_description(&env.root(), screen, &relative);
    }
    common::clear_no_behavior_fixture(env, &id);
    common::declare_fixture_routing(env, &id);
    world.last_change_id = Some(id.clone());
    world.visual_contract.last_change_id = Some(id);
}

fn web_size_entries() -> Vec<(String, &'static str)> {
    vec![
        ("360x780".to_string(), "png"),
        ("1920x1080".to_string(), "png"),
    ]
}

fn terminal_size_entries() -> Vec<(String, &'static str)> {
    vec![("80x24".to_string(), "svg"), ("120x40".to_string(), "svg")]
}

#[given(
    regex = r##"^the change's delta spec contains an @e2e scenario with visual reference steps for `([^`]+)` state `([^`]+)` at both default web sizes$"##
)]
fn delta_spec_reference_steps_web(world: &mut GivnWorld, screen: String, state: String) {
    write_reference_step_delta(world, &screen, &state, &web_size_entries());
}

#[given(
    regex = r##"^the change's delta spec contains an @e2e scenario with visual reference steps for `([^`]+)` state `([^`]+)` at both default terminal sizes$"##
)]
fn delta_spec_reference_steps_terminal(world: &mut GivnWorld, screen: String, state: String) {
    write_reference_step_delta(world, &screen, &state, &terminal_size_entries());
}

#[given(
    regex = r##"^the change's delta spec contains an @e2e scenario with SVG visual reference steps for `([^`]+)` state `([^`]+)` at both default web sizes$"##
)]
fn delta_spec_reference_steps_web_svg(world: &mut GivnWorld, screen: String, state: String) {
    let entries: Vec<(String, &'static str)> = vec![
        ("360x780".to_string(), "svg"),
        ("1920x1080".to_string(), "svg"),
    ];
    write_reference_step_delta(world, &screen, &state, &entries);
    for (size, _) in &entries {
        let relative = format!("{screen}/{size}--{state}.svg");
        let (width, height) = support::size_dimensions(size);
        support::write_evidence(
            &change_dir(world),
            &relative,
            support::svg_bytes(width, height).as_bytes(),
        );
    }
}

#[given(
    regex = r##"^the change has valid terminal screen reference evidence for `([^`]+)` state `([^`]+)` at both default terminal sizes$"##
)]
fn change_has_valid_terminal_evidence(world: &mut GivnWorld, screen: String, state: String) {
    for (size, _) in terminal_size_entries() {
        let relative = format!("{screen}/{size}--{state}.svg");
        let (width, height) = support::size_dimensions(&size);
        let view_box_svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\"/>\n"
        );
        support::write_evidence(&change_dir(world), &relative, view_box_svg.as_bytes());
    }
}

#[given(
    regex = r##"^the change's desktop screen reference evidence for `([^`]+)` state `([^`]+)` contains the image defect "(.*)"$"##
)]
fn desktop_evidence_image_defect(
    world: &mut GivnWorld,
    screen: String,
    state: String,
    defect: String,
) {
    let relative = format!("{screen}/1920x1080--{state}.png");
    let bytes = match defect.as_str() {
        "truncated header" => {
            let mut bytes = support::png_bytes(1920, 1080);
            bytes.truncate(8);
            bytes
        }
        "missing IHDR" => {
            let mut bytes = support::png_bytes(1920, 1080);
            bytes[12..16].copy_from_slice(b"JUNK");
            bytes
        }
        "zero dimensions" => support::png_bytes(0, 1080),
        other => panic!("unknown PNG defect: {other}"),
    };
    support::write_evidence(&change_dir(world), &relative, &bytes);
}

#[given(
    regex = r##"^the change's terminal screen reference evidence for `([^`]+)` state `([^`]+)` contains the SVG defect "(.*)"$"##
)]
fn terminal_evidence_svg_defect(
    world: &mut GivnWorld,
    screen: String,
    state: String,
    defect: String,
) {
    let relative = format!("{screen}/120x40--{state}.svg");
    let bytes = match defect.as_str() {
        "root is not svg" => "<div width=\"120\" height=\"40\"/>\n".to_string(),
        "no root element" => "<?xml version=\"1.0\"?>\n".to_string(),
        "malformed XML" => "<svg".to_string(),
        "no dimensions" => "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>\n".to_string(),
        "invalid viewBox" => {
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 a b\"/>\n".to_string()
        }
        "zero viewBox dimension" => {
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 0 40\"/>\n".to_string()
        }
        "non-integer dimension" => {
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"120.5\" height=\"40\"/>\n"
                .to_string()
        }
        other => panic!("unknown SVG defect: {other}"),
    };
    support::write_evidence(&change_dir(world), &relative, bytes.as_bytes());
}

fn write_screen_evidence(
    world: &GivnWorld,
    screen: &str,
    state: &str,
    size: &str,
    extension: &str,
) {
    let change_dir = change_dir(world);
    let relative = format!("{screen}/{size}--{state}.{extension}");
    support::write_evidence_for_size(&change_dir, &relative);
}

#[given(
    regex = r##"^the change has valid screen reference evidence for `([^`]+)` state `([^`]+)` at both default web sizes$"##
)]
fn change_has_valid_web_evidence(world: &mut GivnWorld, screen: String, state: String) {
    for (size, extension) in web_size_entries() {
        write_screen_evidence(world, &screen, &state, &size, extension);
    }
}

#[given(
    regex = r##"^the change has screen reference evidence for `([^`]+)` state `([^`]+)` at only the mobile size$"##
)]
fn change_has_mobile_only_evidence(world: &mut GivnWorld, screen: String, state: String) {
    write_screen_evidence(world, &screen, &state, "360x780", "png");
}

#[given(
    regex = r##"^the change has an empty screen reference evidence file for `([^`]+)` state `([^`]+)` at the desktop size$"##
)]
fn change_has_empty_desktop_evidence(world: &mut GivnWorld, screen: String, state: String) {
    write_screen_evidence(world, &screen, &state, "360x780", "png");
    let relative = format!("{screen}/1920x1080--{state}.png");
    support::write_evidence(&change_dir(world), &relative, b"");
}

#[given(
    regex = r##"^the change has an invalid image file for `([^`]+)` state `([^`]+)` at the desktop size$"##
)]
fn change_has_invalid_desktop_evidence(world: &mut GivnWorld, screen: String, state: String) {
    write_screen_evidence(world, &screen, &state, "360x780", "png");
    let relative = format!("{screen}/1920x1080--{state}.png");
    support::write_evidence(&change_dir(world), &relative, b"not a png image\n");
}

#[given(
    regex = r##"^the change has a screen reference image for `([^`]+)` state `([^`]+)` at the desktop size with dimensions ([0-9]+)x([0-9]+)$"##
)]
fn change_has_desktop_evidence_dimensions(
    world: &mut GivnWorld,
    screen: String,
    state: String,
    width: u32,
    height: u32,
) {
    write_screen_evidence(world, &screen, &state, "360x780", "png");
    let relative = format!("{screen}/1920x1080--{state}.png");
    support::write_evidence(
        &change_dir(world),
        &relative,
        &support::png_bytes(width, height),
    );
}

#[given(
    regex = r##"^the change has a terminal screen reference SVG for `([^`]+)` state `([^`]+)` at the "([^"]+)" size with dimensions ([0-9]+)x([0-9]+)$"##
)]
fn change_has_terminal_evidence_dimensions(
    world: &mut GivnWorld,
    screen: String,
    state: String,
    size: String,
    width: u32,
    height: u32,
) {
    for (candidate, extension) in terminal_size_entries() {
        let relative = format!("{screen}/{candidate}--{state}.{extension}");
        if candidate == size {
            support::write_evidence(
                &change_dir(world),
                &relative,
                support::svg_bytes(width, height).as_bytes(),
            );
        } else {
            support::write_evidence_for_size(&change_dir(world), &relative);
        }
    }
}
