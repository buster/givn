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
            if report.is_clean() { 0 } else { 1 }
        }
        Err(error) => {
            eprintln!("ise check: {error:#}");
            1
        }
    }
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

/// The two compared set lines, the outside-scope line, and their path
/// lines.
fn render_check(report: &CheckReport) -> String {
    let mut text = String::new();
    for (label, drifts) in [
        ("Specification files", &report.specification),
        ("End-to-end tests", &report.end_to_end),
    ] {
        text.push_str(&format!("{label}: {}\n", counts(drifts)));
        for drift in drifts {
            text.push_str(&format!("{} {}\n", marker(drift), drift.path));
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
