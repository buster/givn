//! CLI adapter for `givn visual request|approve|reject`.
//!
//! The adapter resolves the change, enforces the interactive-terminal
//! requirement for the `tty` channel, and prints the request id and digest or
//! the recorded decision and request id. Approval rules live in the
//! `VisualApproval` Component.

use std::io::IsTerminal;

use anyhow::{Result, bail};

use crate::visual::approval::{ApprovalChannel, ApprovalDecision, VisualApproval};

/// Refresh `visual-diff.md` and write the pending visual approval request.
pub fn request(change: &str) -> Result<()> {
    let project_root = std::env::current_dir()?;
    let change_dir = crate::state::resolve_change_dir(&project_root, change)?;
    let request = VisualApproval::request(&project_root, &change_dir, change)?;
    println!("Visual approval request: {}", request.request_id);
    println!("digest: {}", request.digest);
    Ok(())
}

/// Record an approved receipt for the pending visual approval request.
pub fn approve(change: &str, channel: ApprovalChannel, note: Option<&str>) -> Result<()> {
    decide(change, ApprovalDecision::Approved, channel, note)
}

/// Record a rejected receipt for the pending visual approval request.
pub fn reject(change: &str, channel: ApprovalChannel, note: Option<&str>) -> Result<()> {
    decide(change, ApprovalDecision::Rejected, channel, note)
}

fn decide(
    change: &str,
    decision: ApprovalDecision,
    channel: ApprovalChannel,
    note: Option<&str>,
) -> Result<()> {
    if channel == ApprovalChannel::Tty && !std::io::stdin().is_terminal() {
        bail!(
            "the `tty` approval channel requires an interactive terminal; run the command from a terminal or omit --channel"
        );
    }
    let project_root = std::env::current_dir()?;
    let change_dir = crate::state::resolve_change_dir(&project_root, change)?;
    let receipt = VisualApproval::record_decision(
        &project_root,
        &change_dir,
        change,
        decision,
        channel,
        note,
    )?;
    println!(
        "Recorded visual approval receipt: {} (request {})",
        receipt.decision.as_str(),
        receipt.request_id
    );
    Ok(())
}
