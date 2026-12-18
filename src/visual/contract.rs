//! Fail-closed Visual Design Contract parsing and validation.

use std::path::Path;

use anyhow::{Result, bail};

use crate::config::user_interfaces::{UserInterface, UserInterfaces};
use crate::state::actual_markdown;
use crate::visual::paths::{CANONICAL_PATTERN_HINT, CanonicalReference, is_kebab_case};
use crate::visual::reference_steps::VisualReferenceSteps;
use crate::visual::screens::ScreenDescriptions;

/// One affected screen and its states from the `Screens:` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenStates {
    pub screen: String,
    pub states: Vec<String>,
}

/// The parsed `## Visual Design Contract` fields.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VisualContractSection {
    pub interface: Option<String>,
    pub screens: Vec<ScreenStates>,
    pub removed_references: Vec<String>,
    pub visual_change_none: bool,
    pub visual_change_reason: Option<String>,
}

struct ParsedContract {
    section: VisualContractSection,
    errors: Vec<String>,
}

/// The `VisualDesignContract` Component interface.
pub struct VisualDesignContract;

impl VisualDesignContract {
    /// Parse the `## Visual Design Contract` section from a design document.
    pub fn parse(design: &str) -> Option<VisualContractSection> {
        parse_contract(design).map(|parsed| parsed.section)
    }

    /// Refuse legacy fields and the legacy `Interface: terminal` value in a
    /// declared project, pointing at the correct declared field or value.
    pub fn validate_declared_form(design: &str) -> Result<()> {
        let mut errors = Vec::new();
        for (key, value) in contract_fields(design) {
            match key.as_str() {
                "Viewports" => errors.push(
                    "legacy field 'Viewports:' is not accepted in a declared project; use \
                     'Screens: <screen> (<state>, ...)' with screen capture sizes from \
                     docs/design/tokens.json instead"
                        .to_string(),
                ),
                "States" => errors.push(
                    "legacy field 'States:' is not accepted in a declared project; declare \
                     states in 'Screens: <screen> (<state>, ...)' instead"
                        .to_string(),
                ),
                "Design system" => errors.push(
                    "legacy field 'Design system:' is not accepted in a declared project; the \
                     durable design system is docs/design/design-system.md and affected screens \
                     are named by 'Screens:'"
                        .to_string(),
                ),
                "Interface" if value.eq_ignore_ascii_case("terminal") => errors.push(
                    "legacy value 'Interface: terminal' is not accepted in a declared project; \
                     use 'Interface: tui' (declared values: web, tui, cli, none)"
                        .to_string(),
                ),
                _ => {}
            }
        }
        if !errors.is_empty() {
            bail!("Visual Design Contract: {}", errors.join("; "));
        }
        Ok(())
    }

    /// Validate the change's Visual Design Contract for a declared web or tui
    /// project.
    pub fn validate(
        project_root: &Path,
        change_dir: &Path,
        design: &str,
        interfaces: &UserInterfaces,
    ) -> Result<VisualContractSection> {
        let Some(parsed) = parse_contract(design) else {
            bail!(
                "Visual Design Contract missing from design.md: a declared web or tui change requires a '## Visual Design Contract' section"
            );
        };
        let section = parsed.section;
        Self::validate_declared_form(design)?;

        if section.visual_change_none {
            if design_records_rebuild(design) {
                bail!(
                    "Visual change: none is refused for an ISE rebuild; record the affected screens in the Visual Design Contract"
                );
            }
            if section
                .visual_change_reason
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
            {
                bail!("Visual change: none requires a non-empty 'Visual change reason:' line");
            }
            validate_removed_references(&section)?;
            if !durable_structure_exists(project_root, change_dir) {
                bail!(
                    "Visual change: none is refused while the durable visual structure is incomplete; establish docs/design/tokens.json, docs/design/design-system.md, at least one screen description under docs/design/screens/, and at least one visual reference step"
                );
            }
            return Ok(section);
        }

        if !parsed.errors.is_empty() {
            bail!("Visual Design Contract: {}", parsed.errors.join("; "));
        }
        let Some(raw_interface) = section.interface.as_deref() else {
            bail!("Visual Design Contract is missing the required '- Interface:' line");
        };
        let normalized = normalize_value(raw_interface).to_ascii_lowercase();
        if normalized == "none" {
            bail!("Interface: none is refused for a declared web or tui change");
        }
        let interface = match normalized.as_str() {
            "web" => UserInterface::Web,
            "tui" => UserInterface::Tui,
            "cli" => UserInterface::Cli,
            _ => bail!(
                "Interface '{raw_interface}' is not accepted; use web, tui, or cli in the Visual Design Contract"
            ),
        };
        if !interfaces.contains(interface) {
            bail!(
                "Interface '{}' is not declared for this change (declared interfaces: {})",
                normalized,
                interfaces.display()
            );
        }
        validate_removed_references(&section)?;
        if interface == UserInterface::Cli {
            return Ok(section);
        }
        if section.screens.is_empty() {
            bail!("Visual Design Contract is missing the required '- Screens:' line");
        }
        Ok(section)
    }
}

fn normalize_value(value: &str) -> &str {
    value.trim().trim_matches(['`', '*', '_']).trim()
}

fn parse_contract(design: &str) -> Option<ParsedContract> {
    let body = contract_body(design)?;
    let mut section = VisualContractSection::default();
    let mut errors = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let line = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .unwrap_or(trimmed);
        let Some((raw_key, raw_value)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key.trim().trim_matches(['*', '`', '_']).trim();
        let value = raw_value.trim();
        match key {
            "Interface" => section.interface = Some(normalize_value(value).to_string()),
            "Screens" => section.screens = parse_screens(value, &mut errors),
            "Removed references" => {
                section.removed_references = value
                    .split(',')
                    .map(normalize_value)
                    .filter(|entry| !entry.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            "Visual change" => {
                section.visual_change_none = normalize_value(value).eq_ignore_ascii_case("none");
            }
            "Visual change reason" => {
                section.visual_change_reason = Some(normalize_value(value).to_string());
            }
            _ => {}
        }
    }
    Some(ParsedContract { section, errors })
}

pub(crate) fn contract_body(design: &str) -> Option<String> {
    let actual = actual_markdown(design);
    let mut lines = actual.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim() == "## Visual Design Contract" {
            let mut body = String::new();
            for line in lines {
                let trimmed = line.trim_start();
                if trimmed.starts_with("## ") {
                    break;
                }
                body.push_str(line);
                body.push('\n');
            }
            return Some(body);
        }
    }
    None
}

fn contract_fields(design: &str) -> Vec<(String, String)> {
    let Some(body) = contract_body(design) else {
        return Vec::new();
    };
    let mut fields = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let line = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .unwrap_or(trimmed);
        let Some((raw_key, raw_value)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key
            .trim()
            .trim_matches(['*', '`', '_'])
            .trim()
            .to_string();
        let value = raw_value
            .trim()
            .trim_matches(['`', '*', '_'])
            .trim()
            .to_string();
        fields.push((key, value));
    }
    fields
}

fn parse_screens(value: &str, errors: &mut Vec<String>) -> Vec<ScreenStates> {
    let mut entries = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    for character in value.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                current.push(character);
            }
            ',' if depth == 0 => {
                entries.push(std::mem::take(&mut current));
            }
            _ => current.push(character),
        }
    }
    entries.push(current);
    let mut screens = Vec::new();
    for entry in entries {
        let entry = normalize_value(&entry);
        if entry.is_empty() {
            continue;
        }
        let Some((screen, states_text)) = entry.split_once('(') else {
            errors.push(format!(
                "malformed Screens entry '{entry}'; expected '<screen> (<state>, ...)'"
            ));
            continue;
        };
        let Some(states_text) = states_text.trim().strip_suffix(')') else {
            errors.push(format!(
                "malformed Screens entry '{entry}'; expected '<screen> (<state>, ...)'"
            ));
            continue;
        };
        let screen = screen.trim();
        if !is_kebab_case(screen) {
            errors.push(format!(
                "malformed Screens entry '{entry}'; screen '{screen}' must be kebab-case"
            ));
            continue;
        }
        let states: Vec<String> = states_text
            .split(',')
            .map(normalize_value)
            .filter(|state| !state.is_empty())
            .map(str::to_string)
            .collect();
        if states.is_empty() || states.iter().any(|state| !is_kebab_case(state)) {
            errors.push(format!(
                "malformed Screens entry '{entry}'; expected '<screen> (<state>, ...)'"
            ));
            continue;
        }
        screens.push(ScreenStates {
            screen: screen.to_string(),
            states,
        });
    }
    screens
}

fn validate_removed_references(section: &VisualContractSection) -> Result<()> {
    for entry in &section.removed_references {
        if CanonicalReference::parse_project_relative(entry).is_err() {
            bail!(
                "Removed references entry '{entry}' is not a canonical screen reference; expected {CANONICAL_PATTERN_HINT}"
            );
        }
    }
    Ok(())
}

fn design_records_rebuild(design: &str) -> bool {
    crate::visual::rebuild::design_records_rebuild(design)
}

fn durable_structure_exists(project_root: &Path, change_dir: &Path) -> bool {
    let tokens = project_root.join("docs/design/tokens.json").is_file();
    let design_system = project_root.join("docs/design/design-system.md").is_file();
    let screens = ScreenDescriptions::load(project_root)
        .map(|descriptions| !descriptions.screens.is_empty())
        .unwrap_or(false);
    let reference_steps =
        VisualReferenceSteps::has_reference_step_in_dir(&change_dir.join("specs"))
            || VisualReferenceSteps::has_reference_step_in_dir(&project_root.join("givn/specs"));
    tokens && design_system && screens && reference_steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_format_requires_declared_fields() {
        for (design, expected) in [
            (
                "## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780)\n",
                vec!["Viewports:", "Screens:"],
            ),
            (
                "## Visual Design Contract\n\n- Interface: web\n- States: empty\n",
                vec!["States:", "Screens:"],
            ),
            (
                "## Visual Design Contract\n\n- Interface: web\n- Design system: docs/design/design-system.md\n",
                vec!["Design system:", "docs/design/design-system.md"],
            ),
            (
                "## Visual Design Contract\n\n- Interface: terminal\n",
                vec!["Interface: terminal", "tui"],
            ),
        ] {
            let error = VisualDesignContract::validate_declared_form(design)
                .expect_err("legacy form must be refused in a declared project");
            let message = error.to_string();
            for needle in expected {
                assert!(
                    message.contains(needle),
                    "refusal missing {needle:?}: {message}"
                );
            }
        }
        assert!(
            VisualDesignContract::validate_declared_form(
                "## Visual Design Contract\n\n- Interface: tui\n- Screens: reader (default)\n"
            )
            .is_ok()
        );
    }
}
