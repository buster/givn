//! Step definitions for the `screen-descriptions` capability and the shared
//! declared-visual-project fixtures.

use cucumber::{given, then};

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn fresh_project(world: &mut GivnWorld) -> &common::TestEnv {
    let env = common::make_init_root();
    world.env = Some(env);
    world.env.as_ref().expect("project env was just set")
}

fn declared_web_base(world: &mut GivnWorld) -> &common::TestEnv {
    let env = fresh_project(world);
    support::replace_config_declaration(env, "user-interfaces: [web]");
    env
}

fn write_default_web_references(env: &common::TestEnv) -> Vec<&'static str> {
    let references = vec![
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ];
    for reference in &references {
        support::write_canonical_for_size(&env.root(), reference);
    }
    references
}

#[given("a declared web project with a complete valid visual contract")]
fn declared_web_project_with_complete_contract(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, true, false);
    world.env = Some(env);
}

#[given(
    regex = r#"^a declared web project with a complete valid visual contract declaring `([^`]+)`$"#
)]
fn declared_web_project_with_complete_contract_and_declaration(
    world: &mut GivnWorld,
    declaration: String,
) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, true, false);
    support::replace_config_declaration(&env, &declaration);
    world.env = Some(env);
}

#[given("a declared web project without any screen description")]
fn declared_web_project_without_screen_description(world: &mut GivnWorld) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
}

#[given(
    regex = r#"^a declared web project whose screen description "([^"]+)" embeds the undeclared screen capture size "([^"]+)"$"#
)]
fn declared_web_project_embeds_undeclared_size(
    world: &mut GivnWorld,
    screen: String,
    size: String,
) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let relative = format!("{screen}/{size}--default.png");
    support::write_canonical_for_size(&env.root(), &relative);
    support::write_screen_description(
        &env.root(),
        &screen,
        &support::screen_description(&screen, &[relative.as_str()]),
    );
}

#[given(
    regex = r#"^a declared web project whose screen description "([^"]+)" has an unterminated reference link$"#
)]
fn declared_web_project_unterminated_reference_link(world: &mut GivnWorld, screen: String) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let content = format!(
        "# Screen: {screen}\n\n## Hierarchy\n\nPrimary content first.\n\n## Layout\n\nSingle column at every size.\n\n## Overlays\n\nNo overlay.\n\n## Focus and keymap\n\nFocus starts on the primary action.\n\n## Motion\n\nReduced motion removes transitions.\n\n## References\n\n![broken](reader/360x780--default.png\n"
    );
    support::write_screen_description(&env.root(), &screen, &content);
}

#[given("a declared web project with a complete valid visual contract and `ise` effective")]
fn declared_web_project_with_complete_contract_and_ise(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, true, false);
    let output = common::run_givn(&env, &["addons", "enable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.env = Some(env);
}

#[given("a declared tui project with a complete valid visual contract")]
fn declared_tui_project_with_complete_contract(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, false, true);
    world.env = Some(env);
}

#[given(
    regex = r#"^a declared web project whose screen description "([^"]+)" omits the section "([^"]+)"$"#
)]
fn screen_description_omits_section(world: &mut GivnWorld, screen: String, section: String) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let references = if section == "References" {
        Vec::new()
    } else {
        write_default_web_references(env)
    };
    support::write_screen_description(
        &env.root(),
        &screen,
        &support::screen_description_without_section(&screen, &section, &references),
    );
}

#[given(
    regex = r#"^a declared web project whose screen description "([^"]+)" has sections but embeds no reference$"#
)]
fn screen_description_embeds_no_reference(world: &mut GivnWorld, screen: String) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let content = support::screen_description(&screen, &[]).replace(
        "## References\n\n",
        "## References\n\nNo references recorded.\n\n",
    );
    support::write_screen_description(&env.root(), &screen, &content);
}

#[given(
    regex = r#"^a declared web project whose screen description "([^"]+)" embeds "([^"]+)" which does not exist$"#
)]
fn screen_description_embeds_missing_reference(
    world: &mut GivnWorld,
    screen: String,
    reference: String,
) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    support::write_screen_description(
        &env.root(),
        &screen,
        &support::screen_description(&screen, &[reference.as_str()]),
    );
}

#[given(regex = r#"^an unembedded canonical reference file "([^"]+)"$"#)]
fn unembedded_canonical_reference_file(world: &mut GivnWorld, path: String) {
    let env = support::env(world);
    let relative = path
        .strip_prefix("docs/design/screens/")
        .unwrap_or_else(|| panic!("canonical reference path: {path}"));
    support::write_canonical_for_size(&env.root(), relative);
}

#[given(regex = r#"^a declared web project whose screen reference file is "([^"]+)"$"#)]
fn declared_web_project_with_reference_file(world: &mut GivnWorld, path: String) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let full = env.path(&path);
    std::fs::create_dir_all(full.parent().expect("reference file parent"))
        .expect("create reference directory");
    std::fs::write(full, b"reference bytes").expect("write screen reference file");
}

#[given(regex = r#"^a declared web project whose screen description "([^"]+)" embeds "([^"]+)"$"#)]
fn declared_web_project_screen_embeds_reference(
    world: &mut GivnWorld,
    screen: String,
    reference: String,
) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    support::write_screen_description(
        &env.root(),
        &screen,
        &support::screen_description(&screen, &[reference.as_str()]),
    );
}

#[given(regex = r#"^the screen description "([^"]+)" embeds "([^"]+)"$"#)]
fn screen_description_embeds_reference(world: &mut GivnWorld, screen: String, reference: String) {
    let env = support::env(world);
    support::write_screen_description(
        &env.root(),
        &screen,
        &support::screen_description(&screen, &[reference.as_str()]),
    );
}

#[given(
    regex = r#"^a declared web project whose screen description "([^"]+)" embeds a reference without a description$"#
)]
fn screen_description_embeds_reference_without_description(world: &mut GivnWorld, screen: String) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    support::write_design_system(&env.root());
    let reference = format!("{screen}/360x780--default.png");
    support::write_canonical_for_size(&env.root(), &reference);
    support::write_screen_description(
        &env.root(),
        &screen,
        &support::screen_description_without_reference_description(&screen, &reference),
    );
}

#[given(regex = r#"^an extra file "([^"]+)"$"#)]
fn extra_file(world: &mut GivnWorld, path: String) {
    let env = support::env(world);
    let full = env.path(&path);
    std::fs::create_dir_all(full.parent().expect("extra file parent"))
        .expect("create extra file directory");
    std::fs::write(full, "extra content\n").expect("write extra file");
}

#[then("stderr contains no visual contract finding")]
fn stderr_contains_no_visual_contract_finding(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(
        !stderr.contains("visual contract")
            && !stderr.contains("VISU")
            && !stderr.contains("docs/design"),
        "stderr unexpectedly reports a visual contract finding: {stderr}"
    );
}
