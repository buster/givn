//! E2E step definitions for the `declare-user-interfaces` capability.

use cucumber::{given, when};

use crate::harness as common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

#[given(
    regex = r#"^a givn project with a change "([^"]+)" whose design omits the Visual Design Contract$"#
)]
fn project_with_change_omitting_contract(world: &mut GivnWorld, id: String) {
    let env = common::make_init_root_without_git();
    let change = support::start_change(&env, &id);
    support::write_design_without_contract(&change);
    world.last_change_id = Some(id);
    world.env = Some(env);
}

#[when(regex = r#"^the user declares `([^`]+)` in `givn/config\.yaml`$"#)]
fn user_declares_interfaces(world: &mut GivnWorld, declaration: String) {
    let env = support::env(world);
    support::replace_config_declaration(env, &declaration);
}
