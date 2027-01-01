//! Shared fixtures and assertions for the archive-proof scenarios.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Output;

use crate::common;
use crate::steps::GivnWorld;

pub(crate) const RESULT_RUNNER: &str = "./emit-result.sh";

pub(crate) fn env(world: &GivnWorld) -> &common::TestEnv {
    world.env.as_ref().expect("a fixture project is required")
}

pub(crate) fn root(world: &GivnWorld) -> PathBuf {
    env(world).root()
}

/// The project directory the scenario operates on: the nested-project
/// override when set, otherwise the fixture root.
pub(crate) fn project_base(world: &GivnWorld) -> PathBuf {
    world.cwd_override.clone().unwrap_or_else(|| root(world))
}

pub(crate) fn archive_dir(world: &GivnWorld, id: &str) -> PathBuf {
    root(world).join(format!("givn/archive/{id}"))
}

pub(crate) fn receipt(world: &GivnWorld, id: &str) -> serde_json::Value {
    let path = archive_dir(world, id).join("verification.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read receipt {}: {e}", path.display()));
    serde_json::from_str(&text).expect("receipt is valid JSON")
}

pub(crate) fn receipt_status(world: &GivnWorld, id: &str) -> String {
    receipt(world, id)["status"]
        .as_str()
        .unwrap_or("missing")
        .to_string()
}

/// Create the fixture project if the scenario has none.
pub(crate) fn ensure_env(world: &mut GivnWorld) {
    ensure_env_on(world, common::BackendKind::Git);
}

/// Create the fixture project on the named backend if the scenario has none.
pub(crate) fn ensure_env_on(world: &mut GivnWorld, backend: common::BackendKind) {
    if world.env.is_none() {
        world.env = Some(match backend {
            common::BackendKind::Git => common::make_init_root(),
            common::BackendKind::Fossil => common::make_fossil_root(),
        });
    }
}

/// Write the executable result runner. `kind` selects the trustworthiness of
/// the emitted test-level result (see the shell script below).
pub(crate) fn write_result_runner(env: &common::TestEnv, kind: &str) {
    let script = format!(
        r#"#!/bin/sh
# archive-proof result runner
kind={kind}
scope=${{1:-regular}}
if [ -z "${{GIVN_RESULT_FILE:-}}" ]; then
    exit 0
fi
printf '%s %s\n' "$scope" "${{GIVN_FEATURES:-}}" >> "$(dirname "$GIVN_RESULT_FILE")/invocations.log"
case "$kind" in
    fail) exit 1 ;;
    missing) exit 0 ;;
    malformed) printf '{{"scope":' > "$GIVN_RESULT_FILE"; exit 0 ;;
    failed) total=2; passed=1; failed=1; skipped=0 ;;
    skipped) total=2; passed=1; failed=0; skipped=1 ;;
    zero) total=0; passed=0; failed=0; skipped=0 ;;
    unreconciled) total=3; passed=2; failed=0; skipped=0 ;;
    record) total=2; passed=2; failed=0; skipped=0 ;;
    *) total=2; passed=2; failed=0; skipped=0 ;;
esac
printf '{{"total":%s,"passed":%s,"failed":%s,"skipped":%s}}\n' \
    "$total" "$passed" "$failed" "$skipped" > "$GIVN_RESULT_FILE"
"#
    );
    let path = env.path("emit-result.sh");
    fs::write(&path, script).expect("write result runner");
    let mut permissions = fs::metadata(&path)
        .expect("result runner metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&path, permissions).expect("make result runner executable");
}

/// Point `verify.command` and `verify.e2e_command` at the result runner.
pub(crate) fn configure_commands(env: &common::TestEnv) {
    common::write_commands_yaml(
        &env.path("givn/commands.yaml"),
        &format!(
            "verify:\n  command: \"{RESULT_RUNNER} non_e2e\"\n  e2e_command: \"{RESULT_RUNNER} e2e\"\n"
        ),
    );
}

pub(crate) fn disable_coverage(env: &common::TestEnv) {
    common::remove_addon_locks(env);
    let path = env.path("givn/config.yaml");
    let config = fs::read_to_string(&path).expect("read config");
    fs::write(&path, config.replace("coverage: true", "coverage: false")).expect("write config");
}

pub(crate) fn enable_coverage(env: &common::TestEnv) {
    common::remove_addon_locks(env);
    let path = env.path("givn/config.yaml");
    let config = fs::read_to_string(&path).expect("read config");
    fs::write(&path, config.replace("coverage: false", "coverage: true")).expect("write config");
    let commands = env.path("givn/commands.yaml");
    let content = fs::read_to_string(&commands).expect("read commands");
    if !content.contains("coverage:") {
        let block = "\ncoverage:\n  measure_command: \"./emit-coverage.sh\"\n  \
                     merge_command: \"./merge-coverage.sh\"\n  \
                     non_e2e_path: \"coverage/non-e2e-cobertura.xml\"\n  \
                     e2e_path: \"coverage/e2e-cobertura.xml\"\n  \
                     output_path: \"coverage/cobertura-coverage.xml\"\n";
        fs::write(&commands, format!("{content}{block}")).expect("write commands");
    }
}

/// Coverage scripts. `measure_fails` makes measurement exit non-zero;
/// `undeclared_file` makes the merge write a source file outside the
/// declared evidence paths.
pub(crate) fn write_coverage_scripts(
    env: &common::TestEnv,
    measure_fails: bool,
    undeclared_file: bool,
) {
    let report = |covered: u64| {
        format!(
            r#"<?xml version="1.0"?>
<coverage line-rate="{}" branch-rate="0" lines-covered="{covered}" lines-valid="4" branches-covered="0" branches-valid="0" timestamp="0" version="1">
  <packages><package><classes><class name="fixture" filename="src/fixture.rs"><lines><line number="1" hits="1"/></lines></class></classes></package></packages>
</coverage>"#,
            covered as f64 / 4.0
        )
    };
    let measure = if measure_fails {
        "#!/bin/sh\nexit 1\n".to_string()
    } else {
        format!(
            "#!/bin/sh\nmkdir -p coverage\ncat > \"$GIVN_COVERAGE_NON_E2E_PATH\" <<'XML'\n{}\nXML\ncat > \"$GIVN_COVERAGE_E2E_PATH\" <<'XML'\n{}\nXML\n",
            report(2),
            report(3)
        )
    };
    let undeclared = if undeclared_file {
        "mkdir -p src\nprintf 'pub fn extra() {}\\n' > src/extra.rs\n"
    } else {
        ""
    };
    let merge = format!(
        "#!/bin/sh\n{undeclared}mkdir -p coverage\ncp \"$GIVN_COVERAGE_NON_E2E_PATH\" \"$GIVN_COVERAGE_OUTPUT_PATH\"\n"
    );
    for (name, content) in [("emit-coverage.sh", measure), ("merge-coverage.sh", merge)] {
        let path = env.path(name);
        fs::write(&path, content).expect("write coverage script");
        let mut permissions = fs::metadata(&path)
            .expect("coverage script metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).expect("make coverage script executable");
    }
}

/// Write every artifact the archive gate requires, plus the delta spec.
pub(crate) fn write_change_artifacts(env: &common::TestEnv, id: &str, with_e2e: bool) {
    write_change_artifacts_at(&env.root(), id, with_e2e);
}

/// Same as [`write_change_artifacts`] but rooted at an arbitrary project
/// directory (the nested-project scenario).
pub(crate) fn write_change_artifacts_at(base: &Path, id: &str, with_e2e: bool) {
    let change = base.join(format!("givn/changes/{id}"));
    fs::create_dir_all(&change).expect("create change dir");
    fs::write(
        change.join("proposal.md"),
        "# Proposal: fixture\n\n## Capability Routing\n\n\
         | Proposed capability | Route's recommendation | Decision | Rationale |\n\
         |---|---|---|---|\n\
         | demo-cap | EXTEND demo-cap | `EXTEND demo-cap` | fixture |\n",
    )
    .expect("write proposal");
    let specs = change.join("specs/demo-cap");
    fs::create_dir_all(&specs).expect("create delta specs dir");
    let e2e = if with_e2e {
        "\n  @givn.added @e2e\n  Scenario: Demo e2e scenario\n    Given a thing\n    Then it works\n"
    } else {
        ""
    };
    fs::write(
        specs.join("demo-cap.feature"),
        format!(
            "@givn.delta @demo-cap\nFeature: Demo Capability\n\n  @givn.added\n  Scenario: Demo scenario\n    Given a thing\n    Then it works\n{e2e}"
        ),
    )
    .expect("write delta feature");
    let mut usecase = givn::gherkin::usecase_md::usecase_md_template()
        .replace("<usecase-id>", "demo-cap")
        .replace("<capability-id>", "demo-cap")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the fixture behavior.")
        .replace("<consumer action>", "exercise the capability")
        .replace("<scenario title>", "Demo scenario");
    let table = "| Capability | Consumer action | E2E scenario |\n|---|---|---|\n";
    let original_row = "| demo-cap | exercise the capability | Demo scenario |\n";
    if with_e2e {
        usecase = usecase.replace(
            &format!("{table}{original_row}"),
            &format!("{table}| demo-cap | exercise the capability | Demo e2e scenario |\n"),
        );
    } else {
        usecase = usecase.replace(&format!("{table}{original_row}"), "- none\n");
    }
    let permanent = base.join("givn/specs/demo-cap");
    fs::create_dir_all(&permanent).expect("create permanent fixture usecase dir");
    fs::write(permanent.join("usecase.md"), usecase).expect("write fixture usecase.md");
    fs::write(
        permanent.join("demo-cap.feature"),
        "Feature: Demo Capability\n\n  Scenario: Existing scenario\n    Given an existing thing\n    Then it already works\n",
    )
    .expect("write fixture permanent feature");
    fs::write(
        change.join("design.md"),
        "# Design\n\n## Step Definitions\n\n| Step | File |\n|---|---|\n| archive scenarios | tests/steps/archive_proof_steps.rs |\n",
    )
    .expect("write design");
    fs::write(change.join("design-review.md"), "DESIGN-REVIEW: PASS\n")
        .expect("write design-review");
    fs::write(change.join("tasks.md"), "- [x] COMMIT: a1b2c3d4 -- done\n").expect("write tasks");
    let dispositions = if with_e2e {
        "\n## Overlap dispositions\n\n| Scenario A | Scenario B | Disposition |\n|---|---|---|\n| Demo scenario | Demo e2e scenario | boundary |\n"
    } else {
        ""
    };
    fs::write(
        change.join("review.md"),
        format!("README-IMPACT: none\n{dispositions}\nREVIEW: PASS\n"),
    )
    .expect("write review");
    let steps = base.join("tests/steps");
    fs::create_dir_all(&steps).expect("create fixture step dir");
    fs::write(
        steps.join("archive_proof_steps.rs"),
        "// fixture step definitions\n",
    )
    .expect("write fixture step file");
    fs::write(change.join("arc42.md"), "## Status\n\nSTATUS: DONE\n").expect("write arc42");
}

/// Write a pending verification receipt with merge-progress fields. Returns
/// the exact text written so a scenario can assert it was not rewritten.
pub(crate) fn write_pending_receipt(
    dir: &Path,
    id: &str,
    merge_completed: bool,
    merged_deltas: &[&str],
    merge_in_progress: Option<&str>,
    merge_plan: &[&str],
    merge_targets: &[(&str, &str)],
) -> String {
    let targets: serde_json::Map<String, serde_json::Value> = merge_targets
        .iter()
        .map(|(key, value)| (key.to_string(), serde_json::json!(value)))
        .collect();
    let receipt = serde_json::json!({
        "schema": 4,
        "change": id,
        "status": "pending",
        "merge_completed": merge_completed,
        "merged_deltas": merged_deltas,
        "merge_in_progress": merge_in_progress,
        "merge_plan": merge_plan,
        "merge_targets": targets,
        "candidate_revision": null,
        "tested_revision": null,
        "test_levels": {},
        "coverage": null,
        "started_at_unix": 1,
        "finished_at_unix": null,
    });
    let text = format!("{}\n", serde_json::to_string_pretty(&receipt).unwrap());
    fs::create_dir_all(dir).expect("create archive dir");
    fs::write(dir.join("verification.json"), &text).expect("write pending receipt");
    text
}

/// Copy a candidate's artifacts (and evidence) into a destination, excluding
/// the archive-only receipt and result files.
pub(crate) fn copy_candidate_content(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create duplicate change dir");
    for entry in fs::read_dir(src).expect("read candidate dir") {
        let entry = entry.expect("candidate entry");
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == "verification.json" || name == "results" {
            continue;
        }
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_candidate_content(&path, &target);
        } else {
            fs::copy(&path, &target).expect("copy candidate file");
        }
    }
}

/// Copy a whole directory tree (fixtures only; does not skip evidence).
pub(crate) fn copy_dir_all(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create copy destination");
    for entry in fs::read_dir(src).expect("read source dir") {
        let entry = entry.expect("source entry");
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_all(&path, &target);
        } else {
            fs::copy(&path, &target).expect("copy file");
        }
    }
}

/// Commit only `path` (fixtures that must keep other work staged). A path
/// with no pending change is a no-op.
pub(crate) fn commit_path(env: &common::TestEnv, path: &str, message: &str) {
    match env.backend() {
        common::BackendKind::Git => {
            let status = common::git(env, &["status", "--porcelain", "--", path]);
            if status.stdout.is_empty() {
                return;
            }
            let add = common::git(env, &["add", "--", path]);
            assert!(
                add.status.success(),
                "git add {path} failed: {}",
                String::from_utf8_lossy(&add.stderr)
            );
            let commit = common::git(env, &["commit", "-m", message, "--", path]);
            if !commit.status.success() {
                let stderr = String::from_utf8_lossy(&commit.stderr);
                if stderr.contains("nothing to commit") || stderr.contains("no changes added") {
                    return;
                }
                panic!("git commit {path} failed: {stderr}");
            }
        }
        common::BackendKind::Fossil => {
            let commit = common::fossil(env, &["commit", path, "-m", message]);
            if !commit.status.success() {
                let stderr = String::from_utf8_lossy(&commit.stderr);
                if stderr.contains("nothing has changed") {
                    return;
                }
                panic!("fossil commit {path} failed: {stderr}");
            }
        }
    }
}

/// The receipt status recorded in the current revision, or `"missing"`.
pub(crate) fn committed_receipt_status(world: &GivnWorld, id: &str) -> String {
    let env = env(world);
    let path = format!("givn/archive/{id}/verification.json");
    let output = match env.backend() {
        common::BackendKind::Git => common::git(env, &["show", &format!("HEAD:{path}")]),
        common::BackendKind::Fossil => common::fossil(env, &["cat", &path, "-r", "current"]),
    };
    if !output.status.success() {
        return "missing".to_string();
    }
    serde_json::from_slice::<serde_json::Value>(&output.stdout)
        .ok()
        .and_then(|value| value["status"].as_str().map(str::to_string))
        .unwrap_or_else(|| "unreadable".to_string())
}

/// Write a current change-scoped verification receipt for the fixture.
pub(crate) fn configured_verify_command(world: &GivnWorld) -> String {
    let path = root(world).join("givn/commands.yaml");
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let mut in_verify = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "verify:" {
            in_verify = true;
            continue;
        }
        if in_verify {
            if trimmed.starts_with("e2e_command:") {
                continue;
            }
            if let Some(value) = trimmed.strip_prefix("command:") {
                let value = value.split('#').next().unwrap_or("").trim();
                return value.trim_matches('"').to_string();
            }
        }
    }
    "givn missing-testrunner".to_string()
}

pub(crate) fn configured_e2e_command(world: &GivnWorld) -> String {
    let path = root(world).join("givn/commands.yaml");
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let mut in_verify = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "verify:" {
            in_verify = true;
            continue;
        }
        if in_verify {
            if trimmed.starts_with("command:") {
                continue;
            }
            if let Some(value) = trimmed.strip_prefix("e2e_command:") {
                let value = value.split('#').next().unwrap_or("").trim();
                return value.trim_matches('"').to_string();
            }
        }
    }
    String::new()
}

pub(crate) fn refresh_change_receipt(world: &GivnWorld, id: &str) {
    let root = root(world);
    let change = root.join(format!("givn/changes/{id}"));
    if !change.exists() {
        return;
    }
    let head = current_revision(world);
    let command = configured_verify_command(world);
    let e2e_command = configured_e2e_command(world);
    let delta = change.join("specs");
    let regular = givn::gherkin::parse::has_regular_scenarios(&delta);
    let e2e = givn::gherkin::parse::has_e2e_scenarios(&delta);
    let manifest = givn::config::manifest::Manifest::load_embedded().expect("embedded manifest");
    let tested_content_digest = givn::scm::select(&root)
        .ok()
        .and_then(|backend| givn::proof::digest_tested_content(&root, &backend, id, &manifest).ok())
        .unwrap_or_else(|| "fixture-backend-unavailable".to_string());
    let passed = || givn::proof::ChangeTestLevelResult {
        result: givn::proof::RunnerResult {
            total: 2,
            passed: 2,
            failed: 0,
            skipped: 0,
        },
        seconds: 0.0,
    };
    givn::proof::write_change_receipt(
        &root,
        &change,
        id,
        &head,
        &command,
        &e2e_command,
        &tested_content_digest,
        givn::proof::ChangeVerification {
            non_e2e: regular.then(passed),
            e2e: e2e.then(passed),
            component: None,
        },
        1,
    )
    .expect("write change verification receipt");
}

pub(crate) fn ready_change(world: &mut GivnWorld, id: &str, with_e2e: bool, kind: &str) {
    ready_change_on(world, common::BackendKind::Git, id, with_e2e, kind);
}

/// Same as [`ready_change`] but on the named backend.
pub(crate) fn ready_change_on(
    world: &mut GivnWorld,
    backend: common::BackendKind,
    id: &str,
    with_e2e: bool,
    kind: &str,
) {
    ensure_env_on(world, backend);
    let env = env(world);
    disable_coverage(env);
    write_result_runner(env, kind);
    configure_commands(env);
    write_change_artifacts(env, id, with_e2e);
    common::commit_fixture(env);
    world.last_change_id = Some(id.to_string());
    refresh_change_receipt(world, id);
}

/// Parse the backend step value used by the backend-parameterized Givens.
pub(crate) fn backend_kind(value: &str) -> common::BackendKind {
    match value {
        "Git" => common::BackendKind::Git,
        "Fossil" => common::BackendKind::Fossil,
        other => panic!("unknown backend step value '{other}'"),
    }
}

/// Paths changed by the current revision, relative to the project root.
pub(crate) fn revision_paths(world: &GivnWorld) -> Vec<String> {
    let env = env(world);
    match env.backend() {
        common::BackendKind::Git => {
            let out = common::git(env, &["show", "--name-only", "--format=", "HEAD"]);
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(str::to_string)
                .collect()
        }
        common::BackendKind::Fossil => {
            let out = common::fossil(env, &["diff", "--brief", "--checkin", "current"]);
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|line| {
                    let rest = line.split_once(char::is_whitespace)?.1.trim();
                    if rest.is_empty() {
                        None
                    } else {
                        Some(rest.to_string())
                    }
                })
                .collect()
        }
    }
}

/// The current revision identifier.
pub(crate) fn current_revision(world: &GivnWorld) -> String {
    let env = env(world);
    match env.backend() {
        common::BackendKind::Git => {
            let out = common::git(env, &["rev-parse", "HEAD"]);
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }
        common::BackendKind::Fossil => {
            let out = common::fossil(env, &["info"]);
            let stdout = String::from_utf8_lossy(&out.stdout);
            stdout
                .lines()
                .find_map(|line| line.strip_prefix("checkout:"))
                .and_then(|rest| rest.split_whitespace().next())
                .unwrap_or_default()
                .to_string()
        }
    }
}

/// The revision before the current one (the tested revision when the current
/// revision is the evidence-only finalization).
pub(crate) fn parent_revision(world: &GivnWorld) -> String {
    let env = env(world);
    match env.backend() {
        common::BackendKind::Git => {
            let out = common::git(env, &["rev-parse", "HEAD~1"]);
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }
        common::BackendKind::Fossil => {
            let out = common::fossil(env, &["info"]);
            let stdout = String::from_utf8_lossy(&out.stdout);
            stdout
                .lines()
                .find_map(|line| line.strip_prefix("parent:"))
                .and_then(|rest| rest.split_whitespace().next())
                .unwrap_or_default()
                .to_string()
        }
    }
}

/// The comment of the most recent Fossil check-in.
pub(crate) fn fossil_latest_comment(env: &common::TestEnv) -> String {
    let out = common::fossil(
        env,
        &[
            "sql",
            "select comment from event where type='ci' order by mtime desc limit 1",
        ],
    );
    assert!(
        out.status.success(),
        "fossil sql failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .trim_matches('\'')
        .replace("\\n", "\n")
}

/// Changed paths in the checkout, including untracked/`EXTRA` entries.
pub(crate) fn dirty_entries(world: &GivnWorld) -> Vec<String> {
    let env = env(world);
    match env.backend() {
        common::BackendKind::Git => {
            let out = common::git(env, &["status", "--porcelain", "-uall"]);
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|line| line.get(3..).map(str::to_string))
                .collect()
        }
        common::BackendKind::Fossil => {
            let out = common::fossil(env, &["changes", "--differ"]);
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|line| {
                    let rest = line.split_once(char::is_whitespace)?.1.trim();
                    if rest.is_empty() {
                        return None;
                    }
                    Some(
                        rest.split_once("->")
                            .map(|(_, destination)| destination.trim().to_string())
                            .unwrap_or_else(|| rest.to_string()),
                    )
                })
                .collect()
        }
    }
}

/// Whether the current revision contains `path`.
pub(crate) fn revision_contains(world: &GivnWorld, path: &str) -> bool {
    match env(world).backend() {
        common::BackendKind::Git => revision_contains_at(world, "HEAD", path),
        common::BackendKind::Fossil => revision_contains_at(world, "current", path),
    }
}

/// Whether `path` is present in the named revision.
pub(crate) fn revision_contains_at(world: &GivnWorld, revision: &str, path: &str) -> bool {
    let env = env(world);
    match env.backend() {
        common::BackendKind::Git => {
            common::git(env, &["cat-file", "-e", &format!("{revision}:{path}")])
                .status
                .success()
        }
        common::BackendKind::Fossil => common::fossil(env, &["cat", "-r", revision, path])
            .status
            .success(),
    }
}

/// Run `givn archive --change <id>` from the fixture.
pub(crate) fn run_archive(world: &GivnWorld, id: &str) -> Output {
    let env = env(world);
    common::run_givn(env, &["archive", "--change", id])
}

pub(crate) fn staged_paths(world: &GivnWorld) -> Vec<String> {
    let out = common::git(env(world), &["diff", "--cached", "--name-only"]);
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

pub(crate) fn last_commit_paths(world: &GivnWorld) -> Vec<String> {
    let out = common::git(env(world), &["show", "--name-only", "--format=", "HEAD"]);
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}
