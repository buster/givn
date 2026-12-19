//! Durable screen-description validation.
//!
//! A declared web or tui project carries exactly `docs/design/tokens.json`,
//! `docs/design/design-system.md`, and `docs/design/screens/<screen>.md`, with
//! canonical references embedded by their owning screen description.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};

use crate::config::user_interfaces::UserInterfaces;
use crate::visual::VisualFinding;
use crate::visual::paths::{
    CANONICAL_SCREEN_PREFIX, CanonicalReference, is_kebab_case, screen_description_path,
};
use crate::visual::tokens::{TOKENS_PATH, VisualTokens};

/// Required heading sequence of every screen description.
pub const REQUIRED_SECTIONS: [&str; 6] = [
    "Hierarchy",
    "Layout",
    "Overlays",
    "Focus and keymap",
    "Motion",
    "References",
];

/// The project-relative path of the design-system document.
pub const DESIGN_SYSTEM_PATH: &str = "docs/design/design-system.md";

/// The project-relative screens directory.
pub const SCREENS_DIR: &str = "docs/design/screens/";

/// One parsed Screen reference entry from the References section.
#[derive(Debug, Clone)]
pub struct ScreenReferenceEntry {
    pub target: String,
    pub described: bool,
}

/// One parsed screen description.
#[derive(Debug, Clone)]
pub struct ScreenDescription {
    pub name: String,
    pub path: String,
    pub content: String,
    pub references: Vec<ScreenReferenceEntry>,
}

/// Active-change allowances for pending and removed references.
#[derive(Debug, Clone, Default)]
pub struct ScreenValidationContext {
    pub pending_targets: BTreeSet<String>,
    pub removed_references: BTreeSet<String>,
}

/// All project screen descriptions keyed by screen name.
#[derive(Debug, Clone, Default)]
pub struct ScreenDescriptions {
    pub screens: BTreeMap<String, ScreenDescription>,
}

impl ScreenDescriptions {
    /// Load the direct `docs/design/screens/<screen>.md` descriptions.
    pub fn load(project_root: &Path) -> Result<Self> {
        let directory = project_root.join("docs/design/screens");
        let mut screens = BTreeMap::new();
        if !directory.is_dir() {
            return Ok(Self { screens });
        }
        let mut entries: Vec<std::path::PathBuf> = std::fs::read_dir(&directory)
            .with_context(|| format!("read '{}'", directory.display()))?
            .flatten()
            .map(|entry| entry.path())
            .collect();
        entries.sort();
        for path in entries {
            if !path.is_file() {
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("read '{}'", path.display()))?;
            let references = references_section_entries(&content);
            screens.insert(
                name.to_string(),
                ScreenDescription {
                    name: name.to_string(),
                    path: screen_description_path(name),
                    content,
                    references,
                },
            );
        }
        Ok(Self { screens })
    }

    /// The project-relative canonical paths embedded by current descriptions.
    pub fn embedded_project_paths(&self) -> BTreeSet<String> {
        let mut paths = BTreeSet::new();
        for description in self.screens.values() {
            for entry in &description.references {
                if let Ok(reference) = CanonicalReference::parse_relative(&entry.target) {
                    paths.insert(reference.project_relative());
                }
            }
        }
        paths
    }

    /// Whether a screen description exists for `screen`.
    pub fn has_screen(&self, screen: &str) -> bool {
        self.screens.contains_key(screen)
    }

    /// Validate the durable screen contract for an effective declaration.
    pub fn validate(
        project_root: &Path,
        interfaces: &UserInterfaces,
        tokens: Option<&VisualTokens>,
        context: &ScreenValidationContext,
    ) -> Vec<VisualFinding> {
        if !interfaces.has_visual_interface() {
            return Vec::new();
        }
        let descriptions = match Self::load(project_root) {
            Ok(descriptions) => descriptions,
            Err(error) => {
                return vec![VisualFinding {
                    path: SCREENS_DIR.to_string(),
                    message: format!("read screen descriptions: {error}"),
                }];
            }
        };
        let mut findings = Vec::new();
        let design_system = project_root.join(DESIGN_SYSTEM_PATH);
        let design_system_valid = design_system.is_file()
            && std::fs::read_to_string(&design_system)
                .map(|content| !content.trim().is_empty())
                .unwrap_or(false);
        if !design_system_valid {
            findings.push(VisualFinding {
                path: DESIGN_SYSTEM_PATH.to_string(),
                message: format!(
                    "{DESIGN_SYSTEM_PATH} is required and must not be empty for a declared web or tui project"
                ),
            });
        }
        if descriptions.screens.is_empty() {
            findings.push(VisualFinding {
                path: SCREENS_DIR.to_string(),
                message: format!(
                    "{SCREENS_DIR} requires at least one screen description for a declared web or tui project"
                ),
            });
        }

        let allowed_sizes: BTreeSet<String> = tokens
            .map(|tokens| {
                tokens
                    .declared_sizes(interfaces)
                    .into_iter()
                    .map(|declared| declared.size)
                    .collect()
            })
            .unwrap_or_default();
        let mut embedded_by_screen: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

        for description in descriptions.screens.values() {
            let sections = parse_sections(&description.content);
            for required in REQUIRED_SECTIONS {
                let present = sections
                    .get(required)
                    .is_some_and(|content| !content.trim().is_empty());
                if !present {
                    findings.push(VisualFinding {
                        path: description.path.clone(),
                        message: format!(
                            "screen description '{}' is missing required section '## {required}'",
                            description.name
                        ),
                    });
                }
            }

            let mut embedded_own = BTreeSet::new();
            for entry in &description.references {
                let target = &entry.target;
                if target.starts_with("http://")
                    || target.starts_with("https://")
                    || target.starts_with('#')
                {
                    continue;
                }
                let reference = match CanonicalReference::parse_relative(target) {
                    Ok(reference) => reference,
                    Err(_) => {
                        findings.push(VisualFinding {
                            path: format!("{CANONICAL_SCREEN_PREFIX}{target}"),
                            message: format!(
                                "screen description '{}' embeds invalid screen reference '{target}'; expected docs/design/screens/<screen>/<screen-capture-size>--<state>.png",
                                description.name
                            ),
                        });
                        continue;
                    }
                };
                if reference.screen != description.name {
                    findings.push(VisualFinding {
                        path: reference.project_relative(),
                        message: format!(
                            "screen description '{}' embeds another screen's reference '{target}'",
                            description.name
                        ),
                    });
                    continue;
                }
                let canonical = reference.project_relative();
                embedded_own.insert(canonical.clone());
                if !entry.described {
                    findings.push(VisualFinding {
                        path: canonical.clone(),
                        message: format!(
                            "screen description '{}' embeds screen reference '{}' without a visible description",
                            description.name, target
                        ),
                    });
                }
                if tokens.is_some() && !allowed_sizes.contains(&reference.size) {
                    findings.push(VisualFinding {
                        path: canonical.clone(),
                        message: format!(
                            "screen reference '{target}' embedded by screen '{}' uses undeclared screen capture size '{}'",
                            description.name, reference.size
                        ),
                    });
                }
                let exists = project_root.join(&canonical).is_file();
                if !exists && !context.pending_targets.contains(&canonical) {
                    findings.push(VisualFinding {
                        path: canonical,
                        message: format!(
                            "screen reference '{target}' embedded by screen '{}' does not exist",
                            description.name
                        ),
                    });
                }
            }
            if embedded_own.is_empty() {
                findings.push(VisualFinding {
                    path: description.path.clone(),
                    message: format!(
                        "screen description '{}' embeds no canonical screen reference in its References section",
                        description.name
                    ),
                });
            }
            embedded_by_screen.insert(description.name.clone(), embedded_own);
        }

        for path in files_under_docs_design(project_root) {
            if path == TOKENS_PATH || path == DESIGN_SYSTEM_PATH {
                continue;
            }
            let Some(rest) = path.strip_prefix(SCREENS_DIR) else {
                findings.push(extra_file(&path));
                continue;
            };
            let Some((screen, filename)) = rest.split_once('/') else {
                let valid_description = rest.strip_suffix(".md").is_some_and(is_kebab_case);
                if !valid_description {
                    findings.push(extra_file(&path));
                }
                continue;
            };
            if !is_kebab_case(screen) || filename.contains('/') {
                findings.push(extra_file(&path));
                continue;
            }
            let relative = format!("{screen}/{filename}");
            let reference = match CanonicalReference::parse_relative(&relative) {
                Ok(reference) => reference,
                Err(_) => {
                    findings.push(VisualFinding {
                        path: path.clone(),
                        message: format!(
                            "screen reference file '{filename}' under screen '{screen}' is malformed; expected <screen-capture-size>--<state>.png"
                        ),
                    });
                    continue;
                }
            };
            if tokens.is_some() && !allowed_sizes.contains(&reference.size) {
                findings.push(VisualFinding {
                    path: path.clone(),
                    message: format!(
                        "canonical screen reference '{path}' uses undeclared screen capture size '{}'",
                        reference.size
                    ),
                });
            }
            let embedded = embedded_by_screen
                .get(screen)
                .is_some_and(|paths| paths.contains(&path));
            if !embedded && !context.removed_references.contains(&path) {
                findings.push(VisualFinding {
                    path: path.clone(),
                    message: format!(
                        "orphan screen reference '{path}' is not embedded by the '{screen}' screen description"
                    ),
                });
            }
        }

        findings
    }
}

fn extra_file(path: &str) -> VisualFinding {
    VisualFinding {
        path: path.to_string(),
        message: format!(
            "extra file '{path}' is not part of the durable visual contract; expected only docs/design/tokens.json, docs/design/design-system.md, and docs/design/screens/<screen>.md with canonical references"
        ),
    }
}

fn parse_sections(content: &str) -> BTreeMap<String, String> {
    let mut sections: BTreeMap<String, String> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            current = Some(heading.trim().to_string());
            sections.entry(heading.trim().to_string()).or_default();
            continue;
        }
        if let Some(heading) = &current {
            sections
                .entry(heading.clone())
                .or_default()
                .push_str(&format!("{line}\n"));
        }
    }
    sections
}

fn references_section_entries(content: &str) -> Vec<ScreenReferenceEntry> {
    let sections = parse_sections(content);
    let Some(references) = sections.get("References") else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for line in references.lines() {
        let described = line_has_visible_description(line);
        for target in markdown_image_targets(line) {
            entries.push(ScreenReferenceEntry { target, described });
        }
    }
    entries
}

fn markdown_image_targets(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("![") {
        let after = &rest[start + 2..];
        let Some(alt_end) = after.find("](") else {
            rest = &rest[start + 2..];
            continue;
        };
        let after_alt = &after[alt_end + 2..];
        let Some(target_end) = after_alt.find(')') else {
            break;
        };
        let target = after_alt[..target_end].trim();
        let target = target
            .strip_prefix('<')
            .and_then(|value| value.strip_suffix('>'))
            .unwrap_or(target);
        let target = target.split_whitespace().next().unwrap_or(target);
        if !target.is_empty() {
            targets.push(target.to_string());
        }
        rest = &after_alt[target_end + 1..];
    }
    targets
}

fn line_has_visible_description(line: &str) -> bool {
    let mut text = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("![") {
        text.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(alt_end) = after.find("](") else {
            text.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let after_alt = &after[alt_end + 2..];
        let Some(target_end) = after_alt.find(')') else {
            text.push_str(&rest[start..]);
            rest = "";
            break;
        };
        rest = &after_alt[target_end + 1..];
    }
    text.push_str(rest);
    let trimmed = text.trim_start_matches(|character: char| {
        character == '-'
            || character == '*'
            || character == '+'
            || character == '#'
            || character.is_whitespace()
    });
    trimmed.chars().any(char::is_alphanumeric)
}

fn files_under_docs_design(project_root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    collect_files(&project_root.join("docs/design"), "docs/design", &mut files);
    files.sort();
    files
}

fn collect_files(dir: &Path, relative: &str, files: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let child_relative = format!("{relative}/{name}");
        if path.is_dir() {
            collect_files(&path, &child_relative, files);
        } else if path.is_file() {
            files.push(child_relative);
        }
    }
}
