//! Enforced rebuild-decision gate for the `ise` addon.
//!
//! The new enforcement has its own additional opt-in: the project must have
//! `ise` enabled, the change lock must not record `ise: false`, and the
//! present Ise configuration must resolve `guidance.default_rebuild: true`.
//! A missing, invalid, false, or absent value leaves the new function
//! inactive. A project-wide off dominates the lock for every Ise function;
//! while the project is on, the change lock remains the per-change authority.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

use crate::config::ise::{ISE_CONFIG_PATH, IseConfig};
use crate::config::lock;
use crate::config::manifest::Manifest;
use crate::history::{HistoryEntry, HistoryStore, Scope, store_path};
use crate::ise::IseMatcher;

/// The change-local token that binds evidence to one active change instance.
pub(crate) const INSTANCE_TOKEN_FILE: &str = ".ise-rebuild-instance";

const DECISION_KEY: &str = "Rebuild decision";
const TARGETS_KEY: &str = "Rebuild targets";
const EXECUTION_KEY: &str = "Rebuild execution";
const SKIP_REASON_KEY: &str = "Rebuild skip reason";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RebuildExecution {
    FreshContext,
    SameContext,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RebuildDecision {
    Rebuild {
        targets: Vec<String>,
        execution: RebuildExecution,
    },
    Skip {
        reason: String,
    },
}

/// Whether the new enforcement is active. This is deliberately stricter than
/// `ise_effective_for_change`: a project-wide off stays off even when the
/// change lock says true, and a change lock that says false stays off even
/// when the project enables it.
pub(crate) fn opt_in(project_root: &Path, change_dir: &Path, manifest: &Manifest) -> Result<bool> {
    if !manifest.addons.ise {
        return Ok(false);
    }
    if let Some(lock) = lock::read(change_dir)?
        && !lock.addons.get("ise").copied().unwrap_or(false)
    {
        return Ok(false);
    }
    let Some(config) = lenient_config(project_root) else {
        return Ok(false);
    };
    Ok(config.guidance().default_rebuild())
}

/// Project-level opt-in for a served instruction that has no change context.
/// With no change there is no lock to consult; the project flag and the
/// lenient `default_rebuild` read decide.
pub(crate) fn project_opt_in(project_root: &Path, manifest: &Manifest) -> bool {
    if !manifest.addons.ise {
        return false;
    }
    lenient_config(project_root).is_some_and(|config| config.guidance().default_rebuild())
}

fn lenient_config(project_root: &Path) -> Option<IseConfig> {
    match IseConfig::load(project_root) {
        Ok(Some(config)) => Some(config),
        Ok(None) | Err(_) => None,
    }
}

fn strict_config(project_root: &Path) -> Result<IseConfig> {
    IseConfig::load(project_root)
        .map_err(|error| anyhow::anyhow!("{error}"))?
        .ok_or_else(|| anyhow::anyhow!("'{ISE_CONFIG_PATH}' is missing"))
}

/// Run the active boundary preflight: the configuration must load and the
/// `e2e:` and `source:` entries must be disjoint.
fn strict_boundary(project_root: &Path) -> Result<IseConfig> {
    let config = strict_config(project_root)?;
    let backend = crate::scm::select(project_root)?;
    crate::ise::require_declared_boundary(&backend, &config)?;
    Ok(config)
}

/// Read the design's `Rebuild decision` record. A missing record is
/// `Ok(None)`; malformed or repeated fields are named errors.
pub(crate) fn decision(change_dir: &Path) -> Result<Option<RebuildDecision>> {
    let path = change_dir.join("design.md");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error)
                .map_err(|error| anyhow::anyhow!("read '{}': {error}", path.display()));
        }
    };
    parse_decision(&text)
}

fn parse_decision(text: &str) -> Result<Option<RebuildDecision>> {
    let actual = crate::state::actual_markdown(text);
    let actual = decisions_section(&actual);
    let mut decision: Option<String> = None;
    let mut targets: Option<Vec<String>> = None;
    let mut execution: Option<RebuildExecution> = None;
    let mut skip_reason: Option<String> = None;

    for line in actual.lines() {
        let Some((key, value)) = field_line(line) else {
            continue;
        };
        match key {
            DECISION_KEY => {
                if decision.is_some() {
                    bail!(
                        "ise rebuild decision repeated: design.md records more than one 'Rebuild decision:' line"
                    );
                }
                let value = value.to_ascii_lowercase();
                if value != "rebuild" && value != "skip" {
                    bail!("ise rebuild decision invalid: '{value}' is not 'rebuild' or 'skip'");
                }
                decision = Some(value);
            }
            TARGETS_KEY => {
                if targets.is_some() {
                    bail!(
                        "ise rebuild targets repeated: the 'Rebuild targets:' line appears more than once"
                    );
                }
                let parsed: Vec<String> = value
                    .split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty())
                    .map(str::to_string)
                    .collect();
                targets = Some(parsed);
            }
            EXECUTION_KEY => {
                if execution.is_some() {
                    bail!(
                        "ise rebuild execution repeated: the 'Rebuild execution:' line appears more than once"
                    );
                }
                execution = Some(match value.to_ascii_lowercase().as_str() {
                    "fresh context" => RebuildExecution::FreshContext,
                    "same context" => RebuildExecution::SameContext,
                    other => bail!(
                        "ise rebuild execution invalid: '{other}' is not 'fresh context' or 'same context'"
                    ),
                });
            }
            SKIP_REASON_KEY => {
                if skip_reason.is_some() {
                    bail!(
                        "ise rebuild skip reason repeated: the 'Rebuild skip reason:' line appears more than once"
                    );
                }
                if value.trim().is_empty() {
                    bail!(
                        "ise rebuild skip reason missing: 'Rebuild decision: skip' requires a non-empty 'Rebuild skip reason:'"
                    );
                }
                skip_reason = Some(value.trim().to_string());
            }
            _ => {}
        }
    }

    let Some(decision) = decision else {
        return Ok(None);
    };
    match decision.as_str() {
        "rebuild" => {
            let Some(targets) = targets else {
                bail!(
                    "ise rebuild targets missing: 'Rebuild decision: rebuild' requires a non-empty 'Rebuild targets:' line"
                );
            };
            if targets.is_empty() {
                bail!(
                    "ise rebuild targets missing: 'Rebuild decision: rebuild' requires a non-empty 'Rebuild targets:' line"
                );
            }
            let Some(execution) = execution else {
                bail!(
                    "ise rebuild execution missing: 'Rebuild decision: rebuild' requires 'Rebuild execution: fresh context' or 'Rebuild execution: same context'"
                );
            };
            Ok(Some(RebuildDecision::Rebuild { targets, execution }))
        }
        "skip" => {
            let Some(reason) = skip_reason else {
                bail!(
                    "ise rebuild skip reason missing: 'Rebuild decision: skip' requires a non-empty 'Rebuild skip reason:'"
                );
            };
            Ok(Some(RebuildDecision::Skip { reason }))
        }
        _ => unreachable!(),
    }
}

fn decisions_section(actual: &str) -> &str {
    let Some((_, rest)) = actual.split_once("## Decisions") else {
        return actual;
    };
    rest.split("\n## ").next().unwrap_or(rest)
}

fn field_line(line: &str) -> Option<(&'static str, String)> {
    let line = line.trim();
    let line = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .unwrap_or(line);
    let (key, value) = line.split_once(':')?;
    let key = key.trim_matches(['*', '_', '`', ' ']);
    let key = match key {
        "Rebuild decision" => DECISION_KEY,
        "Rebuild targets" => TARGETS_KEY,
        "Rebuild execution" => EXECUTION_KEY,
        "Rebuild skip reason" => SKIP_REASON_KEY,
        _ => return None,
    };
    Some((key, value.trim_matches(['`', '*', '_', ' ']).to_string()))
}

/// Validate the declaration and target scope. This intentionally does not
/// check whether a target currently exists in the working tree.
///
/// A decision is only meaningful against a declared replaceable boundary, so
/// an empty `source:` is refused here for both `rebuild` and `skip`, before any
/// target path is compared.
fn validate_decision(
    project_root: &Path,
    config: &IseConfig,
    decision: &RebuildDecision,
) -> Result<()> {
    if config.source_roots().is_empty() {
        bail!(
            "Ise: `source` is empty. Declare and maintain the replaceable roots in `{ISE_CONFIG_PATH}` before making a Rebuild decision; an empty or stale `source` is not a skip reason, and `guidance.default_rebuild` is a project setting, not a per-change skip switch."
        );
    }
    let RebuildDecision::Rebuild { targets, .. } = decision else {
        return Ok(());
    };
    let matcher = IseMatcher::new(config);
    for raw in targets {
        let Some(target) = crate::config::ise::normalize_argument_path(project_root, raw) else {
            bail!(
                "ise rebuild target outside project: '{raw}' is not a project-relative path inside the project"
            );
        };
        if matcher.is_retained(&target) {
            let kind = if matcher.is_e2e(&target) {
                "e2e"
            } else {
                "keep"
            };
            bail!("ise rebuild target retained: '{raw}' is part of the Specification ({kind}:)");
        }
        if !matcher.is_replaceable(&target) {
            bail!(
                "ise rebuild target outside source: '{raw}' is outside every configured source: entry ({})",
                matcher.source_roots().join(", ")
            );
        }
    }
    Ok(())
}

/// The design and task preflight: opt-in, strict boundary, one decision, valid
/// targets and execution, or a non-empty skip reason.
pub(crate) fn require_design_gate(
    project_root: &Path,
    change_dir: &Path,
    manifest: &Manifest,
) -> Result<bool> {
    if !opt_in(project_root, change_dir, manifest)? {
        return Ok(false);
    }
    let config = strict_boundary(project_root)?;
    let Some(decision) = decision(change_dir)? else {
        bail!(
            "ise rebuild decision missing: design.md has no 'Rebuild decision: rebuild' or 'Rebuild decision: skip' while the project has ise enabled, the change lock is not false, and guidance.default_rebuild is true"
        );
    };
    validate_decision(project_root, &config, &decision)?;
    Ok(true)
}

/// The review and archive gate: decision plus evidence or reviewed skip.
pub(crate) fn require_review_gate(
    project_root: &Path,
    change_dir: &Path,
    manifest: &Manifest,
) -> Result<()> {
    if !opt_in(project_root, change_dir, manifest)? {
        return Ok(());
    }
    let config = strict_boundary(project_root)?;
    let Some(decision) = decision(change_dir)? else {
        bail!(
            "ise rebuild decision missing: design.md has no 'Rebuild decision: rebuild' or 'Rebuild decision: skip' while the project has ise enabled, the change lock is not false, and guidance.default_rebuild is true"
        );
    };
    validate_decision(project_root, &config, &decision)?;
    match &decision {
        RebuildDecision::Rebuild { targets, execution } => {
            require_fresh_context(project_root, change_dir, execution)?;
            require_evidence(project_root, change_dir, targets)?;
        }
        RebuildDecision::Skip { reason } => {
            require_skip_confirmation(change_dir, reason)?;
        }
    }
    Ok(())
}

fn require_skip_confirmation(change_dir: &Path, reason: &str) -> Result<()> {
    let design_review = read_marker(
        change_dir.join("design-review.md"),
        "Rebuild skip confirmed",
    )?;
    let review = read_marker(change_dir.join("review.md"), "Rebuild skip confirmed")?;
    let expected = normalize_reason(reason);
    for (name, value) in [("design-review.md", design_review), ("review.md", review)] {
        let Some(value) = value else {
            bail!(
                "ise rebuild skip confirmed missing: {name} has no 'Rebuild skip confirmed: <reason>' matching the design's 'Rebuild skip reason:'"
            );
        };
        if normalize_reason(&value) != expected {
            bail!(
                "ise rebuild skip confirmed mismatch: {name}'s 'Rebuild skip confirmed:' does not match the design's 'Rebuild skip reason:'"
            );
        }
    }
    Ok(())
}

fn read_marker(path: PathBuf, marker: &str) -> Result<Option<String>> {
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error)
                .map_err(|error| anyhow::anyhow!("read '{}': {error}", path.display()));
        }
    };
    let actual = crate::state::actual_markdown(&text);
    for line in actual.lines() {
        let line = line
            .trim()
            .trim_start_matches(['-', '*', ' '])
            .trim_matches(['`', '*', '_', ' ']);
        if let Some(value) = line.strip_prefix(&format!("{marker}:")) {
            return Ok(Some(value.trim().to_string()));
        }
    }
    Ok(None)
}

fn normalize_reason(reason: &str) -> String {
    reason
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn require_fresh_context(
    project_root: &Path,
    change_dir: &Path,
    execution: &RebuildExecution,
) -> Result<()> {
    let review = read_execution(change_dir.join("review.md"))?;
    let Some(review_value) = review else {
        bail!(
            "ise rebuild review execution mismatch: review.md does not record 'Rebuild execution:'"
        );
    };
    if review_value != *execution {
        bail!(
            "ise rebuild review execution mismatch: review.md records '{}' but design.md records '{}'",
            execution_name(&review_value),
            execution_name(execution)
        );
    }
    if *execution != RebuildExecution::FreshContext {
        return Ok(());
    }
    let session = read_marker(change_dir.join("review.md"), "Rebuild session")?;
    let subagent = read_marker(change_dir.join("review.md"), "Rebuild subagent")?;
    let Some((kind, value)) = session
        .map(|value| ("session", value))
        .or_else(|| subagent.map(|value| ("subagent", value)))
    else {
        bail!(
            "ise rebuild fresh-context proof missing: review.md claims 'fresh context' without a matching 'Rebuild session:' or 'Rebuild subagent:' record"
        );
    };
    let change_id = change_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let scope = Scope::Change {
        id: change_id.to_string(),
    };
    let entries = read_history(project_root)?;
    let matched = entries.iter().any(|entry| {
        if entry.scope != scope {
            return false;
        }
        if entry.kind != kind {
            return false;
        }
        match kind {
            "session" => {
                entry.session.as_deref() == Some(value.as_str())
                    || entry
                        .data
                        .as_ref()
                        .and_then(|data| data.get("title"))
                        .and_then(|data| data.as_str())
                        == Some(value.as_str())
            }
            "subagent" => {
                entry.name == value
                    || entry
                        .data
                        .as_ref()
                        .and_then(|data| data.get("subagent"))
                        .and_then(|data| data.as_str())
                        == Some(value.as_str())
            }
            _ => false,
        }
    });
    if !matched {
        bail!(
            "ise rebuild fresh-context proof missing: review.md claims 'fresh context' without a matching recorded session or subagent reference"
        );
    }
    Ok(())
}

fn execution_name(value: &RebuildExecution) -> &'static str {
    match value {
        RebuildExecution::FreshContext => "fresh context",
        RebuildExecution::SameContext => "same context",
    }
}

fn read_execution(path: PathBuf) -> Result<Option<RebuildExecution>> {
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error)
                .map_err(|error| anyhow::anyhow!("read '{}': {error}", path.display()));
        }
    };
    let actual = crate::state::actual_markdown(&text);
    for line in actual.lines() {
        let Some((key, value)) = field_line(line) else {
            continue;
        };
        if key == EXECUTION_KEY {
            return Ok(Some(match value.to_ascii_lowercase().as_str() {
                "fresh context" => RebuildExecution::FreshContext,
                "same context" => RebuildExecution::SameContext,
                other => bail!(
                    "ise rebuild execution invalid: '{other}' is not 'fresh context' or 'same context'"
                ),
            }));
        }
    }
    Ok(None)
}

#[derive(Debug, Default, Clone)]
struct CleanData {
    instance: String,
    invocation: String,
    revision: String,
    declared_targets: Vec<String>,
    removed_paths: Vec<String>,
    removed: usize,
}

#[derive(Debug, Default, Clone)]
struct CheckData {
    instance: String,
    invocation: String,
    revision: String,
    declared_targets: Vec<String>,
    specification: bool,
    end_to_end: bool,
}

fn require_evidence(project_root: &Path, change_dir: &Path, targets: &[String]) -> Result<()> {
    if !crate::history::should_record(project_root) {
        bail!(
            "ise rebuild evidence recording disabled: the development record is off; enable recording and rerun the real clean and check"
        );
    }
    let entries = read_history(project_root)?;
    let token = read_instance_token(change_dir)?;
    let change_id = change_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let mut clean: Option<(u64, CleanData)> = None;
    let mut any_instance_clean = false;
    let mut other_instance_clean = false;
    let mut checks: Vec<(u64, CheckData)> = Vec::new();
    let mut commands: Vec<(u64, String, Option<String>)> = Vec::new();
    for entry in &entries {
        if entry.source != "givn"
            || entry.scope
                != (Scope::Change {
                    id: change_id.to_string(),
                })
        {
            continue;
        }
        if entry.kind == "command" && entry.name == "ise" && entry.outcome == "ok" {
            let invocation = entry
                .data
                .as_ref()
                .and_then(|data| data.get("invocation"))
                .and_then(|value| value.as_str())
                .map(str::to_string);
            commands.push((
                entry.id,
                entry.label.clone().unwrap_or_default(),
                invocation,
            ));
            continue;
        }
        if entry.kind != "step" || entry.outcome != "ok" {
            continue;
        }
        match entry.name.as_str() {
            "ise clean" => {
                if let Some(data) = parse_clean(entry) {
                    any_instance_clean = true;
                    if token.as_deref() == Some(data.instance.as_str()) {
                        if clean.as_ref().is_none_or(|(id, _)| entry.id > *id) {
                            clean = Some((entry.id, data));
                        }
                    } else {
                        other_instance_clean = true;
                    }
                }
            }
            "ise check" => {
                if let Some(data) = parse_check(entry)
                    && token.as_deref() == Some(data.instance.as_str())
                {
                    checks.push((entry.id, data));
                }
            }
            _ => {}
        }
    }
    let Some((clean_id, clean)) = clean else {
        if other_instance_clean || (token.is_none() && any_instance_clean) {
            bail!(
                "ise rebuild evidence instance mismatch: the evidence entry belongs to a different change instance"
            );
        }
        bail!(
            "ise rebuild clean evidence missing: no successful Givn 'ise clean' evidence entry for the change instance"
        );
    };
    if !has_command(&commands, clean_id, &clean.invocation, "ise clean", true) {
        bail!(
            "ise rebuild command evidence missing: the targeted clean entry has no matching successful 'ise clean' command entry"
        );
    }
    if clean.removed == 0 || clean.removed_paths.is_empty() {
        bail!(
            "ise rebuild clean evidence insufficient: the latest clean removed no files or does not cover every declared target"
        );
    }
    for target in targets {
        let matched = clean
            .removed_paths
            .iter()
            .any(|path| path == target || path.starts_with(&format!("{target}/")));
        if !matched {
            bail!(
                "ise rebuild target not removed: no removed path matches declared target '{target}'"
            );
        }
    }
    let later: Vec<(u64, CheckData)> = checks
        .into_iter()
        .filter(|(id, _)| *id > clean_id)
        .collect();
    let Some((_, check)) = later
        .iter()
        .filter(|(_, data)| data.revision == clean.revision)
        .max_by_key(|(id, _)| *id)
        .cloned()
    else {
        if let Some((_, mismatched)) = later.iter().max_by_key(|(id, _)| *id) {
            bail!(
                "ise rebuild check evidence mismatch: the check revision '{}' does not match the clean revision '{}'",
                mismatched.revision,
                clean.revision
            );
        }
        bail!(
            "ise rebuild check evidence missing: no successful Givn 'ise check --since' evidence entry after the clean; the latest clean is authoritative"
        );
    };
    if !has_command(
        &commands,
        later
            .iter()
            .filter(|(_, data)| data.revision == clean.revision)
            .max_by_key(|(id, _)| *id)
            .map(|(id, _)| *id)
            .unwrap_or(clean_id),
        &check.invocation,
        "ise check --since",
        false,
    ) {
        bail!(
            "ise rebuild command evidence missing: the targeted check entry has no matching successful 'ise check --since' command entry"
        );
    }
    if check.declared_targets != clean.declared_targets {
        bail!(
            "ise rebuild check evidence targets mismatch: the check declared targets do not match the latest clean"
        );
    }
    if !check.specification || !check.end_to_end {
        bail!(
            "ise rebuild check evidence insufficient: the latest check did not report Specification: match and End-to-end tests: match"
        );
    }
    Ok(())
}

fn parse_clean(entry: &HistoryEntry) -> Option<CleanData> {
    let data = entry.data.as_ref()?;
    Some(CleanData {
        instance: data.get("instance")?.as_str()?.to_string(),
        invocation: data.get("invocation")?.as_str()?.to_string(),
        revision: data.get("revision")?.as_str()?.to_string(),
        declared_targets: data
            .get("declared_targets")?
            .as_array()?
            .iter()
            .filter_map(|value| value.as_str().map(str::to_string))
            .collect(),
        removed_paths: data
            .get("removed_paths")?
            .as_array()?
            .iter()
            .filter_map(|value| value.as_str().map(str::to_string))
            .collect(),
        removed: data.get("removed")?.as_u64()? as usize,
    })
}

fn parse_check(entry: &HistoryEntry) -> Option<CheckData> {
    let data = entry.data.as_ref()?;
    Some(CheckData {
        instance: data.get("instance")?.as_str()?.to_string(),
        invocation: data.get("invocation")?.as_str()?.to_string(),
        revision: data.get("revision")?.as_str()?.to_string(),
        declared_targets: data
            .get("declared_targets")?
            .as_array()?
            .iter()
            .filter_map(|value| value.as_str().map(str::to_string))
            .collect(),
        specification: data.get("specification")?.as_str()? == "match",
        end_to_end: data.get("end_to_end")?.as_str()? == "match",
    })
}

fn has_command(
    commands: &[(u64, String, Option<String>)],
    step_id: u64,
    invocation: &str,
    label_prefix: &str,
    forbid_dry_run: bool,
) -> bool {
    commands.iter().any(|(id, label, command_invocation)| {
        *id > step_id
            && command_invocation.as_deref() == Some(invocation)
            && label.starts_with(label_prefix)
            && (!forbid_dry_run || !label.contains("--dry-run"))
    })
}

fn read_history(project_root: &Path) -> Result<Vec<HistoryEntry>> {
    HistoryStore::at(store_path(project_root))
        .read()
        .map_err(|error| anyhow::anyhow!("read the development record: {error}"))
}

pub(crate) fn instance_token_path(change_dir: &Path) -> PathBuf {
    change_dir.join(INSTANCE_TOKEN_FILE)
}

pub(crate) fn read_instance_token(change_dir: &Path) -> Result<Option<String>> {
    let path = instance_token_path(change_dir);
    match std::fs::read_to_string(&path) {
        Ok(value) => {
            let value = value.trim().to_string();
            if value.is_empty() {
                Ok(None)
            } else {
                Ok(Some(value))
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            Err(error).map_err(|error| anyhow::anyhow!("read '{}': {error}", path.display()))
        }
    }
}

/// Write the change-instance token after the first clean evidence entry was
/// appended. The gate refuses a token without the matching entries.
pub(crate) fn write_instance_token(change_dir: &Path, token: &str) -> Result<()> {
    let path = instance_token_path(change_dir);
    std::fs::write(&path, format!("{token}\n"))
        .map_err(|error| anyhow::anyhow!("write '{}': {error}", path.display()))?;
    Ok(())
}

pub(crate) fn new_instance_token() -> String {
    random_token()
}

fn random_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let mut first = std::collections::hash_map::RandomState::new().build_hasher();
    first.write_u128(now);
    first.write_u32(std::process::id());
    let mut second = std::collections::hash_map::RandomState::new().build_hasher();
    second.write_u128(first.finish() as u128);
    second.write_u128(now);
    format!("{:016x}{:016x}", first.finish(), second.finish())
}

/// The declared targets of the latest successful clean for this instance and
/// base revision. A missing clean yields an empty set; the gate then refuses a
/// check that cannot be bound to a clean.
pub(crate) fn latest_clean_targets(
    project_root: &Path,
    change_dir: &Path,
    token: &str,
    revision: &str,
) -> Result<Vec<String>> {
    let change_id = change_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let entries = read_history(project_root)?;
    let mut latest: Option<(u64, Vec<String>)> = None;
    for entry in &entries {
        if entry.source != "givn"
            || entry.scope
                != (Scope::Change {
                    id: change_id.to_string(),
                })
            || entry.kind != "step"
            || entry.name != "ise clean"
            || entry.outcome != "ok"
        {
            continue;
        }
        let Some(data) = parse_clean(entry) else {
            continue;
        };
        if data.instance == token
            && data.revision == revision
            && latest.as_ref().is_none_or(|(id, _)| entry.id > *id)
        {
            latest = Some((entry.id, data.declared_targets));
        }
    }
    Ok(latest.map(|(_, targets)| targets).unwrap_or_default())
}

/// The history data for one successful clean. The caller writes it through
/// the one recorder only after the opt-in and recording-mode guards pass./// The history data for one successful clean. The caller writes it through
/// the one recorder only after the opt-in and recording-mode guards pass.
pub(crate) fn clean_history_data(
    instance: &str,
    report: &crate::ise::CleanReport,
    declared_targets: &[String],
) -> serde_json::Value {
    serde_json::json!({
        "instance": instance,
        "revision": report.revision,
        "declared_targets": declared_targets,
        "removed_paths": report.removed_paths,
        "removed": report.removed,
    })
}

/// The history data for one successful check.
pub(crate) fn check_history_data(
    instance: &str,
    revision: &str,
    declared_targets: &[String],
    report: &crate::ise::CheckReport,
) -> serde_json::Value {
    serde_json::json!({
        "instance": instance,
        "revision": revision,
        "declared_targets": declared_targets,
        "specification": if report.specification.is_empty() { "match" } else { "drift" },
        "end_to_end": if report.end_to_end.is_empty() { "match" } else { "drift" },
    })
}

/// The evidence entry label is bounded by the recorder; the structured data
/// is authoritative. This helper keeps the label short and stable.
pub(crate) fn clean_label(declared_targets: &[String]) -> String {
    if declared_targets.is_empty() {
        "ise clean".to_string()
    } else {
        format!("ise clean {}", declared_targets.join(" "))
    }
}

pub(crate) fn check_label(revision: &str) -> String {
    format!("ise check --since {revision}")
}

/// The latest clean/check selection and per-target evidence are also exposed
/// for unit tests in this module.
#[cfg(test)]
mod tests {
    use super::*;

    /// The decision record the introducing change wrote, embedded from
    /// `givn/archive/ise-default-rebuild-enforcement/design.md`. The fixture
    /// keeps that record's shape (narrative prose before `## Decisions`, a
    /// `Decides` bullet, a continuation paragraph quoting a `rebuild` example,
    /// and a later `## Architecture Impact` fence) so the parser is checked
    /// against a document it actually receives, not a two-line sample. The
    /// embedded fixture also keeps the test independent of the change
    /// directory, which moves to `givn/archive/` on archive.
    #[test]
    fn the_changes_own_record_parses() {
        let design = r#"# Design

The change records the enforced `Rebuild decision: skip` for the reasons in `Decides D1`.

## Decisions

- **Decides D1 (proposal D1): the enforced rebuild record is `skip` for this bootstrap change.**

Rebuild decision: skip
Rebuild skip reason: The existing CLI components are not rebuilt for this change; it adds the gate check and proves the rebuild and skip paths in isolated test projects.

  The existing CLI components are not rebuilt for this change. Rejected: a `Rebuild decision: rebuild` with targets under `src/**` and `tests/**`; that would delete the implementation and regression tests under test before this change adds the gate.
- **Decides D2 (proposal D2): the confirmation marker is `Rebuild skip confirmed: <reason>`.**

## Architecture Impact

```mermaid
flowchart LR
  D["design.md Rebuild decision"] --> E["IseRebuildEnforcement"]
```
"#;
        let decision = parse_decision(design).unwrap();
        assert_eq!(
            decision,
            Some(RebuildDecision::Skip {
                reason: "The existing CLI components are not rebuilt for this change; it adds the gate check and proves the rebuild and skip paths in isolated test projects.".to_string(),
            }),
            "the recorded skip decision must parse with its full reason"
        );
    }

    #[test]
    fn fenced_examples_do_not_declare() {
        let design = "```\nRebuild decision: skip\nRebuild skip reason: example\n```\n<!-- Rebuild decision: rebuild -->\n";
        assert!(parse_decision(design).unwrap().is_none());
    }

    #[test]
    fn repeated_decision_is_refused() {
        let design = "Rebuild decision: skip\nRebuild decision: rebuild\nRebuild skip reason: x\n";
        assert!(parse_decision(design).is_err());
    }

    #[test]
    fn per_target_removal_is_strict() {
        let clean = CleanData {
            instance: "i".into(),
            invocation: "inv".into(),
            revision: "r".into(),
            declared_targets: vec!["src/parser".into()],
            removed_paths: vec!["src/parser/one.py".into()],
            removed: 1,
        };
        assert!(
            clean
                .removed_paths
                .iter()
                .any(|path| path == "src/parser" || path.starts_with("src/parser/"))
        );
        assert!(
            !clean
                .removed_paths
                .iter()
                .any(|path| path == "src/tui" || path.starts_with("src/tui/"))
        );
    }

    #[test]
    fn random_tokens_differ() {
        assert_ne!(random_token(), random_token());
    }
}
