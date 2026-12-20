//! Fixtures for the enforced default-rebuild gate.
//!
//! The scenarios in this change drive the real CLI. This module builds the
//! project, change, Ise configuration, lock, design, review records, and
//! development-record entries; it never imports the enforcement module.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use crate::steps::{GivnWorld, workflow_enforcement_steps};

pub(crate) const CHANGE: &str = "enforced-change";

#[derive(Debug, Clone)]
pub(crate) struct Outcome {
    pub(crate) success: bool,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Multi {
    pub(crate) design: Option<Outcome>,
    pub(crate) tasks: Option<Outcome>,
    pub(crate) implement: Option<Outcome>,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(crate) change: String,
    pub(crate) token: Option<String>,
    pub(crate) next_event_id: u64,
    pub(crate) base_revision: Option<String>,
    pub(crate) multi: Option<Multi>,
    pub(crate) last_clean_targets: Vec<String>,
}

pub(crate) fn state(world: &GivnWorld) -> &State {
    world
        .default_rebuild
        .as_ref()
        .expect("a default-rebuild fixture is required first")
}

pub(crate) fn change_dir(world: &GivnWorld) -> PathBuf {
    project_root(world)
        .join("givn/changes")
        .join(&state(world).change)
}

pub(crate) fn project_root(world: &GivnWorld) -> PathBuf {
    world.env.as_ref().expect("a fixture project").path("")
}

pub(crate) fn ensure(world: &mut GivnWorld, phrase: &str) {
    if world.default_rebuild.is_some() {
        return;
    }
    workflow_enforcement_steps::scaffold_init_root_change(world, CHANGE);
    workflow_enforcement_steps::set_verify_true(world);
    workflow_enforcement_steps::disable_outline_addon(world);

    let project_ise = !(phrase.contains("ise disabled")
        || phrase.contains("ise off")
        || phrase.contains("ise-off"));
    let lock = parse_lock(phrase).unwrap_or(project_ise);
    write_project_config(
        world,
        project_ise,
        phrase.contains("recording off") || phrase.contains("record mode is off"),
    );
    if phrase.contains("no lock") || phrase.contains("records absent") {
        let path = project_root(world)
            .join("givn/changes")
            .join(CHANGE)
            .join("config-lock.yaml");
        let _ = fs::remove_file(path);
    } else {
        write_lock(world, CHANGE, lock);
    }
    let default_rebuild = if phrase.contains("carrying old clean and check evidence")
        || phrase.contains("active opt-in")
    {
        Some(true)
    } else {
        parse_default_rebuild(phrase)
    };
    write_ise_config(world, phrase, project_ise, default_rebuild);
    if phrase.contains("e2e path overlaps its source") {
        let env = world.env.as_ref().unwrap();
        for path in ["src/one.py", "tests/e2e/run.py"] {
            let full = env.path(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(full, "fixture\n").unwrap();
        }
        let _ = common::git(env, &["add", "-A"]);
        let _ = common::git(env, &["commit", "-m", "fixture boundary files"]);
    }
    write_design(world, CHANGE, phrase);
    let change_root = project_root(world).join("givn/changes").join(CHANGE);
    fs::write(change_root.join(".givn-skip"), "specs\n").unwrap();
    let proposal_path = change_root.join("proposal.md");
    let mut proposal = fs::read_to_string(&proposal_path).unwrap_or_default();
    if !proposal.ends_with('\n') && !proposal.is_empty() {
        proposal.push('\n');
    }
    proposal.push_str("\nBehavior change: none\n");
    fs::write(&proposal_path, proposal).unwrap();
    fs::write(
        project_root(world)
            .join("givn/changes")
            .join(CHANGE)
            .join("design-review.md"),
        "",
    )
    .unwrap();
    fs::write(
        project_root(world)
            .join("givn/changes")
            .join(CHANGE)
            .join("review.md"),
        "",
    )
    .unwrap();
    if phrase.contains("archived change") {
        write_archived_old_instance(world);
    }
    let archived_old = phrase.contains("carrying old clean and check evidence");
    let token = state_token(phrase);
    if let Some(token) = &token {
        let dir = project_root(world).join("givn/changes").join(CHANGE);
        fs::write(dir.join(".ise-rebuild-instance"), format!("{token}\n")).unwrap();
    }
    if phrase.contains("invalid Ise configuration") {
        let env = world.env.as_ref().unwrap();
        let _ = common::git(env, &["add", "-A"]);
        let _ = common::git(env, &["commit", "-m", "fixture invalid config"]);
    }
    let next_event_id = 1;
    world.default_rebuild = Some(State {
        change: CHANGE.to_string(),
        token: if archived_old {
            Some("old".to_string())
        } else {
            token.clone()
        },
        next_event_id,
        base_revision: None,
        multi: None,
        last_clean_targets: Vec::new(),
    });
    if archived_old {
        push_event(
            world,
            "step",
            "ise clean",
            serde_json::json!({"instance": "old", "revision": "base-1", "declared_targets": ["src/parser"], "removed_paths": ["src/parser/one.py"], "removed": 1}),
            "givn",
            "ok",
        );
        push_event(
            world,
            "step",
            "ise check",
            serde_json::json!({"instance": "old", "revision": "base-1", "specification": "match", "end_to_end": "match"}),
            "givn",
            "ok",
        );
        if let Some(state) = world.default_rebuild.as_mut() {
            state.token = token;
        }
    }
}

fn parse_lock(phrase: &str) -> Option<bool> {
    if phrase.contains("no lock") || phrase.contains("records absent") {
        return None;
    }
    if phrase.contains("records ise false")
        || phrase.contains("records ise false")
        || phrase.contains("lock ise false")
        || phrase.contains("lock false")
    {
        return Some(false);
    }
    if phrase.contains("records ise true")
        || phrase.contains("lock ise true")
        || phrase.contains("lock true")
    {
        return Some(true);
    }
    None
}

fn parse_default_rebuild(phrase: &str) -> Option<bool> {
    if phrase.contains("default_rebuild false")
        || phrase.contains("default rebuild false")
        || phrase.contains("omits default_rebuild")
        || phrase.contains("omits the default rebuild setting")
    {
        return Some(false);
    }
    if phrase.contains("default_rebuild true")
        || phrase.contains("default rebuild true")
        || phrase.contains("guidance default_rebuild true")
    {
        return Some(true);
    }
    None
}

fn write_project_config(world: &GivnWorld, ise: bool, recording_off: bool) {
    let path = project_root(world).join("givn/config.yaml");
    let content = fs::read_to_string(&path).unwrap_or_default();
    let replacement = format!("addons:\n  ise: {ise}\n  clean-trunk: false");
    let content = common::replace_top_level_key(&content, "addons", &replacement);
    let content = if recording_off {
        let replacement = "record:\n  mode: off";
        common::replace_top_level_key(&content, "record", replacement)
    } else {
        content
    };
    fs::write(path, content).unwrap();
}

/// Create a second active change and give it a lock with `ise` off. The
/// explicit `--change` serving path selects this change's lock instead of the
/// fixture change's lock.
pub(crate) fn add_second_change_locked_off(world: &mut GivnWorld, change: &str) {
    let env = world.env.as_ref().expect("a fixture project");
    let output = common::run_givn(env, &["new", change]);
    assert!(
        output.status.success(),
        "givn new {change} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    write_lock(world, change, false);
}

fn write_lock(world: &GivnWorld, change: &str, ise: bool) {
    let path = project_root(world)
        .join("givn/changes")
        .join(change)
        .join("config-lock.yaml");
    let addons = [
        ("arc42", true),
        ("communication_policy", true),
        ("coverage", true),
        ("domain_modeling", true),
        ("ise", ise),
        ("outline", true),
        ("readme", true),
    ]
    .iter()
    .map(|(name, value)| format!("  {name}: {value}"))
    .collect::<Vec<_>>()
    .join("\n");
    fs::write(
        path,
        format!("version: 1\naddons:\n{addons}\noverrides: []\n"),
    )
    .unwrap();
}

fn write_ise_config(
    world: &GivnWorld,
    phrase: &str,
    project_ise: bool,
    default_rebuild: Option<bool>,
) {
    let path = project_root(world).join("givn/ise.yaml");
    let mentions_config = phrase.contains("Ise configuration")
        || phrase.contains("default_rebuild")
        || phrase.contains("ise.yaml");
    if phrase.contains("no Ise configuration") || phrase.contains("is missing") {
        let _ = fs::remove_file(path);
        return;
    }
    if !mentions_config && !project_ise {
        let _ = fs::remove_file(path);
        return;
    }
    if phrase.contains("is invalid") || phrase.contains("invalid Ise configuration") {
        fs::write(path, "keep: [\n").unwrap();
        return;
    }
    let empty_source = phrase.contains("no source entries") || phrase.contains("empty source list");
    let source = extract_quoted_after(phrase, "source \"")
        .or_else(|| extract_quoted_after(phrase, "replaces \""))
        .unwrap_or_else(|| "src/**".to_string());
    let e2e = if phrase.contains("e2e path overlaps its source") {
        source.clone()
    } else {
        extract_quoted_after(phrase, "declares \"")
            .or_else(|| extract_quoted_after(phrase, "e2e \""))
            .unwrap_or_else(|| "tests/e2e".to_string())
    };
    let keep = if phrase.contains("retains \"docs/glossary.md\"") {
        "\"givn/specs/**\", \"docs/glossary.md\""
    } else {
        "\"givn/specs/**\""
    };
    let mut guidance = String::new();
    guidance.push_str(&format!(
        "  scope: {}\n",
        extract_quoted_after(phrase, "scope \"").unwrap_or_else(|| "component".to_string())
    ));
    guidance.push_str(&format!(
        "  access: {}\n",
        extract_quoted_after(phrase, "access \"").unwrap_or_else(|| "working-tree".to_string())
    ));
    guidance.push_str(&format!(
        "  outcome: {}\n",
        extract_quoted_after(phrase, "outcome \"").unwrap_or_else(|| "adopt".to_string())
    ));
    guidance.push_str(&format!(
        "  fresh_subagent: {}\n",
        phrase.contains("fresh_subagent true")
    ));
    if let Some(value) = default_rebuild
        && !phrase.contains("omits default_rebuild")
        && !phrase.contains("omits the default rebuild setting")
    {
        guidance.push_str(&format!("  default_rebuild: {value}\n"));
    }
    let source_block = if empty_source {
        "source: []".to_string()
    } else {
        format!("source:\n  - \"{source}\"")
    };
    fs::write(
        path,
        format!("keep:\n  - {keep}\ne2e:\n  - \"{e2e}\"\n{source_block}\nguidance:\n{guidance}"),
    )
    .unwrap();
}

fn write_design(world: &GivnWorld, change: &str, phrase: &str) {
    let path = project_root(world)
        .join("givn/changes")
        .join(change)
        .join("design.md");
    let mut design = String::from("# Design\n\n## Decisions\n\n");
    if phrase.contains("carrying old clean and check evidence") {
        design.push_str("Rebuild decision: rebuild\nRebuild targets: src/parser\nRebuild execution: same context\n");
    } else if phrase.contains("design has no Ise rebuild decision")
        || phrase.contains("design has no enforced Rebuild decision")
    {
        design.push_str("No rebuild decision is recorded.\n");
    } else if phrase.contains("contains only a fenced `Rebuild decision: skip` example") {
        design.push_str("```\nRebuild decision: skip\nRebuild skip reason: example\n```\n<!-- Rebuild decision: rebuild -->\n");
    } else if phrase.contains("records two `Rebuild decision:` lines") {
        design.push_str(
            "Rebuild decision: skip\nRebuild decision: rebuild\nRebuild skip reason: x\n",
        );
    } else if phrase.contains("records `Rebuild decision: maybe`") {
        design.push_str("Rebuild decision: maybe\n");
    } else if phrase
        .contains("records two `Rebuild targets:` lines and two `Rebuild execution:` lines")
    {
        design.push_str("Rebuild decision: rebuild\nRebuild targets: src/parser\nRebuild targets: src/tui\nRebuild execution: same context\nRebuild execution: same context\n");
    } else if phrase.contains("two `Rebuild skip reason:` lines") {
        design.push_str(
            "Rebuild decision: skip\nRebuild skip reason: one\nRebuild skip reason: two\n",
        );
    } else if phrase.contains("records the exact lines `Rebuild decision: skip`") {
        design.push_str("Rebuild decision: skip\nRebuild skip reason: isolated fixture project\n");
    } else if phrase.contains("records `Rebuild decision: skip` and an empty `Rebuild skip reason`")
    {
        design.push_str("Rebuild decision: skip\nRebuild skip reason:\n");
    } else {
        let mut fields: Vec<String> = Vec::new();
        for span in backticks(phrase) {
            if span.starts_with("Rebuild decision:")
                || span.starts_with("Rebuild targets:")
                || span.starts_with("Rebuild execution:")
                || span.starts_with("Rebuild skip reason:")
            {
                fields.push(span);
            }
        }
        if !fields.is_empty() {
            design.push_str(&fields.join("\n"));
            design.push('\n');
        }
    }
    fs::write(path, design).unwrap();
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

fn extract_quoted_after(phrase: &str, marker: &str) -> Option<String> {
    let start = phrase.find(marker)? + marker.len();
    let rest = &phrase[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn write_archived_old_instance(world: &GivnWorld) {
    let dir = project_root(world).join("givn/archive/enforced-change");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("design.md"),
        "# Design\n\n## Decisions\n\nRebuild decision: skip\nRebuild skip reason: old\n",
    )
    .unwrap();
    fs::write(dir.join(".ise-rebuild-instance"), "old\n").unwrap();
}

fn state_token(phrase: &str) -> Option<String> {
    if phrase.contains("instance token \"new\"") {
        Some("new".to_string())
    } else if phrase.contains("instance token \"old\"") {
        Some("old".to_string())
    } else {
        None
    }
}

pub(crate) fn add_event_from_phrase(world: &mut GivnWorld, phrase: &str) {
    let Some(state) = world.default_rebuild.as_ref() else {
        return;
    };
    let token = state
        .token
        .clone()
        .unwrap_or_else(|| "test-token".to_string());
    let clean = || serde_json::json!({"instance": token, "revision": "base-1", "declared_targets": ["src/parser"], "removed_paths": ["src/parser/one.py"], "removed": 1});
    let check = || serde_json::json!({"instance": token, "revision": "base-1", "specification": "match", "end_to_end": "match"});
    if phrase.contains("agent-reported") {
        push_event(world, "step", "ise clean", clean(), "agent", "ok");
        return;
    }
    if phrase.contains("no successful `ise clean`")
        || phrase.contains("no Givn-source successful `ise clean`")
    {
        return;
    }
    if phrase.contains("no successful `ise check --since`")
        || phrase.contains("no Givn-source successful `ise check --since`")
    {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        return;
    }
    if phrase.contains("only a failed `ise check --since`") {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        push_event(
            world,
            "step",
            "ise check",
            serde_json::json!({"instance": token, "revision": "base-1", "specification": "drift", "end_to_end": "match"}),
            "givn",
            "failed",
        );
        return;
    }
    if phrase.contains("only a dry-run `ise clean`") {
        return;
    }
    if phrase.contains("with no removed path matching \"src/missing\"") {
        push_event(
            world,
            "step",
            "ise clean",
            serde_json::json!({"instance": token, "revision": "base-1", "declared_targets": ["src/missing"], "removed_paths": ["src/other.py"], "removed": 1}),
            "givn",
            "ok",
        );
        return;
    }
    if phrase.contains("removed 0") {
        push_event(
            world,
            "step",
            "ise clean",
            serde_json::json!({"instance": token, "revision": "base-1", "declared_targets": ["src/parser"], "removed_paths": [], "removed": 0}),
            "givn",
            "ok",
        );
        return;
    }
    if phrase.contains("later clean B") {
        push_event(
            world,
            "step",
            "ise clean",
            serde_json::json!({"instance": token, "revision": "base-2", "declared_targets": ["src/parser"], "removed_paths": ["src/parser/one.py"], "removed": 1}),
            "givn",
            "ok",
        );
        return;
    }
    if phrase.contains("clean A") {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        push_event(world, "step", "ise check", check(), "givn", "ok");
        return;
    }
    if phrase.contains("whole-system `ise clean`") {
        push_event(
            world,
            "step",
            "ise clean",
            serde_json::json!({"instance": token, "revision": "base-1", "declared_targets": [], "removed_paths": ["src/parser/one.py"], "removed": 1}),
            "givn",
            "ok",
        );
        push_event(world, "step", "ise check", check(), "givn", "ok");
        return;
    }
    if phrase.contains("two-target") || phrase.contains("no removed path matching \"src/tui\"") {
        push_event(
            world,
            "step",
            "ise clean",
            serde_json::json!({"instance": token, "revision": "base-1", "declared_targets": ["src/parser", "src/tui"], "removed_paths": ["src/parser/one.py"], "removed": 1}),
            "givn",
            "ok",
        );
        push_event(world, "step", "ise check", check(), "givn", "ok");
        return;
    }
    if phrase.contains("successful `ise check --since` before the clean") {
        push_event(world, "step", "ise check", check(), "givn", "ok");
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        return;
    }
    if phrase.contains("base-2") {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        push_event(
            world,
            "step",
            "ise check",
            serde_json::json!({"instance": token, "revision": "base-2", "specification": "match", "end_to_end": "match"}),
            "givn",
            "ok",
        );
        return;
    }
    if phrase.contains("name-only session") {
        push_event(
            world,
            "session",
            "session-1",
            serde_json::json!({}),
            "agent",
            "ok",
        );
        return;
    }
    if phrase.contains("under another change") && phrase.contains("session") {
        push_event_scoped(
            world,
            "session",
            "session",
            serde_json::json!({"title": "session-1"}),
            "agent",
            "ok",
            Some("other-change"),
        );
        return;
    }
    if phrase.contains("under another change") && phrase.contains("subagent") {
        push_event_scoped(
            world,
            "subagent",
            "rebuild-parser",
            serde_json::json!({"subagent": "rebuild-parser"}),
            "agent",
            "ok",
            Some("other-change"),
        );
        return;
    }
    if phrase.contains("session") || phrase.contains("subagent") {
        if phrase.contains("subagent") {
            push_event(
                world,
                "subagent",
                "rebuild-parser",
                serde_json::json!({"subagent": "rebuild-parser"}),
                "agent",
                "ok",
            );
        } else {
            push_event(
                world,
                "session",
                "session",
                serde_json::json!({"title": "session-1"}),
                "agent",
                "ok",
            );
        }
        return;
    }
    if phrase.contains("without matching command entries") {
        push_step_only(world, "ise clean", clean(), "givn", "ok");
        push_step_only(world, "ise check", check(), "givn", "ok");
        return;
    }
    if phrase.contains("check with different declared targets") {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        push_check_with_targets(world, &["src/other"]);
        return;
    }
    if phrase.contains("check with empty declared targets") {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        push_check_with_targets(world, &[]);
        return;
    }
    if phrase.contains("truncated command label") {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        push_event(world, "step", "ise check", check(), "givn", "ok");
        return;
    }
    if phrase.contains("successful `ise clean`") || phrase.contains("successful \"ise clean\"") {
        push_event(world, "step", "ise clean", clean(), "givn", "ok");
        return;
    }
    if phrase.contains("successful `ise check --since`") && !phrase.contains("no ") {
        push_event(world, "step", "ise check", check(), "givn", "ok");
    }
}

fn push_check_with_targets(world: &mut GivnWorld, targets: &[&str]) {
    let token = world
        .default_rebuild
        .as_ref()
        .and_then(|state| state.token.clone())
        .unwrap_or_else(|| "test-token".to_string());
    let data = serde_json::json!({
        "instance": token,
        "revision": "base-1",
        "declared_targets": targets,
        "specification": "match",
        "end_to_end": "match",
    });
    push_event(world, "step", "ise check", data, "givn", "ok");
}

fn push_event(
    world: &mut GivnWorld,
    kind: &str,
    name: &str,
    data: serde_json::Value,
    source: &str,
    outcome: &str,
) {
    push_event_scoped(world, kind, name, data, source, outcome, None);
}

fn push_event_scoped(
    world: &mut GivnWorld,
    kind: &str,
    name: &str,
    data: serde_json::Value,
    source: &str,
    outcome: &str,
    scope_change: Option<&str>,
) {
    let (id, change) = {
        let state = world.default_rebuild.as_mut().expect("fixture");
        let id = state.next_event_id;
        state.next_event_id += 1;
        (id, state.change.clone())
    };
    let mut data = data;
    let invocation = format!("inv-{id}");
    if let Some(object) = data.as_object_mut() {
        object.insert(
            "invocation".to_string(),
            serde_json::Value::String(invocation.clone()),
        );
        if name == "ise check" && !object.contains_key("declared_targets") {
            let targets = world
                .default_rebuild
                .as_ref()
                .expect("fixture")
                .last_clean_targets
                .clone();
            object.insert("declared_targets".to_string(), serde_json::json!(targets));
        }
    }
    if name == "ise clean" {
        let targets = data
            .get("declared_targets")
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if let Some(state) = world.default_rebuild.as_mut() {
            state.last_clean_targets = targets;
        }
        let dir = project_root(world).join("givn/changes").join(&change);
        if let Some(instance) = data.get("instance").and_then(|value| value.as_str())
            && !dir.join(".ise-rebuild-instance").exists()
        {
            fs::write(dir.join(".ise-rebuild-instance"), format!("{instance}\n")).unwrap();
        }
    }
    let label = if name == "ise clean" {
        "ise clean src"
    } else if name == "ise check" {
        "ise check --since base-1"
    } else {
        name
    };
    let scope_change = scope_change.unwrap_or(&change);
    let line = serde_json::json!({
        "schema": 1,
        "id": id,
        "at": "2026-12-08T00:00:00.000Z",
        "scope": {"kind": "change", "id": scope_change},
        "source": source,
        "kind": kind,
        "name": name,
        "label": label,
        "outcome": outcome,
        "data": data,
    });
    add_evidence_line(world, line);
    if outcome == "ok" && (name == "ise clean" || name == "ise check") {
        let command_id = {
            let state = world.default_rebuild.as_mut().expect("fixture");
            let id = state.next_event_id;
            state.next_event_id += 1;
            id
        };
        let command = serde_json::json!({
            "schema": 1,
            "id": command_id,
            "at": "2026-12-08T00:00:00.000Z",
            "scope": {"kind": "change", "id": change},
            "source": "givn",
            "kind": "command",
            "name": "ise",
            "label": label,
            "outcome": "ok",
            "data": {"exit_code": 0, "invocation": invocation},
        });
        add_evidence_line(world, command);
    }
}

fn push_step_only(
    world: &mut GivnWorld,
    name: &str,
    data: serde_json::Value,
    source: &str,
    outcome: &str,
) {
    let (id, change) = {
        let state = world.default_rebuild.as_mut().expect("fixture");
        let id = state.next_event_id;
        state.next_event_id += 1;
        (id, state.change.clone())
    };
    let mut data = data;
    if let Some(object) = data.as_object_mut() {
        object.insert(
            "invocation".to_string(),
            serde_json::Value::String(format!("inv-{id}")),
        );
        if name == "ise check" {
            let targets = world
                .default_rebuild
                .as_ref()
                .expect("fixture")
                .last_clean_targets
                .clone();
            object.insert("declared_targets".to_string(), serde_json::json!(targets));
        }
    }
    if name == "ise clean" {
        let targets = data
            .get("declared_targets")
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if let Some(state) = world.default_rebuild.as_mut() {
            state.last_clean_targets = targets;
        }
        let dir = project_root(world).join("givn/changes").join(&change);
        if let Some(instance) = data.get("instance").and_then(|value| value.as_str())
            && !dir.join(".ise-rebuild-instance").exists()
        {
            fs::write(dir.join(".ise-rebuild-instance"), format!("{instance}\n")).unwrap();
        }
    }
    let label = if name == "ise clean" {
        "ise clean src"
    } else {
        "ise check --since base-1"
    };
    add_evidence_line(
        world,
        serde_json::json!({
            "schema": 1,
            "id": id,
            "at": "2026-12-08T00:00:00.000Z",
            "scope": {"kind": "change", "id": change},
            "source": source,
            "kind": "step",
            "name": name,
            "label": label,
            "outcome": outcome,
            "data": data,
        }),
    );
}

pub(crate) fn store_path(world: &GivnWorld) -> PathBuf {
    project_root(world).join("givn/history/events.jsonl")
}

pub(crate) fn add_evidence_line(world: &GivnWorld, line: serde_json::Value) {
    let path = store_path(world);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    use std::io::Write as _;
    writeln!(file, "{line}").unwrap();
}

pub(crate) fn read_events(world: &GivnWorld) -> Vec<serde_json::Value> {
    fs::read_to_string(store_path(world))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

pub(crate) fn run_givn(world: &mut GivnWorld, args: &[&str]) -> Outcome {
    let env = world.env.as_ref().expect("a fixture project");
    let output = common::run_givn(env, args);
    let outcome = Outcome {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    };
    world.last_output = Some(output);
    outcome
}

pub(crate) fn run_clean_then_check(world: &mut GivnWorld, paths: &[&str]) -> Outcome {
    let env = world.env.as_ref().expect("a fixture project");
    let base = current_git_revision(env);
    let mut args = vec!["ise", "clean"];
    args.extend_from_slice(paths);
    let clean = run_givn(world, &args);
    if clean.success {
        if let Some(state) = world.default_rebuild.as_mut() {
            state.base_revision = Some(base.clone());
        }
        let check = run_givn(world, &["ise", "check", "--since", &base]);
        if let Some(state) = world.default_rebuild.as_mut() {
            state.multi = Some(Multi {
                design: Some(check),
                ..Multi::default()
            });
        }
    }
    clean
}

pub(crate) fn current_git_revision(env: &common::TestEnv) -> String {
    String::from_utf8_lossy(&common::git(env, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_string()
}

/// Append a marker before the final sign-off line so `REVIEW: PASS` or
/// `DESIGN-REVIEW: PASS` stays the last line the artifact detector reads.
pub(crate) fn append_before_signoff(path: &Path, text: &str) {
    let content = fs::read_to_string(path).unwrap_or_default();
    for marker in ["REVIEW: PASS", "DESIGN-REVIEW: PASS"] {
        for candidate in [marker.to_string(), format!("**{marker}**")] {
            if let Some(pos) = content.rfind(&candidate)
                && content[pos + candidate.len()..].trim().is_empty()
            {
                let prefix = content[..pos].trim_end();
                let suffix = &content[pos..];
                let mut next = String::new();
                if !prefix.is_empty() {
                    next.push_str(prefix);
                    next.push_str("\n\n");
                }
                next.push_str(text);
                if !next.ends_with('\n') {
                    next.push('\n');
                }
                next.push('\n');
                next.push_str(suffix.trim_start());
                fs::write(path, next).unwrap();
                return;
            }
        }
    }
    append(path, text);
}

pub(crate) fn append(path: &Path, text: &str) {
    let mut content = fs::read_to_string(path).unwrap_or_default();
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(text);
    if !content.ends_with('\n') {
        content.push('\n');
    }
    fs::write(path, content).unwrap();
}
