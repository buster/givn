//! Durable visual interface contract Components and helpers.

pub mod archive;
pub mod contract;
pub mod diff;
pub mod image;
pub mod legacy;
pub mod paths;
pub mod rebuild;
pub mod reference_steps;
pub mod retention;
pub mod review;
pub mod screens;
pub mod tokens;

use std::path::Path;

use crate::config::user_interfaces::UserInterfaces;
use crate::visual::screens::{ScreenDescriptions, ScreenValidationContext};
use crate::visual::tokens::VisualTokens;

/// A named visual-contract refusal carrying its project-relative path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualFinding {
    pub path: String,
    pub message: String,
}

/// Validate the durable `docs/design/` contract for an effective declaration.
pub fn validate_durable_contract(
    project_root: &Path,
    interfaces: &UserInterfaces,
    context: &ScreenValidationContext,
) -> Vec<VisualFinding> {
    if !interfaces.has_visual_interface() {
        return Vec::new();
    }
    let mut findings = VisualTokens::validate(project_root, interfaces);
    let tokens = VisualTokens::load(project_root).ok();
    findings.extend(ScreenDescriptions::validate(
        project_root,
        interfaces,
        tokens.as_ref(),
        context,
    ));
    findings
}
