//! `@e2e` step definitions for the `rules-policy` capability.
//!
//! The scenario drives the built `givn` binary with `givn skills sync` in a
//! fixture project and asserts the Claude Code settings file the CLI selected.
//! The standalone package links no product or test crate, so the settings
//! assertion mirrors `tests/steps/claude_settings_support.rs` locally.

use std::path::Path;

use super::GivnWorld;
use crate::harness as common;
use cucumber::{given, then};
use serde_json::Value;

/// The Claude Code events the development reporter registers for: the events
/// its binary-side mapper reads, one settings entry each.
const CLAUDE_REPORTER_EVENTS: [&str; 9] = [
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionRequest",
    "Notification",
    "SubagentStart",
    "SubagentStop",
    "Stop",
    "SessionEnd",
];

/// The command the development reporter's per-event registration runs.
const CLAUDE_REPORTER_COMMAND: &str = "${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-timeline.sh";

/// The command the attribution hook registration runs.
const CLAUDE_ATTRIBUTION_COMMAND: &str = "${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-attribution.sh";

fn project_root(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

#[given(regex = r#"^a givn/config.yaml with rules "([^"]+)"$"#)]
fn config_with_rules(world: &mut GivnWorld, value: String) {
    let path = project_root(world).path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let lines: Vec<&str> = content
        .lines()
        .filter(|line| !line.trim_start().starts_with("rules:"))
        .collect();
    let joined = format!("{}\nrules: {value}\n", lines.join("\n"));
    std::fs::write(&path, joined).expect("write givn/config.yaml");
}

#[then("the shared Claude settings file registers the attribution and development reporter hooks")]
fn shared_claude_settings_register_hooks(world: &mut GivnWorld) {
    assert_claude_settings_hooks(&project_root(world).root(), ".claude/settings.json");
}

/// Assert one Claude Code settings file (`root.join(relative)`) exists, parses
/// as a JSON object, registers the attribution hook on `PreToolUse` with the
/// `Bash` matcher, and registers the development reporter command for exactly
/// its nine events.
fn assert_claude_settings_hooks(root: &Path, relative: &str) {
    let path = root.join(relative);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read the Claude settings {}: {error}", path.display()));
    assert!(
        !content.trim().is_empty(),
        "the Claude settings {} are empty",
        path.display()
    );
    let settings: Value = serde_json::from_str(&content)
        .unwrap_or_else(|error| panic!("the Claude settings {relative} are not JSON: {error}"));
    let root_object = settings.as_object().unwrap_or_else(|| {
        panic!("the Claude settings {relative} are not a JSON object: {settings}")
    });
    let hooks = root_object
        .get("hooks")
        .and_then(Value::as_object)
        .unwrap_or_else(|| {
            panic!("the Claude settings {relative} carry no hooks object: {settings}")
        });
    let attribution = hooks
        .get("PreToolUse")
        .and_then(Value::as_array)
        .unwrap_or_else(|| {
            panic!("the Claude settings {relative} carry no PreToolUse hooks array")
        });
    let has_attribution = attribution.iter().any(|entry| {
        entry.get("matcher").and_then(Value::as_str) == Some("Bash")
            && entry
                .get("hooks")
                .and_then(Value::as_array)
                .is_some_and(|handlers| {
                    handlers.iter().any(|handler| {
                        handler.get("type").and_then(Value::as_str) == Some("command")
                            && handler.get("command").and_then(Value::as_str)
                                == Some(CLAUDE_ATTRIBUTION_COMMAND)
                    })
                })
    });
    assert!(
        has_attribution,
        "the Claude settings {relative} do not register the attribution hook on PreToolUse/Bash: {settings}"
    );

    let mut registered = Vec::new();
    for (event, entries) in hooks {
        let entries = entries.as_array().unwrap_or_else(|| {
            panic!("the Claude `{event}` hooks in {relative} are not an array: {entries}")
        });
        for entry in entries {
            let handlers = entry
                .get("hooks")
                .and_then(Value::as_array)
                .unwrap_or_else(|| {
                    panic!("a Claude `{event}` entry in {relative} carries no handlers: {entry}")
                });
            for handler in handlers {
                if handler.get("command").and_then(Value::as_str) == Some(CLAUDE_REPORTER_COMMAND) {
                    assert_eq!(
                        handler.get("type").and_then(Value::as_str),
                        Some("command"),
                        "the reporter's `{event}` registration in {relative} is not a command hook: {entry}"
                    );
                    registered.push(event.clone());
                }
            }
        }
    }
    registered.sort();
    registered.dedup();
    let mut expected: Vec<String> = CLAUDE_REPORTER_EVENTS
        .iter()
        .map(|event| (*event).to_string())
        .collect();
    expected.sort();
    assert_eq!(
        registered, expected,
        "the Claude settings {relative} do not register the reporter for exactly its events"
    );
}
