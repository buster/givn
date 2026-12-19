//! The Ise rebuild decision and the component test level an adopted rebuild
//! requires.
//!
//! A rebuilding change records one `Ise rebuild decision` with three axes:
//! `Rebuild scope:`, `Rebuild access:`, and `Rebuild outcome:`. A design with
//! none of the three lines records no rebuild and needs no component test level.
//! A design with any of them must carry all three with valid values; a typo or
//! a missing axis is refused instead of being read as "no rebuild". When the
//! outcome is `adopt`, the replacement enters the change, so the retained
//! component corpus must still execute. `discard` leaves the result outside the
//! project and is covered by the change verification gate.

use std::path::Path;

use anyhow::{Context, Result, bail};

const SCOPE_PREFIX: &str = "Rebuild scope:";
const ACCESS_PREFIX: &str = "Rebuild access:";
const OUTCOME_PREFIX: &str = "Rebuild outcome:";
const SCOPE_AXIS: &str = "Rebuild scope";
const ACCESS_AXIS: &str = "Rebuild access";
const OUTCOME_AXIS: &str = "Rebuild outcome";

/// The hint printed whenever a design records `Rebuild access: clean-room`.
pub(crate) const CLEAN_ROOM_HINT: &str = "warning: Rebuild access: clean-room is recorded. Givn does not automate or verify clean-room isolation yet. For a manual audit, export the base revision with `git archive <revision> | tar -x -C <dir>` or `fossil tarball <revision> <file>` and rebuild there without `.git` or `.fslckout`.";

/// The warning for a clean-room rebuild, if one is recorded.
pub(crate) fn clean_room_hint(access: &str) -> Option<&'static str> {
    (access == "clean-room").then_some(CLEAN_ROOM_HINT)
}

/// What happens to the rebuilt Source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RebuildOutcome {
    /// The replacement enters the change.
    Adopt,
    /// The replacement stays outside the project.
    Discard,
}

/// The declared component corpus an adopted rebuild must execute, when it has
/// at least one component execution unit.
///
/// The change lock is the authority for `ise` effectiveness. A design that
/// records no rebuild, a `discard` outcome, a change with `ise` off, and a
/// corpus with no component scenario all return `None`.
pub(crate) fn adopted_component_test_level(
    project_root: &Path,
    change_dir: &Path,
) -> Result<Option<usize>> {
    let manifest = crate::config::overlay::load_effective_at(project_root)?;
    if !crate::config::lock::ise_effective_for_change(change_dir, &manifest)? {
        return Ok(None);
    }
    if recorded_decision(change_dir)? != Some(RebuildOutcome::Adopt) {
        return Ok(None);
    }
    let declared = super::retained_component_units(project_root)?;
    Ok((declared > 0).then_some(declared))
}

/// The decision recorded in the change's `design.md`.
pub(crate) fn recorded_decision(change_dir: &Path) -> Result<Option<RebuildOutcome>> {
    let path = change_dir.join("design.md");
    let design = match std::fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| format!("read '{}'", path.display()));
        }
    };
    parse_rebuild_decision(&design)
        .with_context(|| format!("parse the Ise rebuild decision in '{}'", path.display()))
}

/// The outcome of the design's Ise rebuild decision.
///
/// The guidance asks for plain lines, so prose mentions do not declare an
/// axis. `state::actual_markdown` removes fenced examples and HTML comments
/// first; a list marker is accepted, and markdown emphasis around the line or
/// the value is ignored. A wrapped inline mention inside a `Decides` paragraph
/// is prose, not a declaration.
///
/// `Ok(None)` means the design names none of the three axes. Any axis present
/// makes the decision a declaration: all three axes must then be present with
/// a valid value.
fn parse_rebuild_decision(design: &str) -> Result<Option<RebuildOutcome>> {
    let actual = crate::state::actual_markdown(design);
    let mut scope: Option<String> = None;
    let mut access: Option<String> = None;
    let mut outcome: Option<String> = None;
    for line in actual.lines() {
        let Some((axis, value)) = decision_line(line) else {
            continue;
        };
        let slot = match axis {
            SCOPE_PREFIX => &mut scope,
            ACCESS_PREFIX => &mut access,
            OUTCOME_PREFIX => &mut outcome,
            other => unreachable!("unhandled rebuild axis '{other}'"),
        };
        if slot.is_some() {
            bail!("the `{axis}` line appears more than once");
        }
        *slot = Some(value);
    }
    if scope.is_none() && access.is_none() && outcome.is_none() {
        return Ok(None);
    }

    require_axis(SCOPE_PREFIX, scope, &["component", "system"])?;
    let access = require_axis(ACCESS_PREFIX, access, &["working-tree", "clean-room"])?;
    if let Some(hint) = clean_room_hint(access) {
        eprintln!("{hint}");
    }
    let outcome = require_axis(OUTCOME_PREFIX, outcome, &["adopt", "discard"])?;
    Ok(Some(match outcome {
        "adopt" => RebuildOutcome::Adopt,
        "discard" => RebuildOutcome::Discard,
        other => unreachable!("a validated outcome is adopt or discard, not '{other}'"),
    }))
}

/// The axis and lower-cased value of a plain decision line.
///
/// A line that starts with an axis name is a declaration even when its value is
/// empty; the empty value then fails validation instead of reading as "no
/// rebuild".
fn decision_line(line: &str) -> Option<(&'static str, String)> {
    let line = line.trim();
    let line = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .unwrap_or(line);
    let (key, value) = line.split_once(':')?;
    let axis = match key.trim_matches(['*', '_', '`', ' ']) {
        SCOPE_AXIS => SCOPE_PREFIX,
        ACCESS_AXIS => ACCESS_PREFIX,
        OUTCOME_AXIS => OUTCOME_PREFIX,
        _ => return None,
    };
    let value = value.trim_matches(['`', '*', '_', '.', ' ']);
    Some((axis, value.to_ascii_lowercase()))
}

/// Validate one axis and return its value. A missing or unknown value names the
/// axis and the accepted values.
fn require_axis<'a>(axis: &str, value: Option<String>, accepted: &[&'a str]) -> Result<&'a str> {
    let accepted_text = accepted.join("|");
    let Some(value) = value else {
        bail!("missing `{axis}` line; declare {accepted_text}");
    };
    accepted
        .iter()
        .copied()
        .find(|candidate| *candidate == value)
        .ok_or_else(|| anyhow::anyhow!("invalid `{axis}` value '{value}'; use {accepted_text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_wide_off_disables_adoption_even_with_a_true_lock() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("givn/changes/rebuild")).unwrap();
        std::fs::write(root.join("givn/config.yaml"), "addons:\n  ise: false\n").unwrap();
        let change = root.join("givn/changes/rebuild");
        std::fs::write(
            change.join("config-lock.yaml"),
            "version: 1\naddons:\n  ise: true\noverrides: []\n",
        )
        .unwrap();
        std::fs::write(
            change.join("design.md"),
            "Rebuild scope: component\nRebuild access: working-tree\nRebuild outcome: adopt\n",
        )
        .unwrap();
        assert_eq!(adopted_component_test_level(root, &change).unwrap(), None);
    }

    #[test]
    fn a_plain_adopt_decision_is_read() {
        assert_eq!(
            parse_rebuild_decision(
                "# Design\n\nRebuild scope: component\nRebuild access: working-tree\nRebuild outcome: adopt\n"
            )
            .unwrap(),
            Some(RebuildOutcome::Adopt)
        );
    }

    #[test]
    fn a_list_item_decision_is_read() {
        assert_eq!(
            parse_rebuild_decision(
                "- **Rebuild scope:** `component`\n- **Rebuild access:** `clean-room`\n- **Rebuild outcome:** `adopt`\n"
            )
            .unwrap(),
            Some(RebuildOutcome::Adopt)
        );
    }

    #[test]
    fn a_colon_outside_the_bold_marker_is_read() {
        assert_eq!(
            parse_rebuild_decision(
                "- **Rebuild scope**: component\n- **Rebuild access**: working-tree\n- **Rebuild outcome**: adopt\n"
            )
            .unwrap(),
            Some(RebuildOutcome::Adopt)
        );
    }

    #[test]
    fn a_prose_mention_is_not_the_decision() {
        let design = "**Decides D1: the Ise rebuild decision is a whole-system rebuild with `Rebuild\noutcome: adopt`.**\n";
        assert_eq!(parse_rebuild_decision(design).unwrap(), None);
    }

    #[test]
    fn a_design_that_quotes_the_rule_does_not_declare_a_decision() {
        let design = "# Design\n\nThe component test level applies to every `Rebuild outcome: adopt` change.\n\n## Decisions\n\n- **Decides D7**: no rebuild.\n";
        assert_eq!(parse_rebuild_decision(design).unwrap(), None);
    }

    #[test]
    fn a_fenced_example_is_not_the_decision() {
        let design = "# Design\n\n```text\nRebuild scope: system\nRebuild access: working-tree\nRebuild outcome: adopt\n```\n";
        assert_eq!(parse_rebuild_decision(design).unwrap(), None);
    }

    #[test]
    fn a_design_without_a_rebuild_line_records_no_rebuild() {
        assert_eq!(
            parse_rebuild_decision("- **Decides D1**: a formatting fix.\n").unwrap(),
            None
        );
    }

    #[test]
    fn a_complete_discard_decision_is_read() {
        assert_eq!(
            parse_rebuild_decision(
                "Rebuild scope: system\nRebuild access: clean-room\nRebuild outcome: discard\n"
            )
            .unwrap(),
            Some(RebuildOutcome::Discard)
        );
    }

    #[test]
    fn an_invalid_outcome_is_refused() {
        let error = parse_rebuild_decision(
            "Rebuild scope: component\nRebuild access: working-tree\nRebuild outcome: ship\n",
        )
        .expect_err("an unknown outcome is refused");
        let message = error.to_string();
        assert!(message.contains("Rebuild outcome:"), "{message}");
        assert!(message.contains("ship"), "{message}");
        assert!(message.contains("adopt|discard"), "{message}");
    }

    #[test]
    fn a_missing_axis_is_refused() {
        let error = parse_rebuild_decision("Rebuild scope: system\nRebuild access: working-tree\n")
            .expect_err("an incomplete decision is refused");
        let message = error.to_string();
        assert!(message.contains("Rebuild outcome:"), "{message}");
        assert!(message.contains("adopt|discard"), "{message}");
    }

    #[test]
    fn an_invalid_scope_or_access_is_refused() {
        for design in [
            "Rebuild scope: team\nRebuild access: working-tree\nRebuild outcome: adopt\n",
            "Rebuild scope: component\nRebuild access: sandbox\nRebuild outcome: adopt\n",
        ] {
            let error =
                parse_rebuild_decision(design).expect_err("an unknown axis value is refused");
            assert!(
                error.to_string().contains("component|system")
                    || error.to_string().contains("working-tree|clean-room"),
                "{error}"
            );
        }
    }

    #[test]
    fn an_empty_axis_value_is_refused() {
        let error = parse_rebuild_decision(
            "Rebuild scope: component\nRebuild access: working-tree\nRebuild outcome:\n",
        )
        .expect_err("an empty axis value is refused");
        assert!(error.to_string().contains("Rebuild outcome:"), "{error}");
    }

    #[test]
    fn a_repeated_axis_is_refused() {
        let error = parse_rebuild_decision(
            "Rebuild scope: component\nRebuild scope: system\nRebuild access: working-tree\nRebuild outcome: adopt\n",
        )
        .expect_err("a repeated axis is refused");
        assert!(error.to_string().contains("more than once"), "{error}");
    }

    #[test]
    fn a_clean_room_decision_emits_the_manual_audit_hint() {
        let hint = clean_room_hint("clean-room").expect("a clean-room hint");
        for expected in [
            "does not automate or verify clean-room isolation",
            "git archive",
            "fossil tarball",
            ".git",
            ".fslckout",
        ] {
            assert!(hint.contains(expected), "{hint}");
        }
        assert!(clean_room_hint("working-tree").is_none());
    }
}
