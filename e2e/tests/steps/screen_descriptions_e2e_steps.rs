//! E2E step definitions for the `screen-descriptions` capability.

use cucumber::given;

use crate::harness as common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

#[given("a declared web project with a complete valid visual contract")]
fn declared_web_project_with_complete_contract(world: &mut GivnWorld) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, true, false);
    world.env = Some(env);
}

#[given(regex = r#"^the screen description "([^"]+)" embeds "([^"]+)" and "([^"]+)"$"#)]
fn screen_description_embeds_two(
    world: &mut GivnWorld,
    screen: String,
    first: String,
    second: String,
) {
    let env = support::env(world);
    let references = [first.as_str(), second.as_str()];
    support::write_screen_description(
        &env.root(),
        &screen,
        &support::screen_description(&screen, &references),
    );
}
