//! `givn ise` — render the working-tree rebuild outcome.
//!
//! The library entry points return the process exit code; only the binary
//! wrapper in `main.rs` converts it with `std::process::exit`. All domain
//! decisions live in `crate::ise`; this module owns the report lines and the
//! exit mapping.

use std::path::Path;

use crate::ise::{CheckReport, CleanReport, Drift, DriftKind};

/// Run `givn ise clean` and return its process exit code.
pub fn clean(project_root: &Path, paths: &[String], dry_run: bool) -> i32 {
    match crate::ise::clean(project_root, paths, dry_run) {
        Ok(report) => {
            print!("{}", render_clean(&report));
            record_clean_evidence(project_root, paths, &report);
            0
        }
        Err(error) => {
            eprintln!("ise clean: {error:#}");
            1
        }
    }
}

/// Run `givn ise check --since <revision> [<path>...]` and return its process
/// exit code.
pub fn check(project_root: &Path, since: &str, paths: &[String]) -> i32 {
    match crate::ise::check_since(project_root, since, paths) {
        Ok(report) => {
            print!("{}", render_check(&report));
            if report.is_clean() {
                record_check_evidence(project_root, since, &report);
                0
            } else {
                eprintln!("ise check: the frozen Specification drifted since {since}");
                for drift in report.specification.iter().chain(report.end_to_end.iter()) {
                    eprintln!("  {} {}", marker(drift), drift.path);
                }
                1
            }
        }
        Err(error) => {
            eprintln!("ise check: {error:#}");
            1
        }
    }
}

fn record_clean_evidence(project_root: &Path, paths: &[String], report: &CleanReport) {
    if report.dry_run {
        return;
    }
    let Some(recorder) = crate::history::current() else {
        return;
    };
    if !recorder.recording_enabled() {
        return;
    }
    let Some(change_dir) = recorder.change_dir() else {
        return;
    };
    let Ok(manifest) = crate::config::overlay::load_effective_at(project_root) else {
        return;
    };
    if !crate::ise::enforcement::opt_in(project_root, &change_dir, &manifest).unwrap_or(false) {
        return;
    }
    let token = crate::ise::enforcement::read_instance_token(&change_dir)
        .ok()
        .flatten()
        .unwrap_or_else(crate::ise::enforcement::new_instance_token);
    let data = crate::ise::enforcement::clean_history_data(&token, report, paths);
    if recorder.record_evidence(
        "ise clean",
        &crate::ise::enforcement::clean_label(paths),
        data,
    ) {
        let _ = crate::ise::enforcement::write_instance_token(&change_dir, &token);
    }
}

fn record_check_evidence(project_root: &Path, since: &str, report: &CheckReport) {
    let Some(recorder) = crate::history::current() else {
        return;
    };
    if !recorder.recording_enabled() {
        return;
    }
    let Some(change_dir) = recorder.change_dir() else {
        return;
    };
    let Ok(manifest) = crate::config::overlay::load_effective_at(project_root) else {
        return;
    };
    if !crate::ise::enforcement::opt_in(project_root, &change_dir, &manifest).unwrap_or(false) {
        return;
    }
    let Ok(Some(token)) = crate::ise::enforcement::read_instance_token(&change_dir) else {
        return;
    };
    let declared_targets =
        crate::ise::enforcement::latest_clean_targets(project_root, &change_dir, &token, since)
            .unwrap_or_default();
    let data =
        crate::ise::enforcement::check_history_data(&token, since, &declared_targets, report);
    let _ = recorder.record_evidence(
        "ise check",
        &crate::ise::enforcement::check_label(since),
        data,
    );
}

/// The clean report, five fixed lines. A dry run replaces `Removed` with
/// `Would remove`.
fn render_clean(report: &CleanReport) -> String {
    let removal = if report.dry_run {
        "Would remove"
    } else {
        "Removed"
    };
    format!(
        "Backend: {}\n\
         Base revision: {}\n\
         {removal}: {}\n\
         Kept specification: {}\n\
         Next: rebuild from the Specification, then run `givn ise check --since {}`\n",
        report.backend, report.revision, report.removed, report.kept_specification, report.revision,
    )
}

/// The combined Specification summary, both test-level set lines, the
/// outside-scope line, and their path lines.
fn render_check(report: &CheckReport) -> String {
    let combined: Vec<&Drift> = report
        .specification
        .iter()
        .chain(report.end_to_end.iter())
        .collect();
    let mut text = format!("Specification: {}\n", counts_refs(&combined));
    for (label, drifts) in [
        ("Retained files (keep)", &report.specification),
        ("End-to-end tests (e2e)", &report.end_to_end),
    ] {
        text.push_str(&format!("  {label}: {}\n", counts(drifts)));
        for drift in drifts {
            text.push_str(&format!("  {} {}\n", marker(drift), drift.path));
        }
    }
    text.push_str(&format!(
        "Changed outside scope: {}\n",
        report.outside_scope.len()
    ));
    for drift in &report.outside_scope {
        text.push_str(&format!("{} {}\n", marker(drift), drift.path));
    }
    text
}

/// The path marker: `+` for an added path, `-` for a changed or missing path.
fn marker(drift: &Drift) -> char {
    match drift.kind {
        DriftKind::Added => '+',
        DriftKind::Changed | DriftKind::Missing => '-',
    }
}

/// The set's count summary, or `match` when it holds no drift.
fn counts(drifts: &[Drift]) -> String {
    counts_by_kind(drifts.iter())
}

/// The combined count summary over both Specification sets.
fn counts_refs(drifts: &[&Drift]) -> String {
    counts_by_kind(drifts.iter().copied())
}

fn counts_by_kind<'a>(drifts: impl Iterator<Item = &'a Drift>) -> String {
    let drifts: Vec<&Drift> = drifts.collect();
    let parts: Vec<String> = [
        (DriftKind::Changed, "changed"),
        (DriftKind::Missing, "missing"),
        (DriftKind::Added, "added"),
    ]
    .into_iter()
    .filter_map(|(kind, label)| {
        let count = drifts.iter().filter(|drift| drift.kind == kind).count();
        (count > 0).then(|| format!("{count} {label}"))
    })
    .collect();
    if parts.is_empty() {
        "match".to_string()
    } else {
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drift(path: &str, kind: DriftKind) -> Drift {
        Drift {
            path: path.to_string(),
            kind,
        }
    }

    #[test]
    fn a_clean_check_prints_both_test_levels_as_match() {
        let report = CheckReport::default();
        assert_eq!(
            render_check(&report),
            "Specification: match\n  Retained files (keep): match\n  End-to-end tests (e2e): match\nChanged outside scope: 0\n"
        );
    }

    #[test]
    fn a_drifted_specification_prints_combined_and_per_level_counts() {
        let report = CheckReport {
            specification: vec![drift("docs/glossary.md", DriftKind::Changed)],
            end_to_end: vec![drift("tests/e2e/run.py", DriftKind::Missing)],
            outside_scope: vec![drift("README.md", DriftKind::Added)],
        };
        assert_eq!(
            render_check(&report),
            "Specification: 1 changed, 1 missing\n  Retained files (keep): 1 changed\n  - docs/glossary.md\n  End-to-end tests (e2e): 1 missing\n  - tests/e2e/run.py\nChanged outside scope: 1\n+ README.md\n"
        );
    }
}
