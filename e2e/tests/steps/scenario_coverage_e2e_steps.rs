//! E2E step definitions for the `measure-scenario-coverage` capability.
//!
//! The e2e package cannot link the product crate, so this file carries the
//! minimal fixture mirror needed by the single `@e2e` scenario.

use crate::steps::GivnWorld;
use cucumber::given;

#[given("a scenario coverage corpus")]
fn scenario_coverage_corpus(_world: &mut GivnWorld) {
    unimplemented!("TODO")
}

#[given(
    regex = r#"^the coverage report covers (\d+) of (\d+) valid lines of "([^"]+)" at lines (.+)$"#
)]
fn coverage_report_covers(
    _world: &mut GivnWorld,
    _covered: u64,
    _valid: u64,
    _path: String,
    _ranges: String,
) {
    unimplemented!("TODO")
}
