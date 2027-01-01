//! Shared assertions for the Claude Code settings file Givn merges its hook
//! registrations into. Not a Gherkin step file: the capability steps in
//! `local_only_rules_steps.rs` and the development-reporter steps in
//! `agent_activity_reporting_steps.rs` assert the same settings shape.

use serde_json::Value;
use std::path::Path;

/// The Claude Code events the development reporter registers for: the events
/// its binary-side mapper reads, one settings entry each.
pub(crate) const CLAUDE_REPORTER_EVENTS: [&str; 9] = [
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
pub(crate) const CLAUDE_REPORTER_COMMAND: &str =
    "${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-timeline.sh";

/// The command the attribution hook registration runs.
pub(crate) const CLAUDE_ATTRIBUTION_COMMAND: &str =
    "${CLAUDE_PROJECT_DIR}/.claude/hooks/givn-attribution.sh";

/// Assert one Claude Code settings file (`root.join(relative)`) exists, parses
/// as a JSON object, registers the attribution hook on `PreToolUse` with the
/// `Bash` matcher, and registers the development reporter command for exactly
/// its nine events.
pub(crate) fn assert_claude_settings_hooks(root: &Path, relative: &str) {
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
