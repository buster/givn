use crate::config::manifest::{HookEntry, HookFull, Manifest};
/// Hook execution engine (ADR-028, arc42 ch.8.12).
///
/// Resolves and executes artifact `post` hooks:
/// - Named built-ins: `lint` (run `givn lint`) and `integrity`.
/// - Shell command strings.
/// - Object form with `allow_failure` / `name`.
///
/// The retired `verify` and `verify-e2e` hook names are refused with a
/// migration message; verification runs through `givn check tasks` and
/// `givn archive` instead.
/// Hooks run with `GIVN_FEATURES` set to the appropriate features path.
/// Failure blocks the gate unless `allow_failure: true`.
use anyhow::Result;

/// Run all post hooks for a given artifact.
///
/// Returns Ok(()) if all required hooks pass.
/// Returns Err if any required hook fails (allow_failure hooks only warn).
pub fn run_artifact_hooks(
    artifact_id: &str,
    manifest: &Manifest,
    features_path: &str,
) -> Result<()> {
    let artifact = manifest
        .artifacts
        .iter()
        .find(|a| a.id == artifact_id)
        .ok_or_else(|| anyhow::anyhow!("artifact '{}' not found in manifest", artifact_id))?;

    if artifact.post.is_empty() {
        return Ok(());
    }

    println!("Running hooks for artifact '{artifact_id}'...");
    let mut failed = false;

    for hook in &artifact.post {
        let (run, allow_failure, name) = normalise_hook(hook);
        let display = name.as_deref().unwrap_or(&run);
        println!("  hook: {display}");

        let result = match run.as_str() {
            "verify" | "verify-e2e" => anyhow::bail!(
                "the built-in hook '{run}' was removed in v1.0; `givn check tasks` and \
                 `givn archive` run verify.command and verify.e2e_command directly. Remove \
                 the hook entry from givn/config.yaml."
            ),
            "lint" => run_shell_command(
                &format!(
                    "{} lint",
                    std::env::current_exe().unwrap_or_default().display()
                ),
                features_path,
            ),
            "integrity" => crate::integrity_hook::run_integrity_hook(
                features_path,
                manifest.addons.arc42,
                manifest.addons.coverage,
                manifest.addons.readme,
            ),
            other => run_shell_command(other, features_path),
        };

        match result {
            Ok(()) => {
                println!("  ✓ {display}");
            }
            Err(e) if allow_failure => {
                eprintln!("  ⚠ {display} (failed, allow_failure=true): {e}");
            }
            Err(e) => {
                eprintln!("  ✗ {display}: {e}");
                failed = true;
            }
        }
    }

    if failed {
        anyhow::bail!("one or more required hooks failed for artifact '{artifact_id}'");
    }
    Ok(())
}

/// Run hooks for all `apply.requires` artifacts as the archive gate.
pub fn run_archive_gate_hooks(manifest: &Manifest, features_path: &str) -> Result<()> {
    for req in &manifest.apply.requires {
        run_artifact_hooks(req, manifest, features_path)?;
    }
    Ok(())
}

/// Normalise a HookEntry into (command_or_builtin, allow_failure, display_name).
///
/// Built-in hook names (`verify`, `verify-e2e`, `lint`, `integrity`) always
/// ignore `allow_failure`, so a retired built-in cannot be downgraded to a
/// warning by configuration.
fn normalise_hook(entry: &HookEntry) -> (String, bool, Option<String>) {
    match entry {
        HookEntry::Short(s) => (s.clone(), false, None),
        HookEntry::Full(HookFull {
            run,
            allow_failure,
            name,
        }) => {
            let is_builtin = matches!(run.as_str(), "verify" | "verify-e2e" | "lint" | "integrity");
            (
                run.clone(),
                if is_builtin { false } else { *allow_failure },
                name.clone(),
            )
        }
    }
}

/// Run one verification command under the runner-result contract.
///
/// Used by `givn check tasks` when no change is selected. The command receives
/// `GIVN_FEATURES` and `GIVN_RESULT_FILE`; a command that exits 0 without a
/// valid result is not a passing run.
pub(crate) fn run_verify_command(command: &str, features_path: &str, label: &str) -> Result<()> {
    println!("  Running {label}: {command}");
    let result_file = std::env::temp_dir().join(format!(
        "givn-verify-{}-{}-{}.json",
        std::process::id(),
        label,
        crate::proof::unix_now()
    ));
    crate::proof::remove_previous_output(&result_file)?;
    let result_path = result_file.to_string_lossy().into_owned();
    let status = crate::subprocess::sh_streamed(
        command,
        &[
            ("GIVN_FEATURES", features_path),
            ("GIVN_RESULT_FILE", &result_path),
        ],
        None,
        "gate hook",
    )?;
    if !status.success() {
        let _ = std::fs::remove_file(&result_file);
        anyhow::bail!(
            "command '{}' exited with status: {}",
            command,
            status.code().unwrap_or(-1)
        );
    }
    let result = crate::proof::RunnerResult::read(&result_file);
    let _ = std::fs::remove_file(&result_file);
    result.map_err(|error| {
        anyhow::anyhow!("the verify command wrote no valid runner result: {error}")
    })?;
    Ok(())
}

/// Refuse an applicable `@e2e` test level whose runner is unconfigured.
pub(crate) fn ensure_e2e_configured(
    manifest: &Manifest,
    has_e2e: bool,
    features_dir: &std::path::Path,
) -> Result<()> {
    let configured = !manifest.verify.e2e_command.is_empty()
        && manifest.verify.e2e_command != "givn missing-e2e-runner";
    if has_e2e && !configured {
        anyhow::bail!(
            "'{}' contains @e2e-tagged scenario(s) but verify.e2e_command is not \
             configured in givn/commands.yaml. An @e2e scenario without a configured \
             e2e runner is an unenforced gap, not an optional one - set verify.e2e_command.",
            features_dir.display()
        );
    }
    Ok(())
}

/// Check whether `tasks.md` content indicates that `@e2e` scenarios were planned.
///
/// Matches section headings and task-item patterns produced by the tasks.md template:
///   - `E2E Smoke Tests` (section heading)
///   - `@e2e Scenario:` (task item in checkbox list)
///   - `## E2e` or `## E2E` (any E2E section heading)
pub(crate) fn has_e2e_intent_in_tasks(content: &str) -> bool {
    let lower = content.to_lowercase();
    lower.contains("e2e smoke tests")
        || lower.contains("@e2e scenario:")
        || lower.contains("## @e2e")
        || lower.contains("## e2e")
}

/// Execute a shell command with GIVN_FEATURES set.
fn run_shell_command(command: &str, features_path: &str) -> Result<()> {
    let status = crate::subprocess::sh_streamed(
        command,
        &[("GIVN_FEATURES", features_path)],
        None,
        "gate hook",
    )?;

    if status.success() {
        Ok(())
    } else {
        anyhow::bail!(
            "command '{}' exited with status: {}",
            command,
            status.code().unwrap_or(-1)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::manifest::{Addons, Apply, Coverage, Manifest, Run, Verify};

    fn manifest_with(e2e_command: &str) -> Manifest {
        Manifest {
            artifacts: vec![],
            apply: Apply {
                requires: vec![],
                tracks: None,
            },
            verify: Verify {
                command: "true".to_string(),
                e2e_command: e2e_command.to_string(),
                features_path: "givn/specs".to_string(),
            },
            run: Run::default(),
            addons: Addons::default(),
            coverage: Coverage::default(),
            givn_config_version: None,
        }
    }

    #[test]
    fn unconfigured_e2e_runner_refuses_an_applicable_tier() {
        let dir = tempfile::tempdir().expect("tempdir");
        let manifest = manifest_with("givn missing-e2e-runner");
        let result = ensure_e2e_configured(&manifest, true, dir.path());
        assert!(
            result.is_err(),
            "an applicable test level without a runner must fail"
        );
    }

    #[test]
    fn unconfigured_e2e_runner_is_inapplicable_without_e2e_scenarios() {
        let dir = tempfile::tempdir().expect("tempdir");
        let manifest = manifest_with("givn missing-e2e-runner");
        assert!(ensure_e2e_configured(&manifest, false, dir.path()).is_ok());
    }

    #[test]
    fn configured_e2e_runner_is_accepted() {
        let dir = tempfile::tempdir().expect("tempdir");
        let manifest = manifest_with("./run-e2e.sh");
        assert!(ensure_e2e_configured(&manifest, true, dir.path()).is_ok());
    }

    #[test]
    fn has_e2e_intent_in_tasks_detects_patterns() {
        assert!(
            super::has_e2e_intent_in_tasks("## E2E Smoke Tests"),
            "must detect E2E Smoke Tests section heading"
        );
        assert!(
            super::has_e2e_intent_in_tasks("- [ ] @e2e Scenario: x"),
            "must detect @e2e Scenario: task item"
        );
        assert!(
            super::has_e2e_intent_in_tasks("## E2E"),
            "must detect E2E section heading"
        );
        assert!(
            super::has_e2e_intent_in_tasks("## @e2e browser smoke"),
            "must detect @e2e section heading"
        );
        assert!(
            !super::has_e2e_intent_in_tasks("Some other content without e2e"),
            "must not detect plain content"
        );
        assert!(
            !super::has_e2e_intent_in_tasks("- [ ] Set up step definitions"),
            "must not detect setup tasks"
        );
    }
}
