//! Kokomo addon façade: the shared `knowledge/` vault check, the discovery
//! flow derived from that vault, and the vault scaffold.
//!
//! Consumers import from this module only; `check`, `flow`, and `vault` are
//! private so the addon's surface is one module boundary.

mod check;
mod flow;
mod vault;

use std::path::Path;

use anyhow::Result;

pub use check::{KNOWLEDGE_FOLDERS, KNOWLEDGE_TEMPLATES};
pub use flow::{DiscoveryState, DiscoveryStep, DraftRecord, StepStatus};
pub use vault::{refresh_contract_assets, scaffold_vault, sync_suite};

/// `givn kokomo check [--json]`: validate the vault and return the exit code.
pub fn check(json: bool) -> Result<i32> {
    check::run_check(json)
}

/// `givn kokomo status [--json]`: report Kokomo discovery progress.
pub fn status(json: bool) -> Result<()> {
    flow::run_status(json)
}

/// The vault contract gate for `givn check`, `givn archive`, and `givn new`.
pub fn validate_vault(project_root: &Path, change: Option<&str>) -> Result<()> {
    check::verify_project(project_root, change)
}

/// Persona ids resolved from the shared vault's `knowledge/personas/`.
pub fn persona_ids(project_root: &Path) -> Vec<String> {
    check::knowledge_persona_ids(project_root)
}

/// The discovery state derived from the vault; an unreadable vault yields the
/// all-pending state.
pub fn discovery_state(project_root: &Path) -> DiscoveryState {
    DiscoveryState::from_vault(project_root).unwrap_or_else(|_| DiscoveryState::all_pending())
}
