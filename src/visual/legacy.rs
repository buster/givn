//! Legacy visual contract boundary for undeclared projects.
//!
//! Everything that supports the undeclared-project legacy visual path lives in
//! this module: the legacy `VisualContract` parser, legacy-field refusal in
//! declared projects, the `givn 1.1.0` migration advisory, and the legacy
//! visual review gate.
//!
//! Removal boundary: delete this module, its re-exports in
//! `src/integrity_hook.rs`, the legacy advisory call sites in
//! `src/cli/lint/mod.rs` and `src/cli/check.rs`, and the `{{else}}` branches of
//! the visual sections in `assets/instructions/{design,steps,specs,review}.md`
//! and `assets/templates/{design,review}.md`.

use std::path::Path;

use anyhow::{Result, bail};

use crate::state::strip_fenced_blocks;
use crate::visual::contract::contract_body;
use crate::visual::paths::scenario_slug;

/// A parsed legacy `## Visual Design Contract` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualContract {
    pub interface: VisualInterface,
    pub viewports: Vec<String>,
    pub states: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualInterface {
    Web,
    Terminal,
    None,
}

/// Parse the legacy `## Visual Design Contract` section from a design document.
///
/// Fenced code blocks are removed before scanning so an example contract
/// inside a fence never triggers the gate. Returns `None` when no section
/// exists. The interface defaults to `None` when the section carries no
/// recognized `- Interface:` line.
pub fn parse_visual_contract(design: &str) -> Option<VisualContract> {
    let without_fences = strip_fenced_blocks(design);
    let lines: Vec<&str> = without_fences.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim() == "## Visual Design Contract")?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.trim_start().starts_with("## "))
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());

    let mut interface = VisualInterface::None;
    let mut viewports = Vec::new();
    let mut states = Vec::new();
    for line in &lines[start + 1..end] {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("- Interface:") {
            interface = match value.trim().to_lowercase().as_str() {
                "web" => VisualInterface::Web,
                "terminal" => VisualInterface::Terminal,
                _ => VisualInterface::None,
            };
        } else if let Some(value) = trimmed.strip_prefix("- Viewports:") {
            viewports = value
                .split(',')
                .map(|entry| {
                    entry
                        .split('(')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_lowercase()
                })
                .filter(|name| !name.is_empty())
                .collect();
        } else if let Some(value) = trimmed.strip_prefix("- States:") {
            states = value
                .split(',')
                .map(|entry| entry.trim().to_lowercase())
                .filter(|name| !name.is_empty())
                .collect();
        }
    }
    Some(VisualContract {
        interface,
        viewports,
        states,
    })
}

/// Legacy contract fields and the declared-form checks around them.
pub struct LegacyVisualContract;

impl LegacyVisualContract {
    /// Refuse legacy contract fields or the legacy `Interface: terminal`
    /// value in a declared project, naming the correct declared field or value.
    pub fn refuse_in_declared_project(design: &str) -> Result<()> {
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

    /// Return the non-blocking migration advisory for an undeclared project
    /// whose contract carries declared-only markers, naming `givn 1.1.0`.
    pub fn migration_advisory(design: &str) -> Option<String> {
        let mut markers = Vec::new();
        for (key, value) in contract_fields(design) {
            match key.as_str() {
                "Screens" => markers.push("'Screens:'".to_string()),
                "Removed references" => markers.push("'Removed references:'".to_string()),
                "Visual change" => markers.push("'Visual change:'".to_string()),
                "Visual change reason" => markers.push("'Visual change reason:'".to_string()),
                "Interface" => {
                    let normalized = value.to_ascii_lowercase();
                    if normalized == "tui" || normalized == "cli" {
                        markers.push(format!("'Interface: {normalized}'"));
                    }
                }
                _ => {}
            }
        }
        markers.sort();
        markers.dedup();
        if markers.is_empty() {
            return None;
        }
        Some(format!(
            "legacy visual path: declared-only Visual Design Contract marker {} is ignored; \
             add user-interfaces to givn/config.yaml to migrate before legacy visual contract \
             support is removed in givn 1.1.0",
            markers.join(", ")
        ))
    }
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

/// Check the legacy visual review verdict for an undeclared project change.
/// A change without a contract section is exempt.
pub fn check_visual_review(change_dir: &Path) -> Result<()> {
    let design_path = change_dir.join("design.md");
    if !design_path.exists() {
        return Ok(());
    }
    let design = std::fs::read_to_string(&design_path)?;
    if let Some(advisory) = LegacyVisualContract::migration_advisory(&design) {
        eprintln!("advisory: {advisory}");
    }
    let Some(contract) = parse_visual_contract(&design) else {
        return Ok(());
    };
    if contract.interface == VisualInterface::None {
        return Ok(());
    }
    if contract.interface == VisualInterface::Web && contract.viewports.is_empty() {
        bail!(
            "visual design contract declares a web interface without viewports — \
             name at least one viewport (default: mobile, desktop)"
        );
    }

    let review_path = change_dir.join("review.md");
    if !review_path.exists() {
        bail!(
            "review.md is missing the visual verdict — add \
             'VISUAL-REVIEW: PASS' or 'VISUAL-REVIEW: UNVERIFIED'"
        );
    }
    let review = std::fs::read_to_string(&review_path)?;
    match visual_verdict(&review) {
        VisualVerdict::Pass => {}
        VisualVerdict::Ambiguous => bail!(
            "review.md carries both VISUAL-REVIEW: PASS and VISUAL-REVIEW: UNVERIFIED — \
             record exactly one visual verdict"
        ),
        VisualVerdict::Unverified => bail!(
            "visual review is VISUAL-REVIEW: UNVERIFIED — a human sign-off must resolve it \
             to VISUAL-REVIEW: PASS before review can pass"
        ),
        VisualVerdict::Missing => bail!(
            "review.md is missing the visual verdict — add \
             'VISUAL-REVIEW: PASS' for a declared visual interface"
        ),
    }

    check_persona_disposition(&review, change_dir)?;
    check_visual_evidence(change_dir, &contract)
}

/// A web or terminal visual design contract requires a `PERSONAS:` line naming
/// at least one confirmed Persona, and the value must resolve to a persona file
/// in the project collection. `Interface: none` is exempt: a non-visual
/// contract carries no persona obligation. Fenced examples in the review
/// template do not satisfy the check.
fn check_persona_disposition(review: &str, change_dir: &Path) -> Result<()> {
    let stripped = strip_fenced_blocks(review);
    let Some(value) = persona_disposition(&stripped) else {
        bail!(
            "review.md is missing the persona disposition — add \
             'PERSONAS: <confirmed persona>' to review.md"
        );
    };
    if value.is_empty() || value.eq_ignore_ascii_case("none") {
        bail!(
            "a web or terminal visual design contract requires at least one confirmed Persona — \
             'PERSONAS: {value}' is not a confirmed persona"
        );
    }
    // change_dir is <project_root>/givn/changes/<id>; the persona collection
    // lives at <project_root>/givn/personas.
    let project_root = change_dir
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent);
    let resolved = project_root
        .map(|root| root.join("givn/personas").join(format!("{value}.md")))
        .is_some_and(|path| path.is_file());
    if !resolved {
        bail!(
            "the persona disposition '{value}' matches no file in givn/personas/ — \
             name a confirmed Persona; a reasoned none is valid only when the design \
             declares no visual design contract"
        );
    }
    Ok(())
}

/// Extract the value of the first `PERSONAS:` line.
fn persona_disposition(review: &str) -> Option<String> {
    review.lines().find_map(|line| {
        line.trim()
            .strip_prefix("PERSONAS:")
            .map(|value| value.trim().to_string())
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisualVerdict {
    Pass,
    Unverified,
    Ambiguous,
    Missing,
}

fn visual_verdict(review: &str) -> VisualVerdict {
    match (
        crate::state::actual_entries(review, "VISUAL-REVIEW:")
            .iter()
            .any(|v| v == "PASS"),
        crate::state::actual_entries(review, "VISUAL-REVIEW:")
            .iter()
            .any(|v| v == "UNVERIFIED"),
    ) {
        (true, true) => VisualVerdict::Ambiguous,
        (false, true) => VisualVerdict::Unverified,
        (true, false) => VisualVerdict::Pass,
        (false, false) => VisualVerdict::Missing,
    }
}

/// A zero-byte evidence file counts as missing.
fn is_non_empty_file(path: &Path) -> bool {
    path.metadata()
        .map(|meta| meta.is_file() && meta.len() > 0)
        .unwrap_or(false)
}

/// Check that every delta `@e2e` scenario has the declared legacy evidence.
fn check_visual_evidence(change_dir: &Path, contract: &VisualContract) -> Result<()> {
    let titles = crate::integrity_hook::collect_e2e_scenario_titles(&change_dir.join("specs"))?;
    let evidence_root = change_dir.join("evidence/visual");
    let mut errors = Vec::new();
    for title in &titles {
        let slug = scenario_slug(title);
        match contract.interface {
            VisualInterface::Web => {
                for viewport in &contract.viewports {
                    let path = evidence_root.join(&slug).join(format!("{viewport}.png"));
                    if !is_non_empty_file(&path) {
                        errors.push(format!(
                            "visual evidence missing for scenario '{title}' at viewport \
                             '{viewport}' (expected {})",
                            path.display()
                        ));
                    }
                }
                if !titles.is_empty() {
                    for state in &contract.states {
                        for viewport in &contract.viewports {
                            let found = titles.iter().any(|candidate| {
                                is_non_empty_file(
                                    &evidence_root
                                        .join(scenario_slug(candidate))
                                        .join(format!("{viewport}--{state}.png")),
                                )
                            });
                            if !found {
                                errors.push(format!(
                                    "visual state evidence missing for state '{state}' at viewport \
                                     '{viewport}' (expected a non-empty {viewport}--{state}.png \
                                     under evidence/visual/<scenario-slug>/)"
                                ));
                            }
                        }
                    }
                }
            }
            VisualInterface::Terminal => {
                let path = evidence_root.join(&slug).join("transcript.txt");
                if !is_non_empty_file(&path) {
                    errors.push(format!(
                        "visual evidence missing for scenario '{title}' (expected {})",
                        path.display()
                    ));
                }
            }
            VisualInterface::None => {}
        }
    }
    if !errors.is_empty() {
        for error in &errors {
            eprintln!("[integrity] {error}");
        }
        bail!("integrity check failed: visual evidence");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn make_change_dir() -> (TempDir, std::path::PathBuf) {
        let dir = TempDir::new().unwrap();
        let change = dir.path().join("givn/changes/test-change");
        std::fs::create_dir_all(&change).unwrap();
        (dir, change)
    }

    #[test]
    fn fenced_contract_example_is_ignored() {
        let design = "# Design\n\n```\n## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780)\n```\n";
        assert_eq!(parse_visual_contract(design), None);
    }

    #[test]
    fn fenced_contract_example_with_states_is_ignored() {
        let design = "# Design\n\n```\n## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780)\n- States: empty\n```\n";
        assert_eq!(parse_visual_contract(design), None);
    }

    #[test]
    fn web_contract_parses_interface_and_viewports() {
        let design = "## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780), desktop (1920x1080)\n\nprose\n";
        let contract = parse_visual_contract(design).unwrap();
        assert_eq!(contract.interface, VisualInterface::Web);
        assert_eq!(contract.viewports, vec!["mobile", "desktop"]);
        assert!(contract.states.is_empty());
    }

    #[test]
    fn states_are_parsed_and_optional() {
        let with_states = "## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780)\n- States: empty, loading, error\n";
        let contract = parse_visual_contract(with_states).unwrap();
        assert_eq!(contract.states, vec!["empty", "loading", "error"]);

        let empty_line = "## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780)\n- States:\n";
        assert!(parse_visual_contract(empty_line).unwrap().states.is_empty());
    }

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
            let error = LegacyVisualContract::refuse_in_declared_project(design)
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
            LegacyVisualContract::refuse_in_declared_project(
                "## Visual Design Contract\n\n- Interface: tui\n- Screens: reader (default)\n"
            )
            .is_ok()
        );
    }

    #[test]
    fn legacy_migration_advisory_names_the_release() {
        let design = "## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780)\n- Screens: reader (default)\n";
        let advisory = LegacyVisualContract::migration_advisory(design).expect("advisory");
        assert!(advisory.contains("Screens:"));
        assert!(advisory.contains("migrate"));
        assert!(advisory.contains("givn 1.1.0"));
        assert!(
            LegacyVisualContract::migration_advisory(
                "## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780)\n"
            )
            .is_none()
        );
    }

    fn write_web_contract_with_states(change: &std::path::Path, states: &str) {
        let design = format!(
            "## Visual Design Contract\n\n- Interface: web\n- Viewports: mobile (360x780), desktop (1920x1080)\n- States: {states}\n"
        );
        std::fs::write(change.join("design.md"), design).unwrap();
    }

    fn write_delta_e2e(change: &std::path::Path, title: &str) {
        let specs = change.join("specs/fixture");
        std::fs::create_dir_all(&specs).unwrap();
        let feature = format!(
            "@givn.delta @fixture\n\nFeature: Fixture\n\n  @givn.added @e2e\n  Scenario: {title}\n    Given a\n    When b\n    Then c\n"
        );
        std::fs::write(specs.join("fixture.feature"), feature).unwrap();
    }

    fn write_evidence(change: &std::path::Path, title: &str, file: &str) {
        let path = change
            .join("evidence/visual")
            .join(scenario_slug(title))
            .join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"bytes").unwrap();
    }

    #[test]
    fn declared_states_require_evidence_per_viewport() {
        let (_dir, change) = make_change_dir();
        write_web_contract_with_states(&change, "empty, loading");
        write_delta_e2e(&change, "Consumer opens the dashboard");
        write_evidence(&change, "Consumer opens the dashboard", "mobile.png");
        write_evidence(&change, "Consumer opens the dashboard", "desktop.png");
        let design = std::fs::read_to_string(change.join("design.md")).unwrap();
        let contract = parse_visual_contract(&design).unwrap();
        assert!(check_visual_evidence(&change, &contract).is_err());

        write_evidence(&change, "Consumer opens the dashboard", "mobile--empty.png");
        write_evidence(
            &change,
            "Consumer opens the dashboard",
            "desktop--empty.png",
        );
        write_evidence(
            &change,
            "Consumer opens the dashboard",
            "mobile--loading.png",
        );
        write_evidence(
            &change,
            "Consumer opens the dashboard",
            "desktop--loading.png",
        );
        assert!(check_visual_evidence(&change, &contract).is_ok());
    }

    #[test]
    fn empty_state_evidence_file_counts_as_missing() {
        let (_dir, change) = make_change_dir();
        write_web_contract_with_states(&change, "empty");
        write_delta_e2e(&change, "Consumer opens the dashboard");
        write_evidence(&change, "Consumer opens the dashboard", "mobile.png");
        write_evidence(&change, "Consumer opens the dashboard", "desktop.png");
        write_evidence(&change, "Consumer opens the dashboard", "mobile--empty.png");
        let empty = change
            .join("evidence/visual")
            .join(scenario_slug("Consumer opens the dashboard"))
            .join("desktop--empty.png");
        std::fs::write(empty, b"").unwrap();
        let design = std::fs::read_to_string(change.join("design.md")).unwrap();
        let contract = parse_visual_contract(&design).unwrap();
        assert!(check_visual_evidence(&change, &contract).is_err());
    }

    #[test]
    fn persona_disposition_requires_a_confirmed_persona() {
        let (dir, change) = make_change_dir();
        let personas = dir.path().join("givn/personas");
        std::fs::create_dir_all(&personas).unwrap();
        std::fs::write(personas.join("shopper-anna.md"), "# Persona\n").unwrap();

        assert_eq!(
            persona_disposition("PERSONAS: shopper-anna\n"),
            Some("shopper-anna".to_string())
        );
        assert!(check_persona_disposition("PERSONAS: shopper-anna\n", &change).is_ok());
        assert!(
            check_persona_disposition("PERSONAS: unknown-persona\n", &change).is_err(),
            "an unresolved persona ID must fail the check"
        );
        assert!(check_persona_disposition("PERSONAS: none\n", &change).is_err());
        assert!(
            check_persona_disposition("PERSONAS: none — operator confirmed\n", &change).is_err()
        );
        assert!(check_persona_disposition("PERSONAS:\n", &change).is_err());
        assert!(check_persona_disposition("no marker\n", &change).is_err());
    }

    #[test]
    fn fenced_persona_scaffold_does_not_count() {
        let (dir, change) = make_change_dir();
        std::fs::create_dir_all(dir.path().join("givn/personas")).unwrap();
        let review = "```\nPERSONAS: fixture-persona\n```\n";
        assert!(check_persona_disposition(review, &change).is_err());
    }

    #[test]
    fn absent_section_is_exempt() {
        assert_eq!(
            parse_visual_contract("# Design\n\nNo contract here.\n"),
            None
        );
    }

    #[test]
    fn no_visual_contract_accepts_not_applicable() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("design.md"), "# Design\n").unwrap();
        std::fs::write(
            dir.path().join("review.md"),
            "VISUAL-REVIEW: NOT APPLICABLE\n",
        )
        .unwrap();
        check_visual_review(dir.path()).unwrap();
    }

    #[test]
    fn no_visual_contract_remains_exempt() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("design.md"), "# Design\n").unwrap();
        check_visual_review(dir.path()).unwrap();
    }

    fn write_none_contract(change: &std::path::Path) {
        std::fs::write(
            change.join("design.md"),
            "## Visual Design Contract\n\n- Interface: none\n",
        )
        .unwrap();
    }

    #[test]
    fn interface_none_does_not_require_visual_evidence() {
        let (_dir, change) = make_change_dir();
        write_none_contract(&change);
        write_delta_e2e(&change, "Consumer opens the dashboard");
        check_visual_review(&change).unwrap();
    }

    #[test]
    fn interface_none_is_exempt_from_persona_gate() {
        let (_dir, change) = make_change_dir();
        write_none_contract(&change);
        write_delta_e2e(&change, "Consumer opens the dashboard");
        check_visual_review(&change).unwrap();

        std::fs::write(change.join("review.md"), "PERSONAS: none\n").unwrap();
        check_visual_review(&change).unwrap();

        std::fs::write(
            change.join("review.md"),
            "PERSONAS: none — operator confirmed\n",
        )
        .unwrap();
        check_visual_review(&change).unwrap();
    }

    #[test]
    fn interface_none_default_is_exempt_from_persona_gate() {
        let (_dir, change) = make_change_dir();
        std::fs::write(
            change.join("design.md"),
            "## Visual Design Contract\n\nNo interface line.\n",
        )
        .unwrap();
        check_visual_review(&change).unwrap();
    }

    #[test]
    fn scenario_slug_matches_the_documented_rule() {
        assert_eq!(
            scenario_slug("Consumer opens the dashboard"),
            "consumer-opens-the-dashboard"
        );
        assert_eq!(scenario_slug("C001: Paused -- now!"), "c001-paused-now");
    }
}
