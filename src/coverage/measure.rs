//! Coverage measurement: temporary corpus and report paths, configured
//! command execution, report validation, and the single-level merge skip.

use std::path::Path;

use anyhow::{Context, Result, bail};
use tempfile::TempDir;

use crate::cobertura::CoberturaReport;
use crate::config::manifest::Manifest;
use crate::coverage::selection::{CoverageLevel, ScenarioSelection};

const COVERAGE_SENTINEL: &str = "givn missing-coverage";

/// A validated measurement result. The temporary directory owns the corpus
/// and report paths and removes them on drop.
pub struct Measurement {
    pub report: CoberturaReport,
    _temp: TempDir,
}

pub(crate) fn measure(
    project_root: &Path,
    manifest: &Manifest,
    selection: &ScenarioSelection,
) -> Result<Measurement> {
    let coverage = &manifest.coverage;
    if coverage.measure_command == COVERAGE_SENTINEL || coverage.merge_command == COVERAGE_SENTINEL
    {
        bail!(
            "coverage is not configured: set coverage.measure_command and \
             coverage.merge_command in givn/commands.yaml (replacing the \
             givn missing-coverage sentinel)"
        );
    }

    let temp = TempDir::new().context("create temporary coverage directory")?;
    let corpus_root = temp.path().join("corpus");
    let reports = temp.path().join("reports");
    std::fs::create_dir_all(&corpus_root)
        .with_context(|| format!("create corpus directory {}", corpus_root.display()))?;
    std::fs::create_dir_all(&reports)
        .with_context(|| format!("create report directory {}", reports.display()))?;
    crate::coverage::corpus::materialize(project_root, selection, &corpus_root)?;

    let non_e2e = reports.join("non-e2e-cobertura.xml");
    let e2e = reports.join("e2e-cobertura.xml");
    let output = reports.join("cobertura-coverage.xml");
    let corpus_text = path_text(&corpus_root)?;
    let non_e2e_text = path_text(&non_e2e)?;
    let e2e_text = path_text(&e2e)?;
    let output_text = path_text(&output)?;
    let level_text = selection.level.to_string();
    let envs: Vec<(&str, &str)> = vec![
        ("GIVN_FEATURES", corpus_text.as_str()),
        ("GIVN_COVERAGE_LEVELS", level_text.as_str()),
        ("GIVN_COVERAGE_NON_E2E_PATH", non_e2e_text.as_str()),
        ("GIVN_COVERAGE_E2E_PATH", e2e_text.as_str()),
        ("GIVN_COVERAGE_OUTPUT_PATH", output_text.as_str()),
    ];

    run_command(
        project_root,
        &coverage.measure_command,
        &envs,
        "coverage measurement",
        "coverage measure command",
    )?;

    let report = match selection.level {
        CoverageLevel::NonE2e => parse_and_validate(&non_e2e, "non-e2e")?,
        CoverageLevel::E2e => parse_and_validate(&e2e, "e2e")?,
        CoverageLevel::Both => {
            parse_and_validate(&non_e2e, "non-e2e")?;
            parse_and_validate(&e2e, "e2e")?;
            run_command(
                project_root,
                &coverage.merge_command,
                &envs,
                "coverage merge",
                "coverage merge command",
            )?;
            parse_and_validate(&output, "merged")?
        }
    };

    Ok(Measurement {
        report,
        _temp: temp,
    })
}

fn path_text(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_string)
        .with_context(|| format!("temporary path is not valid UTF-8: {}", path.display()))
}

fn run_command(
    project_root: &Path,
    command: &str,
    envs: &[(&str, &str)],
    label: &str,
    failure_label: &str,
) -> Result<()> {
    let status =
        crate::subprocess::sh_streamed_stdout_to_stderr(command, envs, Some(project_root), label)
            .with_context(|| format!("failed to start {label} command: {command}"))?;
    if !status.success() {
        bail!(
            "{failure_label} failed (exit code {}): {command}",
            status.code().unwrap_or(-1)
        );
    }
    Ok(())
}

fn parse_and_validate(path: &Path, label: &str) -> Result<CoberturaReport> {
    let failure = |reason: String| {
        anyhow::anyhow!(
            "invalid coverage output: {label} Cobertura report {}: {reason}",
            path.display()
        )
    };
    let report = crate::cobertura::parse(path).map_err(|error| failure(error.to_string()))?;
    crate::cobertura::validate(&report).map_err(|error| failure(error.to_string()))?;
    Ok(report)
}
