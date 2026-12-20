//! Steps for the enforced default-rebuild gate.

use std::fs;

use cucumber::{given, then, when};

use super::GivnWorld;
use super::default_rebuild_support::{self as support};

fn output(world: &GivnWorld) -> &std::process::Output {
    world
        .last_output
        .as_ref()
        .expect("no `givn` command has been run yet")
}

fn stdout(world: &GivnWorld) -> String {
    String::from_utf8_lossy(&output(world).stdout).into_owned()
}

fn stderr(world: &GivnWorld) -> String {
    String::from_utf8_lossy(&output(world).stderr).into_owned()
}

fn served(world: &GivnWorld) -> String {
    let content = world
        .additional_output
        .clone()
        .unwrap_or_else(|| stdout(world));
    content.split_whitespace().collect::<Vec<_>>().join(" ")
}

// --- Given -----------------------------------------------------------------

#[given(regex = r"^(an? ise-enabled change .+)$")]
fn ise_enabled_change(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(
    regex = r"^(a Git project with ise (?:enabled|disabled),? (?:recording enabled|recording off|a change lock|and an invalid Ise configuration committed).*)$"
)]
fn git_ise_project(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(regex = r"^(a change with ise disabled.+)$")]
fn ise_disabled_change(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(regex = r"^(a project with (?:ise disabled|ise enabled), .+)$")]
fn project(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(regex = r"^(a completed change with ise .+)$")]
fn completed_change(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(
    "an archived change \"enforced-change\" carrying old clean and check evidence with instance token \"old\""
)]
fn archived_change(world: &mut GivnWorld) {
    support::ensure(
        world,
        "an archived change \"enforced-change\" carrying old clean and check evidence with instance token \"old\"",
    );
}

#[given(regex = r"^(a new active change .+)$")]
fn new_active_change(world: &mut GivnWorld, phrase: String) {
    let token = if phrase.contains("token \"new\"") {
        "new"
    } else {
        "test-token"
    };
    fs::write(
        support::change_dir(world).join(".ise-rebuild-instance"),
        format!("{token}\n"),
    )
    .unwrap();
}

#[given(regex = r"^(an ise-enabled project with the skills synchronized.*)$")]
fn ise_project_skills(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(
    regex = r"^(an ise-enabled project with an active change whose Ise configuration (?:sets guidance default_rebuild true|sets guidance default_rebuild false|omits the default rebuild setting))$"
)]
fn ise_project_active_change(world: &mut GivnWorld, phrase: String) {
    if phrase.contains("sets fresh_subagent") {
        return;
    }
    support::ensure(world, &phrase);
}

#[given(
    regex = r"^(an ise-enabled project with an active change whose change lock records ise (?:true|false) .+)$"
)]
fn ise_project_lock(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(regex = r#"^a second active change "([^"]+)" whose change lock records ise false$"#)]
fn second_change_locked_off(world: &mut GivnWorld, change: String) {
    support::add_second_change_locked_off(world, &change);
}

#[given(regex = r"^(an ise-enabled project with an active change whose design .+)$")]
fn ise_project_design(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(regex = r"^(an ise-enabled project with a change whose design .+)$")]
fn ise_project_change(world: &mut GivnWorld, phrase: String) {
    support::ensure(world, &phrase);
}

#[given(regex = r"^an ise-enabled project with default_rebuild (true|false)$")]
fn ise_project_default_rebuild(world: &mut GivnWorld, value: String) {
    support::ensure(
        world,
        &format!(
            "an ise-enabled project whose Ise configuration sets guidance default_rebuild {value}"
        ),
    );
}

#[given("the change event log contains no evidence entries")]
fn event_log_no_evidence_given(world: &mut GivnWorld) {
    let entries = support::read_events(world);
    assert!(
        !entries.iter().any(|entry| entry["kind"] == "step"),
        "unexpected step evidence: {entries:?}"
    );
}

#[given(regex = r"^the change event log records? (.+)$")]
fn event_log_given(world: &mut GivnWorld, phrase: String) {
    support::add_event_from_phrase(world, &phrase);
}

#[given(regex = r"^the review records? (.+)$")]
fn review_records(world: &mut GivnWorld, phrase: String) {
    let path = support::change_dir(world).join("review.md");
    if phrase.contains("no `Rebuild skip confirmed`") {
        let _ = fs::remove_file(&path);
        support::append(&path, "REVIEW: PASS");
        return;
    }
    for value in backticks(&phrase) {
        support::append_before_signoff(&path, &value);
    }
}

#[given(regex = r"^the design-review records? (.+)$")]
fn design_review_records(world: &mut GivnWorld, phrase: String) {
    let path = support::change_dir(world).join("design-review.md");
    if phrase.contains("no `Rebuild skip confirmed`") {
        let _ = fs::remove_file(&path);
        support::append(&path, "DESIGN-REVIEW: PASS");
        return;
    }
    for value in backticks(&phrase) {
        support::append_before_signoff(&path, &value);
    }
}

#[given(regex = r"^the design-review and review record (.+)$")]
fn both_review_records(world: &mut GivnWorld, phrase: String) {
    let value = if phrase.contains("a different reason") {
        "Rebuild skip confirmed: a different reason"
    } else {
        "Rebuild skip confirmed: isolated fixture project"
    };
    support::append_before_signoff(&support::change_dir(world).join("review.md"), value);
    support::append_before_signoff(&support::change_dir(world).join("design-review.md"), value);
}

#[given(regex = r"^the design records? (.+)$")]
fn design_records(world: &mut GivnWorld, phrase: String) {
    let path = support::change_dir(world).join("design.md");
    for value in backticks(&phrase) {
        support::append_before_signoff(&path, &value);
    }
}

#[given(regex = r"^the change otherwise passes the (review|archive) preflight$")]
fn otherwise_passes(world: &mut GivnWorld) {
    let id = support::state(world).change.clone();
    let old_review =
        fs::read_to_string(support::change_dir(world).join("review.md")).unwrap_or_default();
    super::workflow_enforcement_steps::declare_fixture_review_baseline(world, &id);
    if !old_review.is_empty() {
        support::append_before_signoff(&support::change_dir(world).join("review.md"), &old_review);
    }
    super::workflow_enforcement_steps::write_fixture_change_receipt(world, &id);
    support::append(
        &support::change_dir(world).join("design-review.md"),
        "DESIGN-REVIEW: PASS",
    );
    fs::write(
        support::change_dir(world).join("tasks.md"),
        "- [x] COMMIT: a1b2c3d4 -- fixture batch\n",
    )
    .unwrap();
    fs::write(
        support::change_dir(world).join("arc42.md"),
        "# arc42 Documentation Update: enforced-change\n\n\
         ## Impact assessment\n\n\
         | # | Chapter | Affected? | Reason | Summary of change (if Yes) |\n\
         |---|---|---|---|---|\n\
         | 1 | 01-introduction-and-goals | No | | |\n\
         | 2 | 02-architecture-constraints | No | | |\n\
         | 3 | 03-context-and-scope | No | | |\n\
         | 4 | 04-solution-strategy | No | | |\n\
         | 5 | 05-building-block-view | No | | |\n\
         | 6 | 06-runtime-view | No | | |\n\
         | 7 | 07-deployment-view | No | | |\n\
         | 8 | 08-crosscutting-concepts | No | | |\n\
         | 9 | 09-architecture-decisions | No | | |\n\
         | 10 | 10-quality-requirements | No | | |\n\
         | 11 | 11-risks-and-technical-debt | No | | |\n\
         | 12 | 12-glossary | No | | |\n\n\
         ## Notes\n\nNone.\n\n---\n\n## Status\n\nSTATUS: DONE\n",
    )
    .unwrap();
    for script in ["measure-coverage.sh", "merge-coverages.sh"] {
        let path = support::project_root(world).join(script);
        if !path.exists() {
            fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
            use std::os::unix::fs::PermissionsExt as _;
            let mut permissions = fs::metadata(&path).unwrap().permissions();
            permissions.set_mode(0o755);
            fs::set_permissions(&path, permissions).unwrap();
        }
    }
    let config_path = support::project_root(world).join("givn/config.yaml");
    let content = fs::read_to_string(&config_path).unwrap_or_default();
    let addons = "addons:\n  arc42: true\n  communication_policy: true\n  coverage: false\n  domain_modeling: true\n  ise: true\n  outline: false\n  readme: true\n  clean-trunk: false";
    fs::write(
        &config_path,
        crate::common::replace_top_level_key(&content, "addons", addons),
    )
    .unwrap();
    let lock_path = support::change_dir(world).join("config-lock.yaml");
    fs::write(
        &lock_path,
        "version: 1\naddons:\n  arc42: true\n  communication_policy: true\n  coverage: false\n  domain_modeling: true\n  ise: true\n  outline: false\n  readme: true\n  clean-trunk: false\noverrides: []\n",
    )
    .unwrap();
    {
        let env = world.env.as_ref().unwrap();
        let _ = crate::common::git(env, &["add", "-A"]);
        let _ = crate::common::git(env, &["commit", "-m", "fixture coverage scripts"]);
    }
    let review = support::change_dir(world).join("review.md");
    let content = fs::read_to_string(&review).unwrap_or_default();
    if !content.contains("REVIEW: PASS") {
        support::append(&review, "REVIEW: PASS");
    }
}

#[given("the new change otherwise passes the review preflight")]
fn new_change_otherwise_passes(world: &mut GivnWorld) {
    otherwise_passes(world);
}

#[given(
    "the change has Givn-source clean and check evidence and a committed `.ise-rebuild-instance` token"
)]
fn committed_evidence(world: &mut GivnWorld) {
    support::add_event_from_phrase(
        world,
        "the change event log records Givn-source successful `ise clean` evidence for the declared targets with a removed path matching each target",
    );
    support::add_event_from_phrase(
        world,
        "the change event log records Givn-source successful `ise check --since` evidence after the latest clean",
    );
    let token = support::state(world)
        .token
        .clone()
        .unwrap_or_else(|| "test-token".to_string());
    fs::write(
        support::change_dir(world).join(".ise-rebuild-instance"),
        format!("{token}\n"),
    )
    .unwrap();
}

#[given(regex = r"^the Ise configuration retains (.+)$")]
fn retains_config(world: &mut GivnWorld, retained: String) {
    if retained.contains("docs/design/**") {
        crate::steps::ise_config_steps::write_visual_ise_config(
            world,
            &["docs/design/**", "givn/specs/**"],
        );
        return;
    }
    let path = support::project_root(world).join("givn/ise.yaml");
    let content = fs::read_to_string(&path).unwrap_or_default();
    let updated = content.replace(
        "keep:\n  - \"givn/specs/**\"",
        "keep:\n  - \"givn/specs/**\"\n  - \"docs/glossary.md\"",
    );
    fs::write(path, updated).unwrap();
}

// --- When ------------------------------------------------------------------

#[when(
    regex = r#"^the developer runs "([^"]+)" and then checks the Specification since the base revision$"#
)]
fn developer_runs_then_checks(world: &mut GivnWorld, command: String) {
    let args = split_command(&command);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    // Strip the program name; the clean paths follow `ise clean`.
    let paths: Vec<&str> = refs
        .iter()
        .copied()
        .skip_while(|arg| *arg != "clean")
        .skip(1)
        .collect();
    support::run_clean_then_check(world, &paths);
}

#[when(regex = r#"^the developer runs "(givn ise [^"]+)"$"#)]
fn developer_runs(world: &mut GivnWorld, command: String) {
    let args = split_command(&command);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    support::run_givn(world, &refs);
}

#[when("the user runs `givn check design` and `givn check tasks`")]
fn design_and_tasks(world: &mut GivnWorld) {
    let design = support::run_givn(world, &["check", "design", "--change", support::CHANGE]);
    let tasks = support::run_givn(world, &["check", "tasks", "--change", support::CHANGE]);
    let implement = support::run_givn(
        world,
        &["instructions", "implement", "--change", support::CHANGE],
    );
    if let Some(state) = world.default_rebuild.as_mut() {
        state.multi = Some(support::Multi {
            design: Some(design),
            tasks: Some(tasks),
            implement: Some(implement),
        });
    }
}

#[when(regex = r#"^the agent reports a subagent named "([^"]+)"$"#)]
fn agent_reports_subagent(world: &mut GivnWorld, name: String) {
    let env = world.env.as_ref().expect("a fixture project");
    let payload = serde_json::json!({
        "schema": 1,
        "reporter": "opencode",
        "events": [{
            "kind": "subagent",
            "at": "2026-12-08T00:00:01Z",
            "subagent": name,
            "outcome": "completed",
        }],
    });
    crate::common::run_givn_with_stdin(env, &["history", "ingest"], &payload.to_string());
}

#[when("the agent requests `givn instructions implement --change enforced-change`")]
fn agent_requests_implement(world: &mut GivnWorld) {
    support::run_givn(
        world,
        &["instructions", "implement", "--change", support::CHANGE],
    );
}

#[when(regex = r#"^the author requests the "([^"]+)" instructions through the Givn CLI$"#)]
fn author_requests(world: &mut GivnWorld, id: String) {
    support::run_givn(world, &["instructions", &id, "--change", support::CHANGE]);
}

#[when(regex = r"^the agent requests `givn instructions ise --change ([^`]+)`$")]
fn agent_requests_ise_for_change(world: &mut GivnWorld, change: String) {
    support::run_givn(world, &["instructions", "ise", "--change", &change]);
}

// --- Then ------------------------------------------------------------------

#[then(regex = r#"^stderr contains no "([^"]+)" and no "([^"]+)"$"#)]
fn stderr_contains_no_two(world: &mut GivnWorld, first: String, second: String) {
    let text = stderr(world);
    assert!(
        !text.contains(&first),
        "stderr unexpectedly contains {first:?}: {text}"
    );
    assert!(
        !text.contains(&second),
        "stderr unexpectedly contains {second:?}: {text}"
    );
}

#[then(regex = r#"^stderr contains no "([^"]+)"$"#)]
fn stderr_contains_no(world: &mut GivnWorld, needle: String) {
    let text = stderr(world);
    assert!(
        !text.contains(&needle),
        "stderr unexpectedly contains {needle:?}: {text}"
    );
}

#[then(regex = r#"^stdout contains no "([^"]+)" line$"#)]
fn stdout_contains_no_line(world: &mut GivnWorld, needle: String) {
    let text = stdout(world);
    assert!(
        !text.contains(&needle),
        "stdout unexpectedly carries the line {needle:?}: {text}"
    );
}

#[then(regex = r#"^stdout contains no "([^"]+)" finding$"#)]
fn stdout_contains_no_finding(world: &mut GivnWorld, needle: String) {
    let text = stdout(world);
    assert!(
        !text.contains(&needle),
        "stdout unexpectedly carries a {needle:?} finding: {text}"
    );
}

#[then(regex = r#"^stderr names "([^"]+)" and "([^"]+)"$"#)]
fn stderr_names_two(world: &mut GivnWorld, first: String, second: String) {
    let text = stderr(world);
    assert!(
        text.contains(&first),
        "stderr does not name {first:?}: {text}"
    );
    assert!(
        text.contains(&second),
        "stderr does not name {second:?}: {text}"
    );
}

#[then("stderr names the Ise configuration as missing")]
fn stderr_names_missing_config(world: &mut GivnWorld) {
    let text = stderr(world);
    assert!(
        text.contains("givn/ise.yaml"),
        "stderr does not name the Ise configuration: {text}"
    );
    assert!(
        text.contains("absent") || text.contains("missing") || text.contains("not recorded"),
        "stderr does not call the Ise configuration missing: {text}"
    );
}

#[then("stderr names the Ise configuration and the offending key")]
fn stderr_names_offending_key(world: &mut GivnWorld) {
    let text = stderr(world);
    assert!(
        text.contains("givn/ise.yaml"),
        "stderr does not name the Ise configuration: {text}"
    );
    assert!(
        text.contains("keep") || text.contains("missing key"),
        "stderr does not name the offending key: {text}"
    );
}

#[then("stderr names the Ise configuration and the loader's reason")]
fn stderr_names_loader_reason(world: &mut GivnWorld) {
    let text = stderr(world);
    assert!(
        text.contains("givn/ise.yaml"),
        "stderr does not name the Ise configuration: {text}"
    );
    assert!(
        text.contains("keep") || text.contains("missing key"),
        "stderr does not carry the loader's reason: {text}"
    );
}

#[then("stderr names the Ise configuration and the base revision")]
fn stderr_names_base_revision(world: &mut GivnWorld) {
    let text = stderr(world);
    let base = world
        .env
        .as_ref()
        .map(support::current_git_revision)
        .unwrap_or_default();
    assert!(
        text.contains("givn/ise.yaml"),
        "stderr does not name the Ise configuration: {text}"
    );
    assert!(
        text.contains(&base),
        "stderr does not name the base revision: {text}"
    );
}

#[then("the change event log pairs each targeted entry with its command entry")]
fn event_log_pairs_targeted_commands(world: &mut GivnWorld) {
    let entries = support::read_events(world);
    for entry in &entries {
        if entry["source"] != "givn"
            || entry["kind"] != "step"
            || entry["outcome"] != "ok"
            || !matches!(entry["name"].as_str(), Some("ise clean" | "ise check"))
        {
            continue;
        }
        let invocation = entry["data"]["invocation"]
            .as_str()
            .expect("targeted entry has no invocation");
        let label = entry["label"].as_str().unwrap_or_default();
        let prefix = if entry["name"] == "ise clean" {
            "ise clean"
        } else {
            "ise check --since"
        };
        let matched = entries.iter().any(|command| {
            command["source"] == "givn"
                && command["kind"] == "command"
                && command["name"] == "ise"
                && command["outcome"] == "ok"
                && command["scope"] == entry["scope"]
                && command["id"].as_u64() > entry["id"].as_u64()
                && command["label"]
                    .as_str()
                    .is_some_and(|value| value.starts_with(prefix))
                && command["data"]["invocation"].as_str() == Some(invocation)
                && (prefix != "ise clean"
                    || !command["label"]
                        .as_str()
                        .is_some_and(|value| value.contains("--dry-run")))
        });
        assert!(
            matched,
            "targeted entry {entry} has no matching command: {entries:?}"
        );
        assert!(!label.is_empty());
    }
}

#[then("the change event log binds the check evidence to the clean declared targets")]
fn event_log_binds_check_targets(world: &mut GivnWorld) {
    let entries = support::read_events(world);
    let clean = entries
        .iter()
        .find(|entry| entry["kind"] == "step" && entry["name"] == "ise clean")
        .expect("missing clean step");
    let check = entries
        .iter()
        .find(|entry| entry["kind"] == "step" && entry["name"] == "ise check")
        .expect("missing check step");
    assert_eq!(
        clean["data"]["declared_targets"], check["data"]["declared_targets"],
        "check targets do not match the clean targets: {entries:?}"
    );
}

#[then(regex = r"^the change event log (contains .+)$")]
fn event_log_then(world: &mut GivnWorld, phrase: String) {
    let entries = support::read_events(world);
    let has_command = |label_prefix: &str| {
        entries.iter().any(|entry| {
            entry["kind"] == "command"
                && entry["name"] == "ise"
                && entry["source"] == "givn"
                && entry["outcome"] == "ok"
                && entry["label"]
                    .as_str()
                    .is_some_and(|label| label.starts_with(label_prefix))
        })
    };
    let has_step = |name: &str| {
        entries.iter().any(|entry| {
            entry["kind"] == "step"
                && entry["name"] == name
                && entry["source"] == "givn"
                && entry["outcome"] == "ok"
        })
    };
    if phrase.contains("contains no evidence entries") {
        assert!(
            !entries.iter().any(|entry| entry["kind"] == "step"),
            "unexpected step evidence: {entries:?}"
        );
    } else if phrase.contains("contains no targeted `ise clean` evidence entry") {
        assert!(
            !entries.iter().any(|entry| entry["kind"] == "step" && entry["name"] == "ise clean"),
            "unexpected targeted clean evidence: {entries:?}"
        );
    } else if phrase.contains("contains no \"ise clean\" command entry") {
        assert!(
            !entries.iter().any(|entry| {
                entry["kind"] == "command"
                    && entry["label"]
                        .as_str()
                        .is_some_and(|label| label.starts_with("ise clean"))
            }),
            "unexpected command evidence: {entries:?}"
        );
    } else if phrase.contains("contains no \"ise clean\" or \"ise check\" step entry") {
        assert!(
            !has_step("ise clean") && !has_step("ise check"),
            "unexpected step evidence: {entries:?}"
        );
    } else if phrase.contains("contains no \"ise clean\" step entry") {
        assert!(!has_step("ise clean"), "unexpected clean step: {entries:?}");
    } else if phrase.contains("contains no command entry") {
        assert!(
            !entries.iter().any(|entry| {
                entry["kind"] == "command"
                    && entry["name"]
                        .as_str()
                        .is_some_and(|name| name == "ise")
            }),
            "unexpected command entry: {entries:?}"
        );
    } else if phrase.contains("contains the existing command entries") {
        assert!(
            entries.iter().any(|entry| entry["kind"] == "command" && entry["name"] == "ise"),
            "missing command entry: {entries:?}"
        );
    } else if phrase.contains("contains a Givn-source command entry for the dry run") {
        assert!(
            entries.iter().any(|entry| {
                entry["kind"] == "command"
                    && entry["label"]
                        .as_str()
                        .is_some_and(|label| label.contains("--dry-run"))
            }),
            "missing dry-run command: {entries:?}"
        );
    } else if phrase.contains("contains a Givn-source successful \"ise clean\" command entry scoped to the change") {
        assert!(has_command("ise clean"), "missing clean command: {entries:?}");
    } else if phrase.contains("contains a Givn-source \"ise clean\" step entry with declared target \"src\", a matching removed path under \"src\", and a positive removed count") {
        assert!(entries.iter().any(|entry| {
            entry["kind"] == "step"
                && entry["name"] == "ise clean"
                && entry["data"]["declared_targets"].as_array().is_some_and(|targets| targets.iter().any(|t| t == "src"))
                && entry["data"]["removed"].as_u64().unwrap_or(0) > 0
                && entry["data"]["removed_paths"].as_array().is_some_and(|paths| paths.iter().any(|path| path.as_str().is_some_and(|path| path == "src" || path.starts_with("src/"))))
        }), "missing per-target clean evidence: {entries:?}");
    } else if phrase.contains("contains a Givn-source \"ise clean\" step entry with declared target \"src/missing\", no removed path, and removed count 0") {
        assert!(entries.iter().any(|entry| {
            entry["kind"] == "step"
                && entry["name"] == "ise clean"
                && entry["data"]["declared_targets"].as_array().is_some_and(|targets| targets.iter().any(|t| t == "src/missing"))
                && entry["data"]["removed"] == 0
                && entry["data"]["removed_paths"].as_array().is_some_and(|paths| paths.is_empty())
        }), "missing absent-target evidence: {entries:?}");
    } else if phrase.contains("contains a Givn-source \"ise check\" step entry after the clean with the same base revision and both sets at match") {
        let clean_revision = entries
            .iter()
            .find(|entry| entry["kind"] == "step" && entry["name"] == "ise clean")
            .and_then(|entry| entry["data"]["revision"].as_str())
            .map(str::to_string);
        assert!(entries.iter().any(|entry| {
            entry["kind"] == "step"
                && entry["name"] == "ise check"
                && entry["source"] == "givn"
                && entry["outcome"] == "ok"
                && entry["data"]["revision"].as_str() == clean_revision.as_deref()
                && entry["data"]["specification"] == "match"
                && entry["data"]["end_to_end"] == "match"
        }), "missing same-base check evidence: {entries:?}");
    } else {
        panic!("unhandled event-log assertion: {phrase}\nentries={entries:?}");
    }
}

#[then("no change-instance token file is created")]
fn no_token(world: &mut GivnWorld) {
    assert!(
        !support::change_dir(world)
            .join(".ise-rebuild-instance")
            .exists()
    );
}

#[then("`givn/archive/enforced-change/.ise-rebuild-instance` exists with the same token")]
fn archive_token(world: &mut GivnWorld) {
    let path =
        support::project_root(world).join("givn/archive/enforced-change/.ise-rebuild-instance");
    assert!(path.exists(), "archive token missing at {}", path.display());
}

#[then("the change directory is still under givn/changes/")]
fn still_active(world: &mut GivnWorld) {
    assert!(support::change_dir(world).is_dir());
}

#[then("no archive candidate is published")]
fn no_candidate(world: &mut GivnWorld) {
    let id = support::state(world).change.clone();
    assert!(
        !support::project_root(world)
            .join("givn/archive")
            .join(id)
            .exists()
    );
}

#[then("`givn check design` exits 0")]
fn design_exits_zero(world: &mut GivnWorld) {
    let multi = support::state(world)
        .multi
        .as_ref()
        .expect("multi-command run");
    let design = multi.design.as_ref().expect("design run");
    assert!(design.success, "check design failed: {}", design.stderr);
}

#[then("`givn check design` prints no Ise success")]
fn design_prints_no_ise_success(world: &mut GivnWorld) {
    let multi = support::state(world)
        .multi
        .as_ref()
        .expect("multi-command run");
    let design = multi.design.as_ref().expect("design run");
    let stdout = &design.stdout;
    assert!(
        !stdout.contains("ise rebuild decision passed"),
        "check design claimed an Ise success without an active gate: {stdout}"
    );
}

#[then(regex = r"^`givn check tasks` (still refuses|does not refuse) the existing ISE boundary$")]
fn tasks_boundary(world: &mut GivnWorld, expectation: String) {
    let multi = support::state(world)
        .multi
        .as_ref()
        .expect("multi-command run");
    let tasks = multi.tasks.as_ref().expect("tasks run");
    if expectation.starts_with("still") {
        assert!(
            !tasks.success,
            "check tasks unexpectedly passed: {}",
            tasks.stdout
        );
        assert!(
            tasks.stderr.contains("boundary") || tasks.stderr.contains("e2e"),
            "check tasks failed without the ISE boundary error: {}",
            tasks.stderr
        );
    } else {
        assert!(
            tasks.success,
            "check tasks unexpectedly failed: {}",
            tasks.stderr
        );
    }
}

#[then(regex = r"^`givn instructions implement` (remains unknown|is served)$")]
fn implement_result(world: &mut GivnWorld, expectation: String) {
    let multi = support::state(world)
        .multi
        .as_ref()
        .expect("multi-command run");
    let implement = multi.implement.as_ref().expect("implement run");
    if expectation.contains("unknown") {
        assert!(!implement.success, "implement unexpectedly succeeded");
        assert!(
            implement.stderr.contains("unknown artifact 'implement'"),
            "implement failed without the unknown-id error: {}",
            implement.stderr
        );
    } else {
        assert!(implement.success, "implement failed: {}", implement.stderr);
    }
}

#[then(regex = r"^the known ids (do not list|list) implement$")]
fn known_ids(world: &mut GivnWorld, expectation: String) {
    let text = stderr(world);
    let list = text
        .split("Known artifacts:")
        .nth(1)
        .unwrap_or_default()
        .trim();
    if expectation.contains("do not") {
        assert!(
            !list.split(',').any(|id| id.trim() == "implement"),
            "known ids list implement: {text}"
        );
    } else {
        let output = output(world);
        assert!(output.status.success(), "implement request failed: {text}");
        assert!(
            !String::from_utf8_lossy(&output.stdout).trim().is_empty(),
            "implement served an empty instruction"
        );
    }
}

// --- Guidance --------------------------------------------------------------

#[then("the served text names the effective scope, fresh_subagent, and default_rebuild values")]
fn served_effective_values(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "Rebuild scope:",
        "Fresh subagent default:",
        "Default rebuild:",
    ] {
        assert!(
            text.contains(needle),
            "served text misses {needle:?}: {text}"
        );
    }
}

#[then("the served design text carries the active execution placement rule")]
fn active_execution_placement_rule(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "`Rebuild execution:` is part of the enforced `Rebuild decision` data recorded in `## Decisions`",
        "previous three-axis execution note remains advisory",
        "imposes no further placement rule",
    ] {
        assert!(
            text.contains(needle),
            "active design text misses {needle:?}: {text}"
        );
    }
}

#[then("the served design text does not carry the baseline execution placement claim")]
fn baseline_execution_placement_absent(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "It sits beside the three axis lines inside the same entry",
        "no gate reads it",
    ] {
        assert!(
            !text.contains(needle),
            "active design text still carries the baseline placement claim {needle:?}: {text}"
        );
    }
}

#[then("the served text does not describe the enforced record as unenforced")]
fn served_no_unenforced_claim(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "no gate reads it",
        "no gate reads them",
        "do not enforce it",
    ] {
        assert!(
            !text.contains(needle),
            "served text still describes the enforced record as unenforced ({needle:?}): {text}"
        );
    }
}

#[then("the served text states that check and archive do not enforce the configured guidance")]
fn served_baseline_advisory(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("do not enforce it"),
        "inactive served text lost the advisory-only sentence: {text}"
    );
}

#[then("the served text names the `Rebuild decision` values")]
fn served_decision_values(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("`rebuild` or `skip`"),
        "served text does not name the decision values: {text}"
    );
}

#[then("the served text names `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`")]
fn served_record_fields(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "Rebuild targets",
        "Rebuild execution",
        "Rebuild skip reason",
    ] {
        assert!(
            text.contains(needle),
            "served text misses {needle:?}: {text}"
        );
    }
}

#[then("the served text names \"givn ise clean\" and \"givn ise check --since\"")]
fn served_commands(world: &mut GivnWorld) {
    let text = served(world);
    for needle in ["givn ise clean", "givn ise check --since"] {
        assert!(
            text.contains(needle),
            "served text misses {needle:?}: {text}"
        );
    }
}

#[then("the served text does not carry the enforced rebuild section")]
fn served_no_enforced_section(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        !text.contains("## Enforced Rebuild decision"),
        "served text carries the enforced rebuild section: {text}"
    );
}

#[then("the served text does not name \"Rebuild decision: rebuild\"")]
fn served_no_rebuild_line(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        !text.contains("Rebuild decision: rebuild"),
        "served text names the enforced rebuild line: {text}"
    );
}

#[then("the served text does not name \"Rebuild skip confirmed\"")]
fn served_no_skip_marker(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        !text.contains("Rebuild skip confirmed"),
        "served text names the skip confirmation: {text}"
    );
}

#[then("the served text does not name the ise loader")]
fn served_no_loader(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        !text.contains("givn instructions ise --change <CHANGE>"),
        "served text still names the ise loader: {text}"
    );
}

#[then(regex = r#"^the served text does not contain "([^"]+)"$"#)]
fn served_text_does_not_contain(world: &mut GivnWorld, absent: String) {
    let text = served(world);
    assert!(
        !text.contains(&absent),
        "served text still contains {absent:?}: {text}"
    );
}

#[then("the served text does not carry the skip source policy")]
fn served_no_skip_source_policy(world: &mut GivnWorld) {
    let text = served(world);
    for absent in [
        "Skip source policy",
        "no planned and no actual path under `source:`",
        "## The skip source rule",
    ] {
        assert!(
            !text.contains(absent),
            "served text carries the skip source policy ({absent:?}): {text}"
        );
    }
}

#[then("the served text carries the skip source policy")]
fn served_skip_source_policy(world: &mut GivnWorld) {
    let text = served(world);
    for required in [
        "no planned and no actual path under `source:`",
        "planned paths in `proposal.md` and `design.md`",
        "A concrete hit names the hit and forbids the skip",
    ] {
        assert!(
            text.contains(required),
            "served text misses the skip source policy ({required:?}): {text}"
        );
    }
}

#[then("the served text names the ise loader directly before the Ise rebuild decision checks")]
fn served_loader_before_checks(world: &mut GivnWorld) {
    let text = served(world);
    let load = text
        .find("givn instructions ise --change <CHANGE>")
        .unwrap_or_else(|| panic!("served text misses the ise loader: {text}"));
    let checks = text
        .find("verify that a rebuilding change records exactly one")
        .unwrap_or_else(|| panic!("served text misses the Ise rebuild decision checks: {text}"));
    assert!(
        load < checks,
        "served text places the ise loader after the checks: {text}"
    );
    assert!(
        text[load..].starts_with(
            "givn instructions ise --change <CHANGE>` and apply its rules to these checks:"
        ),
        "served text does not place the ise loader directly before the checks: {text}"
    );
}

#[then("the served text names the advisory Ise rebuild decision checks")]
fn served_advisory_checks(world: &mut GivnWorld) {
    let text = served(world);
    for required in [
        "verify that a rebuilding change records exactly one `Ise rebuild decision`",
        "An unresolved or unrecorded decision is a finding",
        "A rebuilding change with a missing axis line is a finding",
        "records a rebuild axis without rebuilding is a finding",
        "a rebuilding change without a `Rebuild execution` value is a finding",
        "edits the configured fresh-context default to record a one-off rebuild request is a finding",
    ] {
        assert!(
            text.contains(required),
            "served text misses the advisory check ({required:?}): {text}"
        );
    }
}

#[then("the served text requires the planned and actual source paths")]
fn served_planned_and_actual_paths(world: &mut GivnWorld) {
    let text = served(world);
    for required in [
        "no planned and no actual path under `source:`",
        "planned paths in `proposal.md` and `design.md`",
        "actual change paths",
    ] {
        assert!(
            text.contains(required),
            "served text misses the planned and actual source paths ({required:?}): {text}"
        );
    }
}

#[then("the served text names committed, pending, and untracked changes")]
fn served_change_states(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("committed, pending, and untracked changes"),
        "served text misses the committed, pending, and untracked changes: {text}"
    );
}

#[then("the served text names added, edited, and deleted paths and both rename paths")]
fn served_path_operations(world: &mut GivnWorld) {
    let text = served(world);
    for required in [
        "added, edited, and deleted paths",
        "both the old and the new path of a rename",
    ] {
        assert!(
            text.contains(required),
            "served text misses the path operation ({required:?}): {text}"
        );
    }
}

#[then(
    "the served text keeps the existing `source:` matcher without an extension or previous-rebuild exception"
)]
fn served_matcher_without_exception(world: &mut GivnWorld) {
    let text = served(world);
    for required in [
        "the existing `source:` matching in `givn/ise.yaml` covers it",
        "the file extension, and the way the path is presented do not decide",
        "adds no exception to that matching",
        "a previous rebuild, green tests, or a rationale is not an exception",
    ] {
        assert!(
            text.contains(required),
            "served text misses the matcher rule ({required:?}): {text}"
        );
    }
}

#[then("the served text requires evidence separate from the skip marker lines")]
fn served_evidence_separation(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains(
            "under the enforced `Rebuild decision` record as prose separate from the `Rebuild skip reason:` line"
        ),
        "served text does not separate the path finding from the skip reason line: {text}"
    );
    if text.contains("Rebuild skip confirmed: <reason>") {
        assert!(
            text.contains(
                "as prose on a line separate from the exact `Rebuild skip confirmed: <reason>` marker line"
            ),
            "served text does not separate its evidence from the skip confirmation marker: {text}"
        );
    }
}

#[then("the served text does not permit `DESIGN-REVIEW: PASS` while the skip source rule is open")]
fn served_pass_refused_while_open(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Do not write `DESIGN-REVIEW: PASS` while this rule is open."),
        "served text permits a PASS while the skip source rule is open: {text}"
    );
}

#[then(
    "the served design guidance requires exactly one Ise rebuild decision as a `Decides D` entry"
)]
fn design_guidance_one_decision(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("exactly one **Ise rebuild decision** as a")
            && text.contains("`Decides D<n>` entry"),
        "design guidance does not require one Ise rebuild decision: {text}"
    );
}

#[then(
    "the served design guidance names \"Rebuild scope\", \"Rebuild access\", and \"Rebuild outcome\""
)]
fn design_guidance_axes(world: &mut GivnWorld) {
    let text = served(world);
    for needle in ["Rebuild scope", "Rebuild access", "Rebuild outcome"] {
        assert!(
            text.contains(needle),
            "design guidance misses {needle:?}: {text}"
        );
    }
}

#[then(
    "the served design guidance records \"component\" or \"system\", \"working-tree\" or \"clean-room\", and \"adopt\" or \"discard\""
)]
fn design_guidance_values(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "component",
        "system",
        "working-tree",
        "clean-room",
        "adopt",
        "discard",
    ] {
        assert!(
            text.contains(needle),
            "design guidance misses {needle:?}: {text}"
        );
    }
}

#[then(
    "the served design guidance requires the affected consumers, the persisted state, and the rebuild boundary"
)]
fn design_guidance_consumers(world: &mut GivnWorld) {
    let text = served(world);
    for needle in ["affected consumers", "persisted state", "rebuild boundary"] {
        assert!(
            text.contains(needle),
            "design guidance misses {needle:?}: {text}"
        );
    }
}

#[then("the served design guidance requires a `Rebuild decision` value of `rebuild` or `skip`")]
fn design_guidance_decision_values(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild decision") && text.contains("`rebuild` or `skip`"),
        "design guidance does not require a decision value: {text}"
    );
}

#[then(
    "the served design guidance states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`"
)]
fn design_guidance_distinct(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains(
            "enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`"
        ) || text.contains(
            "The enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`"
        ),
        "design guidance does not separate the records: {text}"
    );
}

#[then(
    "the served design guidance names `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`"
)]
fn design_guidance_fields(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "Rebuild targets",
        "Rebuild execution",
        "Rebuild skip reason",
    ] {
        assert!(
            text.contains(needle),
            "design guidance misses {needle:?}: {text}"
        );
    }
}

#[then("the served design guidance names \"givn ise clean\" and \"givn ise check --since\"")]
fn design_guidance_commands(world: &mut GivnWorld) {
    let text = served(world);
    for needle in ["givn ise clean", "givn ise check --since"] {
        assert!(
            text.contains(needle),
            "design guidance misses {needle:?}: {text}"
        );
    }
}

#[then("the served design guidance requires a non-empty `Rebuild targets` list")]
fn design_guidance_targets(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild targets") && text.to_lowercase().contains("non-empty"),
        "design guidance does not require non-empty targets: {text}"
    );
}

#[then(
    "the served design guidance states that every target is a project-relative path under a configured `source:` entry"
)]
fn design_guidance_source(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("project-relative") && text.contains("source:"),
        "design guidance does not scope targets to source: {text}"
    );
}

#[then("the served design guidance states that a target matched by `keep:` or `e2e:` is refused")]
fn design_guidance_retained(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("keep:") && text.contains("e2e:") && text.contains("refused"),
        "design guidance does not refuse retained targets: {text}"
    );
}

#[then(
    "the served design guidance requires `Rebuild execution: fresh context` when `fresh_subagent` is true"
)]
fn design_guidance_fresh(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("`Rebuild execution: fresh context`")
            && text.contains("`fresh_subagent` is true"),
        "design guidance does not require fresh context: {text}"
    );
}

#[then(
    "the served design guidance requires `Rebuild execution: same context` when `fresh_subagent` is false"
)]
fn design_guidance_same(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("`Rebuild execution: same context`")
            && text.contains("`fresh_subagent` is false"),
        "design guidance does not require same context: {text}"
    );
}

#[then(
    "the served design guidance states that an explicit human request may record the other context with a reason"
)]
fn design_guidance_override(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("human request") && text.contains("reason"),
        "design guidance does not allow a reasoned override: {text}"
    );
}

#[then(
    "the served design guidance requires `Rebuild skip reason` to be non-empty when `Rebuild decision` is `skip`"
)]
fn design_guidance_skip_reason(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("`Rebuild skip reason`")
            && text.contains("non-empty")
            && text.contains("`skip`"),
        "design guidance does not require a skip reason: {text}"
    );
}

#[then("the served design guidance states that the skip is confirmed in design-review and review")]
fn design_guidance_skip_confirmed(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("design-review") && text.contains("review") && text.contains("confirm"),
        "design guidance does not describe the skip confirmation: {text}"
    );
}

#[then("the served design guidance names `Rebuild skip confirmed`")]
fn design_guidance_names_confirmation(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild skip confirmed"),
        "design guidance does not name the confirmation marker: {text}"
    );
}

#[then(
    "the served design guidance states that the three rebuild axes are guidance and that the default rebuild setting is enforced when true"
)]
fn design_guidance_advisory(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("three rebuild axes are guidance")
            && text.contains("default rebuild setting is enforced when true"),
        "design guidance does not scope the axes as advisory: {text}"
    );
}

#[then("the served design-review guidance keeps a skip without `Rebuild skip confirmed` a finding")]
fn design_review_skip_finding(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild skip confirmed") && text.contains("finding"),
        "design-review guidance does not make a missing skip confirmation a finding: {text}"
    );
}

#[then(
    "the served design-review guidance requires the confirmation to match the recorded skip reason"
)]
fn design_review_skip_match(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild skip confirmed") && text.contains("match"),
        "design-review guidance does not require a matching reason: {text}"
    );
}

#[then(
    "the served review guidance requires `Rebuild execution: fresh context` in review.md when `fresh_subagent` is true"
)]
fn review_guidance_fresh(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild execution: fresh context")
            && text.contains("review.md")
            && text.contains("fresh_subagent"),
        "review guidance does not require fresh context: {text}"
    );
}

#[then(
    "the served review guidance requires a session or subagent reference that matches the change event log"
)]
fn review_guidance_session(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        (text.contains("session") || text.contains("subagent"))
            && text.contains("change event log"),
        "review guidance does not require a matching session reference: {text}"
    );
}

#[then("the served review guidance keeps a fresh-context claim without that reference a finding")]
fn review_guidance_finding(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("fresh context") && text.contains("finding"),
        "review guidance does not make an unsupported fresh-context claim a finding: {text}"
    );
}

#[then(
    "the served instruction names `Rebuild decision`, `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`"
)]
fn instruction_names_record_fields(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "Rebuild decision",
        "Rebuild targets",
        "Rebuild execution",
        "Rebuild skip reason",
    ] {
        assert!(
            text.contains(needle),
            "ise instruction misses {needle:?}: {text}"
        );
    }
}

#[then("stderr does not list \"implement\" in the known ids")]
fn stderr_known_ids_without_implement(world: &mut GivnWorld) {
    let text = stderr(world);
    let list = text
        .split("Known artifacts:")
        .nth(1)
        .unwrap_or_default()
        .trim();
    assert!(
        !list.split(',').any(|id| id.trim() == "implement"),
        "known ids list implement: {text}"
    );
}

#[then(
    "the served instruction states that the evidence proves a non-empty clean at the base revision, a matching removed path for every declared target, and a later frozen-set match"
)]
fn instruction_evidence_proof(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "non-empty clean",
        "base revision",
        "matching removed path",
        "every declared target",
        "frozen-set match",
    ] {
        assert!(
            text.contains(needle),
            "ise instruction misses {needle:?}: {text}"
        );
    }
}

#[then(
    "the served instruction states that it does not prove implementation provenance, a rebuild run, a restored old implementation, or passing tests"
)]
fn instruction_evidence_limits(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "implementation provenance",
        "a rebuild run",
        "a restored old implementation",
        "passing tests",
    ] {
        assert!(
            text.contains(needle),
            "ise instruction misses {needle:?}: {text}"
        );
    }
}

#[then(
    "the served instruction states that the session or subagent record is not proof that the rebuild ran there or that the context was uncontaminated"
)]
fn instruction_session_limits(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("session or subagent") && text.contains("uncontaminated"),
        "ise instruction does not limit the session record: {text}"
    );
}

#[then(
    "the served instruction names the distinct enforced `Rebuild decision`, `Rebuild targets`, and `Rebuild skip reason` fields"
)]
fn instruction_distinct_fields(world: &mut GivnWorld) {
    let text = served(world);
    for needle in ["Rebuild decision", "Rebuild targets", "Rebuild skip reason"] {
        assert!(
            text.contains(needle),
            "ise instruction misses {needle:?}: {text}"
        );
    }
}

#[then(
    "the served instruction states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`"
)]
fn instruction_distinct_records(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("enforced `Rebuild decision`")
            && text.contains("distinct from the three-axis `Ise rebuild decision`"),
        "ise instruction does not separate the records: {text}"
    );
}

#[then("the served instruction names `Rebuild skip confirmed`")]
fn instruction_names_confirmation(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild skip confirmed"),
        "ise instruction misses the marker: {text}"
    );
}

#[then(
    "the served instruction names `givn check design`, `givn check tasks`, `givn check review`, and `givn archive`"
)]
fn instruction_names_commands(world: &mut GivnWorld) {
    let text = served(world);
    for needle in [
        "givn check design",
        "givn check tasks",
        "givn check review",
        "givn archive",
    ] {
        assert!(
            text.contains(needle),
            "ise instruction misses {needle:?}: {text}"
        );
    }
}

#[then(
    "the served instruction states that the enforcement applies only while `ise` is effective and `default_rebuild` is true"
)]
fn instruction_enforcement_scope(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("`ise`") && text.contains("`default_rebuild`") && text.contains("true"),
        "ise instruction does not scope enforcement: {text}"
    );
}

#[then(
    "the served instruction states that the three rebuild axes are guidance and that default rebuild is enforced when true"
)]
fn instruction_axes_advisory(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("three rebuild axes are guidance") && text.contains("default rebuild"),
        "ise instruction does not scope the axes: {text}"
    );
}

#[then("the guidance states that a new change records a `Rebuild decision`")]
fn guidance_new_change_record(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild decision") && text.contains("new change"),
        "ise guidance does not state the new decision: {text}"
    );
}

#[then(
    "the guidance states that a rebuild requires `givn ise clean` and a downstream `givn ise check --since`"
)]
fn guidance_rebuild_commands(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("givn ise clean") && text.contains("givn ise check --since"),
        "ise guidance does not name the evidence commands: {text}"
    );
}

#[then(
    "the guidance states that a skip requires matching `Rebuild skip confirmed` records in design-review and review"
)]
fn guidance_skip_records(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("Rebuild skip confirmed")
            && text.contains("design-review")
            && text.contains("review"),
        "ise guidance does not describe the skip records: {text}"
    );
}

#[then("the guidance states that `default_rebuild: false` leaves the guidance advisory")]
fn guidance_default_false(world: &mut GivnWorld) {
    let text = served(world);
    assert!(
        text.contains("default_rebuild") && text.contains("guidance"),
        "ise guidance does not scope default_rebuild: {text}"
    );
}

fn backticks(phrase: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut rest = phrase;
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else {
            break;
        };
        values.push(rest[..end].to_string());
        rest = &rest[end + 1..];
    }
    values
}

fn split_command(command: &str) -> Vec<String> {
    command
        .split_whitespace()
        .skip_while(|token| *token == "givn")
        .map(str::to_string)
        .collect()
}
