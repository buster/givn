//! `givn test-result`: write the four-count runner result contract.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Write explicit runner counts to `GIVN_RESULT_FILE`.
///
/// The runner contract is four integers and a process exit code. `scope` is
/// never required: Givn labels the invocation that supplied the result path.
pub fn run(total: u64, passed: u64, failed: u64, skipped: u64) -> Result<()> {
    write_current_result(total, passed, failed, skipped)
}

/// Read a Cucumber JSON report and write its reconciled scenario counts to
/// `GIVN_RESULT_FILE`.
///
/// Background elements are ignored. A scenario counts as failed when a step or
/// hook reports `failed`, `undefined`, `pending`, or `ambiguous`; it counts as
/// skipped when a step reports `skipped`; otherwise it counts as passed.
pub fn run_cucumber_json(path: &Path) -> Result<()> {
    let (total, passed, failed, skipped) = count_cucumber_json(path)?;
    write_current_result(total, passed, failed, skipped)
}

fn write_current_result(total: u64, passed: u64, failed: u64, skipped: u64) -> Result<()> {
    let path = std::env::var("GIVN_RESULT_FILE")
        .map(PathBuf::from)
        .context(
            "GIVN_RESULT_FILE is not set — run this helper from a Givn verification command \
         (givn check tasks, givn archive, or a configured hook)",
        )?;
    write_result(&path, total, passed, failed, skipped)?;
    println!(
        "givn test-result: total {total}, passed {passed}, failed {failed}, skipped {skipped}"
    );
    Ok(())
}

fn write_result(path: &Path, total: u64, passed: u64, failed: u64, skipped: u64) -> Result<()> {
    if passed + failed + skipped != total {
        bail!(
            "result counts do not reconcile: passed {passed} + failed {failed} + skipped {skipped} \
             != total {total}"
        );
    }
    let payload = serde_json::json!({
        "total": total,
        "passed": passed,
        "failed": failed,
        "skipped": skipped,
    });
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create result directory {}", parent.display()))?;
    }
    let temporary = path.with_file_name(format!(
        ".{}.{}.givn-tmp",
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "result.json".to_string()),
        std::process::id()
    ));
    std::fs::write(&temporary, format!("{payload}\n"))
        .with_context(|| format!("write result {}", temporary.display()))?;
    std::fs::rename(&temporary, path)
        .with_context(|| format!("publish result {}", path.display()))?;
    Ok(())
}

#[derive(Debug, Deserialize)]
struct CucumberFeature {
    #[serde(default)]
    elements: Vec<CucumberElement>,
}

#[derive(Debug, Deserialize)]
struct CucumberElement {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    steps: Vec<CucumberStep>,
    #[serde(default)]
    before: Vec<CucumberHook>,
    #[serde(default)]
    after: Vec<CucumberHook>,
}

#[derive(Debug, Deserialize)]
struct CucumberStep {
    #[serde(default)]
    result: Option<StepResult>,
}

#[derive(Debug, Deserialize)]
struct CucumberHook {
    #[serde(default)]
    result: Option<StepResult>,
}

#[derive(Debug, Deserialize)]
struct StepResult {
    #[serde(default)]
    status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScenarioOutcome {
    Passed,
    Failed,
    Skipped,
}

fn count_cucumber_json(path: &Path) -> Result<(u64, u64, u64, u64)> {
    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("read Cucumber JSON report {}", path.display()))?;
    let features: Vec<CucumberFeature> = serde_json::from_str(&contents)
        .with_context(|| format!("parse Cucumber JSON report {}", path.display()))?;

    let mut total = 0;
    let mut passed = 0;
    let mut failed = 0;
    let mut skipped = 0;
    for element in features.iter().flat_map(|feature| &feature.elements) {
        if element.kind == "background" {
            continue;
        }
        total += 1;
        match scenario_outcome(element) {
            ScenarioOutcome::Passed => passed += 1,
            ScenarioOutcome::Failed => failed += 1,
            ScenarioOutcome::Skipped => skipped += 1,
        }
    }
    Ok((total, passed, failed, skipped))
}

fn scenario_outcome(element: &CucumberElement) -> ScenarioOutcome {
    if element
        .before
        .iter()
        .chain(&element.after)
        .filter_map(|hook| hook.result.as_ref())
        .any(|result| is_failure(&result.status))
    {
        return ScenarioOutcome::Failed;
    }

    let mut skipped = false;
    for step in &element.steps {
        let Some(result) = step.result.as_ref() else {
            continue;
        };
        if is_failure(&result.status) {
            return ScenarioOutcome::Failed;
        }
        if result.status == "skipped" {
            skipped = true;
        }
    }

    if skipped {
        ScenarioOutcome::Skipped
    } else {
        ScenarioOutcome::Passed
    }
}

fn is_failure(status: &str) -> bool {
    matches!(status, "failed" | "undefined" | "pending" | "ambiguous")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_report(dir: &tempfile::TempDir, contents: &str) -> PathBuf {
        let path = dir.path().join("cucumber.json");
        std::fs::write(&path, contents).unwrap();
        path
    }

    fn count_for_steps(steps: &str) -> (u64, u64, u64, u64) {
        let dir = tempfile::TempDir::new().unwrap();
        let contents =
            format!(r#"[{{"elements":[{{"type":"scenario","name":"example","steps":{steps}}}]}}]"#);
        let path = write_report(&dir, &contents);
        count_cucumber_json(&path).unwrap()
    }

    #[test]
    fn counts_passed_scenario() {
        let counts = count_for_steps(r#"[{"result":{"status":"passed"}}]"#);
        assert_eq!(counts, (1, 1, 0, 0));
    }

    #[test]
    fn counts_failed_scenario() {
        let counts = count_for_steps(r#"[{"result":{"status":"failed"}}]"#);
        assert_eq!(counts, (1, 0, 1, 0));
    }

    #[test]
    fn counts_undefined_scenario_as_failed() {
        let counts = count_for_steps(r#"[{"result":{"status":"undefined"}}]"#);
        assert_eq!(counts, (1, 0, 1, 0));
    }

    #[test]
    fn counts_pending_scenario_as_failed() {
        let counts = count_for_steps(r#"[{"result":{"status":"pending"}}]"#);
        assert_eq!(counts, (1, 0, 1, 0));
    }

    #[test]
    fn counts_ambiguous_scenario_as_failed() {
        let counts = count_for_steps(r#"[{"result":{"status":"ambiguous"}}]"#);
        assert_eq!(counts, (1, 0, 1, 0));
    }

    #[test]
    fn counts_skipped_scenario() {
        let counts =
            count_for_steps(r#"[{"result":{"status":"passed"}},{"result":{"status":"skipped"}}]"#);
        assert_eq!(counts, (1, 0, 0, 1));
    }

    #[test]
    fn counts_failed_before_hook_as_failed() {
        let dir = tempfile::TempDir::new().unwrap();
        let contents = r#"[{"elements":[{"type":"scenario","before":[{"result":{"status":"failed"}}],"steps":[{"result":{"status":"skipped"}}]}]}]"#;
        let path = write_report(&dir, contents);
        assert_eq!(count_cucumber_json(&path).unwrap(), (1, 0, 1, 0));
    }

    #[test]
    fn counts_failed_after_hook_as_failed() {
        let dir = tempfile::TempDir::new().unwrap();
        let contents = r#"[{"elements":[{"type":"scenario","steps":[{"result":{"status":"passed"}}],"after":[{"result":{"status":"failed"}}]}]}]"#;
        let path = write_report(&dir, contents);
        assert_eq!(count_cucumber_json(&path).unwrap(), (1, 0, 1, 0));
    }

    #[test]
    fn ignores_backgrounds() {
        let dir = tempfile::TempDir::new().unwrap();
        let contents = r#"[
            {
                "elements": [
                    {
                        "type": "background",
                        "steps": [
                            {"result": {"status": "failed"}},
                            {"result": {"status": "skipped"}}
                        ]
                    },
                    {
                        "type": "scenario",
                        "steps": [{"result": {"status": "passed"}}]
                    }
                ]
            }
        ]"#;
        let path = write_report(&dir, contents);
        assert_eq!(count_cucumber_json(&path).unwrap(), (1, 1, 0, 0));
    }

    #[test]
    fn sums_counts_across_features_and_scenarios() {
        let dir = tempfile::TempDir::new().unwrap();
        let contents = r#"[
            {
                "elements": [
                    {"type": "scenario", "steps": [{"result": {"status": "passed"}}]},
                    {"type": "scenario", "steps": [{"result": {"status": "failed"}}]}
                ]
            },
            {
                "elements": [
                    {"type": "scenario", "steps": [{"result": {"status": "skipped"}}]}
                ]
            }
        ]"#;
        let path = write_report(&dir, contents);
        assert_eq!(count_cucumber_json(&path).unwrap(), (3, 1, 1, 1));
    }

    #[test]
    fn rejects_malformed_json() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = write_report(&dir, "{not json");
        let err = count_cucumber_json(&path).unwrap_err();
        assert!(
            err.to_string().contains("parse Cucumber JSON report"),
            "{err}"
        );
    }

    #[test]
    fn rejects_missing_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("absent.json");
        let err = count_cucumber_json(&path).unwrap_err();
        assert!(
            err.to_string().contains("read Cucumber JSON report"),
            "{err}"
        );
    }

    #[test]
    fn run_cucumber_json_writes_result_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let report = write_report(
            &dir,
            r#"[{"elements":[{"type":"scenario","steps":[{"result":{"status":"passed"}}]}]}]"#,
        );
        let result = dir.path().join("result.json");
        // SAFETY: this test is the only one that touches GIVN_RESULT_FILE in
        // this module, and it restores the previous value before returning.
        let previous = std::env::var_os("GIVN_RESULT_FILE");
        unsafe { std::env::set_var("GIVN_RESULT_FILE", &result) };
        let outcome = run_cucumber_json(&report);
        match previous {
            Some(value) => unsafe { std::env::set_var("GIVN_RESULT_FILE", value) },
            None => unsafe { std::env::remove_var("GIVN_RESULT_FILE") },
        }
        outcome.unwrap();
        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&result).unwrap()).unwrap();
        assert_eq!(value["total"], 1);
        assert_eq!(value["passed"], 1);
        assert_eq!(value["failed"], 0);
        assert_eq!(value["skipped"], 0);
    }

    #[test]
    fn writes_reconciling_counts_without_scope() {
        let dir = tempfile::TempDir::new().unwrap();
        let result = dir.path().join("result.json");
        write_result(&result, 3, 3, 0, 0).unwrap();
        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&result).unwrap()).unwrap();
        assert_eq!(value["total"], 3);
        assert_eq!(value["passed"], 3);
        assert!(value.get("scope").is_none());
        assert!(!dir.path().join(".result.json.givn-tmp").exists());
    }

    #[test]
    fn writes_failed_and_skipped_counts_for_a_red_run() {
        let dir = tempfile::TempDir::new().unwrap();
        let result = dir.path().join("result.json");
        write_result(&result, 3, 1, 1, 1).unwrap();
        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&result).unwrap()).unwrap();
        assert_eq!(value["failed"], 1);
        assert_eq!(value["skipped"], 1);
    }

    #[test]
    fn rejects_non_reconciling_counts() {
        let dir = tempfile::TempDir::new().unwrap();
        let result = dir.path().join("result.json");
        let err = write_result(&result, 2, 1, 0, 0).unwrap_err();
        assert!(err.to_string().contains("do not reconcile"), "{err}");
    }
}
