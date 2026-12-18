//! Step definitions for the `visual-contract-migration` capability.

use cucumber::given;

use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

#[given(regex = r#"^a prepared visual migration change "([^"]+)"$"#)]
fn prepared_visual_migration_change(world: &mut GivnWorld, id: String) {
    let env = support::env(world);
    support::write_prepared_visual_migration_change(
        env,
        &id,
        "1.0.0",
        "1.1.0",
        "fixture-upgrade-commit",
    );
}
