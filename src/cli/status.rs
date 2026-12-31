use crate::cli::knowledge_flow::DiscoveryState;
use crate::config::overlay::load_effective;
use crate::config::user_interfaces::{UserInterfaceDeclaration, UserInterfaces};
use crate::config::visual_approval::VisualApprovalPolicy;
use crate::state::{
    ArtifactStatus, ChangeState, ChangedScenarioVerification, list_archived, list_changes,
};
use anyhow::Result;

/// Show lifecycle state derived from the filesystem.
///
/// Without --change: lists all active changes with a brief summary.
/// With --change <id>: shows the full artifact checklist, current stage,
/// next required step, and any optional steps still pending.
/// With --json: machine-readable output for use by agents/commands.
pub fn run(change: Option<&str>, json: bool) -> Result<()> {
    let project_root = std::env::current_dir()?;

    if !project_root.join("givn").exists() {
        anyhow::bail!("givn/ not found. Run `givn init` first.");
    }

    let manifest = load_effective()?;
    let scm = scm_name(&project_root);
    let discovery = load_discovery(&project_root, manifest.addons.knowledge)?;

    if !json {
        print_scm_line(&project_root);
    }

    if let Some(id) = change {
        let change_dir = crate::state::resolve_change_dir(&project_root, id)?;
        if !change_dir.exists() {
            let archived_dir = project_root.join("givn/archive").join(id);
            if archived_dir.exists() {
                let interfaces =
                    UserInterfaceDeclaration::effective_for_change(&project_root, &archived_dir)?;
                let visual_approval = VisualApprovalPolicy::effective_for_change(&archived_dir)?;
                report_effective_policies(&project_root, &interfaces, visual_approval, !json);
                let proof = archive_state(&project_root, id);
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "id": id,
                            "archived": true,
                            "archive_status": proof.as_str(),
                            "scm": scm,
                            "visual_approval": visual_approval.as_str(),
                        }))?
                    );
                } else {
                    println!("Change '{id}': archived");
                    match proof {
                        ArchiveState::Proven => println!("Archive: proven archive"),
                        ArchiveState::PendingCandidate => println!(
                            "Archive: pending archive candidate — no current proof; \
                             resume: givn archive --change {id}"
                        ),
                    }
                }
                return Ok(());
            }
            anyhow::bail!("change '{}' not found", id);
        }
        let interfaces =
            UserInterfaceDeclaration::effective_for_change(&project_root, &change_dir)?;
        let visual_approval = VisualApprovalPolicy::effective_for_change(&change_dir)?;
        report_effective_policies(&project_root, &interfaces, visual_approval, !json);
        let state = ChangeState::from_manifest(&change_dir, &manifest);
        if json {
            print_json(&state, scm, visual_approval, discovery.as_ref())?;
        } else {
            print_detail(&state);
            print_discovery_section(discovery.as_ref());
        }
    } else {
        let interfaces = UserInterfaceDeclaration::load(&project_root)?;
        let visual_approval = VisualApprovalPolicy::load(&project_root)?;
        let changes = list_changes(&project_root, &manifest);
        let archived = list_archived(&project_root);
        let unproven = crate::state::list_unproven_archives(&project_root);

        // Auto-default to detail view when exactly one active change exists.
        if changes.len() == 1 {
            if json {
                let active = summary_json(&changes[0]);
                let out = with_discovery(
                    serde_json::json!({
                        "active": active,
                        "archived": archived,
                        "unproven_archives": unproven,
                        "scm": scm,
                        "visual_approval": visual_approval.as_str(),
                    }),
                    discovery.as_ref(),
                );
                println!("{}", serde_json::to_string_pretty(&out)?);
                report_effective_policies(&project_root, &interfaces, visual_approval, false);
            } else {
                print_detail(&changes[0]);
                print_unproven_archives(&unproven);
                print_discovery_section(discovery.as_ref());
                report_effective_policies(&project_root, &interfaces, visual_approval, true);
            }
            return Ok(());
        }

        if changes.is_empty() && archived.is_empty() {
            if json {
                let out = with_discovery(
                    serde_json::json!({
                        "active": [],
                        "archived": [],
                        "unproven_archives": [],
                        "scm": scm,
                        "visual_approval": visual_approval.as_str(),
                    }),
                    discovery.as_ref(),
                );
                println!("{}", serde_json::to_string_pretty(&out)?);
                report_effective_policies(&project_root, &interfaces, visual_approval, false);
            } else {
                println!("No changes found. Run `givn new <id>` to create one.");
                print_discovery_section(discovery.as_ref());
                report_effective_policies(&project_root, &interfaces, visual_approval, true);
            }
            return Ok(());
        }

        if json {
            let active: Vec<serde_json::Value> = changes.iter().map(summary_json).collect();
            let out = with_discovery(
                serde_json::json!({
                    "active": active,
                    "archived": archived,
                    "unproven_archives": unproven,
                    "scm": scm,
                    "visual_approval": visual_approval.as_str(),
                }),
                discovery.as_ref(),
            );
            println!("{}", serde_json::to_string_pretty(&out)?);
            report_effective_policies(&project_root, &interfaces, visual_approval, false);
        } else {
            if !changes.is_empty() {
                println!("Active changes:\n");
                for change in &changes {
                    print_summary(change);
                }
            }
            if !archived.is_empty() {
                println!("\nArchived: {}", archived.join(", "));
            }
            print_unproven_archives(&unproven);
            print_discovery_section(discovery.as_ref());
            report_effective_policies(&project_root, &interfaces, visual_approval, true);
        }
    }

    Ok(())
}

/// The cheap archive proof state projected for an archived change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArchiveState {
    Proven,
    PendingCandidate,
}

impl ArchiveState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Proven => "proven",
            Self::PendingCandidate => "pending-candidate",
        }
    }
}

/// A proven receipt names the same change, binds the candidate to the tested
/// revision and records at least one verification result. Anything else is a
/// pending candidate, never a counterfeit proven archive.
fn archive_state(project_root: &std::path::Path, id: &str) -> ArchiveState {
    if !matches!(
        crate::proof::read_status(project_root, id),
        crate::proof::ArchiveProof::Proven
    ) {
        return ArchiveState::PendingCandidate;
    }
    let Some(receipt) = crate::proof::read_receipt(&project_root.join("givn/archive").join(id))
    else {
        return ArchiveState::PendingCandidate;
    };
    let matching_revision = receipt.candidate_revision.is_some()
        && receipt.candidate_revision == receipt.tested_revision;
    if receipt.change == id && matching_revision && !receipt.test_levels.is_empty() {
        ArchiveState::Proven
    } else {
        ArchiveState::PendingCandidate
    }
}

/// The backend name for machine-readable output.
fn scm_name(project_root: &std::path::Path) -> &'static str {
    match crate::scm::select(project_root) {
        Ok(crate::scm::Backend::Git(_)) => "git",
        Ok(crate::scm::Backend::Fossil(_)) => "fossil",
        Err(_) => "none",
    }
}

/// Report the effective user interfaces and visual approval policy. The legacy
/// path reports the shared rejection on stderr and leaves the command exit
/// code at 0.
fn report_effective_policies(
    project_root: &std::path::Path,
    interfaces: &UserInterfaces,
    visual_approval: VisualApprovalPolicy,
    print_lines: bool,
) {
    if print_lines {
        println!("User interfaces: {}", interfaces.display());
        println!("Visual approval: {}", visual_approval.as_str());
    }
    if interfaces.is_legacy() {
        let pending = crate::visual::migration::pending_visual_migration_change(project_root);
        match pending {
            Some(id) => eprintln!(
                "{} (pending visual migration change: {id})",
                crate::config::user_interfaces::LEGACY_VISUAL_PATH_REFUSAL
            ),
            None => eprintln!(
                "{}",
                crate::config::user_interfaces::LEGACY_VISUAL_PATH_REFUSAL
            ),
        }
    }
}

/// Report the version-control backend that owns the project (A19: any
/// selection failure reports `none` with the unavailable note; the specific
/// reason surfaces from the command that needs the backend).
fn print_scm_line(project_root: &std::path::Path) {
    match crate::scm::select(project_root) {
        Ok(crate::scm::Backend::Git(_)) => println!("SCM: git"),
        Ok(crate::scm::Backend::Fossil(_)) => println!("SCM: fossil"),
        Err(_) => println!("SCM: none (archive and managed upgrade are unavailable)"),
    }
}

/// Surface unproven archive candidates and route the developer to resume.
fn print_unproven_archives(unproven: &[String]) {
    if unproven.is_empty() {
        return;
    }
    println!("\nUnproven archives: {}", unproven.join(", "));
    for id in unproven {
        println!("  {id} — resume: givn archive --change {id}");
    }
}

// ─── Human-readable output ───────────────────────────────────────────────────

fn print_summary(state: &ChangeState) {
    let next = state.next_required().map(|a| a.id.as_str()).unwrap_or("—");
    let stage = state.stage_label();
    println!("  {}  [{}]  next: {}", state.id, stage, next);
}

fn print_detail(state: &ChangeState) {
    println!("Change: {}", state.id);
    println!("Stage:  {}", state.stage_label());
    print_changed_scenario_verification(state);
    println!();

    // Artifact checklist.
    println!("Artifacts:");
    for a in &state.artifacts {
        let marker = match a.status {
            ArtifactStatus::Done => "✓",
            ArtifactStatus::Partial => "~",
            ArtifactStatus::Pending => "·",
            ArtifactStatus::Skipped => "⊘",
        };
        let tags = {
            let mut t = Vec::new();
            if a.gates_archive {
                t.push("gates archive");
            }
            if a.optional {
                t.push("optional");
            }
            if t.is_empty() {
                String::new()
            } else {
                format!("  ({})", t.join(", "))
            }
        };
        let extra = if let Some(ref p) = a.tasks_progress {
            format!("  {}/{} tasks", p.done, p.total)
        } else {
            String::new()
        };
        println!("  {marker} {}{tags}{extra}", a.id);
    }

    // Pending task descriptions when tasks are Partial (in-progress).
    if let Some(tasks) = state.artifacts.iter().find(|a| a.id == "tasks")
        && tasks.status == ArtifactStatus::Partial
    {
        let tasks_path = std::env::current_dir()
            .unwrap_or_default()
            .join("givn/changes")
            .join(&state.id)
            .join("tasks.md");
        if let Ok(content) = std::fs::read_to_string(&tasks_path) {
            let pending: Vec<&str> = content
                .lines()
                .filter(|l| l.contains("[ ]"))
                .take(3)
                .collect();
            if !pending.is_empty() {
                println!();
                println!("Pending tasks:");
                for task in &pending {
                    println!("  {}", task.trim());
                }
            }
        }
        println!();
        println!("Check off each task in tasks.md immediately after completing it.");
        println!("An unchecked box means that scenario is not done.");
    }

    println!();

    // Next required step.
    match state.next_required() {
        None => {
            println!(
                "All required artifacts complete. Archive prerequisites and merged-candidate verification still apply."
            );
            println!("  Run: givn archive --change {}", state.id);
        }
        Some(next) => {
            println!("Next required:  {}", next.id);
            println!("  Run: givn instructions {} --change {}", next.id, state.id);
        }
    }

    // Optional steps still pending.
    let optional = state.optional_pending();
    if !optional.is_empty() {
        println!();
        println!("Optional (pending):");
        for a in optional {
            println!("  · {}", a.id);
        }
    }
}

fn print_changed_scenario_verification(state: &ChangeState) {
    let verification = &state.verification;
    println!("Changed-scenario verification:");
    println!("  Receipt:     {}", verification.state_detail());
    let required_by = verification.required_by();
    if required_by.is_empty() {
        println!("  Required by: none");
    } else {
        println!("  Required by: {}", required_by.join(", "));
    }
    if let Some(detail) = verification.error_detail() {
        println!("  Detail:      {detail}");
    }
    let reasons = verification.stale_reasons();
    if !reasons.is_empty() {
        println!("  Reasons:");
        for reason in reasons {
            println!("    - {reason}");
        }
    }
    if matches!(
        verification,
        ChangedScenarioVerification::Missing | ChangedScenarioVerification::Stale { .. }
    ) {
        println!("  Run:         givn check tasks --change {}", state.id);
    }
}

fn verification_json(verification: &ChangedScenarioVerification) -> serde_json::Value {
    let mut out = serde_json::json!({
        "state": verification.state_name(),
        "required_by": verification.required_by(),
        "detail": verification.state_detail(),
        "stale_reasons": verification.stale_reasons(),
    });
    if let Some(scenarios) = verification.scenarios() {
        out["scenarios"] = serde_json::json!(scenarios);
    }
    if let Some(revision) = verification.tested_revision() {
        out["tested_revision"] = serde_json::json!(revision);
    }
    if let Some(revision) = verification.current_revision() {
        out["current_revision"] = serde_json::json!(revision);
    }
    if let Some(error) = verification.error_detail() {
        out["error"] = serde_json::json!(error);
    }
    out
}

// ─── JSON output ─────────────────────────────────────────────────────────────

fn summary_json(state: &ChangeState) -> serde_json::Value {
    let next = state.next_required().map(|a| a.id.as_str());
    serde_json::json!({
        "id": state.id,
        "stage": state.stage_label(),
        "next_required": next,
        "all_required_done": state.all_required_done(),
        "changed_scenario_verification": verification_json(&state.verification),
    })
}

fn print_json(
    state: &ChangeState,
    scm: &str,
    visual_approval: VisualApprovalPolicy,
    discovery: Option<&DiscoveryState>,
) -> Result<()> {
    let artifacts: Vec<serde_json::Value> = state
        .artifacts
        .iter()
        .map(|a| {
            let status_str = match a.status {
                ArtifactStatus::Done => "done",
                ArtifactStatus::Partial => "partial",
                ArtifactStatus::Pending => "pending",
                ArtifactStatus::Skipped => "skipped",
            };
            let mut v = serde_json::json!({
                "id": a.id,
                "status": status_str,
                "optional": a.optional,
                "gates_archive": a.gates_archive,
            });
            if let Some(ref p) = a.tasks_progress {
                v["tasks_total"] = serde_json::json!(p.total);
                v["tasks_done"] = serde_json::json!(p.done);
            }
            v
        })
        .collect();

    let next = state.next_required().map(|a| {
        serde_json::json!({
            "id": a.id,
            "optional": a.optional,
        })
    });

    let optional_pending: Vec<&str> = state
        .optional_pending()
        .iter()
        .map(|a| a.id.as_str())
        .collect();

    let mut out = serde_json::json!({
        "id": state.id,
        "scm": scm,
        "visual_approval": visual_approval.as_str(),
        "stage": state.stage_label(),
        "all_required_done": state.all_required_done(),
        "changed_scenario_verification": verification_json(&state.verification),
        "next_required": next,
        "optional_pending": optional_pending,
        "artifacts": artifacts,
        "verify_command": state.verify_command,
    });
    if !state.e2e_command.is_empty() {
        out["e2e_command"] = serde_json::json!(state.e2e_command);
    }
    let out = with_discovery(out, discovery);
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}

/// Derive the discovery state only while the knowledge addon is enabled. With
/// the addon disabled no vault file is read and no discovery output appears.
fn load_discovery(
    project_root: &std::path::Path,
    knowledge: bool,
) -> Result<Option<DiscoveryState>> {
    if !knowledge {
        return Ok(None);
    }
    Ok(Some(DiscoveryState::from_vault(project_root)?))
}

/// Add the top-level `discovery` object in knowledge mode; the absent addon
/// keeps the JSON shape unchanged.
fn with_discovery(
    mut out: serde_json::Value,
    discovery: Option<&DiscoveryState>,
) -> serde_json::Value {
    if let Some(state) = discovery {
        out["discovery"] = serde_json::json!(state);
    }
    out
}

/// Print the compact `Discovery:` block after the non-archived text views.
fn print_discovery_section(discovery: Option<&DiscoveryState>) {
    if let Some(discovery) = discovery {
        println!();
        print!("{}", discovery_block(discovery));
    }
}

/// The compact discovery block: steps 3 through 8, the next step and story,
/// open questions, and open feedback.
fn discovery_block(discovery: &DiscoveryState) -> String {
    let mut out = String::from("Discovery:\n");
    for step in &discovery.steps {
        out.push_str(&format!(
            "  step {} {}: {}",
            step.number,
            step.skill,
            step.status.label()
        ));
        if let Some(reason) = &step.reason {
            out.push_str(&format!(" ({reason})"));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "  next step: {}\n",
        discovery.next_step.as_deref().unwrap_or("none")
    ));
    out.push_str(&format!(
        "  next story: {}\n",
        discovery.next_story.as_deref().unwrap_or("none")
    ));
    out.push_str(&format!(
        "  open questions: {}\n",
        join_or_none(&discovery.open_questions)
    ));
    out.push_str(&format!(
        "  open feedback: {}\n",
        join_or_none(&discovery.open_feedback)
    ));
    out
}

fn join_or_none(ids: &[String]) -> String {
    if ids.is_empty() {
        "none".to_string()
    } else {
        ids.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::knowledge_flow::{DiscoveryStep, DraftRecord, StepStatus};

    fn step(number: u8, skill: &str, status: StepStatus, reason: Option<&str>) -> DiscoveryStep {
        DiscoveryStep {
            number,
            skill: skill.to_string(),
            status,
            draft_records: Vec::new(),
            open_feedback: Vec::new(),
            reason: reason.map(str::to_string),
        }
    }

    fn discovery_state() -> DiscoveryState {
        DiscoveryState {
            steps: vec![
                step(3, "process-modelling", StepStatus::Done, None),
                step(
                    4,
                    "ubiquitous-language",
                    StepStatus::InProgress,
                    Some("draft: TERM-002"),
                ),
                step(5, "context-mapping", StepStatus::Done, None),
                step(6, "feature-map", StepStatus::Done, None),
                step(7, "feature-map", StepStatus::Done, None),
                step(8, "feature-story", StepStatus::Done, None),
            ],
            next_step: Some("ubiquitous-language".to_string()),
            next_story: Some("ST-001".to_string()),
            ready_stories: Vec::new(),
            open_questions: Vec::new(),
            open_feedback: vec!["FB-001".to_string()],
            draft_records: vec![DraftRecord {
                id: "TERM-002".to_string(),
                record_type: "Term".to_string(),
                skill: "ubiquitous-language".to_string(),
            }],
        }
    }

    #[test]
    fn discovery_block_reports_steps_next_story_and_open_ids() {
        let block = discovery_block(&discovery_state());
        assert!(block.starts_with("Discovery:\n"), "{block}");
        for expected in [
            "step 3 process-modelling: done",
            "step 4 ubiquitous-language: in_progress (draft: TERM-002)",
            "step 5 context-mapping: done",
            "step 6 feature-map: done",
            "step 7 feature-map: done",
            "step 8 feature-story: done",
            "next step: ubiquitous-language",
            "next story: ST-001",
            "open questions: none",
            "open feedback: FB-001",
        ] {
            assert!(block.contains(expected), "missing {expected:?}: {block}");
        }
    }

    #[test]
    fn knowledge_disabled_loads_no_discovery() {
        let directory = tempfile::tempdir().unwrap();
        let vault = directory.path().join("knowledge/terms");
        std::fs::create_dir_all(&vault).unwrap();
        std::fs::write(
            vault.join("TERM-002.md"),
            "---\nid: TERM-002\ntype: Term\ntitle: Buchung\ndescription: Fixture.\nowner: shared\nstatus: draft\nconfidence: confirmed\n---\nBody.\n",
        )
        .unwrap();

        assert!(
            load_discovery(directory.path(), false).unwrap().is_none(),
            "disabled knowledge addon must not derive discovery"
        );
        let discovery = load_discovery(directory.path(), true)
            .unwrap()
            .expect("knowledge addon derives discovery");
        assert_eq!(discovery.next_step.as_deref(), Some("process-modelling"));
    }

    #[test]
    fn with_discovery_adds_the_field_only_in_knowledge_mode() {
        let base = serde_json::json!({ "active": [] });
        let ideation = with_discovery(base.clone(), None);
        assert!(
            ideation.get("discovery").is_none(),
            "disabled knowledge addon adds a discovery field: {ideation}"
        );

        let state = discovery_state();
        let knowledge = with_discovery(base, Some(&state));
        assert!(knowledge.get("discovery").is_some());
        assert_eq!(knowledge["discovery"]["next_step"], "ubiquitous-language");
        assert_eq!(knowledge["discovery"]["next_story"], "ST-001");
        assert_eq!(knowledge["discovery"]["open_feedback"][0], "FB-001");
    }
}
