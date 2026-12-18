use cucumber::{given, then, when};

use crate::steps::GivnWorld;

fn project_root(world: &GivnWorld) -> std::path::PathBuf {
    world
        .env
        .as_ref()
        .map(|env| env.path(""))
        .expect("a project root is required first")
}

#[then(regex = r##"^the ejected design template contains "(.+)"$"##)]
fn ejected_design_template_contains(world: &mut GivnWorld, needle: String) {
    let stdout = crate::steps::stdout(world);
    assert!(
        stdout.contains("givn/artifacts/design/design.md"),
        "eject output did not identify the design template path: {stdout}"
    );

    let path = project_root(world).join("givn/artifacts/design/design.md");
    let content = std::fs::read_to_string(&path).expect("read ejected design template");
    assert!(
        content.contains(&needle),
        "ejected design template missing {needle:?}: {content}"
    );
}

#[then(regex = r##"^the ejected design template does not contain "(.+)"$"##)]
fn ejected_design_template_does_not_contain(world: &mut GivnWorld, needle: String) {
    let stdout = crate::steps::stdout(world);
    assert!(
        stdout.contains("givn/artifacts/design/design.md"),
        "eject output did not identify the design template path: {stdout}"
    );

    let path = project_root(world).join("givn/artifacts/design/design.md");
    let content = std::fs::read_to_string(&path).expect("read ejected design template");
    assert!(
        !content.contains(&needle),
        "ejected design template unexpectedly contains {needle:?}: {content}"
    );
}

fn ejected_template_contains(world: &mut GivnWorld, artifact: &str, file: &str, needle: &str) {
    let stdout = crate::steps::stdout(world);
    let expected = format!("givn/artifacts/{artifact}/{file}");
    assert!(
        stdout.contains(&expected),
        "eject output did not identify the {artifact} template path: {stdout}"
    );

    let path = project_root(world).join(&expected);
    let content = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "read ejected {artifact} template {}: {error}",
            path.display()
        )
    });
    assert!(
        content.contains(needle),
        "ejected {artifact} template missing {needle:?}: {content}"
    );
}

#[then(regex = r##"^the ejected proposal template contains "(.+)"$"##)]
fn ejected_proposal_template_contains(world: &mut GivnWorld, needle: String) {
    ejected_template_contains(world, "proposal", "proposal.md", &needle);
}

#[then(regex = r##"^the ejected design-review template contains "(.+)"$"##)]
fn ejected_design_review_template_contains(world: &mut GivnWorld, needle: String) {
    ejected_template_contains(world, "design-review", "design-review.md", &needle);
}

#[then(regex = r##"^the ejected review template does not contain "(.+)"$"##)]
fn ejected_review_template_does_not_contain(world: &mut GivnWorld, needle: String) {
    let stdout = crate::steps::stdout(world);
    let expected = "givn/artifacts/review/review.md";
    assert!(
        stdout.contains(expected),
        "eject output did not identify the review template path: {stdout}"
    );

    let path = project_root(world).join(expected);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read ejected review template {}: {error}", path.display()));
    assert!(
        !content.contains(&needle),
        "ejected review template unexpectedly contains {needle:?}: {content}"
    );
}

// --- Declared visual interface contract scenarios --------------------------

use crate::common;
use crate::steps::visual_contract_support as support;

fn contract_design(body: &str) -> String {
    format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n{body}\n\n## Notes\n\nFollow-up context.\n"
    )
}

fn change_with_design(world: &mut GivnWorld, id: &str, design: String) {
    let env = support::env(world);
    let change = support::start_change(env, id);
    support::write_design(&change, &design);
    world.visual_contract.last_change_id = Some(id.to_string());
    world.last_change_id = Some(id.to_string());
}

#[given(regex = r#"^a change "([^"]+)" whose design declares `Interface: ([^`]+)`$"#)]
fn change_declares_interface(world: &mut GivnWorld, id: String, interface: String) {
    change_with_design(
        world,
        &id,
        contract_design(&format!("- Interface: {interface}")),
    );
}

#[given(
    regex = r#"^a change "([^"]+)" whose design declares `Interface: ([^`]+)` without a Screens line$"#
)]
fn change_declares_interface_without_screens(world: &mut GivnWorld, id: String, interface: String) {
    change_with_design(
        world,
        &id,
        contract_design(&format!("- Interface: {interface}")),
    );
}

#[given(
    regex = r#"^a change "([^"]+)" whose design declares `Interface: ([^`]+)` and `Screens: ([^`]+)`$"#
)]
fn change_declares_interface_and_screens(
    world: &mut GivnWorld,
    id: String,
    interface: String,
    screens: String,
) {
    change_with_design(
        world,
        &id,
        contract_design(&format!("- Interface: {interface}\n- Screens: {screens}")),
    );
}

#[given(
    regex = r#"^a change "([^"]+)" whose design declares `Interface: ([^`]+)` with the malformed Screens line "([^"]*)"$"#
)]
fn change_declares_interface_with_malformed_screens(
    world: &mut GivnWorld,
    id: String,
    interface: String,
    screens: String,
) {
    change_with_design(
        world,
        &id,
        contract_design(&format!("- Interface: {interface}\n- Screens: {screens}")),
    );
}

#[given(
    regex = r#"^a change "([^"]+)" whose design declares a Visual Design Contract without an Interface line$"#
)]
fn change_declares_contract_without_interface(world: &mut GivnWorld, id: String) {
    change_with_design(world, &id, contract_design("- Screens: reader (default)"));
}

#[given(
    regex = r#"^a change "([^"]+)" whose design declares `Interface: ([^`]+)` with the legacy `([^`]+):` field$"#
)]
fn change_declares_interface_with_legacy_field(
    world: &mut GivnWorld,
    id: String,
    interface: String,
    field: String,
) {
    let value = match field.as_str() {
        "Viewports" => "mobile (360x780), desktop (1920x1080)",
        "States" => "empty, loading",
        "Design system" => "docs/design/design-system.md",
        other => panic!("unknown legacy visual contract field: {other}"),
    };
    change_with_design(
        world,
        &id,
        contract_design(&format!("- Interface: {interface}\n- {field}: {value}")),
    );
}

#[given(regex = r#"^a change "([^"]+)" whose design contains the declared-only marker "([^"]+)"$"#)]
fn change_design_contains_declared_only_marker(world: &mut GivnWorld, id: String, marker: String) {
    let body = format!("- Interface: web\n- Viewports: mobile (360x780)\n{marker}");
    change_with_design(world, &id, contract_design(&body));
}

fn mark_behavior_none(change_dir: &std::path::Path) {
    let proposal_path = change_dir.join("proposal.md");
    let mut proposal = std::fs::read_to_string(&proposal_path).unwrap_or_default();
    if !proposal.contains("Behavior change:") {
        if !proposal.ends_with('\n') {
            proposal.push('\n');
        }
        proposal.push_str("\nBehavior change: none\n");
        std::fs::write(&proposal_path, proposal).expect("write proposal.md");
    }
    let skip_path = change_dir.join(".givn-skip");
    if !skip_path.exists() {
        std::fs::write(skip_path, "specs\n").expect("write .givn-skip");
    }
}

#[given(
    regex = r#"^a change "([^"]+)" whose design records a rebuild and omits the Visual Design Contract$"#
)]
fn change_records_rebuild_without_contract(world: &mut GivnWorld, id: String) {
    let design = "# Design: fixture\n\n## Decisions\n\n- Rebuild scope: component\n- Rebuild access: working-tree\n- Rebuild outcome: discard\n"
        .to_string();
    change_with_design(world, &id, design);
}

#[given(
    regex = r#"^a change "([^"]+)" whose design records `Visual change: none` with reason "([^"]+)"$"#
)]
fn change_records_visual_change_none_with_reason(
    world: &mut GivnWorld,
    id: String,
    reason: String,
) {
    change_with_design(
        world,
        &id,
        contract_design(&format!(
            "- Visual change: none\n- Visual change reason: {reason}"
        )),
    );
    let env = support::env(world);
    mark_behavior_none(&support::change_dir(env, &id));
}

#[given(
    regex = r#"^a change "([^"]+)" whose design records `Visual change: none` without a reason$"#
)]
fn change_records_visual_change_none_without_reason(world: &mut GivnWorld, id: String) {
    change_with_design(world, &id, contract_design("- Visual change: none"));
}

#[given(
    regex = r#"^a change "([^"]+)" whose design records a rebuild and `Visual change: none` with reason "([^"]+)"$"#
)]
fn change_records_rebuild_visual_change_none(world: &mut GivnWorld, id: String, reason: String) {
    let design = format!(
        "# Design: fixture\n\n## Decisions\n\n- Rebuild scope: component\n- Rebuild access: working-tree\n- Rebuild outcome: adopt\n\n## Visual Design Contract\n\n- Visual change: none\n- Visual change reason: {reason}\n"
    );
    change_with_design(world, &id, design);
}

#[when(
    regex = r#"^the user starts a change "([^"]+)" whose design records `Visual change: none` with reason "([^"]+)"$"#
)]
fn user_starts_change_with_visual_change_none(world: &mut GivnWorld, id: String, reason: String) {
    change_with_design(
        world,
        &id,
        contract_design(&format!(
            "- Visual change: none\n- Visual change reason: {reason}"
        )),
    );
}

#[given("a declared web project with no durable visual contract artifacts")]
fn declared_web_without_contract_artifacts(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "user-interfaces: [web]");
    let design = env.path("docs/design");
    if design.exists() {
        std::fs::remove_dir_all(&design).expect("remove durable design artifacts");
    }
    world.env = Some(env);
}

#[given("a givn project without a `user-interfaces` key")]
fn project_without_declaration(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "# no user interface declaration");
    assert!(
        support::declared_interfaces(&env).is_none(),
        "the legacy fixture unexpectedly declares user interfaces"
    );
    world.env = Some(env);
}

#[given(
    "the change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/plan-form.md`"
)]
fn change_adds_durable_contract_artifacts(world: &mut GivnWorld) {
    let env = support::env(world);
    assert!(
        world.visual_contract.last_change_id.is_some(),
        "a change fixture must exist first"
    );
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let references = [
        "plan-form/360x780--default.png",
        "plan-form/1920x1080--default.png",
    ];
    support::write_screen_description(
        &env.root(),
        "plan-form",
        &support::screen_description("plan-form", &references),
    );
}
