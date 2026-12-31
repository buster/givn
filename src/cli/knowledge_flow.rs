//! `givn knowledge status` — derive Kokomo discovery progress from the vault.
//!
//! Discovery state (steps 3 through 8, the next step, the next story, ready
//! stories, open questions, open feedback, and draft records) is derived once
//! from the Markdown records under `knowledge/`. The derivation is read-only
//! and never mutates the vault.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Result, bail};
use serde::Serialize;

use crate::cli::knowledge::{
    collect_markdown, linked_ids, parse_frontmatter, single_wikilink_id, string_field,
};

/// Step definition: `(number, skill, required record types, additional observed types)`.
const STEP_DEFS: &[(u8, &str, &[&str], &[&str])] = &[
    (
        3,
        "process-modelling",
        &["Process", "Command", "Event", "Actor", "Rule"],
        &["Policy", "ReadModel", "Aggregate"],
    ),
    (4, "ubiquitous-language", &["Term"], &[]),
    (
        5,
        "context-mapping",
        &["BoundedContext", "Subdomain"],
        &["ContextRelationship", "ContextInterface"],
    ),
    (6, "feature-map", &["Epic", "Goal"], &[]),
    (7, "feature-map", &["Milestone", "Story"], &[]),
    (8, "feature-story", &["AcceptanceCriterion"], &[]),
];

/// Milestone that collects later vision extensions; the feature-story skill
/// never recommends a story from it.
const BACKLOG_MILESTONE: &str = "MS-999";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StepStatus {
    Pending,
    InProgress,
    Done,
}

impl StepStatus {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::Done => "done",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct DraftRecord {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) record_type: String,
    pub(crate) skill: String,
}

impl DraftRecord {
    pub(crate) fn label(&self) -> String {
        format!("{} ({}, draft)", self.id, self.record_type)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct DiscoveryStep {
    pub(crate) number: u8,
    pub(crate) skill: String,
    pub(crate) status: StepStatus,
    pub(crate) draft_records: Vec<String>,
    pub(crate) open_feedback: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct DiscoveryState {
    pub(crate) steps: Vec<DiscoveryStep>,
    pub(crate) next_step: Option<String>,
    pub(crate) next_story: Option<String>,
    pub(crate) ready_stories: Vec<String>,
    pub(crate) open_questions: Vec<String>,
    pub(crate) open_feedback: Vec<String>,
    pub(crate) draft_records: Vec<DraftRecord>,
}

#[derive(Debug, Clone)]
struct Record {
    id: String,
    record_type: String,
    status: String,
    frontmatter: serde_yaml_ng::Value,
}

impl DiscoveryState {
    /// Derive the discovery state from `knowledge/`. A missing vault yields the
    /// all-pending state with empty lists.
    pub(crate) fn from_vault(project_root: &Path) -> Result<Self> {
        let root = project_root.join("knowledge");
        if !root.is_dir() {
            return Ok(Self::all_pending());
        }

        let mut files = Vec::new();
        collect_markdown(&root, &mut files)?;
        files.sort();

        let mut id_by_stem: BTreeMap<String, String> = BTreeMap::new();
        let mut records: BTreeMap<String, Record> = BTreeMap::new();
        for path in files {
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(Some(frontmatter)) = parse_frontmatter(&content) else {
                continue;
            };
            let (Some(id), Some(record_type)) = (
                string_field(&frontmatter, "id"),
                string_field(&frontmatter, "type"),
            ) else {
                continue;
            };
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                id_by_stem.insert(stem.to_string(), id.clone());
            }
            let status = string_field(&frontmatter, "status").unwrap_or_default();
            records.insert(
                id.clone(),
                Record {
                    id,
                    record_type,
                    status,
                    frontmatter,
                },
            );
        }

        let mut feedback_target_types: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for feedback in records
            .values()
            .filter(|record| record.record_type == "Feedback" && record.status == "open")
        {
            let mut types = BTreeSet::new();
            for target_id in linked_ids(&feedback.frontmatter, "targets", &id_by_stem) {
                if let Some(target) = records.get(&target_id) {
                    types.insert(target.record_type.clone());
                }
            }
            feedback_target_types.insert(feedback.id.clone(), types);
        }

        let mut steps = Vec::new();
        for (number, skill, required, additional) in STEP_DEFS {
            let mut observed: BTreeSet<&str> = required.iter().copied().collect();
            observed.extend(additional.iter().copied());

            let mut draft_ids: Vec<String> = records
                .values()
                .filter(|record| {
                    observed.contains(record.record_type.as_str()) && record.status == "draft"
                })
                .map(|record| record.id.clone())
                .collect();
            draft_ids.sort();

            let mut feedback_ids: Vec<String> = feedback_target_types
                .iter()
                .filter(|(_, types)| types.iter().any(|typ| observed.contains(typ.as_str())))
                .map(|(id, _)| id.clone())
                .collect();
            feedback_ids.sort();

            let missing_required: Vec<&str> = required
                .iter()
                .copied()
                .filter(|typ| !records.values().any(|r| r.record_type.as_str() == *typ))
                .collect();

            let status = if !draft_ids.is_empty() || !feedback_ids.is_empty() {
                StepStatus::InProgress
            } else if !missing_required.is_empty() {
                StepStatus::Pending
            } else {
                StepStatus::Done
            };

            let reason = match status {
                StepStatus::InProgress => {
                    let mut parts = Vec::new();
                    if !draft_ids.is_empty() {
                        parts.push(format!("draft: {}", draft_ids.join(", ")));
                    }
                    if !feedback_ids.is_empty() {
                        parts.push(format!("feedback: {}", feedback_ids.join(", ")));
                    }
                    Some(parts.join("; "))
                }
                StepStatus::Pending => Some(format!("missing: {}", missing_required.join(", "))),
                StepStatus::Done => None,
            };

            steps.push(DiscoveryStep {
                number: *number,
                skill: (*skill).to_string(),
                status,
                draft_records: draft_ids,
                open_feedback: feedback_ids,
                reason,
            });
        }

        let next_step = steps
            .iter()
            .find(|step| step.status != StepStatus::Done)
            .map(|step| step.skill.clone());

        let mut draft_records: Vec<DraftRecord> = records
            .values()
            .filter(|record| record.status == "draft")
            .map(|record| DraftRecord {
                id: record.id.clone(),
                record_type: record.record_type.clone(),
                skill: skill_for_type(&record.record_type).to_string(),
            })
            .collect();
        draft_records.sort_by(|left, right| left.id.cmp(&right.id));

        let mut open_questions: Vec<String> = records
            .values()
            .filter(|record| {
                record.record_type == "Question"
                    && matches!(record.status.as_str(), "open" | "blocked")
            })
            .map(|record| record.id.clone())
            .collect();
        open_questions.sort();

        let mut open_feedback: Vec<String> = feedback_target_types.keys().cloned().collect();
        open_feedback.sort();

        let implemented: BTreeSet<String> = records
            .values()
            .filter(|record| record.record_type == "Change")
            .flat_map(|record| linked_ids(&record.frontmatter, "implements", &id_by_stem))
            .collect();

        let mut acs_by_story: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for record in records
            .values()
            .filter(|record| record.record_type == "AcceptanceCriterion")
        {
            if let Some(story_id) = single_wikilink_id(&record.frontmatter, "story", &id_by_stem) {
                acs_by_story
                    .entry(story_id)
                    .or_default()
                    .push(record.status.clone());
            }
        }

        let story_records: Vec<&Record> = records
            .values()
            .filter(|record| record.record_type == "Story")
            .collect();
        let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for story in &story_records {
            let dependencies: BTreeSet<String> =
                linked_ids(&story.frontmatter, "depends_on", &id_by_stem)
                    .into_iter()
                    .filter(|dependency| {
                        records
                            .get(dependency)
                            .is_some_and(|target| target.record_type == "Story")
                    })
                    .collect();
            graph.insert(story.id.clone(), dependencies);
        }
        let cyclic = stories_in_cycles(&graph);

        let mut sorted_stories = story_records;
        sorted_stories.sort_by_key(|story| story_sort_key(story, &id_by_stem));

        let next_story = sorted_stories
            .iter()
            .find(|story| {
                let milestone = story_milestone(story, &id_by_stem);
                milestone != BACKLOG_MILESTONE
                    && !implemented.contains(&story.id)
                    && matches!(story.status.as_str(), "reviewed" | "approved")
            })
            .map(|story| story.id.clone());

        let ready_stories: Vec<String> = sorted_stories
            .iter()
            .filter(|story| {
                let milestone = story_milestone(story, &id_by_stem);
                story.status == "approved"
                    && milestone != BACKLOG_MILESTONE
                    && !implemented.contains(&story.id)
                    && !cyclic.contains(&story.id)
                    && story_acceptance_criteria_approved(&story.id, &acs_by_story)
                    && story_dependencies_ready(story, &records, &id_by_stem)
            })
            .map(|story| story.id.clone())
            .collect();

        Ok(Self {
            steps,
            next_step,
            next_story,
            ready_stories,
            open_questions,
            open_feedback,
            draft_records,
        })
    }

    pub(crate) fn all_pending() -> Self {
        let steps: Vec<DiscoveryStep> = STEP_DEFS
            .iter()
            .map(|(number, skill, required, _additional)| DiscoveryStep {
                number: *number,
                skill: (*skill).to_string(),
                status: StepStatus::Pending,
                draft_records: Vec::new(),
                open_feedback: Vec::new(),
                reason: Some(format!("missing: {}", required.join(", "))),
            })
            .collect();
        let next_step = steps.first().map(|step| step.skill.clone());
        Self {
            steps,
            next_step,
            next_story: None,
            ready_stories: Vec::new(),
            open_questions: Vec::new(),
            open_feedback: Vec::new(),
            draft_records: Vec::new(),
        }
    }

    /// Human-readable status report used by `givn knowledge status`.
    pub(crate) fn render_text(&self) -> String {
        let mut out = String::from("Discovery:\n");
        for step in &self.steps {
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
            "next step: {}\n",
            self.next_step.as_deref().unwrap_or("none")
        ));
        out.push_str(&format!(
            "next story: {}\n",
            self.next_story.as_deref().unwrap_or("none")
        ));
        out.push_str(&format!(
            "ready stories: {}\n",
            join_or_none(&self.ready_stories)
        ));
        out.push_str(&format!(
            "open questions: {}\n",
            join_or_none(&self.open_questions)
        ));
        out.push_str(&format!(
            "open feedback: {}\n",
            join_or_none(&self.open_feedback)
        ));
        let drafts = if self.draft_records.is_empty() {
            "none".to_string()
        } else {
            self.draft_records
                .iter()
                .map(DraftRecord::label)
                .collect::<Vec<_>>()
                .join(", ")
        };
        out.push_str(&format!("draft records: {drafts}\n"));
        out
    }
}

fn join_or_none(ids: &[String]) -> String {
    if ids.is_empty() {
        "none".to_string()
    } else {
        ids.join(", ")
    }
}

fn skill_for_type(record_type: &str) -> &'static str {
    for (_, skill, required, additional) in STEP_DEFS {
        if required.contains(&record_type) || additional.contains(&record_type) {
            return skill;
        }
    }
    ""
}

fn story_sort_key(record: &Record, id_by_stem: &BTreeMap<String, String>) -> (String, i64, String) {
    let milestone = story_milestone(record, id_by_stem);
    let order = record
        .frontmatter
        .get("order")
        .and_then(serde_yaml_ng::Value::as_i64)
        .unwrap_or(i64::MAX);
    (milestone, order, record.id.clone())
}

fn story_milestone(record: &Record, id_by_stem: &BTreeMap<String, String>) -> String {
    single_wikilink_id(&record.frontmatter, "milestone", id_by_stem).unwrap_or_default()
}

fn story_acceptance_criteria_approved(
    story_id: &str,
    acs_by_story: &BTreeMap<String, Vec<String>>,
) -> bool {
    let Some(statuses) = acs_by_story.get(story_id) else {
        return false;
    };
    !statuses.is_empty() && statuses.iter().all(|status| status == "approved")
}

fn story_dependencies_ready(
    story: &Record,
    records: &BTreeMap<String, Record>,
    id_by_stem: &BTreeMap<String, String>,
) -> bool {
    linked_ids(&story.frontmatter, "depends_on", id_by_stem)
        .into_iter()
        .all(|dependency| {
            records
                .get(&dependency)
                .is_some_and(|target| matches!(target.status.as_str(), "reviewed" | "approved"))
        })
}

fn stories_in_cycles(graph: &BTreeMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    let mut in_cycle = BTreeSet::new();
    for start in graph.keys() {
        let mut stack: Vec<&String> = graph[start].iter().collect();
        let mut visited: BTreeSet<&String> = BTreeSet::new();
        while let Some(node) = stack.pop() {
            if node == start {
                in_cycle.insert(start.clone());
                break;
            }
            if !visited.insert(node) {
                continue;
            }
            if let Some(dependencies) = graph.get(node) {
                stack.extend(dependencies.iter());
            }
        }
    }
    in_cycle
}

/// `givn knowledge status [--json]`. Refuses when the knowledge addon is
/// disabled; the vault is not read in that case.
pub fn run_status(json: bool) -> Result<()> {
    let project_root = std::env::current_dir()?;
    let manifest = crate::config::overlay::load_effective()?;
    if !manifest.addons.knowledge {
        bail!("knowledge addon is disabled");
    }
    let state = DiscoveryState::from_vault(&project_root)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&state)?);
    } else {
        print!("{}", state.render_text());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_record(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn record(id: &str, record_type: &str, status: &str, extra: &str) -> String {
        format!(
            "---\nid: {id}\ntype: {record_type}\ntitle: {id}\ndescription: Fixture {id}.\nowner: kokomo\nstatus: {status}\nconfidence: confirmed\n{extra}---\nBody text.\n"
        )
    }

    fn write_step3_records(root: &Path, status: &str) {
        for (folder, id, record_type) in [
            ("processes", "PROC-001", "Process"),
            ("commands", "CMD-001", "Command"),
            ("events", "EV-001", "Event"),
            ("actors", "ACT-001", "Actor"),
            ("rules", "RULE-001", "Rule"),
        ] {
            write_record(
                root,
                &format!("knowledge/{folder}/{id}.md"),
                &record(id, record_type, status, ""),
            );
        }
    }

    fn write_valid_vault(root: &Path) {
        write_step3_records(root, "reviewed");
        write_record(
            root,
            "knowledge/terms/TERM-001.md",
            &record("TERM-001", "Term", "reviewed", ""),
        );
        write_record(
            root,
            "knowledge/subdomains/SD-001.md",
            &record("SD-001", "Subdomain", "reviewed", ""),
        );
        write_record(
            root,
            "knowledge/bounded-contexts/BC-001.md",
            &record("BC-001", "BoundedContext", "reviewed", ""),
        );
        write_record(
            root,
            "knowledge/goals/GOAL-001.md",
            &record("GOAL-001", "Goal", "reviewed", ""),
        );
        write_record(
            root,
            "knowledge/epics/EP-001.md",
            &record("EP-001", "Epic", "reviewed", ""),
        );
        write_record(
            root,
            "knowledge/milestones/MS-001.md",
            &record("MS-001", "Milestone", "reviewed", ""),
        );
        write_record(
            root,
            "knowledge/stories/ST-001.md",
            &record("ST-001", "Story", "reviewed", "milestone: \"[[MS-001]]\"\n"),
        );
        write_record(
            root,
            "knowledge/acceptance-criteria/AC-001.md",
            &record(
                "AC-001",
                "AcceptanceCriterion",
                "reviewed",
                "story: \"[[ST-001]]\"\n",
            ),
        );
        write_record(
            root,
            "knowledge/changes/CHG-001.md",
            &record("CHG-001", "Change", "draft", "implements: []\n"),
        );
        write_record(
            root,
            "knowledge/feedback/FB-001.md",
            &record("FB-001", "Feedback", "open", "targets: [\"[[ST-001]]\"]\n"),
        );
    }

    #[test]
    fn missing_vault_directory_is_all_pending() {
        let directory = tempfile::tempdir().unwrap();
        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert_eq!(state.steps.len(), 6);
        assert!(
            state
                .steps
                .iter()
                .all(|step| step.status == StepStatus::Pending)
        );
        assert_eq!(state.next_step.as_deref(), Some("process-modelling"));
        assert!(state.next_story.is_none());
        assert!(state.ready_stories.is_empty());
        assert!(state.open_questions.is_empty());
        assert!(state.open_feedback.is_empty());
        assert!(state.draft_records.is_empty());
    }

    #[test]
    fn valid_vault_derives_steps_next_story_and_serialization() {
        let directory = tempfile::tempdir().unwrap();
        write_valid_vault(directory.path());
        let state = DiscoveryState::from_vault(directory.path()).unwrap();

        let statuses: Vec<StepStatus> = state.steps.iter().map(|step| step.status).collect();
        assert_eq!(
            statuses,
            vec![
                StepStatus::Done,
                StepStatus::Done,
                StepStatus::Done,
                StepStatus::Done,
                StepStatus::InProgress,
                StepStatus::Done,
            ]
        );
        assert_eq!(state.next_step.as_deref(), Some("feature-map"));
        assert_eq!(state.next_story.as_deref(), Some("ST-001"));
        assert!(state.ready_stories.is_empty());
        assert!(state.open_questions.is_empty());
        assert_eq!(state.open_feedback, vec!["FB-001"]);
        assert_eq!(state.steps[4].open_feedback, vec!["FB-001"]);
        assert_eq!(state.steps[4].reason.as_deref(), Some("feedback: FB-001"));
        assert_eq!(
            state.draft_records,
            vec![DraftRecord {
                id: "CHG-001".to_string(),
                record_type: "Change".to_string(),
                skill: String::new(),
            }]
        );

        let json = serde_json::to_value(&state).unwrap();
        for field in [
            "steps",
            "next_step",
            "next_story",
            "ready_stories",
            "open_questions",
            "open_feedback",
            "draft_records",
        ] {
            assert!(json.get(field).is_some(), "missing JSON field {field}");
        }
        let step = &json["steps"][0];
        assert_eq!(step["number"], 3);
        assert_eq!(step["skill"], "process-modelling");
        assert_eq!(step["status"], "done");
        assert!(step["draft_records"].is_array());
        assert!(step["open_feedback"].is_array());
        assert_eq!(json["draft_records"][0]["type"], "Change");
        assert!(state.render_text().contains("process-modelling"));
        assert!(state.render_text().contains("ST-001"));
        assert!(state.render_text().contains("FB-001"));
    }

    #[test]
    fn draft_term_marks_ubiquitous_language_in_progress() {
        let directory = tempfile::tempdir().unwrap();
        write_step3_records(directory.path(), "reviewed");
        write_record(
            directory.path(),
            "knowledge/terms/TERM-002.md",
            &record("TERM-002", "Term", "draft", ""),
        );
        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert_eq!(state.steps[0].status, StepStatus::Done);
        assert_eq!(state.steps[1].status, StepStatus::InProgress);
        assert_eq!(state.steps[1].draft_records, vec!["TERM-002"]);
        assert_eq!(state.steps[1].reason.as_deref(), Some("draft: TERM-002"));
        assert_eq!(state.next_step.as_deref(), Some("ubiquitous-language"));
        assert_eq!(state.draft_records.len(), 1);
        assert_eq!(state.draft_records[0].skill, "ubiquitous-language");
    }

    #[test]
    fn open_feedback_targeting_term_marks_ubiquitous_language_in_progress() {
        let directory = tempfile::tempdir().unwrap();
        write_step3_records(directory.path(), "reviewed");
        write_record(
            directory.path(),
            "knowledge/terms/TERM-001.md",
            &record("TERM-001", "Term", "reviewed", ""),
        );
        write_record(
            directory.path(),
            "knowledge/feedback/FB-002.md",
            &record(
                "FB-002",
                "Feedback",
                "open",
                "targets: [\"[[TERM-001]]\"]\n",
            ),
        );
        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert_eq!(state.steps[1].status, StepStatus::InProgress);
        assert_eq!(state.steps[1].open_feedback, vec!["FB-002"]);
        assert_eq!(state.next_step.as_deref(), Some("ubiquitous-language"));
        assert_eq!(state.open_feedback, vec!["FB-002"]);
    }

    #[test]
    fn missing_required_type_leaves_step_pending_with_reason() {
        let directory = tempfile::tempdir().unwrap();
        write_record(
            directory.path(),
            "knowledge/terms/TERM-001.md",
            &record("TERM-001", "Term", "reviewed", ""),
        );
        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert_eq!(state.steps[0].status, StepStatus::Pending);
        assert!(
            state.steps[0]
                .reason
                .as_deref()
                .unwrap()
                .contains("Process")
        );
        assert_eq!(state.steps[1].status, StepStatus::Done);
        assert_eq!(state.next_step.as_deref(), Some("process-modelling"));
    }

    #[test]
    fn ready_stories_require_approved_story_acs_and_dependencies_in_order() {
        let directory = tempfile::tempdir().unwrap();
        write_record(
            directory.path(),
            "knowledge/milestones/MS-001.md",
            &record("MS-001", "Milestone", "reviewed", ""),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-001.md",
            &record(
                "ST-001",
                "Story",
                "approved",
                "milestone: \"[[MS-001]]\"\norder: 2\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/acceptance-criteria/AC-001.md",
            &record(
                "AC-001",
                "AcceptanceCriterion",
                "approved",
                "story: \"[[ST-001]]\"\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-002.md",
            &record(
                "ST-002",
                "Story",
                "reviewed",
                "milestone: \"[[MS-001]]\"\norder: 1\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-003.md",
            &record(
                "ST-003",
                "Story",
                "approved",
                "milestone: \"[[MS-001]]\"\norder: 1\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/acceptance-criteria/AC-003.md",
            &record(
                "AC-003",
                "AcceptanceCriterion",
                "approved",
                "story: \"[[ST-003]]\"\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-004.md",
            &record(
                "ST-004",
                "Story",
                "approved",
                "milestone: \"[[MS-002]]\"\norder: 1\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/acceptance-criteria/AC-004.md",
            &record(
                "AC-004",
                "AcceptanceCriterion",
                "approved",
                "story: \"[[ST-004]]\"\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-005.md",
            &record(
                "ST-005",
                "Story",
                "approved",
                "milestone: \"[[MS-001]]\"\norder: 3\ndepends_on: [\"[[ST-002]]\"]\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/acceptance-criteria/AC-005.md",
            &record(
                "AC-005",
                "AcceptanceCriterion",
                "approved",
                "story: \"[[ST-005]]\"\n",
            ),
        );

        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert_eq!(state.next_story.as_deref(), Some("ST-002"));
        assert_eq!(
            state.ready_stories,
            vec!["ST-003", "ST-001", "ST-005", "ST-004"]
        );
    }

    #[test]
    fn draft_acceptance_criterion_and_dependency_cycle_block_ready_story() {
        let directory = tempfile::tempdir().unwrap();
        write_record(
            directory.path(),
            "knowledge/milestones/MS-001.md",
            &record("MS-001", "Milestone", "reviewed", ""),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-001.md",
            &record(
                "ST-001",
                "Story",
                "approved",
                "milestone: \"[[MS-001]]\"\ndepends_on: [\"[[ST-002]]\"]\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-002.md",
            &record(
                "ST-002",
                "Story",
                "reviewed",
                "milestone: \"[[MS-001]]\"\ndepends_on: [\"[[ST-001]]\"]\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/acceptance-criteria/AC-001.md",
            &record(
                "AC-001",
                "AcceptanceCriterion",
                "approved",
                "story: \"[[ST-001]]\"\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/acceptance-criteria/AC-002.md",
            &record(
                "AC-002",
                "AcceptanceCriterion",
                "draft",
                "story: \"[[ST-002]]\"\n",
            ),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-003.md",
            &record("ST-003", "Story", "approved", "milestone: \"[[MS-001]]\"\n"),
        );
        write_record(
            directory.path(),
            "knowledge/acceptance-criteria/AC-003.md",
            &record(
                "AC-003",
                "AcceptanceCriterion",
                "draft",
                "story: \"[[ST-003]]\"\n",
            ),
        );

        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert!(state.ready_stories.is_empty());
        assert_eq!(state.next_story.as_deref(), Some("ST-001"));
    }

    #[test]
    fn backlog_milestone_and_implemented_stories_are_not_recommended() {
        let directory = tempfile::tempdir().unwrap();
        write_record(
            directory.path(),
            "knowledge/milestones/MS-999.md",
            &record("MS-999", "Milestone", "reviewed", ""),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-001.md",
            &record("ST-001", "Story", "reviewed", "milestone: \"[[MS-999]]\"\n"),
        );
        write_record(
            directory.path(),
            "knowledge/milestones/MS-001.md",
            &record("MS-001", "Milestone", "reviewed", ""),
        );
        write_record(
            directory.path(),
            "knowledge/stories/ST-002.md",
            &record("ST-002", "Story", "reviewed", "milestone: \"[[MS-001]]\"\n"),
        );
        write_record(
            directory.path(),
            "knowledge/changes/CHG-001.md",
            &record(
                "CHG-001",
                "Change",
                "reviewed",
                "implements: [\"[[ST-002]]\"]\n",
            ),
        );
        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert!(state.next_story.is_none());
    }

    #[test]
    fn open_and_blocked_questions_are_reported_sorted() {
        let directory = tempfile::tempdir().unwrap();
        write_record(
            directory.path(),
            "knowledge/questions/Q-002.md",
            &record("Q-002", "Question", "blocked", ""),
        );
        write_record(
            directory.path(),
            "knowledge/questions/Q-001.md",
            &record("Q-001", "Question", "open", ""),
        );
        write_record(
            directory.path(),
            "knowledge/questions/Q-003.md",
            &record("Q-003", "Question", "answered", ""),
        );
        let state = DiscoveryState::from_vault(directory.path()).unwrap();
        assert_eq!(state.open_questions, vec!["Q-001", "Q-002"]);
    }
}
