//! E2E step definitions for the `visual-tokens` capability.

use cucumber::then;

use crate::steps::GivnWorld;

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
