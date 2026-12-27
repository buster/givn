//! `givn knowledge check` — validate the shared knowledge vault.
//!
//! The vault is the single Kokomo/Givn knowledge store (see
//! `assets/instructions/knowledge.md`). This command is deliberately not a
//! query or graph engine: vaultdb owns querying and graph traversal. It checks
//! the record contract and delegates schema/link validation to the vaultdb CLI
//! when it is installed.

use anyhow::{Context, Result, bail};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Collection folders defined by the embedded `vaultdb-schema.yaml` and
/// scaffolded by `givn addons enable knowledge`. `eventstorming` stores the
/// input artifacts and has no record type.
pub(crate) const KNOWLEDGE_FOLDERS: &[&str] = &[
    "vision",
    "eventstorming",
    "personas",
    "actors",
    "terms",
    "subdomains",
    "bounded-contexts",
    "aggregates",
    "context-relationships",
    "interfaces",
    "processes",
    "commands",
    "policies",
    "events",
    "read-models",
    "rules",
    "goals",
    "milestones",
    "epics",
    "stories",
    "acceptance-criteria",
    "questions",
    "decisions",
    "evidence",
    "usecases",
    "changes",
    "feedback",
];

/// Template files owned by the embedded knowledge contract. Scaffolding,
/// refresh, and drift checks read this one list.
pub(crate) const KNOWLEDGE_TEMPLATES: &[&str] = &[
    "RULE.md",
    "PERSONA.md",
    "ACCEPTANCE_CRITERION.md",
    "USECASE.md",
    "FEEDBACK.md",
    "EVIDENCE.md",
    "VISION.md",
    "GOAL.md",
    "AGGREGATE.md",
    "DECISION.md",
];

/// Kokomo and shared record types that may be referenced from
/// `Question.affects` and `Evidence.supports`. Givn-owned index records stay
/// out because shared records never link to Givn records.
const DOMAIN_RECORD_TYPES: &[&str] = &[
    "Vision",
    "Persona",
    "Actor",
    "Term",
    "Subdomain",
    "BoundedContext",
    "Aggregate",
    "ContextRelationship",
    "ContextInterface",
    "Process",
    "Command",
    "Policy",
    "Event",
    "ReadModel",
    "Rule",
    "Goal",
    "Milestone",
    "Epic",
    "Story",
    "AcceptanceCriterion",
    "Question",
    "Decision",
    "Evidence",
];

const KOKOMO_TYPES: &[&str] = &[
    "Vision",
    "Persona",
    "Actor",
    "Term",
    "Subdomain",
    "BoundedContext",
    "Aggregate",
    "ContextRelationship",
    "ContextInterface",
    "Process",
    "Command",
    "Policy",
    "Event",
    "ReadModel",
    "Rule",
    "Goal",
    "Milestone",
    "Epic",
    "Story",
    "AcceptanceCriterion",
];

const GIVN_TYPES: &[&str] = &["UseCase", "Change", "Feedback"];
const SHARED_TYPES: &[&str] = &["Question", "Decision", "Evidence", "Convention"];

const EXPECTED_FOLDER_TYPES: &[(&str, &str)] = &[
    ("vision", "Vision"),
    ("personas", "Persona"),
    ("actors", "Actor"),
    ("terms", "Term"),
    ("subdomains", "Subdomain"),
    ("bounded-contexts", "BoundedContext"),
    ("aggregates", "Aggregate"),
    ("context-relationships", "ContextRelationship"),
    ("interfaces", "ContextInterface"),
    ("processes", "Process"),
    ("commands", "Command"),
    ("policies", "Policy"),
    ("events", "Event"),
    ("read-models", "ReadModel"),
    ("rules", "Rule"),
    ("goals", "Goal"),
    ("milestones", "Milestone"),
    ("epics", "Epic"),
    ("stories", "Story"),
    ("acceptance-criteria", "AcceptanceCriterion"),
    ("questions", "Question"),
    ("decisions", "Decision"),
    ("evidence", "Evidence"),
    ("usecases", "UseCase"),
    ("changes", "Change"),
    ("feedback", "Feedback"),
];

const EXPECTED_PREFIXES: &[(&str, &str)] = &[
    ("Vision", "VIS-"),
    ("Persona", "PER-"),
    ("Actor", "ACT-"),
    ("Term", "TERM-"),
    ("Subdomain", "SD-"),
    ("BoundedContext", "BC-"),
    ("Aggregate", "AGG-"),
    ("ContextRelationship", "CM-"),
    ("ContextInterface", "IF-"),
    ("Process", "PROC-"),
    ("Command", "CMD-"),
    ("Policy", "POL-"),
    ("Event", "EV-"),
    ("ReadModel", "RM-"),
    ("Rule", "RULE-"),
    ("Goal", "GOAL-"),
    ("Milestone", "MS-"),
    ("Epic", "EP-"),
    ("Story", "ST-"),
    ("AcceptanceCriterion", "AC-"),
    ("Question", "Q-"),
    ("Decision", "DEC-"),
    ("Evidence", "EVID-"),
    ("UseCase", "UC-"),
    ("Change", "CHG-"),
    ("Feedback", "FB-"),
];

/// Allowed target types for known relation fields. An empty list means the
/// relation may point to any record type.
const RELATION_TARGETS: &[(&str, &[&str])] = &[
    ("context", &["BoundedContext"]),
    ("constrains", &["Command", "Aggregate", "Rule"]),
    ("story", &["Story"]),
    ("verifies", &["Rule"]),
    (
        "uses",
        &["Command", "Policy", "ReadModel", "ContextInterface"],
    ),
    ("epic", &["Epic"]),
    ("milestone", &["Milestone"]),
    ("processes", &["Process"]),
    ("rules", &["Rule"]),
    ("acceptance_criteria", &["AcceptanceCriterion"]),
    ("actor", &["Actor"]),
    ("upstream", &["BoundedContext"]),
    ("downstream", &["BoundedContext"]),
    ("subdomain", &["Subdomain"]),
    ("relationship", &["ContextRelationship"]),
    ("commands", &["Command"]),
    ("policies", &["Policy"]),
    ("goals", &["Goal"]),
    ("resolves", &["Question"]),
    ("affects", DOMAIN_RECORD_TYPES),
    ("usecases", &["UseCase"]),
    ("implements", &["Story"]),
    ("change", &["Change"]),
    ("delivers", &["Story"]),
    ("targets", &[]),
    ("see_also", &[]),
    ("data", &["Term"]),
    ("next", &["Event"]),
    ("trigger", &["Event"]),
    ("result", &["Command"]),
    ("supports", DOMAIN_RECORD_TYPES),
    ("users", &["Actor"]),
];

/// Typed relation fields that accept only a YAML list of wikilinks.
const WIKILINK_LIST_RELATIONS: &[(&str, &[&str])] = &[
    ("Policy", &["trigger", "result", "rules"]),
    ("Process", &["trigger", "commands", "policies"]),
    ("Event", &["data", "next"]),
    ("Evidence", &["supports"]),
    ("Story", &["processes", "rules"]),
];

/// Index records that carry their relations in frontmatter and may have an
/// empty body. All other record types need an explanatory body.
const BODY_OPTIONAL_TYPES: &[&str] = &["UseCase", "Change", "Convention"];

/// File-location fields are unstable across archive and are forbidden in the
/// vault. Cross-references use stable IDs and `change_id`.
const FORBIDDEN_PATH_FIELDS: &[&str] = &["path", "feature_file"];

/// Reverse-direction fields that mirror a canonical relation. Each relation is
/// stored once on its source record; the reverse is read through vaultdb.
const FORBIDDEN_REVERSE_FIELDS: &[(&str, &[&str])] = &[
    ("Rule", &["verified_by"]),
    (
        "BoundedContext",
        &["aggregates", "rules", "processes", "relationships"],
    ),
    ("Command", &["rules"]),
    ("Aggregate", &["rules"]),
    ("Story", &["acceptance_criteria"]),
    ("Epic", &["stories"]),
    ("Milestone", &["stories"]),
    ("Process", &["events"]),
    ("Subdomain", &["contexts"]),
];

/// Generic descriptions copied from the spike generator; they carry no
/// domain knowledge and fail the check.
const PLACEHOLDER_DESCRIPTIONS: &[&str] = &[
    "Akzeptanzabsicht aus der Feature Story.",
    "Fachliches Ereignis aus dem Big Picture.",
    "Command im Prozessmodell.",
    "Fachlicher Prozess.",
    "Beziehung zwischen Kontexten.",
    "Schnittstelle zwischen Kontexten.",
    "Automatische Reaktion im Prozessmodell.",
    "Feature high level aus der Feature Map.",
];

fn is_placeholder_description(description: &str) -> bool {
    PLACEHOLDER_DESCRIPTIONS.contains(&description)
        || description.starts_with("Konsistenzgrenze für ")
}

#[derive(Debug, Default, Serialize)]
struct Report {
    findings: Vec<String>,
    notes: Vec<String>,
    records: usize,
}

/// Validate `knowledge/` under the current project root and exit non-zero on
/// findings. The command is intentionally a thin contract checker; use
/// `vaultdb --vault knowledge ...` for queries and graph traversal.
pub fn run_check(json: bool) -> Result<i32> {
    let project_root = std::env::current_dir()?;
    let root = project_root.join("knowledge");
    if !root.is_dir() {
        bail!("knowledge/ not found; run `givn addons enable knowledge` first");
    }
    let mut report = check_vault(&root, true)?;
    check_embedded_contract(&project_root, &root, &mut report)?;
    check_givn_contracts(&project_root, &root, None, &mut report)?;
    check_arc42_knowledge_refs(
        &project_root,
        &root,
        arc42_enabled(&project_root),
        &mut report,
    )?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for finding in &report.findings {
            println!("! {finding}");
        }
        for note in &report.notes {
            println!("  {note}");
        }
        if report.findings.is_empty() {
            println!("knowledge base valid: {} record(s)", report.records);
        } else {
            println!(
                "knowledge base has {} finding(s) across {} record(s)",
                report.findings.len(),
                report.records
            );
        }
    }
    Ok(if report.findings.is_empty() { 0 } else { 1 })
}

/// Run the full vault contract check as a gate for `givn check <artifact>`
/// (except `rules`) and `givn archive` while the `knowledge` addon is enabled.
/// The explicit `givn knowledge check` command keeps the detailed report
/// output.
pub fn verify_project(project_root: &Path, change: Option<&str>) -> Result<()> {
    let root = project_root.join("knowledge");
    if !root.is_dir() {
        bail!("knowledge/ not found; run `givn addons enable knowledge` first");
    }
    let mut report = check_vault(&root, true)?;
    check_embedded_contract(project_root, &root, &mut report)?;
    check_givn_contracts(project_root, &root, change, &mut report)?;
    check_arc42_knowledge_refs(
        project_root,
        &root,
        arc42_enabled(project_root),
        &mut report,
    )?;
    if report.findings.is_empty() {
        println!("  ✓ knowledge base valid: {} record(s)", report.records);
        Ok(())
    } else {
        for finding in &report.findings {
            println!("  ✗ knowledge: {finding}");
        }
        bail!(
            "knowledge check failed: {} finding(s) across {} record(s)",
            report.findings.len(),
            report.records
        );
    }
}

fn check_vault(root: &Path, run_external: bool) -> Result<Report> {
    let mut report = Report::default();
    if !root.join("CONVENTIONS.md").is_file() {
        report
            .findings
            .push("knowledge/CONVENTIONS.md is missing".to_string());
    }
    if !root.join("vaultdb-schema.yaml").is_file() {
        report
            .findings
            .push("knowledge/vaultdb-schema.yaml is missing".to_string());
    }
    for folder in KNOWLEDGE_FOLDERS {
        if !root.join(folder).is_dir() {
            report
                .findings
                .push(format!("knowledge/{folder}/ collection folder is missing"));
        }
    }
    let schema_source =
        crate::config::embedded::Assets::get_str("addons/knowledge/vaultdb-schema.yaml")
            .context("embedded knowledge schema is missing")?;
    let schema: serde_yaml_ng::Value = serde_yaml_ng::from_str(&schema_source)?;
    let mut files = Vec::new();
    collect_markdown(root, &mut files)?;
    files.sort();

    let mut ids: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut names: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut parsed: Vec<(PathBuf, String, Option<serde_yaml_ng::Value>)> = Vec::new();

    for path in files {
        let relative = path.strip_prefix(root).unwrap_or(&path);
        if relative.components().any(|c| {
            c.as_os_str()
                .to_str()
                .is_some_and(|s| s.starts_with('.') && s != "." && s != "..")
        }) {
            continue;
        }
        let content =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        let frontmatter = parse_frontmatter(&content)
            .with_context(|| format!("parse frontmatter in {}", path.display()))?;
        let Some(frontmatter) = frontmatter else {
            // Convention files are allowed only at the vault root, and even
            // they carry frontmatter. Any other bare file is a finding.
            report
                .findings
                .push(format!("{}: missing YAML frontmatter", relative.display()));
            continue;
        };
        report.records += 1;

        let id = string_field(&frontmatter, "id");
        let typ = string_field(&frontmatter, "type");
        let owner = string_field(&frontmatter, "owner");
        let confidence = string_field(&frontmatter, "confidence");

        let folder = path
            .parent()
            .and_then(|p| p.strip_prefix(root).ok())
            .and_then(|p| p.to_str())
            .unwrap_or("");
        check_schema_record(&schema, folder, &frontmatter, relative, &mut report);

        if let Some(confidence) = &confidence
            && !matches!(confidence.as_str(), "confirmed" | "assumed")
        {
            report.findings.push(format!(
                "{}: confidence `{confidence}` must be `confirmed` or `assumed`",
                relative.display()
            ));
        }

        if let Some(description) = string_field(&frontmatter, "description")
            && is_placeholder_description(description.trim())
        {
            report.findings.push(format!(
                "{}: placeholder description `{description}` carries no domain knowledge",
                relative.display()
            ));
        }

        for field in FORBIDDEN_PATH_FIELDS {
            if frontmatter.get(*field).is_some() {
                report.findings.push(format!(
                    "{}: path field `{field}` is not allowed in knowledge records; use stable IDs",
                    relative.display()
                ));
            }
        }

        if let Some(typ) = &typ
            && let Some((_, reverse_fields)) =
                FORBIDDEN_REVERSE_FIELDS.iter().find(|(t, _)| t == typ)
        {
            for field in *reverse_fields {
                if frontmatter.get(*field).is_some() {
                    report.findings.push(format!(
                        "{}: reverse relation field `{field}` is not allowed for type `{typ}`; store the canonical relation on the source record",
                        relative.display()
                    ));
                }
            }
        }

        if let Some(typ) = &typ
            && let Some((_, fields)) = WIKILINK_LIST_RELATIONS.iter().find(|(t, _)| t == typ)
        {
            for field in *fields {
                let Some(value) = frontmatter.get(*field) else {
                    continue;
                };
                let Some(items) = value.as_sequence() else {
                    report.findings.push(format!(
                        "{}: relation field `{field}` for `{typ}` must be a list of wikilinks",
                        relative.display()
                    ));
                    continue;
                };
                for item in items {
                    let Some(raw) = item.as_str() else {
                        report.findings.push(format!(
                            "{}: relation field `{field}` for `{typ}` must contain only wikilinks",
                            relative.display()
                        ));
                        continue;
                    };
                    if wikilink_target(raw).is_none() {
                        report.findings.push(format!(
                            "{}: relation field `{field}` for `{typ}` contains non-wikilink value `{raw}`",
                            relative.display()
                        ));
                    }
                }
            }
        }

        if let Some(typ) = &typ
            && !BODY_OPTIONAL_TYPES.contains(&typ.as_str())
            && body_after_frontmatter(&content).is_empty()
        {
            report.findings.push(format!(
                "{}: missing explanatory body for type `{typ}`",
                relative.display()
            ));
        }

        if let Some(typ) = &typ
            && matches!(typ.as_str(), "UseCase" | "Change")
            && !body_after_frontmatter(&content).is_empty()
        {
            report.findings.push(format!(
                "{}: index record `{typ}` must keep its body empty; relations live in frontmatter",
                relative.display()
            ));
        }

        if let Some(id) = &id {
            if let Some(previous) = ids.insert(id.clone(), path.clone()) {
                report.findings.push(format!(
                    "duplicate id `{id}` in {} and {}",
                    relative_to(root, &previous),
                    relative_to(root, &path)
                ));
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                report.findings.push(format!(
                    "{}: filename has no usable stem",
                    relative.display()
                ));
                continue;
            };
            if !record_stem_matches_id(stem, id) {
                report.findings.push(format!(
                    "{}: filename must be `<{id}>.md` or `<{id}>-<slug>.md` with a lowercase kebab slug",
                    relative.display()
                ));
            }
            if let Some(typ) = &typ
                && let Some((_, prefix)) = EXPECTED_PREFIXES.iter().find(|(t, _)| t == typ)
                && !id.starts_with(prefix)
            {
                report.findings.push(format!(
                    "{}: id `{id}` must start with prefix `{prefix}` for type `{typ}`",
                    relative.display()
                ));
            }
            if let Some(previous) = names.insert(stem.to_string(), path.clone()) {
                report.findings.push(format!(
                    "duplicate record name `{stem}` in {} and {}; wikilinks resolve by filename stem",
                    relative_to(root, &previous),
                    relative_to(root, &path)
                ));
            }
        }

        if let Some(typ) = &typ {
            if let Some((_, expected)) = EXPECTED_FOLDER_TYPES.iter().find(|(f, _)| *f == folder) {
                if typ != expected {
                    report.findings.push(format!(
                        "{}: type `{typ}` does not match collection `{folder}` (expected `{expected}`)",
                        relative.display()
                    ));
                }
            } else if folder.is_empty() {
                // Root-level Convention documents are allowed.
                if typ != "Convention" {
                    report.findings.push(format!(
                        "{}: root-level knowledge document must have type Convention, got `{typ}`",
                        relative.display()
                    ));
                }
            } else {
                report.findings.push(format!(
                    "{}: unknown knowledge collection `{folder}`",
                    relative.display()
                ));
            }

            if let Some(owner) = &owner {
                let expected_owner = if KOKOMO_TYPES.contains(&typ.as_str()) {
                    Some("kokomo")
                } else if GIVN_TYPES.contains(&typ.as_str()) {
                    Some("givn")
                } else if SHARED_TYPES.contains(&typ.as_str()) {
                    Some("shared")
                } else {
                    None
                };
                if let Some(expected) = expected_owner
                    && owner != expected
                    && !(typ == "Convention" && owner == "shared")
                {
                    report.findings.push(format!(
                        "{}: owner `{owner}` does not match type `{typ}` (expected `{expected}`)",
                        relative.display()
                    ));
                }
            }
        }

        parsed.push((path, content, Some(frontmatter)));
    }

    let mut name_types: BTreeMap<String, String> = BTreeMap::new();
    for (path, _, frontmatter) in &parsed {
        if let Some(frontmatter) = frontmatter
            && let Some(typ) = string_field(frontmatter, "type")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            name_types.insert(stem.to_string(), typ);
        }
    }

    let mut name_owners: BTreeMap<String, String> = BTreeMap::new();
    for (path, _, frontmatter) in &parsed {
        if let Some(frontmatter) = frontmatter
            && let Some(owner) = string_field(frontmatter, "owner")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            name_owners.insert(stem.to_string(), owner);
        }
    }

    let mut id_by_stem: BTreeMap<String, String> = BTreeMap::new();
    let mut records_by_id: BTreeMap<String, (&serde_yaml_ng::Value, PathBuf)> = BTreeMap::new();
    for (path, _, frontmatter) in &parsed {
        if let Some(frontmatter) = frontmatter
            && let (Some(id), Some(stem)) = (
                string_field(frontmatter, "id"),
                path.file_stem().and_then(|s| s.to_str()),
            )
        {
            id_by_stem.insert(stem.to_string(), id.clone());
            records_by_id.insert(id, (frontmatter, path.clone()));
        }
    }

    // Only Givn-owned records may link to Givn-owned records. Kokomo records
    // link to Kokomo and shared records; shared records may link to Kokomo.
    for (path, content, frontmatter) in &parsed {
        let Some(frontmatter) = frontmatter else {
            continue;
        };
        let source_owner = string_field(frontmatter, "owner");
        if source_owner.as_deref() == Some("givn") {
            continue;
        }
        for target in extract_wikilinks(content) {
            let resolved = target.rsplit('/').next().unwrap_or(&target);
            if name_owners
                .get(resolved)
                .is_some_and(|owner| owner == "givn")
            {
                let subject = match source_owner.as_deref() {
                    Some("kokomo") => "Kokomo-owned",
                    Some("shared") => "shared",
                    _ => "non-Givn",
                };
                report.findings.push(format!(
                    "{}: {subject} record links to Givn-owned `{resolved}`; only Givn records may link to Givn records",
                    path.strip_prefix(root).unwrap_or(path).display()
                ));
            }
        }
    }

    // Validate known typed relation fields against the target record type.
    for (path, _, frontmatter) in &parsed {
        let Some(frontmatter) = frontmatter else {
            continue;
        };
        for (field, allowed) in RELATION_TARGETS {
            if allowed.is_empty() {
                continue;
            }
            let Some(value) = frontmatter.get(*field) else {
                continue;
            };
            let mut targets = Vec::new();
            match value {
                serde_yaml_ng::Value::String(s) => targets.push(s.clone()),
                serde_yaml_ng::Value::Sequence(seq) => {
                    for item in seq {
                        if let Some(s) = item.as_str() {
                            targets.push(s.to_string());
                        }
                    }
                }
                _ => {}
            }
            for raw in targets {
                let Some(target) = wikilink_target(&raw) else {
                    continue;
                };
                let resolved = target.rsplit('/').next().unwrap_or(target);
                if let Some(actual) = name_types.get(resolved)
                    && !allowed.contains(&actual.as_str())
                {
                    report.findings.push(format!(
                        "{}: relation `{field}` points to `{resolved}` of type `{actual}` (allowed: {})",
                        path.strip_prefix(root).unwrap_or(path).display(),
                        allowed.join(", ")
                    ));
                }
            }
        }
    }

    // Semantic relation checks: context consistency, planning consistency,
    // lifecycle consistency, body hygiene, and title collisions.
    let mut process_contexts: BTreeMap<String, String> = BTreeMap::new();
    let mut command_processes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut policy_processes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (process_id, (process_fm, _)) in &records_by_id {
        if string_field(process_fm, "type").as_deref() != Some("Process") {
            continue;
        }
        if let Some(context) = single_wikilink_id(process_fm, "context", &id_by_stem) {
            process_contexts.insert(process_id.clone(), context);
        }
        for command_id in linked_ids(process_fm, "commands", &id_by_stem) {
            command_processes
                .entry(command_id)
                .or_default()
                .insert(process_id.clone());
        }
        for policy_id in linked_ids(process_fm, "policies", &id_by_stem) {
            policy_processes
                .entry(policy_id)
                .or_default()
                .insert(process_id.clone());
        }
    }
    for (story_id, story_ac_ids) in acceptance_criteria_by_story(&records_by_id, &id_by_stem) {
        let Some((story_fm, story_path)) = records_by_id.get(&story_id) else {
            continue;
        };
        let mut expected_rules = BTreeSet::new();
        let mut expected_processes = BTreeSet::new();
        for ac_id in story_ac_ids {
            let Some((ac_fm, _)) = records_by_id.get(&ac_id) else {
                continue;
            };
            expected_rules.extend(
                linked_ids(ac_fm, "verifies", &id_by_stem)
                    .into_iter()
                    .filter(|id| id.starts_with("RULE-")),
            );
            for use_id in linked_ids(ac_fm, "uses", &id_by_stem) {
                if use_id.starts_with("CMD-") {
                    if let Some(processes) = command_processes.get(&use_id) {
                        expected_processes.extend(processes.iter().cloned());
                    }
                } else if use_id.starts_with("POL-")
                    && let Some(processes) = policy_processes.get(&use_id)
                {
                    expected_processes.extend(processes.iter().cloned());
                }
            }
        }
        let actual_rules = linked_ids(story_fm, "rules", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("RULE-"))
            .collect::<BTreeSet<_>>();
        let actual_processes = linked_ids(story_fm, "processes", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("PROC-"))
            .collect::<BTreeSet<_>>();
        let source = relative_to(root, story_path);
        compare_sets(
            &mut report,
            &source,
            "rules",
            &actual_rules,
            &expected_rules,
            &format!("acceptance criteria of `{story_id}`"),
        );
        compare_sets(
            &mut report,
            &source,
            "processes",
            &actual_processes,
            &expected_processes,
            &format!("acceptance criteria of `{story_id}`"),
        );
    }

    let mut model_titles: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (record_id, (frontmatter, _)) in &records_by_id {
        if matches!(
            string_field(frontmatter, "type").as_deref(),
            Some("Process" | "Command" | "Event")
        ) && let Some(title) = string_field(frontmatter, "title")
        {
            model_titles
                .entry(title)
                .or_default()
                .push(record_id.clone());
        }
    }

    for (path, content, frontmatter) in &parsed {
        let Some(frontmatter) = frontmatter else {
            continue;
        };
        let Some(typ) = string_field(frontmatter, "type") else {
            continue;
        };
        let source = relative_to(root, path);
        let body = body_after_frontmatter(content);
        match typ.as_str() {
            "BoundedContext" => {
                let kind = string_field(frontmatter, "kind");
                let has_subdomain =
                    single_wikilink_id(frontmatter, "subdomain", &id_by_stem).is_some();
                if kind.as_deref() == Some("internal") && !has_subdomain {
                    report.findings.push(format!(
                        "{source}: internal bounded context requires `subdomain`"
                    ));
                }
                if kind.as_deref() == Some("external") && has_subdomain {
                    report.findings.push(format!(
                        "{source}: external bounded context must not link a `subdomain`"
                    ));
                }
            }
            "Term" => {
                if let Some(value_range) = string_field(frontmatter, "value_range") {
                    let repeated: Vec<String> = frontmatter
                        .get("states")
                        .and_then(serde_yaml_ng::Value::as_sequence)
                        .map(|states| {
                            states
                                .iter()
                                .filter_map(serde_yaml_ng::Value::as_str)
                                .filter(|state| {
                                    !state.trim().is_empty() && contains_word(&value_range, state)
                                })
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default();
                    if !repeated.is_empty() {
                        report.findings.push(format!(
                            "{source}: `value_range` repeats lifecycle state(s) {}; list states only in `states`",
                            repeated.join(", ")
                        ));
                    }
                }
            }
            "Decision" => {
                let decision_id =
                    string_field(frontmatter, "id").unwrap_or_else(|| "<unknown>".to_string());
                for question_id in linked_ids(frontmatter, "resolves", &id_by_stem) {
                    if let Some((question_fm, _)) = records_by_id.get(&question_id)
                        && string_field(question_fm, "type").as_deref() == Some("Question")
                        && string_field(question_fm, "status").as_deref() == Some("open")
                    {
                        report.findings.push(format!(
                            "{source}: Question `{question_id}` is resolved by `{decision_id}` but still has status `open`; set it to `answered`"
                        ));
                    }
                }
            }
            "Epic" => {
                if let Some(title) = string_field(frontmatter, "title")
                    && let Some(collisions) = model_titles.get(&title)
                {
                    report.findings.push(format!(
                        "{source}: Epic title `{title}` duplicates model record title ({}); name the epic as a user-outcome bracket",
                        collisions.join(", ")
                    ));
                }
            }
            "Story" | "Vision" => {
                let mut frontmatter_links = BTreeSet::new();
                collect_frontmatter_link_targets(frontmatter, &mut frontmatter_links);
                let repeated: BTreeSet<String> = extract_wikilinks(&body)
                    .into_iter()
                    .filter_map(|target| {
                        let resolved = normalize_link_target(&target).to_string();
                        frontmatter_links.contains(&resolved).then_some(resolved)
                    })
                    .collect();
                if !repeated.is_empty() {
                    report.findings.push(format!(
                        "{source}: body repeats frontmatter link(s) {}; link once in frontmatter",
                        repeated
                            .iter()
                            .map(|target| format!("[[{target}]]"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
                if typ == "Story" {
                    let mut copied = BTreeSet::new();
                    for rule_id in linked_ids(frontmatter, "rules", &id_by_stem) {
                        let Some((rule_fm, _)) = records_by_id.get(&rule_id) else {
                            continue;
                        };
                        for text in [
                            string_field(rule_fm, "title"),
                            string_field(rule_fm, "description"),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            let trimmed = text.trim();
                            if trimmed.len() >= 4
                                && body.contains(trimmed)
                                && copied.insert((rule_id.clone(), trimmed.to_string()))
                            {
                                report.findings.push(format!(
                                    "{source}: Story body copies `Rule` `{rule_id}` text (`{trimmed}`); keep rule text in the Rule record"
                                ));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Validate Command.context and Event.context against their Process.context.
    for (process_id, (process_fm, _)) in &records_by_id {
        if string_field(process_fm, "type").as_deref() != Some("Process") {
            continue;
        }
        let Some(process_context) = single_wikilink_id(process_fm, "context", &id_by_stem) else {
            continue;
        };
        for command_id in linked_ids(process_fm, "commands", &id_by_stem) {
            let Some((command_fm, command_path)) = records_by_id.get(&command_id) else {
                continue;
            };
            if string_field(command_fm, "type").as_deref() != Some("Command") {
                continue;
            }
            match single_wikilink_id(command_fm, "context", &id_by_stem) {
                Some(context) if context == process_context => {}
                Some(context) => report.findings.push(format!(
                    "{}: Command `{command_id}` context `{context}` differs from process `{process_id}` context `{process_context}`",
                    relative_to(root, command_path)
                )),
                None => report.findings.push(format!(
                    "{}: Command `{command_id}` in process `{process_id}` has no `context` matching `{process_context}`",
                    relative_to(root, command_path)
                )),
            }
        }
    }
    for (event_id, (event_fm, event_path)) in &records_by_id {
        if string_field(event_fm, "type").as_deref() != Some("Event") {
            continue;
        }
        let Some(process_id) = single_wikilink_id(event_fm, "process", &id_by_stem) else {
            continue;
        };
        let Some(process_context) = process_contexts.get(&process_id) else {
            continue;
        };
        match single_wikilink_id(event_fm, "context", &id_by_stem) {
            Some(context) if context == *process_context => {}
            Some(context) => report.findings.push(format!(
                "{}: Event `{event_id}` context `{context}` differs from process `{process_id}` context `{process_context}`",
                relative_to(root, event_path)
            )),
            None => report.findings.push(format!(
                "{}: Event `{event_id}` in process `{process_id}` has no `context` matching `{process_context}`",
                relative_to(root, event_path)
            )),
        }
    }

    // vaultdb resolves wikilinks by the target record's filename stem, also
    // when it is path-qualified. The immutable `id` in frontmatter is not a
    // link target when the file carries a slug.
    for (path, content, _) in &parsed {
        for target in extract_wikilinks(content) {
            let resolved = target.rsplit('/').next().unwrap_or(&target);
            if !names.contains_key(resolved) {
                report.findings.push(format!(
                    "{}: unresolved wikilink [[{target}]]",
                    path.strip_prefix(root).unwrap_or(path).display()
                ));
            }
        }
    }

    if run_external {
        check_with_vaultdb(root, &mut report)?;
    }

    Ok(report)
}

const ROOT_CONVENTION_FIELDS: &[&str] = &[
    "id",
    "type",
    "title",
    "description",
    "owner",
    "status",
    "confidence",
    "tags",
];

const ROOT_CONVENTION_REQUIRED: &[&str] = &[
    "id",
    "type",
    "title",
    "description",
    "owner",
    "status",
    "confidence",
];

fn check_schema_record(
    schema: &serde_yaml_ng::Value,
    folder: &str,
    frontmatter: &serde_yaml_ng::Value,
    relative: &Path,
    report: &mut Report,
) {
    let collection = if folder.is_empty() {
        None
    } else {
        schema.get("collections").and_then(|c| c.get(folder))
    };
    let allowed: Option<BTreeSet<String>> = if folder.is_empty() {
        Some(
            ROOT_CONVENTION_FIELDS
                .iter()
                .map(|s| s.to_string())
                .collect(),
        )
    } else {
        collection
            .and_then(|spec| spec.get("fields"))
            .and_then(serde_yaml_ng::Value::as_mapping)
            .map(|fields| {
                fields
                    .keys()
                    .filter_map(serde_yaml_ng::Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
    };
    if let Some(allowed) = allowed
        && let Some(map) = frontmatter.as_mapping()
    {
        let collection_label = if folder.is_empty() { "<root>" } else { folder };
        for key in map.keys() {
            let Some(field) = key.as_str() else {
                continue;
            };
            if !allowed.contains(field) {
                report.findings.push(format!(
                    "{}: unknown frontmatter field `{field}` for collection `{collection_label}`",
                    relative.display()
                ));
            }
        }
    }
    let required_fields: Vec<String> = if folder.is_empty() {
        ROOT_CONVENTION_REQUIRED
            .iter()
            .map(|field| field.to_string())
            .collect()
    } else {
        collection
            .and_then(|spec| spec.get("required"))
            .and_then(serde_yaml_ng::Value::as_sequence)
            .map(|required| {
                required
                    .iter()
                    .filter_map(serde_yaml_ng::Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    for field in required_fields {
        let missing = match frontmatter.get(&field) {
            None => true,
            Some(value) => value.is_null() || value.as_str().is_some_and(str::is_empty),
        };
        if missing {
            report.findings.push(format!(
                "{}: required frontmatter field `{field}` is missing or empty",
                relative.display()
            ));
        }
    }
    let Some(spec) = collection else {
        return;
    };
    if let Some(fields) = spec
        .get("fields")
        .and_then(serde_yaml_ng::Value::as_mapping)
    {
        for (name, field_schema) in fields {
            let Some(field) = name.as_str() else {
                continue;
            };
            let Some(actual) = frontmatter.get(field) else {
                continue;
            };
            let Some(enum_values) = field_schema
                .get("enum")
                .and_then(serde_yaml_ng::Value::as_sequence)
            else {
                continue;
            };
            if let Some(value) = actual.as_str() {
                let allowed: BTreeSet<&str> = enum_values
                    .iter()
                    .filter_map(serde_yaml_ng::Value::as_str)
                    .collect();
                if !allowed.contains(value) {
                    report.findings.push(format!(
                        "{}: field `{field}` value `{value}` must be one of: {}",
                        relative.display(),
                        allowed.into_iter().collect::<Vec<_>>().join(", ")
                    ));
                }
            }
        }
    }
}

fn check_embedded_contract(project_root: &Path, root: &Path, report: &mut Report) -> Result<()> {
    for (relative, asset, label) in [
        (
            "vaultdb-schema.yaml",
            "addons/knowledge/vaultdb-schema.yaml",
            "schema",
        ),
        (
            "CONVENTIONS.md",
            "addons/knowledge/CONVENTIONS.md",
            "conventions",
        ),
    ] {
        let Some(expected) = crate::config::embedded::Assets::get_str(asset) else {
            continue;
        };
        let path = root.join(relative);
        if !path.is_file() {
            continue;
        }
        let actual =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        if actual != expected {
            report.findings.push(format!(
                "knowledge/{relative} differs from the embedded knowledge {label}; run the knowledge addon refresh"
            ));
        }
    }
    for name in KNOWLEDGE_TEMPLATES {
        let asset = format!("addons/knowledge/templates/{name}");
        let Some(expected) = crate::config::embedded::Assets::get_str(&asset) else {
            continue;
        };
        let path = root.join(".templates").join(name);
        let actual = std::fs::read_to_string(&path).unwrap_or_default();
        if actual != expected {
            report.findings.push(format!(
                "knowledge/.templates/{name} differs from the embedded template; run the knowledge addon refresh"
            ));
        }
    }
    let kokomo_root = project_root.join("kokomo");
    if kokomo_root.is_dir() {
        for relative in crate::config::embedded::KokomoAssets::iter() {
            let relative = relative.as_ref();
            let Some(file) = crate::config::embedded::KokomoAssets::get(relative) else {
                continue;
            };
            let path = kokomo_root.join(relative);
            let expected = file.data.as_ref();
            let actual = std::fs::read(&path).ok();
            if actual.as_deref() != Some(expected) {
                report.findings.push(format!(
                    "kokomo/{relative} differs from the embedded Kokomo suite; run `givn skills sync`"
                ));
            }
        }
    }
    if crate::config::overlay::load_effective_at(project_root)
        .map(|manifest| manifest.addons.knowledge)
        .unwrap_or(false)
    {
        check_kokomo_target_copies(project_root, report)?;
    }
    Ok(())
}

/// Validate the managed Kokomo skill directories copied into the configured
/// agent targets. Only directories carrying `.givn-kokomo` are managed copies;
/// a same-named project-owned skill is preserved by sync and skipped here.
fn check_kokomo_target_copies(project_root: &Path, report: &mut Report) -> Result<()> {
    let targets = crate::config::overlay::load_skills_targets(project_root)?;
    let configured = targets.into_iter().collect::<BTreeSet<_>>();
    let mut embedded_skills: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for relative in crate::config::embedded::KokomoAssets::iter() {
        let relative = relative.as_ref();
        let Some(rest) = relative.strip_prefix("skills/") else {
            continue;
        };
        let Some((name, file)) = rest.split_once('/') else {
            continue;
        };
        if name.is_empty() || file.is_empty() {
            continue;
        }
        embedded_skills
            .entry(name.to_string())
            .or_default()
            .push(relative.to_string());
    }
    for files in embedded_skills.values_mut() {
        files.sort();
    }

    for target in crate::skills::targets::AgentTarget::ALL {
        if !configured.contains(target.name()) {
            continue;
        }
        let target_dir = project_root.join(target.dir());
        for (name, files) in &embedded_skills {
            let dest_dir = target_dir.join("skills").join(name);
            let marker = dest_dir.join(".givn-kokomo");
            if dest_dir.exists() && !marker.exists() {
                continue;
            }
            if !dest_dir.exists() {
                report.findings.push(format!(
                    "{}/skills/{name} is missing from the Kokomo skill copy; run `givn skills sync`",
                    target.dir()
                ));
                continue;
            }
            let mut expected_files = BTreeSet::new();
            for relative in files {
                let expected_path = target_dir.join(relative);
                let expected = crate::config::embedded::KokomoAssets::get(relative)
                    .map(|file| file.data.into_owned())
                    .unwrap_or_default();
                let relative_in_skill = relative
                    .strip_prefix(&format!("skills/{name}/"))
                    .unwrap_or(relative);
                expected_files.insert(relative_in_skill.to_string());
                let actual = std::fs::read(&expected_path).ok();
                if actual.as_deref() != Some(expected.as_slice()) {
                    report.findings.push(format!(
                        "{} differs from the embedded Kokomo suite; run `givn skills sync`",
                        relative_to(project_root, &expected_path)
                    ));
                }
            }
            let mut actual_files = Vec::new();
            collect_relative_files(&dest_dir, &dest_dir, &mut actual_files)?;
            for relative in actual_files {
                if relative == ".givn-kokomo" || expected_files.contains(&relative) {
                    continue;
                }
                let path = dest_dir.join(&relative);
                report.findings.push(format!(
                    "{} is not part of the embedded Kokomo skill copy; run `givn skills sync`",
                    relative_to(project_root, &path)
                ));
            }
        }
    }
    Ok(())
}

fn collect_relative_files(dir: &Path, base: &Path, out: &mut Vec<String>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_relative_files(&path, base, out)?;
        } else if path.is_file() {
            let relative = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.push(relative);
        }
    }
    Ok(())
}

#[derive(Debug)]
struct ParsedScenario {
    name: String,
    tags: BTreeSet<String>,
}

#[derive(Debug)]
struct ParsedFeature {
    file: PathBuf,
    scenarios: Vec<ParsedScenario>,
}

#[derive(Debug, Default)]
struct UsecaseIndexFields {
    actors: BTreeSet<String>,
    capabilities: BTreeSet<String>,
    rules: BTreeSet<String>,
    acceptance_criteria: BTreeSet<String>,
    delivers: BTreeSet<String>,
}

#[derive(Debug, Default)]
struct SyncReport {
    written: Vec<PathBuf>,
    unchanged: usize,
}

#[derive(Debug)]
struct SpecRoot {
    specs: PathBuf,
    change: Option<String>,
}

#[derive(Debug)]
struct ContractCandidate {
    directory: PathBuf,
    contract_path: PathBuf,
    change: Option<String>,
}

type ContractCandidates = BTreeMap<String, Vec<ContractCandidate>>;

fn relative_to(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn arc42_enabled(project_root: &Path) -> bool {
    crate::config::overlay::load_effective_at(project_root)
        .map(|manifest| manifest.addons.arc42)
        .unwrap_or(false)
}

/// In knowledge-base mode, chapter 03 is a linked view of the bounded contexts
/// in the vault. Enforce that the durable chapter names every BC record and
/// points at the vault instead of silently omitting the domain structure.
fn check_arc42_knowledge_refs(
    project_root: &Path,
    knowledge_root: &Path,
    arc42_enabled: bool,
    report: &mut Report,
) -> Result<()> {
    if !arc42_enabled {
        return Ok(());
    }
    let chapter = project_root
        .join("docs")
        .join("arc42")
        .join("03-context-and-scope.md");
    if !chapter.is_file() {
        return Ok(());
    }
    let mut bc_ids = BTreeSet::new();
    let bc_dir = knowledge_root.join("bounded-contexts");
    if bc_dir.is_dir() {
        for entry in
            std::fs::read_dir(&bc_dir).with_context(|| format!("read {}", bc_dir.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md") {
                continue;
            }
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("read {}", path.display()))?;
            let Some(frontmatter) = parse_frontmatter(&content)? else {
                continue;
            };
            if string_field(&frontmatter, "type").as_deref() == Some("BoundedContext")
                && let Some(id) = string_field(&frontmatter, "id")
            {
                bc_ids.insert(id);
            }
        }
    }
    if bc_ids.is_empty() {
        return Ok(());
    }
    let content =
        std::fs::read_to_string(&chapter).with_context(|| format!("read {}", chapter.display()))?;
    let relative = relative_to(project_root, &chapter);
    if !content.to_ascii_lowercase().contains("## bounded contexts") {
        return Ok(());
    }
    if !content.contains("knowledge/bounded-contexts/") {
        report.findings.push(format!(
            "{relative}: does not link to the knowledge vault under `knowledge/bounded-contexts/`"
        ));
    }
    for id in bc_ids {
        if !contains_id_token(&content, &id) {
            report.findings.push(format!(
                "{relative}: does not reference bounded context `{id}` from knowledge/bounded-contexts/"
            ));
        }
    }
    Ok(())
}

fn contains_id_token(content: &str, id: &str) -> bool {
    content.match_indices(id).any(|(start, _)| {
        let before = content[..start].chars().next_back();
        let after = content[start + id.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_alphanumeric())
            && !after.is_some_and(|c| c.is_ascii_alphanumeric())
    })
}

fn discover_contracts(
    project_root: &Path,
    active_change: Option<&str>,
) -> Result<(Vec<SpecRoot>, ContractCandidates)> {
    let mut spec_roots = vec![SpecRoot {
        specs: project_root.join("givn/specs"),
        change: None,
    }];
    let changes_root = project_root.join("givn/changes");
    if let Some(change) = active_change {
        let specs = changes_root.join(change).join("specs");
        if specs.is_dir() {
            spec_roots.push(SpecRoot {
                specs,
                change: Some(change.to_string()),
            });
        }
    } else if changes_root.is_dir() {
        let mut entries = std::fs::read_dir(&changes_root)?
            .filter_map(Result::ok)
            .collect::<Vec<_>>();
        entries.sort_by_key(|entry| entry.path());
        for entry in entries {
            let specs = entry.path().join("specs");
            if specs.is_dir() {
                spec_roots.push(SpecRoot {
                    specs,
                    change: Some(entry.file_name().to_string_lossy().into_owned()),
                });
            }
        }
    }
    let mut contracts_by_uc: ContractCandidates = BTreeMap::new();
    for spec_root in &spec_roots {
        if !spec_root.specs.is_dir() {
            continue;
        }
        let mut entries = std::fs::read_dir(&spec_root.specs)?
            .filter_map(Result::ok)
            .collect::<Vec<_>>();
        entries.sort_by_key(|entry| entry.path());
        for entry in entries {
            let directory = entry.path();
            if !directory.is_dir() {
                continue;
            }
            let Some(name) = directory.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !name.starts_with("uc-") || !directory.join("usecase.md").is_file() {
                continue;
            }
            contracts_by_uc
                .entry(name.to_ascii_uppercase())
                .or_default()
                .push(ContractCandidate {
                    contract_path: directory.join("usecase.md"),
                    directory,
                    change: spec_root.change.clone(),
                });
        }
    }
    Ok((spec_roots, contracts_by_uc))
}

fn collect_parsed_features(
    project_root: &Path,
    specs: &Path,
    report: &mut Report,
) -> Result<Vec<ParsedFeature>> {
    let mut files = crate::gherkin::parse::collect_feature_files(specs);
    files.sort();
    let mut out = Vec::new();
    for file in files {
        let text =
            std::fs::read_to_string(&file).with_context(|| format!("read {}", file.display()))?;
        match gherkin::Feature::parse(&text, gherkin::GherkinEnv::default()) {
            Ok(feature) => {
                let scenarios = feature
                    .scenarios
                    .iter()
                    .map(|scenario| ParsedScenario {
                        name: scenario.name.clone(),
                        tags: scenario
                            .tags
                            .iter()
                            .map(|tag| tag.trim_start_matches('@').to_string())
                            .collect(),
                    })
                    .collect();
                out.push(ParsedFeature { file, scenarios });
            }
            Err(error) => report.findings.push(format!(
                "{}: failed to parse feature: {error}",
                relative_to(project_root, &file)
            )),
        }
    }
    Ok(out)
}

fn collect_acceptance_tags(features: &[ParsedFeature]) -> BTreeMap<String, BTreeSet<PathBuf>> {
    let mut acceptance_tags: BTreeMap<String, BTreeSet<PathBuf>> = BTreeMap::new();
    for feature in features {
        for scenario in &feature.scenarios {
            for tag in scenario.tags.iter().filter(|tag| tag.starts_with("AC-")) {
                acceptance_tags
                    .entry(tag.clone())
                    .or_default()
                    .insert(feature.file.clone());
            }
        }
    }
    acceptance_tags
}

fn collect_e2e_titles_by_file(features: &[ParsedFeature]) -> BTreeMap<PathBuf, BTreeSet<String>> {
    let mut out: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    for feature in features {
        let titles = out.entry(feature.file.clone()).or_default();
        for scenario in &feature.scenarios {
            if scenario.tags.contains("e2e") {
                titles.insert(scenario.name.clone());
            }
        }
    }
    out
}

fn derive_usecase_index_fields(
    document: &crate::gherkin::usecase_md::UsecaseDoc,
    contract_dirs: &[PathBuf],
    acceptance_tags: &BTreeMap<String, BTreeSet<PathBuf>>,
    ac_stories: &BTreeMap<String, BTreeSet<String>>,
) -> UsecaseIndexFields {
    let actors = document
        .actors
        .iter()
        .flat_map(|actor| extract_prefixed_ids(actor, "ACT-"))
        .collect();
    let rules = document
        .rules
        .iter()
        .flat_map(|rule| extract_prefixed_ids(rule, "RULE-"))
        .collect();
    let capabilities = document
        .interactions
        .iter()
        .map(|interaction| interaction.capability.clone())
        .collect();
    let acceptance_criteria: BTreeSet<String> = acceptance_tags
        .iter()
        .filter(|(_, files)| {
            files.iter().any(|file| {
                contract_dirs
                    .iter()
                    .any(|directory| file.starts_with(directory))
            })
        })
        .map(|(id, _)| id.clone())
        .collect();
    let mut delivers = BTreeSet::new();
    for ac_id in &acceptance_criteria {
        if let Some(stories) = ac_stories.get(ac_id) {
            delivers.extend(stories.iter().cloned());
        }
    }
    UsecaseIndexFields {
        actors,
        capabilities,
        rules,
        acceptance_criteria,
        delivers,
    }
}

fn check_givn_contracts(
    project_root: &Path,
    root: &Path,
    active_change: Option<&str>,
    report: &mut Report,
) -> Result<()> {
    let (spec_roots, contracts_by_uc) = discover_contracts(project_root, active_change)?;
    for (uc_id, candidates) in &contracts_by_uc {
        let active = candidates
            .iter()
            .filter(|candidate| candidate.change.is_some())
            .collect::<Vec<_>>();
        if active.len() > 1 {
            let paths = active
                .iter()
                .map(|candidate| {
                    format!(
                        "{} (change `{}`)",
                        relative_to(project_root, &candidate.contract_path),
                        candidate.change.as_deref().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            report.findings.push(format!(
                "use-case contract `{uc_id}` is defined by multiple active changes: {paths}; keep one active delta"
            ));
        }
    }

    let mut features = Vec::new();
    for spec_root in &spec_roots {
        if spec_root.specs.is_dir() {
            features.extend(collect_parsed_features(
                project_root,
                &spec_root.specs,
                report,
            )?);
        }
    }
    for feature in &features {
        for scenario in &feature.scenarios {
            for tag in &scenario.tags {
                if is_scenario_relation_tag(tag) {
                    report.findings.push(format!(
                        "{}: scenario `{}` carries relation tag `@{tag}`; Gherkin scenarios carry only `@AC-*` tags and relations live in the AcceptanceCriterion record",
                        relative_to(project_root, &feature.file),
                        scenario.name
                    ));
                }
            }
        }
    }
    let acceptance_tags = collect_acceptance_tags(&features);
    let e2e_titles_by_file = collect_e2e_titles_by_file(&features);

    let mut id_by_stem: BTreeMap<String, String> = BTreeMap::new();
    let mut records: Vec<(PathBuf, serde_yaml_ng::Value)> = Vec::new();
    let mut files = Vec::new();
    collect_markdown(root, &mut files)?;
    files.sort();
    for path in files {
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Some(frontmatter) = parse_frontmatter(&content)? else {
            continue;
        };
        if let (Some(id), Some(stem)) = (
            string_field(&frontmatter, "id"),
            path.file_stem().and_then(|s| s.to_str()),
        ) {
            id_by_stem.insert(stem.to_string(), id);
        }
        records.push((path, frontmatter));
    }
    let mut ac_stories: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, frontmatter) in &records {
        if string_field(frontmatter, "type").as_deref() != Some("AcceptanceCriterion") {
            continue;
        }
        let Some(ac_id) = string_field(frontmatter, "id") else {
            continue;
        };
        let stories = linked_ids(frontmatter, "story", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("ST-"))
            .collect::<BTreeSet<_>>();
        ac_stories.insert(ac_id, stories);
    }

    let mut parsed_docs: BTreeMap<PathBuf, crate::gherkin::usecase_md::UsecaseDoc> =
        BTreeMap::new();
    for candidates in contracts_by_uc.values() {
        let contract_dirs = candidates
            .iter()
            .map(|candidate| candidate.directory.clone())
            .collect::<Vec<_>>();
        for candidate in candidates {
            let contract_path = &candidate.contract_path;
            let relative = relative_to(project_root, contract_path);
            let text = std::fs::read_to_string(contract_path)
                .with_context(|| format!("read {}", contract_path.display()))?;
            let document = match crate::gherkin::usecase_md::parse_usecase_md(&text) {
                Ok(document) => document,
                Err(error) => {
                    report
                        .findings
                        .push(format!("{relative}: invalid use-case contract: {error}"));
                    continue;
                }
            };
            let interaction_capabilities: BTreeSet<String> = document
                .interactions
                .iter()
                .map(|interaction| interaction.capability.clone())
                .collect();
            let declared_capabilities: BTreeSet<String> =
                document.capabilities.iter().cloned().collect();
            compare_sets(
                report,
                &relative,
                "capabilities",
                &declared_capabilities,
                &interaction_capabilities,
                "the `## Interactions` inventory",
            );
            for capability in &interaction_capabilities {
                let expected: BTreeSet<String> = document
                    .interactions
                    .iter()
                    .filter(|interaction| &interaction.capability == capability)
                    .map(|interaction| interaction.e2e_scenario.clone())
                    .collect();
                let mut found = false;
                let mut actual = BTreeSet::new();
                for directory in &contract_dirs {
                    let feature_path = directory.join(format!("{capability}.feature"));
                    if let Some(titles) = e2e_titles_by_file.get(&feature_path) {
                        found = true;
                        actual.extend(titles.iter().cloned());
                    }
                }
                if !found {
                    report.findings.push(format!(
                        "{relative}: capability `{capability}` has no feature file `{capability}.feature` in the use-case directory"
                    ));
                    continue;
                }
                compare_sets(
                    report,
                    &relative,
                    &format!("e2e scenarios for capability `{capability}`"),
                    &actual,
                    &expected,
                    "the `## Interactions` inventory",
                );
            }
            parsed_docs.insert(contract_path.clone(), document);
        }
    }

    for (path, frontmatter) in &records {
        if string_field(frontmatter, "type").as_deref() != Some("UseCase") {
            continue;
        }
        let Some(id) = string_field(frontmatter, "id") else {
            continue;
        };
        let directory = id.to_ascii_lowercase();
        let source = relative_to(root, path);
        let Some(candidates) = contracts_by_uc.get(&id.to_ascii_uppercase()) else {
            report.findings.push(format!(
                "{source}: canonical use-case contract for `{directory}` is missing from the Givn spec corpus"
            ));
            continue;
        };
        let candidate = candidates
            .iter()
            .rev()
            .find(|candidate| candidate.change.is_some())
            .or_else(|| candidates.last())
            .expect("contract candidates are non-empty");
        let contract_path = &candidate.contract_path;
        let Some(document) = parsed_docs.get(contract_path) else {
            continue;
        };
        let contract_dirs = candidates
            .iter()
            .map(|candidate| candidate.directory.clone())
            .collect::<Vec<_>>();
        let expected =
            derive_usecase_index_fields(document, &contract_dirs, &acceptance_tags, &ac_stories);
        let index_actors = linked_ids(frontmatter, "actors", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("ACT-"))
            .collect::<BTreeSet<_>>();
        let index_rules = linked_ids(frontmatter, "rules", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("RULE-"))
            .collect::<BTreeSet<_>>();
        let index_capabilities = string_list_field(frontmatter, "capabilities");
        let index_acceptance_criteria = linked_ids(frontmatter, "acceptance_criteria", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("AC-"))
            .collect::<BTreeSet<_>>();
        let index_delivers = linked_ids(frontmatter, "delivers", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("ST-"))
            .collect::<BTreeSet<_>>();
        let context = relative_to(project_root, contract_path);
        compare_sets(
            report,
            &source,
            "actors",
            &index_actors,
            &expected.actors,
            &context,
        );
        compare_sets(
            report,
            &source,
            "rules",
            &index_rules,
            &expected.rules,
            &context,
        );
        compare_sets(
            report,
            &source,
            "capabilities",
            &index_capabilities,
            &expected.capabilities,
            &context,
        );
        compare_sets(
            report,
            &source,
            "acceptance_criteria",
            &index_acceptance_criteria,
            &expected.acceptance_criteria,
            &context,
        );
        compare_sets(
            report,
            &source,
            "delivers",
            &index_delivers,
            &expected.delivers,
            &context,
        );
    }

    let uc_index_ids = records
        .iter()
        .filter(|(_, frontmatter)| string_field(frontmatter, "type").as_deref() == Some("UseCase"))
        .filter_map(|(_, frontmatter)| string_field(frontmatter, "id"))
        .collect::<BTreeSet<_>>();
    for (index_id, candidates) in &contracts_by_uc {
        if uc_index_ids.contains(index_id) {
            continue;
        }
        for candidate in candidates {
            report.findings.push(format!(
                "{}: canonical use-case contract has no knowledge usecase index record `{index_id}`",
                relative_to(project_root, &candidate.contract_path)
            ));
        }
    }

    if !acceptance_tags.is_empty() {
        let acceptance_criterion_ids = records
            .iter()
            .filter(|(_, frontmatter)| {
                string_field(frontmatter, "type").as_deref() == Some("AcceptanceCriterion")
            })
            .filter_map(|(_, frontmatter)| string_field(frontmatter, "id"))
            .collect::<BTreeSet<_>>();
        for (path, frontmatter) in &records {
            if string_field(frontmatter, "type").as_deref() != Some("AcceptanceCriterion") {
                continue;
            }
            let Some(id) = string_field(frontmatter, "id") else {
                continue;
            };
            let source = relative_to(root, path);
            if !acceptance_tags.contains_key(&id) {
                report.findings.push(format!(
                    "{source}: acceptance criterion has no Gherkin scenario tagged @{id} in the Givn spec corpus"
                ));
            }
        }
        for (id, files) in &acceptance_tags {
            if acceptance_criterion_ids.contains(id) {
                continue;
            }
            let context = files
                .iter()
                .map(|file| relative_to(project_root, file))
                .collect::<Vec<_>>()
                .join(", ");
            report.findings.push(format!(
                "feature scenario @{id} in {context} has no knowledge acceptance criterion record"
            ));
        }
    }

    let mut change_ids: BTreeMap<String, String> = BTreeMap::new();
    for (path, frontmatter) in &records {
        if string_field(frontmatter, "type").as_deref() != Some("Change") {
            continue;
        }
        let source = relative_to(root, path);
        if let Some(change_id) = string_field(frontmatter, "change_id")
            && !change_id.trim().is_empty()
        {
            let change_id = change_id.trim();
            if let Err(error) = crate::state::validate_id(change_id) {
                report
                    .findings
                    .push(format!("{source}: invalid `change_id`: {error}"));
            }
            if let Some(previous) = change_ids.insert(change_id.to_string(), source.clone()) {
                report.findings.push(format!(
                    "{source}: duplicate `change_id` `{change_id}` (also in {previous})"
                ));
            }
        }
    }
    Ok(())
}

/// Execute `givn knowledge sync`: regenerate the Givn-owned UseCase index
/// records from the canonical use-case contracts, the `@AC-*` feature tags,
/// and the AcceptanceCriterion story links.
pub fn run_sync() -> Result<()> {
    let project_root = std::env::current_dir()?;
    let root = project_root.join("knowledge");
    if !root.is_dir() {
        bail!("knowledge/ not found; run `givn addons enable knowledge` first");
    }
    let report = sync_knowledge(&project_root, &root)?;
    for path in &report.written {
        println!("  updated {}", relative_to(&project_root, path));
    }
    if report.written.is_empty() {
        println!(
            "knowledge sync: {} use-case index record(s) unchanged",
            report.unchanged
        );
    } else {
        println!(
            "knowledge sync: {} updated, {} unchanged",
            report.written.len(),
            report.unchanged
        );
    }
    Ok(())
}

fn sync_knowledge(project_root: &Path, root: &Path) -> Result<SyncReport> {
    let (spec_roots, contracts_by_uc) = discover_contracts(project_root, None)?;
    let mut parse_report = Report::default();
    let mut features = Vec::new();
    for spec_root in &spec_roots {
        if spec_root.specs.is_dir() {
            features.extend(collect_parsed_features(
                project_root,
                &spec_root.specs,
                &mut parse_report,
            )?);
        }
    }
    if !parse_report.findings.is_empty() {
        bail!(
            "knowledge sync cannot read the Givn spec corpus:\n{}",
            parse_report.findings.join("\n")
        );
    }
    let acceptance_tags = collect_acceptance_tags(&features);

    let mut vault_records: Vec<(PathBuf, serde_yaml_ng::Value)> = Vec::new();
    let mut files = Vec::new();
    collect_markdown(root, &mut files)?;
    files.sort();
    for path in files {
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Some(frontmatter) = parse_frontmatter(&content)? else {
            continue;
        };
        vault_records.push((path, frontmatter));
    }
    let mut id_by_stem: BTreeMap<String, String> = BTreeMap::new();
    let mut stem_by_id: BTreeMap<String, String> = BTreeMap::new();
    for (path, frontmatter) in &vault_records {
        if let (Some(id), Some(stem)) = (
            string_field(frontmatter, "id"),
            path.file_stem().and_then(|s| s.to_str()),
        ) {
            id_by_stem.insert(stem.to_string(), id.clone());
            stem_by_id.insert(id, stem.to_string());
        }
    }
    let mut ac_stories: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut usecase_records: BTreeMap<String, Vec<(PathBuf, serde_yaml_ng::Value)>> =
        BTreeMap::new();
    for (path, frontmatter) in &vault_records {
        let Some(id) = string_field(frontmatter, "id") else {
            continue;
        };
        match string_field(frontmatter, "type").as_deref() {
            Some("AcceptanceCriterion") => {
                let stories = linked_ids(frontmatter, "story", &id_by_stem)
                    .into_iter()
                    .filter(|id| id.starts_with("ST-"))
                    .collect::<BTreeSet<_>>();
                ac_stories.insert(id, stories);
            }
            Some("UseCase") => {
                usecase_records
                    .entry(id)
                    .or_default()
                    .push((path.clone(), frontmatter.clone()));
            }
            _ => {}
        }
    }

    let mut plans: Vec<(PathBuf, String)> = Vec::new();
    let mut unchanged = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for (uc_id, candidates) in &contracts_by_uc {
        let active = candidates
            .iter()
            .filter(|candidate| candidate.change.is_some())
            .collect::<Vec<_>>();
        if active.len() > 1 {
            let paths = active
                .iter()
                .map(|candidate| relative_to(project_root, &candidate.contract_path))
                .collect::<Vec<_>>()
                .join(", ");
            errors.push(format!(
                "use-case contract `{uc_id}` is defined by multiple active changes: {paths}"
            ));
            continue;
        }
        let candidate = candidates
            .iter()
            .rev()
            .find(|candidate| candidate.change.is_some())
            .or_else(|| candidates.last())
            .expect("contract candidates are non-empty");
        let text = match std::fs::read_to_string(&candidate.contract_path) {
            Ok(text) => text,
            Err(error) => {
                errors.push(format!(
                    "{}: cannot read: {error}",
                    relative_to(project_root, &candidate.contract_path)
                ));
                continue;
            }
        };
        let document = match crate::gherkin::usecase_md::parse_usecase_md(&text) {
            Ok(document) => document,
            Err(error) => {
                errors.push(format!(
                    "{}: invalid use-case contract: {error}",
                    relative_to(project_root, &candidate.contract_path)
                ));
                continue;
            }
        };
        let contract_dirs = candidates
            .iter()
            .map(|candidate| candidate.directory.clone())
            .collect::<Vec<_>>();
        let expected =
            derive_usecase_index_fields(&document, &contract_dirs, &acceptance_tags, &ac_stories);
        let existing = usecase_records.get(uc_id);
        if existing.is_some_and(|records| records.len() > 1) {
            errors.push(format!(
                "use-case index `{uc_id}` exists more than once in knowledge/usecases"
            ));
            continue;
        }
        let (path, existing_frontmatter) = match existing.and_then(|records| records.first()) {
            Some((path, frontmatter)) => (path.clone(), Some(frontmatter)),
            None => (root.join("usecases").join(format!("{uc_id}.md")), None),
        };
        let title = existing_frontmatter
            .and_then(|frontmatter| string_field(frontmatter, "title"))
            .unwrap_or_else(|| default_usecase_title(uc_id, &candidate.directory));
        let description = existing_frontmatter
            .and_then(|frontmatter| string_field(frontmatter, "description"))
            .unwrap_or_else(|| "Givn index record for the use-case contract.".to_string());
        let status = existing_frontmatter
            .and_then(|frontmatter| string_field(frontmatter, "status"))
            .unwrap_or_else(|| "approved".to_string());
        let confidence = existing_frontmatter
            .and_then(|frontmatter| string_field(frontmatter, "confidence"))
            .unwrap_or_else(|| "assumed".to_string());
        let content = render_usecase_index(
            uc_id,
            &title,
            &description,
            &status,
            &confidence,
            &expected,
            &stem_by_id,
        )?;
        let current = std::fs::read_to_string(&path).ok();
        if current.as_deref() == Some(content.as_str()) {
            unchanged += 1;
        } else {
            plans.push((path, content));
        }
    }
    for (uc_id, records) in &usecase_records {
        if contracts_by_uc.contains_key(uc_id) {
            continue;
        }
        for (path, _) in records {
            errors.push(format!(
                "{}: use-case index record has no canonical use-case contract `{uc_id}`",
                relative_to(project_root, path)
            ));
        }
    }
    if !errors.is_empty() {
        bail!("knowledge sync failed:\n{}", errors.join("\n"));
    }
    let mut report = SyncReport {
        written: Vec::new(),
        unchanged,
    };
    for (path, content) in plans {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, content).with_context(|| format!("write {}", path.display()))?;
        report.written.push(path);
    }
    Ok(report)
}

fn default_usecase_title(uc_id: &str, directory: &Path) -> String {
    let name = directory
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let lowercase_id = uc_id.to_ascii_lowercase();
    let slug = name
        .strip_prefix(&lowercase_id)
        .and_then(|rest| rest.strip_prefix('-'))
        .unwrap_or("");
    if slug.is_empty() {
        return uc_id.to_string();
    }
    let text = slug.replace('-', " ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => uc_id.to_string(),
    }
}

fn render_usecase_index(
    id: &str,
    title: &str,
    description: &str,
    status: &str,
    confidence: &str,
    fields: &UsecaseIndexFields,
    stem_by_id: &BTreeMap<String, String>,
) -> Result<String> {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("id: {id}\n"));
    out.push_str("type: UseCase\n");
    out.push_str(&format!("title: {}\n", yaml_scalar(title)?));
    out.push_str(&format!("description: {}\n", yaml_scalar(description)?));
    out.push_str("owner: givn\n");
    out.push_str(&format!("status: {status}\n"));
    out.push_str(&format!("confidence: {confidence}\n"));
    write_index_link_list(&mut out, "actors", &fields.actors, stem_by_id);
    write_index_scalar_list(&mut out, "capabilities", &fields.capabilities)?;
    write_index_link_list(&mut out, "rules", &fields.rules, stem_by_id);
    write_index_link_list(
        &mut out,
        "acceptance_criteria",
        &fields.acceptance_criteria,
        stem_by_id,
    );
    write_index_link_list(&mut out, "delivers", &fields.delivers, stem_by_id);
    out.push_str("---\n");
    Ok(out)
}

fn yaml_scalar(value: &str) -> Result<String> {
    let rendered = serde_yaml_ng::to_string(value)?;
    Ok(rendered.trim_end_matches('\n').to_string())
}

fn write_index_link_list(
    out: &mut String,
    field: &str,
    values: &BTreeSet<String>,
    stem_by_id: &BTreeMap<String, String>,
) {
    if values.is_empty() {
        out.push_str(&format!("{field}: []\n"));
        return;
    }
    out.push_str(&format!("{field}:\n"));
    for id in values {
        let stem = stem_by_id
            .get(id)
            .map(String::as_str)
            .unwrap_or(id.as_str());
        out.push_str(&format!("- '[[{stem}]]'\n"));
    }
}

fn write_index_scalar_list(out: &mut String, field: &str, values: &BTreeSet<String>) -> Result<()> {
    if values.is_empty() {
        out.push_str(&format!("{field}: []\n"));
        return Ok(());
    }
    out.push_str(&format!("{field}:\n"));
    for value in values {
        out.push_str(&format!("- {}\n", yaml_scalar(value)?));
    }
    Ok(())
}

fn is_scenario_relation_tag(tag: &str) -> bool {
    ["RULE-", "CMD-", "POL-", "RM-", "IF-"]
        .iter()
        .any(|prefix| tag.starts_with(prefix))
}

fn single_wikilink_id(
    frontmatter: &serde_yaml_ng::Value,
    field: &str,
    id_by_stem: &BTreeMap<String, String>,
) -> Option<String> {
    linked_ids(frontmatter, field, id_by_stem)
        .into_iter()
        .next()
}

fn normalize_link_target(raw: &str) -> &str {
    raw.rsplit('/').next().unwrap_or(raw)
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let haystack = haystack.to_lowercase();
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return false;
    }
    haystack.match_indices(&needle).any(|(start, _)| {
        let before = haystack[..start].chars().next_back();
        let after = haystack[start + needle.len()..].chars().next();
        !before.is_some_and(|ch| ch.is_alphanumeric())
            && !after.is_some_and(|ch| ch.is_alphanumeric())
    })
}

fn collect_frontmatter_link_targets(value: &serde_yaml_ng::Value, out: &mut BTreeSet<String>) {
    match value {
        serde_yaml_ng::Value::String(text) => {
            for target in extract_wikilinks(text) {
                out.insert(normalize_link_target(&target).to_string());
            }
        }
        serde_yaml_ng::Value::Sequence(sequence) => {
            for item in sequence {
                collect_frontmatter_link_targets(item, out);
            }
        }
        serde_yaml_ng::Value::Mapping(mapping) => {
            for value in mapping.values() {
                collect_frontmatter_link_targets(value, out);
            }
        }
        _ => {}
    }
}

fn acceptance_criteria_by_story(
    records_by_id: &BTreeMap<String, (&serde_yaml_ng::Value, PathBuf)>,
    id_by_stem: &BTreeMap<String, String>,
) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (ac_id, (frontmatter, _)) in records_by_id {
        if string_field(frontmatter, "type").as_deref() != Some("AcceptanceCriterion") {
            continue;
        }
        if let Some(story_id) = single_wikilink_id(frontmatter, "story", id_by_stem) {
            out.entry(story_id).or_default().push(ac_id.clone());
        }
    }
    out
}

fn linked_ids(
    frontmatter: &serde_yaml_ng::Value,
    field: &str,
    id_by_stem: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(value) = frontmatter.get(field) else {
        return out;
    };
    let mut targets = Vec::new();
    match value {
        serde_yaml_ng::Value::String(text) => {
            targets.extend(extract_wikilinks(text));
        }
        serde_yaml_ng::Value::Sequence(sequence) => {
            for item in sequence {
                if let Some(text) = item.as_str() {
                    targets.extend(extract_wikilinks(text));
                }
            }
        }
        _ => {}
    }
    for target in targets {
        let stem = target.rsplit('/').next().unwrap_or(&target);
        out.insert(
            id_by_stem
                .get(stem)
                .cloned()
                .unwrap_or_else(|| stem.to_string()),
        );
    }
    out
}

fn string_list_field(frontmatter: &serde_yaml_ng::Value, field: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(value) = frontmatter.get(field) else {
        return out;
    };
    match value {
        serde_yaml_ng::Value::String(text) => {
            out.insert(text.clone());
        }
        serde_yaml_ng::Value::Sequence(sequence) => {
            for item in sequence {
                if let Some(text) = item.as_str() {
                    out.insert(text.to_string());
                }
            }
        }
        _ => {}
    }
    out
}

fn extract_prefixed_ids(text: &str, prefix: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (index, _) in text.match_indices(prefix) {
        let before_ok = text[..index]
            .chars()
            .next_back()
            .is_none_or(|ch| !ch.is_ascii_alphanumeric());
        let digits: String = text[index + prefix.len()..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if before_ok && !digits.is_empty() {
            out.insert(format!("{prefix}{digits}"));
        }
    }
    out
}

fn compare_sets(
    report: &mut Report,
    source: &str,
    label: &str,
    actual: &BTreeSet<String>,
    expected: &BTreeSet<String>,
    context: &str,
) {
    let missing = expected.difference(actual).cloned().collect::<Vec<_>>();
    let extra = actual.difference(expected).cloned().collect::<Vec<_>>();
    if missing.is_empty() && extra.is_empty() {
        return;
    }
    let format_ids = |ids: &[String]| {
        if ids.is_empty() {
            "none".to_string()
        } else {
            ids.join(", ")
        }
    };
    report.findings.push(format!(
        "{source}: {label} differ from {context} (missing: {}; extra: {})",
        format_ids(&missing),
        format_ids(&extra)
    ));
}

fn body_after_frontmatter(content: &str) -> String {
    let mut lines = content.lines();
    if lines.next().map(str::trim) != Some("---") {
        return String::new();
    }
    let mut closed = false;
    for line in lines.by_ref() {
        if line.trim() == "---" {
            closed = true;
            break;
        }
    }
    if !closed {
        return String::new();
    }
    lines.collect::<Vec<_>>().join("\n").trim().to_string()
}

fn record_stem_matches_id(stem: &str, id: &str) -> bool {
    if stem == id {
        return true;
    }
    stem.strip_prefix(id)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(is_valid_slug)
}

fn is_valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Run the vaultdb CLI checks. `vaultdb schema validate` currently exits 0 on
/// violations, so the output is inspected in addition to the exit status.
fn check_with_vaultdb(root: &Path, report: &mut Report) -> Result<()> {
    let probe = Command::new("vaultdb").arg("--help").output();
    let Ok(probe) = probe else {
        report.findings.push(
            "vaultdb CLI not found on PATH; install with `cargo install vaultdb`".to_string(),
        );
        return Ok(());
    };
    if !probe.status.success() {
        report.findings.push(format!(
            "vaultdb --help failed: {}",
            String::from_utf8_lossy(&probe.stderr).trim()
        ));
        return Ok(());
    }

    let mut folders: Vec<String> = std::fs::read_dir(root)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .collect();
    folders.sort();

    for folder in folders {
        let output = Command::new("vaultdb")
            .arg("--vault")
            .arg(root)
            .args(["schema", "validate", &folder])
            .output()
            .with_context(|| format!("run vaultdb schema validate {folder}"))?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let combined = format!("{stdout}\n{stderr}");
        let lower = combined.to_ascii_lowercase();
        if !output.status.success()
            || lower.contains("violation")
            || lower.contains("no schema defined")
        {
            report.findings.push(format!(
                "vaultdb schema validate {folder}: {}",
                combined.trim().replace('\n', " | ")
            ));
        }
    }

    let unresolved = Command::new("vaultdb")
        .arg("--vault")
        .arg(root)
        .args(["unresolved", ".", "--recursive"])
        .output()
        .context("run vaultdb unresolved")?;
    let stdout = String::from_utf8_lossy(&unresolved.stdout);
    let stderr = String::from_utf8_lossy(&unresolved.stderr);
    let combined = format!("{stdout}\n{stderr}");
    let lower = combined.to_ascii_lowercase();
    if !unresolved.status.success()
        || (lower.contains("unresolved link") && !lower.contains("no unresolved links"))
    {
        report.findings.push(format!(
            "vaultdb unresolved: {}",
            combined.trim().replace('\n', " | ")
        ));
    } else {
        report
            .notes
            .push("vaultdb unresolved: no unresolved links".to_string());
    }
    Ok(())
}

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let hidden = path
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.starts_with('.'));
            if hidden {
                continue;
            }
            collect_markdown(&path, out)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

fn parse_frontmatter(content: &str) -> Result<Option<serde_yaml_ng::Value>> {
    let mut lines = content.lines();
    if lines.next().map(str::trim) != Some("---") {
        return Ok(None);
    }
    let mut yaml = String::new();
    let mut closed = false;
    for line in lines {
        if line.trim() == "---" {
            closed = true;
            break;
        }
        yaml.push_str(line);
        yaml.push('\n');
    }
    if !closed {
        bail!("frontmatter block is not closed");
    }
    let value = serde_yaml_ng::from_str(&yaml)?;
    Ok(Some(value))
}

fn string_field(value: &serde_yaml_ng::Value, key: &str) -> Option<String> {
    value.get(key).and_then(|v| v.as_str()).map(str::to_string)
}

fn wikilink_target(raw: &str) -> Option<&str> {
    raw.strip_prefix("[[")?
        .strip_suffix("]]")
        .map(|inner| inner.split(['|', '#']).next().unwrap_or("").trim())
        .filter(|target| !target.is_empty())
}

fn extract_wikilinks(content: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut in_fence = false;
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        // Ignore inline code spans (`...`) so documented examples do not look
        // like broken links.
        let mut outside_code = String::new();
        let mut in_code = false;
        for ch in line.chars() {
            if ch == '`' {
                in_code = !in_code;
            } else if !in_code {
                outside_code.push(ch);
            }
        }
        let mut rest = outside_code.as_str();
        while let Some(start) = rest.find("[[") {
            rest = &rest[start + 2..];
            let Some(end) = rest.find("]]") else {
                break;
            };
            let inner = &rest[..end];
            let target = inner
                .split(['|', '#'])
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !target.is_empty() {
                out.insert(target);
            }
            rest = &rest[end + 2..];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_record(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn write_vault_basics(root: &Path) {
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        write_record(
            root,
            "CONVENTIONS.md",
            "---\nid: CONVENTIONS\ntype: Convention\ntitle: Conventions\ndescription: Shared conventions.\nowner: shared\nstatus: approved\nconfidence: assumed\n---\n",
        );
        write_record(root, "vaultdb-schema.yaml", "collections: {}\n");
    }

    fn usecase_contract(
        usecase: &str,
        actors: &[&str],
        rules: &[&str],
        capabilities: &[&str],
        interactions: &[(&str, &str, &str)],
    ) -> String {
        let level = if capabilities.is_empty() { "+" } else { "!" };
        let bullets = |values: &[&str]| {
            if values.is_empty() {
                "- none".to_string()
            } else {
                values
                    .iter()
                    .map(|value| format!("- {value}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        };
        let interactions = if interactions.is_empty() {
            "- none".to_string()
        } else {
            let mut table =
                String::from("| Capability | Consumer action | E2E scenario |\n|---|---|---|\n");
            for (capability, action, scenario) in interactions {
                table.push_str(&format!("| {capability} | {action} | {scenario} |\n"));
            }
            table.trim_end().to_string()
        };
        format!(
            "# Use case: {usecase}\n\n## Level\n\n{level}\n\n## Actors\n\n{actors}\n\n## Goal\n\nGoal text.\n\n## Trigger\n\nTrigger text.\n\n## Preconditions\n\n- Precondition.\n\n## Main flow\n\n1. Actor acts.\n\n## Extensions\n\n- none\n\n## Rules\n\n{rules}\n\n## Examples\n\n- Example.\n\n## Minimal guarantee\n\nMinimal guarantee.\n\n## Success guarantee\n\nSuccess guarantee.\n\n## Personas\n\n- none\n\n## Capabilities\n\n{capabilities}\n\n## Interactions\n\n{interactions}\n\n## Includes\n\n- none\n\n## Extends\n\n- none\n\n## Out of scope\n\nNothing.\n\n## Diagram\n\n```mermaid\nflowchart LR\n  A --> B\n```\n",
            actors = bullets(actors),
            rules = bullets(rules),
            capabilities = bullets(capabilities),
        )
    }

    #[test]
    fn valid_record_and_link_pass() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "terms/TERM-001.md",
            "---\nid: TERM-001\ntype: Term\ntitle: Termin\nowner: kokomo\nstatus: draft\ndescription: Ein Termin.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\n---\nbody\n",
        );
        write_record(
            dir.path(),
            "subdomains/SD-001.md",
            "---\nid: SD-001\ntype: Subdomain\ntitle: Terminbuchung\nowner: kokomo\nstatus: draft\ndescription: Kernbereich Terminbuchung.\nconfidence: assumed\nkind: core\n---\nbody\n",
        );
        write_record(
            dir.path(),
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Termine\nowner: kokomo\nstatus: draft\ndescription: Termine verwalten.\nconfidence: assumed\nkind: internal\nsubdomain: \"[[SD-001]]\"\n---\nbody\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        assert_eq!(report.records, 4);
    }

    #[test]
    fn vision_record_and_goal_links_pass() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "vision/VIS-001.md",
            "---\nid: VIS-001\ntype: Vision\ntitle: Vision\nowner: kokomo\nstatus: approved\ndescription: Eine Vision.\nconfidence: assumed\ngoals: [\"[[GOAL-001]]\"]\n---\nbody\n",
        );
        write_record(
            dir.path(),
            "goals/GOAL-001.md",
            "---\nid: GOAL-001\ntype: Goal\ntitle: Ziel\nowner: kokomo\nstatus: approved\ndescription: Ein Ziel.\nconfidence: assumed\n---\nbody\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        assert_eq!(report.records, 3);
    }

    #[test]
    fn wrong_owner_and_unresolved_link_are_findings() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel\nowner: givn\nstatus: draft\nconfidence: assumed\ncontext: \"[[BC-999]]\"\n---\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.iter().any(|f| f.contains("owner")));
        assert!(report.findings.iter().any(|f| f.contains("BC-999")));
    }

    #[test]
    fn duplicate_ids_and_filename_are_findings() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        let record = "---\nid: Q-001\ntype: Question\ntitle: Frage\nowner: shared\nstatus: open\nconfidence: assumed\n---\n";
        write_record(dir.path(), "questions/Q-001.md", record);
        write_record(dir.path(), "decisions/Q-001.md", record);
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.iter().any(|f| f.contains("duplicate id")));
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("does not match collection"))
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.contains(&dir.path().display().to_string())),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn id_slug_filenames_are_valid_and_must_start_with_the_id() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "rules/RULE-001-termin-buchen.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel\nowner: kokomo\nstatus: draft\ndescription: Eine Regel.\nconfidence: assumed\n---\nEin Termin wird nur einmal gebucht.\n",
        );
        write_record(
            dir.path(),
            "terms/TERM-001.md",
            "---\nid: TERM-001\ntype: Term\ntitle: Termin\nowner: kokomo\nstatus: draft\ndescription: Ein Begriff.\nconfidence: assumed\nsee_also: [\"[[RULE-001-termin-buchen]]\"]\n---\nEin Termin ist ein Zeitfenster.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        assert!(record_stem_matches_id("RULE-001-termin-buchen", "RULE-001"));
        assert!(!record_stem_matches_id("RULE-001-Bad Slug", "RULE-001"));
        assert!(!record_stem_matches_id("RULE-999-termin", "RULE-001"));
    }

    #[test]
    fn missing_frontmatter_prefix_and_target_type_are_findings() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(dir.path(), "terms/TERM-001.md", "no frontmatter\n");
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: BAD-001\ntype: Rule\ntitle: Regel\nowner: kokomo\nstatus: draft\nconfidence: assumed\ncontext: \"[[TERM-002]]\"\n---\n",
        );
        write_record(
            dir.path(),
            "terms/TERM-002.md",
            "---\nid: TERM-002\ntype: Term\ntitle: Termin\nowner: kokomo\nstatus: draft\nconfidence: assumed\n---\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("missing YAML frontmatter"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("must start with prefix"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("relation `context`"))
        );
    }

    #[test]
    fn placeholder_description_and_missing_body_are_findings() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel\nowner: kokomo\nstatus: draft\nconfidence: assumed\ndescription: Command im Prozessmodell.\n---\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("placeholder description"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("missing explanatory body"))
        );
    }

    #[test]
    fn path_fields_and_kokomo_to_givn_links_are_findings() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "usecases/UC-001.md",
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: draft\nconfidence: assumed\ndescription: Givn index record.\n---\n",
        );
        write_record(
            dir.path(),
            "changes/CHG-001.md",
            "---\nid: CHG-001\ntype: Change\ntitle: Change\nowner: givn\nstatus: draft\nconfidence: assumed\ndescription: Change index.\nchange_id: beispiel\npath: givn/changes/beispiel\n---\n",
        );
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel\nowner: kokomo\nstatus: draft\nconfidence: assumed\ndescription: Eine echte Regel.\nsee_also: [\"[[UC-001]]\"]\n---\nRegeltext.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("path field `path`"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("Kokomo-owned record links to Givn-owned"))
        );
        assert!(
            !report
                .findings
                .iter()
                .any(|f| f.contains("missing explanatory body"))
        );
    }

    #[test]
    fn embedded_schema_matches_knowledge_folders_and_folder_types() {
        let schema =
            crate::config::embedded::Assets::get_str("addons/knowledge/vaultdb-schema.yaml")
                .expect("embedded knowledge schema");
        let parsed: serde_yaml_ng::Value = serde_yaml_ng::from_str(&schema).unwrap();
        let collections = parsed
            .get("collections")
            .and_then(serde_yaml_ng::Value::as_mapping)
            .expect("collections mapping");
        let schema_folders: BTreeSet<String> = collections
            .iter()
            .filter_map(|(_, value)| value.get("folder").and_then(|f| f.as_str()))
            .map(str::to_string)
            .collect();
        let expected: BTreeSet<String> = KNOWLEDGE_FOLDERS
            .iter()
            .map(|folder| folder.to_string())
            .collect();
        assert_eq!(schema_folders, expected);

        let typed: BTreeSet<String> = EXPECTED_FOLDER_TYPES
            .iter()
            .map(|(folder, _)| folder.to_string())
            .collect();
        let mut untyped = expected;
        untyped.remove("eventstorming");
        assert_eq!(typed, untyped);
    }

    #[test]
    fn reverse_relation_fields_are_findings() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel\nowner: kokomo\nstatus: draft\nconfidence: assumed\ndescription: Eine echte Regel.\nverified_by: []\n---\nRegeltext.\n",
        );
        write_record(
            dir.path(),
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Kontext\nowner: kokomo\nstatus: draft\nconfidence: assumed\ndescription: Ein echter Kontext.\nkind: internal\nrules: []\n---\nKontexttext.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("reverse relation field `verified_by`"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("reverse relation field `rules`"))
        );
    }

    #[test]
    fn missing_or_invalid_confidence_is_a_finding() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel\nowner: kokomo\nstatus: draft\ndescription: Eine echte Regel.\n---\nRegeltext.\n",
        );
        write_record(
            dir.path(),
            "terms/TERM-001.md",
            "---\nid: TERM-001\ntype: Term\ntitle: Termin\nowner: kokomo\nstatus: draft\nconfidence: maybe\ndescription: Ein echter Begriff.\n---\nBegriffstext.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("required frontmatter field `confidence`"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("confidence `maybe` must be `confirmed` or `assumed`"))
        );
    }

    #[test]
    fn unknown_fields_missing_folders_and_shared_givn_links_are_findings() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        std::fs::remove_dir(dir.path().join("decisions")).unwrap();
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel\nowner: kokomo\nstatus: draft\ndescription: Eine echte Regel.\nconfidence: assumed\nsources: []\n---\nRegeltext.\n",
        );
        write_record(
            dir.path(),
            "changes/CHG-001.md",
            "---\nid: CHG-001\ntype: Change\ntitle: Change\nowner: givn\nstatus: approved\ndescription: Ein Change.\nconfidence: assumed\nchange_id: demo\n---\n",
        );
        write_record(
            dir.path(),
            "questions/Q-001.md",
            "---\nid: Q-001\ntype: Question\ntitle: Frage\nowner: shared\nstatus: open\ndescription: Eine Frage.\nconfidence: assumed\n---\nSiehe [[CHG-001]].\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("unknown frontmatter field `sources`"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("knowledge/decisions/ collection folder is missing"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("shared record links to Givn-owned"))
        );
    }

    #[test]
    fn cross_contract_check_detects_index_and_tag_drift() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            knowledge,
            "usecases/UC-001.md",
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: [\"[[ACT-001]]\"]\ncapabilities: [cap-one]\nrules: [\"[[RULE-001]]\"]\nacceptance_criteria: [\"[[AC-001]]\"]\ndelivers: [\"[[ST-001]]\"]\n---\n",
        );
        write_record(
            knowledge,
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Titel\nowner: kokomo\nstatus: reviewed\ndescription: Ein Akzeptanzkriterium.\nconfidence: assumed\nstory: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\n---\nText.\n",
        );
        let contract_dir = project.path().join("givn/specs/uc-001");
        std::fs::create_dir_all(&contract_dir).unwrap();
        std::fs::write(
            contract_dir.join("usecase.md"),
            usecase_contract(
                "uc-001",
                &["ACT-001 Actor"],
                &["RULE-001"],
                &["cap-one"],
                &[("cap-one", "do something", "Titel")],
            ),
        )
        .unwrap();
        std::fs::write(
            contract_dir.join("cap-one.feature"),
            "Feature: Demo\n\n  @AC-001 @e2e\n  Scenario: Titel\n    Given something\n",
        )
        .unwrap();

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        std::fs::write(
            contract_dir.join("usecase.md"),
            usecase_contract(
                "uc-001",
                &["ACT-002 Actor"],
                &["RULE-001"],
                &["cap-one"],
                &[("cap-one", "do something", "Titel")],
            ),
        )
        .unwrap();
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("actors differ") && f.contains("ACT-001"))
        );

        let unreferenced = project.path().join("givn/specs/uc-002");
        std::fs::create_dir_all(&unreferenced).unwrap();
        std::fs::write(
            unreferenced.join("usecase.md"),
            usecase_contract("uc-002", &["ACT-001 Actor"], &["RULE-001"], &[], &[]),
        )
        .unwrap();
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("no knowledge usecase index record `UC-002`"))
        );
    }

    #[test]
    fn cross_contract_check_reads_active_change_delta() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            knowledge,
            "usecases/UC-001.md",
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: [\"[[ACT-001]]\"]\ncapabilities: [cap-one]\nrules: [\"[[RULE-001]]\"]\nacceptance_criteria: [\"[[AC-001]]\"]\ndelivers: [\"[[ST-001]]\"]\n---\n",
        );
        write_record(
            knowledge,
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Titel\nowner: kokomo\nstatus: reviewed\ndescription: Ein Akzeptanzkriterium.\nconfidence: assumed\nstory: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\n---\nText.\n",
        );
        let delta = project.path().join("givn/changes/demo/specs/uc-001");
        std::fs::create_dir_all(&delta).unwrap();
        let contract = usecase_contract(
            "uc-001",
            &["ACT-001 Actor"],
            &["RULE-001"],
            &["cap-one"],
            &[("cap-one", "do something", "Titel")],
        );
        std::fs::write(delta.join("usecase.md"), &contract).unwrap();
        std::fs::write(
            delta.join("cap-one.feature"),
            "Feature: Demo\n\n  @AC-001 @e2e\n  Scenario: Titel\n    Given something\n",
        )
        .unwrap();

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, Some("demo"), &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        std::fs::remove_dir_all(&delta).unwrap();
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, Some("demo"), &mut report).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("canonical use-case contract"))
        );
    }

    fn write_embedded_contract(root: &Path) {
        for (relative, asset) in [
            (
                "vaultdb-schema.yaml",
                "addons/knowledge/vaultdb-schema.yaml",
            ),
            ("CONVENTIONS.md", "addons/knowledge/CONVENTIONS.md"),
        ] {
            let content = crate::config::embedded::Assets::get_str(asset).unwrap();
            write_record(root, relative, &content);
        }
        for name in KNOWLEDGE_TEMPLATES {
            let content = crate::config::embedded::Assets::get_str(&format!(
                "addons/knowledge/templates/{name}"
            ))
            .unwrap();
            write_record(root, &format!(".templates/{name}"), &content);
        }
    }

    #[test]
    fn multiple_active_change_contracts_are_a_conflict() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            knowledge,
            "usecases/UC-001.md",
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: [\"[[ACT-001]]\"]\ncapabilities: []\nrules: [\"[[RULE-001]]\"]\nacceptance_criteria: []\ndelivers: []\n---\n",
        );
        let contract = usecase_contract("uc-001", &["ACT-001 Actor"], &["RULE-001"], &[], &[]);
        for change in ["one", "two"] {
            write_record(
                project.path(),
                &format!("givn/changes/{change}/specs/uc-001/usecase.md"),
                &contract,
            );
        }

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("multiple active changes")
                    && finding.contains("UC-001")
                    && finding.contains("givn/changes/one/specs/uc-001/usecase.md")
                    && finding.contains("givn/changes/two/specs/uc-001/usecase.md")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.contains(&project.path().display().to_string())),
            "{:?}",
            report.findings
        );

        std::fs::remove_dir_all(project.path().join("givn/changes/two")).unwrap();
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn acceptance_criterion_tags_allow_multiple_scenarios_and_require_records() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            project.path(),
            "givn/specs/demo/demo.feature",
            "Feature: Demo\n\n  @AC-001\n  Scenario: Titel\n    Given something\n\n  @AC-001\n  Scenario: Titel zwei\n    Given something else\n\n  Scenario: Ohne Tag\n    Given something untagged\n",
        );

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("feature scenario @AC-001")
                    && finding.contains("has no knowledge acceptance criterion record")
                    && finding.contains("givn/specs/demo/demo.feature")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.contains("defined more than once")),
            "{:?}",
            report.findings
        );

        write_record(
            knowledge,
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Titel\nowner: kokomo\nstatus: reviewed\ndescription: Ein Akzeptanzkriterium.\nconfidence: assumed\nstory: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\n---\nText.\n",
        );
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        write_record(
            knowledge,
            "acceptance-criteria/AC-002.md",
            "---\nid: AC-002\ntype: AcceptanceCriterion\ntitle: Anderes Kriterium\nowner: kokomo\nstatus: reviewed\ndescription: Ein anderes Akzeptanzkriterium.\nconfidence: assumed\nstory: \"[[ST-001]]\"\nverifies: []\nuses: []\n---\nWenn etwas passiert, dann passiert das.\n",
        );
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding
                    == "acceptance-criteria/AC-002.md: acceptance criterion has no Gherkin scenario tagged @AC-002 in the Givn spec corpus"
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.contains("@AC-AC-")),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn canonical_contract_findings_use_relative_paths() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            project.path(),
            "givn/specs/uc-002/usecase.md",
            &usecase_contract("uc-002", &["ACT-001 Actor"], &["RULE-001"], &[], &[]),
        );

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding
                    == "givn/specs/uc-002/usecase.md: canonical use-case contract has no knowledge usecase index record `UC-002`"
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.contains(&project.path().display().to_string())),
            "{:?}",
            report.findings
        );

        write_record(
            knowledge,
            "usecases/UC-001.md",
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: []\ncapabilities: []\nrules: []\nacceptance_criteria: []\ndelivers: []\n---\n",
        );
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains(
                    "usecases/UC-001.md: canonical use-case contract for `uc-001` is missing from the Givn spec corpus",
                )
            }),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn change_ids_do_not_require_active_or_archive_directories() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            knowledge,
            "changes/CHG-001.md",
            "---\nid: CHG-001\ntype: Change\ntitle: Change\nowner: givn\nstatus: approved\ndescription: Ein Change.\nconfidence: assumed\nchange_id: archived-change\n---\n",
        );

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn invalid_and_duplicate_change_ids_are_findings() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        for (name, change_id) in [
            ("CHG-001", "archived-change"),
            ("CHG-002", "archived-change"),
            ("CHG-003", "Bad_ID"),
        ] {
            write_record(
                knowledge,
                &format!("changes/{name}.md"),
                &format!(
                    "---\nid: {name}\ntype: Change\ntitle: Change\nowner: givn\nstatus: approved\ndescription: Ein Change.\nconfidence: assumed\nchange_id: {change_id}\n---\n"
                ),
            );
        }
        write_record(
            knowledge,
            "changes/CHG-004.md",
            "---\nid: CHG-004\ntype: Change\ntitle: Change\nowner: givn\nstatus: approved\ndescription: Ein Change.\nconfidence: assumed\n---\n",
        );

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(
                |finding| finding.contains("invalid `change_id`") && finding.contains("Bad_ID")
            ),
            "{:?}",
            report.findings
        );
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("duplicate `change_id` `archived-change`")
                    && finding.contains("changes/CHG-002.md")
                    && finding.contains("changes/CHG-001.md")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.contains("has no directory under")),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn change_id_is_required_by_the_schema() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "changes/CHG-004.md",
            "---\nid: CHG-004\ntype: Change\ntitle: Change\nowner: givn\nstatus: approved\ndescription: Ein Change.\nconfidence: assumed\n---\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("required frontmatter field `change_id`")),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn gherkin_relation_tags_are_rejected_and_ac_relations_are_independent() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            knowledge,
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Freier Termin wird gebucht\nowner: kokomo\nstatus: reviewed\ndescription: Die Kundin bucht einen freien Termin erfolgreich.\nconfidence: assumed\nstory: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\", \"[[IF-001]]\"]\n---\nText.\n",
        );
        write_record(
            project.path(),
            "givn/specs/uc-001/demo.feature",
            "Feature: Demo\n\n  @AC-001 @e2e\n  Scenario: Erster Weg\n    Given something\n\n  @AC-001\n  Scenario: Zweiter Weg\n    Given something else\n",
        );

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        write_record(
            project.path(),
            "givn/specs/uc-001/demo.feature",
            "Feature: Demo\n\n  @AC-001 @RULE-001 @e2e\n  Scenario: Erster Weg\n    Given something\n",
        );
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("carries relation tag `@RULE-001`")
                    && finding.contains("only `@AC-*` tags")
            }),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn stale_agent_target_kokomo_copy_is_a_finding() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        write_embedded_contract(&root);
        write_record(
            project.path(),
            "givn/config.yaml",
            "user-interfaces: [none]\naddons:\n  knowledge: true\nskills:\n  targets: [maki]\n",
        );
        let kokomo = project.path().join("kokomo");
        for relative in crate::config::embedded::KokomoAssets::iter() {
            let relative = relative.as_ref();
            let file = crate::config::embedded::KokomoAssets::get(relative).unwrap();
            let path = kokomo.join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, file.data.as_ref()).unwrap();
        }
        for relative in crate::config::embedded::KokomoAssets::iter() {
            let relative = relative.as_ref();
            let Some(rest) = relative.strip_prefix("skills/") else {
                continue;
            };
            let Some((name, _)) = rest.split_once('/') else {
                continue;
            };
            let file = crate::config::embedded::KokomoAssets::get(relative).unwrap();
            let path = project.path().join(".maki").join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, file.data.as_ref()).unwrap();
            let marker = project
                .path()
                .join(".maki/skills")
                .join(name)
                .join(".givn-kokomo");
            std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
            std::fs::write(marker, "managed\n").unwrap();
        }

        let mut report = Report::default();
        check_embedded_contract(project.path(), &root, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        let stale = project.path().join(".maki/skills/feature-story/SKILL.md");
        std::fs::write(&stale, "stale\n").unwrap();
        let mut report = Report::default();
        check_embedded_contract(project.path(), &root, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains(".maki/skills/feature-story/SKILL.md")
                    && finding.contains("givn skills sync")
            }),
            "{:?}",
            report.findings
        );

        let expected = crate::config::embedded::KokomoAssets::get("skills/feature-story/SKILL.md")
            .unwrap()
            .data
            .into_owned();
        std::fs::write(&stale, expected).unwrap();
        let extra = project.path().join(".maki/skills/feature-story/old.md");
        std::fs::write(&extra, "old\n").unwrap();
        let mut report = Report::default();
        check_embedded_contract(project.path(), &root, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains(".maki/skills/feature-story/old.md")
                    && finding.contains("not part of the embedded Kokomo skill copy")
            }),
            "{:?}",
            report.findings
        );
        std::fs::remove_file(&extra).unwrap();

        std::fs::remove_dir_all(project.path().join(".maki/skills/feature-story")).unwrap();
        let mut report = Report::default();
        check_embedded_contract(project.path(), &root, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains(".maki/skills/feature-story is missing from the Kokomo skill copy")
            }),
            "{:?}",
            report.findings
        );
    }
    #[test]
    fn typed_policy_event_and_evidence_relations_validate() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "events/EV-001.md",
            "---\nid: EV-001\ntype: Event\ntitle: Erstes Ereignis\ndescription: Erstes Ereignis.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\ndata: [\"[[TERM-001]]\"]\nnext: [\"[[EV-002]]\"]\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "events/EV-002.md",
            "---\nid: EV-002\ntype: Event\ntitle: Zweites Ereignis\ndescription: Zweites Ereignis.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "terms/TERM-001.md",
            "---\nid: TERM-001\ntype: Term\ntitle: Termin\ndescription: Ein Termin.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "commands/CMD-001.md",
            "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\ndescription: Termin buchen.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "policies/POL-001.md",
            "---\nid: POL-001\ntype: Policy\ntitle: Termin bestätigen\ndescription: Nach Buchung bestätigen.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\ntrigger: [\"[[EV-001]]\"]\nresult: [\"[[CMD-001]]\"]\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "questions/Q-001.md",
            "---\nid: Q-001\ntype: Question\ntitle: Frage\ndescription: Eine Frage.\nowner: shared\nstatus: open\nconfidence: assumed\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "evidence/EVID-001.md",
            "---\nid: EVID-001\ntype: Evidence\ntitle: Kundenantwort\ndescription: Kunde bestätigt die Annahme.\nowner: shared\nstatus: reviewed\nconfidence: assumed\nkind: customer_answer\nsupports: [\"[[Q-001]]\"]\n---\nBeschreibung.\n",
        );

        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        write_record(
            dir.path(),
            "policies/POL-001.md",
            "---\nid: POL-001\ntype: Policy\ntitle: Termin bestätigen\ndescription: Nach Buchung bestätigen.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\ntrigger: \"[[EV-001]]\"\nresult: [\"[[EV-002]]\"]\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "events/EV-001.md",
            "---\nid: EV-001\ntype: Event\ntitle: Erstes Ereignis\ndescription: Erstes Ereignis.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\ndata: [\"[[CMD-001]]\"]\nnext: [\"[[EV-002]]\"]\n---\nBeschreibung.\n",
        );
        write_record(
            dir.path(),
            "evidence/EVID-001.md",
            "---\nid: EVID-001\ntype: Evidence\ntitle: Kundenantwort\ndescription: Kunde bestätigt die Annahme.\nowner: shared\nstatus: reviewed\nconfidence: assumed\nkind: customer_answer\nsupports: [\"[[CONVENTIONS]]\"]\n---\nBeschreibung.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("relation field `trigger`") && f.contains("list of wikilinks")),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("relation `data`") && f.contains("allowed: Term")),
            "{:?}",
            report.findings
        );
        assert!(
            report.findings.iter().any(|f| {
                f.contains("relation `result`")
                    && f.contains("allowed: Command")
                    && f.contains("EV-002")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("relation `supports`") && f.contains("allowed:")),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn arc42_knowledge_refs_require_bounded_context_links() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        write_record(
            &root,
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Terminverwaltung\ndescription: Verwaltet Termine.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\nkind: internal\n---\nBeschreibung.\n",
        );
        let chapter = project.path().join("docs/arc42/03-context-and-scope.md");
        std::fs::create_dir_all(chapter.parent().unwrap()).unwrap();
        std::fs::write(&chapter, "# 3. Context and Scope\n").unwrap();
        let mut legacy_report = Report::default();
        check_arc42_knowledge_refs(project.path(), &root, true, &mut legacy_report).unwrap();
        assert!(legacy_report.findings.is_empty());

        std::fs::write(&chapter, "# 3. Context and Scope\n\n## Bounded contexts\n").unwrap();
        let mut report = Report::default();
        check_arc42_knowledge_refs(project.path(), &root, true, &mut report).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.contains("knowledge/bounded-contexts/")),
            "{:?}",
            report.findings
        );
        assert!(
            report.findings.iter().any(|f| f.contains("BC-001")),
            "{:?}",
            report.findings
        );

        let mut disabled_report = Report::default();
        check_arc42_knowledge_refs(project.path(), &root, false, &mut disabled_report).unwrap();
        assert!(disabled_report.findings.is_empty());

        std::fs::write(
            &chapter,
            "# 3. Context and Scope\n\n## Bounded contexts\n\n| BC-001 | Terminverwaltung | [Record](../../knowledge/bounded-contexts/BC-001.md) |\n",
        )
        .unwrap();
        let mut report = Report::default();
        check_arc42_knowledge_refs(project.path(), &root, true, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn arc42_assets_are_knowledge_aware() {
        let instruction =
            crate::config::embedded::Assets::get_str("addons/arc42-docs/instructions.md").unwrap();
        assert!(instruction.contains("{{#if addons.knowledge}}"));
        let enabled =
            crate::skills::render::render_conditionals(&instruction, &[("knowledge", true)])
                .unwrap();
        let disabled =
            crate::skills::render::render_conditionals(&instruction, &[("knowledge", false)])
                .unwrap();
        assert!(enabled.contains("knowledge/bounded-contexts/"));
        assert!(enabled.contains("knowledge/terms/TERM-*.md"));
        assert!(!disabled.contains("knowledge/bounded-contexts/"));
        assert!(!disabled.contains("knowledge/terms/TERM-*.md"));
        assert!(disabled.contains("docs/glossary.md"));

        let chapter3 = crate::config::embedded::Assets::get_str(
            "addons/arc42-docs/chapters/03-context-and-scope.md",
        )
        .unwrap();
        assert!(chapter3.contains("## Bounded contexts"));
        assert!(!chapter3.contains("knowledge-base mode"));
        assert!(!chapter3.contains("knowledge/bounded-contexts/"));
        let chapter5 = crate::config::embedded::Assets::get_str(
            "addons/arc42-docs/chapters/05-building-block-view.md",
        )
        .unwrap();
        assert!(!chapter5.contains("knowledge-base mode"));
        assert!(!chapter5.contains("knowledge/bounded-contexts/"));
        let chapter12 =
            crate::config::embedded::Assets::get_str("addons/arc42-docs/chapters/12-glossary.md")
                .unwrap();
        assert!(chapter12.contains("../glossary.md"));
        assert!(!chapter12.contains("knowledge-base mode"));
        assert!(!chapter12.contains("knowledge/terms/TERM-*.md"));
        assert!(!chapter12.contains("knowledge/definitions"));
        assert!(!chapter12.contains("DEF-*"));
    }

    #[test]
    fn embedded_schema_defines_typed_policy_event_evidence_fields() {
        let schema =
            crate::config::embedded::Assets::get_str("addons/knowledge/vaultdb-schema.yaml")
                .unwrap();
        let parsed: serde_yaml_ng::Value = serde_yaml_ng::from_str(&schema).unwrap();
        let collections = &parsed["collections"];
        assert_eq!(
            collections["policies"]["fields"]["trigger"]["type"].as_str(),
            Some("list")
        );
        assert_eq!(
            collections["policies"]["fields"]["result"]["type"].as_str(),
            Some("list")
        );
        assert_eq!(
            collections["events"]["fields"]["data"]["type"].as_str(),
            Some("list")
        );
        assert_eq!(
            collections["events"]["fields"]["next"]["type"].as_str(),
            Some("list")
        );
        assert_eq!(collections["evidence"]["folder"].as_str(), Some("evidence"));
        let kinds: Vec<&str> = collections["evidence"]["fields"]["kind"]["enum"]
            .as_sequence()
            .unwrap()
            .iter()
            .filter_map(serde_yaml_ng::Value::as_str)
            .collect();
        assert!(kinds.contains(&"customer_answer"));
        assert!(kinds.contains(&"workshop"));
    }

    #[test]
    fn embedded_schema_models_the_renamed_and_cleaned_collections() {
        let schema =
            crate::config::embedded::Assets::get_str("addons/knowledge/vaultdb-schema.yaml")
                .unwrap();
        let parsed: serde_yaml_ng::Value = serde_yaml_ng::from_str(&schema).unwrap();
        let collections = &parsed["collections"];
        for removed in ["definitions", "releases", "features", "stages", "scenarios"] {
            assert!(
                collections.get(removed).is_none(),
                "removed collection {removed}"
            );
        }
        assert_eq!(
            collections["acceptance-criteria"]["folder"].as_str(),
            Some("acceptance-criteria")
        );
        assert_eq!(collections["epics"]["folder"].as_str(), Some("epics"));
        assert_eq!(collections["stories"]["folder"].as_str(), Some("stories"));
        assert_eq!(
            collections["milestones"]["folder"].as_str(),
            Some("milestones")
        );
        assert!(collections["stories"]["fields"].get("epic").is_some());
        assert!(collections["stories"]["fields"].get("milestone").is_some());
        assert!(
            collections["acceptance-criteria"]["fields"]
                .get("kind")
                .is_none()
        );
        assert!(
            collections["acceptance-criteria"]["fields"]
                .get("assumed")
                .is_none()
        );
        assert_eq!(
            collections["subdomains"]["fields"]["kind"]["enum"]
                .as_sequence()
                .unwrap()
                .iter()
                .filter_map(serde_yaml_ng::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["core", "supporting", "generic"]
        );
        assert_eq!(
            collections["bounded-contexts"]["fields"]["kind"]["enum"]
                .as_sequence()
                .unwrap()
                .iter()
                .filter_map(serde_yaml_ng::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["internal", "external"]
        );
        assert!(
            collections["interfaces"]["required"]
                .as_sequence()
                .unwrap()
                .iter()
                .any(|field| field.as_str() == Some("relationship"))
        );
        assert!(collections["interfaces"]["fields"].get("from").is_none());
        assert!(collections["interfaces"]["fields"].get("to").is_none());
        assert!(
            collections["context-relationships"]["fields"]
                .get("interfaces")
                .is_none()
        );
        assert!(collections["goals"]["fields"].get("vision").is_none());
        assert!(collections["personas"]["fields"].get("actors").is_none());
        assert!(collections["actors"]["fields"].get("tasks").is_none());
        assert_eq!(
            collections["processes"]["fields"]["trigger"]["type"].as_str(),
            Some("list")
        );
        for (name, collection) in collections.as_mapping().unwrap() {
            let name = name.as_str().unwrap();
            if name == "eventstorming" {
                continue;
            }
            let required = collection["required"]
                .as_sequence()
                .unwrap()
                .iter()
                .filter_map(serde_yaml_ng::Value::as_str)
                .collect::<Vec<_>>();
            assert!(
                required.contains(&"description"),
                "collection {name} must require description"
            );
        }
        assert!(
            collections["personas"]["fields"]
                .get("represents")
                .is_none()
        );
        assert_eq!(
            collections["goals"]["fields"]["metric"]["type"].as_str(),
            Some("string")
        );
        let patterns: Vec<&str> = collections["context-relationships"]["fields"]["pattern"]["enum"]
            .as_sequence()
            .unwrap()
            .iter()
            .filter_map(serde_yaml_ng::Value::as_str)
            .collect();
        assert_eq!(
            patterns,
            vec![
                "partnership",
                "shared_kernel",
                "customer_supplier",
                "conformist",
                "anticorruption_layer",
                "open_host_service",
                "published_language",
                "separate_ways"
            ]
        );
        assert!(
            collections["changes"]["required"]
                .as_sequence()
                .unwrap()
                .iter()
                .any(|field| field.as_str() == Some("change_id"))
        );
    }

    #[test]
    fn story_rules_and_processes_are_checked_against_acceptance_criteria() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "subdomains/SD-001.md",
            "---\nid: SD-001\ntype: Subdomain\ntitle: Terminbuchung\nowner: kokomo\nstatus: reviewed\ndescription: Kernbereich.\nconfidence: assumed\nkind: core\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Terminverwaltung\nowner: kokomo\nstatus: reviewed\ndescription: Verwaltet Termine.\nconfidence: assumed\nkind: internal\nsubdomain: \"[[SD-001]]\"\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel eins\nowner: kokomo\nstatus: reviewed\ndescription: Eine Regel.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\n---\nRegeltext.\n",
        );
        write_record(
            dir.path(),
            "commands/CMD-001.md",
            "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Termin buchen.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "policies/POL-001.md",
            "---\nid: POL-001\ntype: Policy\ntitle: Buchung bestätigen\nowner: kokomo\nstatus: reviewed\ndescription: Bestätigt die Buchung.\nconfidence: assumed\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "processes/PROC-001.md",
            "---\nid: PROC-001\ntype: Process\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Ablauf der Buchung.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\ncommands: [\"[[CMD-001]]\"]\npolicies: [\"[[POL-001]]\"]\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Freier Termin wird gebucht\nowner: kokomo\nstatus: reviewed\ndescription: Die Kundin bucht einen freien Termin.\nconfidence: assumed\nstory: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\n---\nText.\n",
        );
        write_record(
            dir.path(),
            "stories/ST-001.md",
            "---\nid: ST-001\ntype: Story\ntitle: Einfache Terminbuchung\nowner: kokomo\nstatus: reviewed\ndescription: Erste Story.\nconfidence: assumed\nrules: [\"[[RULE-001]]\"]\nprocesses: [\"[[PROC-001]]\"]\nsize: S\n---\nDie Story beschreibt das Verhalten.\n",
        );

        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        write_record(
            dir.path(),
            "stories/ST-001.md",
            "---\nid: ST-001\ntype: Story\ntitle: Einfache Terminbuchung\nowner: kokomo\nstatus: reviewed\ndescription: Erste Story.\nconfidence: assumed\nrules: []\nprocesses: []\nsize: S\n---\nDie Story beschreibt das Verhalten.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("rules differ from acceptance criteria of `ST-001`")
                    && finding.contains("missing: RULE-001")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("processes differ from acceptance criteria of `ST-001`")
                    && finding.contains("missing: PROC-001")
            }),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn command_and_event_context_must_match_process_context() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        for (sd, bc) in [("SD-001", "BC-001"), ("SD-002", "BC-002")] {
            write_record(
                dir.path(),
                &format!("subdomains/{sd}.md"),
                &format!(
                    "---\nid: {sd}\ntype: Subdomain\ntitle: Bereich {sd}\nowner: kokomo\nstatus: reviewed\ndescription: Bereich.\nconfidence: assumed\nkind: core\n---\nBody.\n"
                ),
            );
            write_record(
                dir.path(),
                &format!("bounded-contexts/{bc}.md"),
                &format!(
                    "---\nid: {bc}\ntype: BoundedContext\ntitle: Kontext {bc}\nowner: kokomo\nstatus: reviewed\ndescription: Kontext.\nconfidence: assumed\nkind: internal\nsubdomain: \"[[{sd}]]\"\n---\nBody.\n"
                ),
            );
        }
        write_record(
            dir.path(),
            "processes/PROC-001.md",
            "---\nid: PROC-001\ntype: Process\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Ablauf.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\ncommands: [\"[[CMD-001]]\"]\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "commands/CMD-001.md",
            "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Termin buchen.\nconfidence: assumed\ncontext: \"[[BC-002]]\"\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "events/EV-001.md",
            "---\nid: EV-001\ntype: Event\ntitle: Termin gebucht\nowner: kokomo\nstatus: reviewed\ndescription: Termin gebucht.\nconfidence: assumed\nprocess: \"[[PROC-001]]\"\ncontext: \"[[BC-002]]\"\n---\nBody.\n",
        );

        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("Command `CMD-001` context `BC-002` differs from process `PROC-001` context `BC-001`")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("Event `EV-001` context `BC-002` differs from process `PROC-001` context `BC-001`")
            }),
            "{:?}",
            report.findings
        );

        for (relative, content) in [
            (
                "commands/CMD-001.md",
                "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Termin buchen.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\n---\nBody.\n",
            ),
            (
                "events/EV-001.md",
                "---\nid: EV-001\ntype: Event\ntitle: Termin gebucht\nowner: kokomo\nstatus: reviewed\ndescription: Termin gebucht.\nconfidence: assumed\nprocess: \"[[PROC-001]]\"\ncontext: \"[[BC-001]]\"\n---\nBody.\n",
            ),
        ] {
            write_record(dir.path(), relative, content);
        }
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn subdomain_is_required_for_internal_and_forbidden_for_external_context() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "subdomains/SD-001.md",
            "---\nid: SD-001\ntype: Subdomain\ntitle: Terminbuchung\nowner: kokomo\nstatus: reviewed\ndescription: Kernbereich.\nconfidence: assumed\nkind: core\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Terminverwaltung\nowner: kokomo\nstatus: reviewed\ndescription: Verwaltet Termine.\nconfidence: assumed\nkind: internal\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "bounded-contexts/BC-090.md",
            "---\nid: BC-090\ntype: BoundedContext\ntitle: Zahlungsanbieter\nowner: kokomo\nstatus: reviewed\ndescription: Externer Dienst.\nconfidence: assumed\nkind: external\nsubdomain: \"[[SD-001]]\"\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("internal bounded context requires `subdomain`")),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding
                    .contains("external bounded context must not link a `subdomain`")),
            "{:?}",
            report.findings
        );

        write_record(
            dir.path(),
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Terminverwaltung\nowner: kokomo\nstatus: reviewed\ndescription: Verwaltet Termine.\nconfidence: assumed\nkind: internal\nsubdomain: \"[[SD-001]]\"\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "bounded-contexts/BC-090.md",
            "---\nid: BC-090\ntype: BoundedContext\ntitle: Zahlungsanbieter\nowner: kokomo\nstatus: reviewed\ndescription: Externer Dienst.\nconfidence: assumed\nkind: external\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn term_value_range_must_not_repeat_lifecycle_states() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "terms/TERM-001.md",
            "---\nid: TERM-001\ntype: Term\ntitle: Termin\nowner: kokomo\nstatus: reviewed\ndescription: Ein Termin.\nconfidence: assumed\nstates: [\"frei\", \"gebucht\"]\nvalue_range: \"frei, gebucht\"\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("`value_range` repeats lifecycle state")),
            "{:?}",
            report.findings
        );
        write_record(
            dir.path(),
            "terms/TERM-001.md",
            "---\nid: TERM-001\ntype: Term\ntitle: Termin\nowner: kokomo\nstatus: reviewed\ndescription: Ein Termin.\nconfidence: assumed\nstates: [\"frei\", \"gebucht\"]\nvalue_range: \"1..5\"\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn decision_resolves_requires_answered_question() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "questions/Q-001.md",
            "---\nid: Q-001\ntype: Question\ntitle: Darf ein Termin mehrfach verschoben werden?\nowner: shared\nstatus: open\ndescription: Offene Frage.\nconfidence: assumed\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "decisions/DEC-001.md",
            "---\nid: DEC-001\ntype: Decision\ntitle: Verschiebung später\nowner: shared\nstatus: approved\ndescription: Die Verschiebung folgt später.\nconfidence: confirmed\nresolves: [\"[[Q-001]]\"]\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains(
                    "Question `Q-001` is resolved by `DEC-001` but still has status `open`",
                )
            }),
            "{:?}",
            report.findings
        );
        write_record(
            dir.path(),
            "questions/Q-001.md",
            "---\nid: Q-001\ntype: Question\ntitle: Darf ein Termin mehrfach verschoben werden?\nowner: shared\nstatus: answered\ndescription: Offene Frage.\nconfidence: assumed\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn epic_title_copying_a_model_record_is_a_finding() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "processes/PROC-001.md",
            "---\nid: PROC-001\ntype: Process\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Ablauf.\nconfidence: assumed\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "epics/EP-001.md",
            "---\nid: EP-001\ntype: Epic\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Epic.\nconfidence: assumed\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding
                    .contains("Epic title `Termin buchen` duplicates model record title (PROC-001)")
            }),
            "{:?}",
            report.findings
        );
        write_record(
            dir.path(),
            "epics/EP-001.md",
            "---\nid: EP-001\ntype: Epic\ntitle: Kundinnen buchen Termine\nowner: kokomo\nstatus: reviewed\ndescription: Epic.\nconfidence: assumed\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn story_and_vision_bodies_do_not_repeat_frontmatter_links_or_copy_rule_text() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "goals/GOAL-001.md",
            "---\nid: GOAL-001\ntype: Goal\ntitle: Zuverlässig buchen\nowner: kokomo\nstatus: reviewed\ndescription: Termine zuverlässig reservieren.\nconfidence: assumed\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "vision/VIS-001.md",
            "---\nid: VIS-001\ntype: Vision\ntitle: Terminbuchung\nowner: kokomo\nstatus: approved\ndescription: Vision der Terminbuchung.\nconfidence: assumed\ngoals: [\"[[GOAL-001]]\"]\n---\nDie Vision beschreibt [[GOAL-001]].\n",
        );
        write_record(
            dir.path(),
            "rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel eins\nowner: kokomo\nstatus: reviewed\ndescription: Eine Regel.\nconfidence: assumed\n---\nRegeltext.\n",
        );
        write_record(
            dir.path(),
            "stories/ST-001.md",
            "---\nid: ST-001\ntype: Story\ntitle: Einfache Buchung\nowner: kokomo\nstatus: reviewed\ndescription: Erste Story.\nconfidence: assumed\nrules: [\"[[RULE-001]]\"]\nsize: S\n---\n[[RULE-001]] Regel eins: Eine Regel.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("body repeats frontmatter link")
                    && finding.contains("GOAL-001")),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("body repeats frontmatter link")
                    && finding.contains("RULE-001")),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| { finding.contains("Story body copies `Rule` `RULE-001` text") }),
            "{:?}",
            report.findings
        );

        write_record(
            dir.path(),
            "vision/VIS-001.md",
            "---\nid: VIS-001\ntype: Vision\ntitle: Terminbuchung\nowner: kokomo\nstatus: approved\ndescription: Vision der Terminbuchung.\nconfidence: assumed\ngoals: [\"[[GOAL-001]]\"]\n---\nDie Vision beschreibt das Ziel.\n",
        );
        write_record(
            dir.path(),
            "stories/ST-001.md",
            "---\nid: ST-001\ntype: Story\ntitle: Einfache Buchung\nowner: kokomo\nstatus: reviewed\ndescription: Erste Story.\nconfidence: assumed\nrules: [\"[[RULE-001]]\"]\nsize: S\n---\nDie Story beschreibt das Verhalten.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn question_affects_and_evidence_supports_accept_domain_types() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "subdomains/SD-001.md",
            "---\nid: SD-001\ntype: Subdomain\ntitle: Terminbuchung\nowner: kokomo\nstatus: reviewed\ndescription: Kernbereich.\nconfidence: assumed\nkind: core\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Terminverwaltung\nowner: kokomo\nstatus: reviewed\ndescription: Verwaltet Termine.\nconfidence: assumed\nkind: internal\nsubdomain: \"[[SD-001]]\"\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "context-relationships/CM-001.md",
            "---\nid: CM-001\ntype: ContextRelationship\ntitle: Selbstbeziehung\nowner: kokomo\nstatus: reviewed\ndescription: Interne Beziehung.\nconfidence: assumed\nupstream: \"[[BC-001]]\"\ndownstream: \"[[BC-001]]\"\npattern: conformist\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "commands/CMD-001.md",
            "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Termin buchen.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "policies/POL-001.md",
            "---\nid: POL-001\ntype: Policy\ntitle: Buchung bestätigen\nowner: kokomo\nstatus: reviewed\ndescription: Bestätigt die Buchung.\nconfidence: assumed\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "processes/PROC-001.md",
            "---\nid: PROC-001\ntype: Process\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Ablauf.\nconfidence: assumed\ncontext: \"[[BC-001]]\"\ncommands: [\"[[CMD-001]]\"]\npolicies: [\"[[POL-001]]\"]\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Freier Termin wird gebucht\nowner: kokomo\nstatus: reviewed\ndescription: Die Kundin bucht einen freien Termin.\nconfidence: assumed\n---\nText.\n",
        );
        write_record(
            dir.path(),
            "questions/Q-001.md",
            "---\nid: Q-001\ntype: Question\ntitle: Frage\nowner: shared\nstatus: open\ndescription: Eine Frage.\nconfidence: assumed\naffects: [\"[[CMD-001]]\", \"[[POL-001]]\", \"[[SD-001]]\", \"[[CM-001]]\", \"[[AC-001]]\"]\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "evidence/EVID-001.md",
            "---\nid: EVID-001\ntype: Evidence\ntitle: Kundenantwort\nowner: shared\nstatus: reviewed\ndescription: Kunde bestätigt die Annahme.\nconfidence: assumed\nkind: customer_answer\nsupports: [\"[[CMD-001]]\", \"[[POL-001]]\", \"[[PROC-001]]\"]\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn interaction_inventory_is_validated_against_feature_files() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            knowledge,
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Titel\nowner: kokomo\nstatus: reviewed\ndescription: Ein Akzeptanzkriterium.\nconfidence: assumed\nstory: \"[[ST-001]]\"\nverifies: []\nuses: []\n---\nText.\n",
        );
        write_record(
            knowledge,
            "usecases/UC-001.md",
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors:\n- '[[ACT-001]]'\ncapabilities:\n- cap-one\nrules:\n- '[[RULE-001]]'\nacceptance_criteria:\n- '[[AC-001]]'\ndelivers:\n- '[[ST-001]]'\n---\n",
        );
        let contract_dir = project.path().join("givn/specs/uc-001");
        std::fs::create_dir_all(&contract_dir).unwrap();
        std::fs::write(
            contract_dir.join("usecase.md"),
            usecase_contract(
                "uc-001",
                &["ACT-001 Actor"],
                &["RULE-001"],
                &["cap-one"],
                &[("cap-one", "do it", "Titel")],
            ),
        )
        .unwrap();
        std::fs::write(
            contract_dir.join("cap-one.feature"),
            "Feature: Demo\n\n  @AC-001 @e2e\n  Scenario: Titel\n    Given something\n",
        )
        .unwrap();

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        std::fs::write(
            contract_dir.join("usecase.md"),
            usecase_contract(
                "uc-001",
                &["ACT-001 Actor"],
                &["RULE-001"],
                &["cap-one"],
                &[("cap-one", "do it", "Anderer Titel")],
            ),
        )
        .unwrap();
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("e2e scenarios for capability `cap-one`")
                    && finding.contains("Anderer Titel")
                    && finding.contains("Titel")
            }),
            "{:?}",
            report.findings
        );

        std::fs::write(
            contract_dir.join("usecase.md"),
            usecase_contract(
                "uc-001",
                &["ACT-001 Actor"],
                &["RULE-001"],
                &["cap-one", "cap-two"],
                &[("cap-one", "do it", "Titel")],
            ),
        )
        .unwrap();
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("capabilities differ from the `## Interactions` inventory")
                    && finding.contains("extra: cap-two")
            }),
            "{:?}",
            report.findings
        );

        std::fs::write(
            contract_dir.join("usecase.md"),
            usecase_contract(
                "uc-001",
                &["ACT-001 Actor"],
                &["RULE-001"],
                &["cap-one", "cap-two"],
                &[
                    ("cap-one", "do it", "Titel"),
                    ("cap-two", "do more", "Zweiter Titel"),
                ],
            ),
        )
        .unwrap();
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("capability `cap-two` has no feature file `cap-two.feature`")
            }),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn sync_generates_usecase_index_and_check_detects_drift() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            knowledge,
            "actors/ACT-001-sender.md",
            "---\nid: ACT-001\ntype: Actor\ntitle: Sender\nowner: kokomo\nstatus: reviewed\ndescription: Sendet Meldungen.\nconfidence: assumed\nactor_type: role\n---\nBody.\n",
        );
        write_record(
            knowledge,
            "rules/RULE-001-regel.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Regel eins\nowner: kokomo\nstatus: reviewed\ndescription: Eine Regel.\nconfidence: assumed\n---\nRegeltext.\n",
        );
        write_record(
            knowledge,
            "stories/ST-001-story.md",
            "---\nid: ST-001\ntype: Story\ntitle: Story eins\nowner: kokomo\nstatus: reviewed\ndescription: Eine Story.\nconfidence: assumed\n---\nBody.\n",
        );
        write_record(
            knowledge,
            "acceptance-criteria/AC-001-kriterium.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Kriterium eins\nowner: kokomo\nstatus: reviewed\ndescription: Ein Kriterium.\nconfidence: assumed\nstory: \"[[ST-001-story]]\"\nverifies: []\nuses: []\n---\nText.\n",
        );
        let contract_dir = project.path().join("givn/specs/uc-001");
        std::fs::create_dir_all(&contract_dir).unwrap();
        std::fs::write(
            contract_dir.join("usecase.md"),
            usecase_contract(
                "uc-001",
                &["ACT-001 Sender"],
                &["RULE-001"],
                &["cap-one"],
                &[("cap-one", "do it", "Titel")],
            ),
        )
        .unwrap();
        std::fs::write(
            contract_dir.join("cap-one.feature"),
            "Feature: Demo\n\n  @AC-001 @e2e\n  Scenario: Titel\n    Given something\n",
        )
        .unwrap();

        let report = sync_knowledge(project.path(), knowledge).unwrap();
        assert_eq!(report.written.len(), 1, "{:?}", report.written);
        assert_eq!(report.unchanged, 0);
        let index_path = knowledge.join("usecases/UC-001.md");
        assert_eq!(report.written[0], index_path);
        let content = std::fs::read_to_string(&index_path).unwrap();
        assert!(content.contains("id: UC-001"), "{content}");
        assert!(
            content.contains("actors:\n- '[[ACT-001-sender]]'"),
            "{content}"
        );
        assert!(content.contains("capabilities:\n- cap-one"), "{content}");
        assert!(
            content.contains("rules:\n- '[[RULE-001-regel]]'"),
            "{content}"
        );
        assert!(
            content.contains("acceptance_criteria:\n- '[[AC-001-kriterium]]'"),
            "{content}"
        );
        assert!(
            content.contains("delivers:\n- '[[ST-001-story]]'"),
            "{content}"
        );
        assert!(content.ends_with("---\n"), "{content}");

        let report = sync_knowledge(project.path(), knowledge).unwrap();
        assert!(report.written.is_empty());
        assert_eq!(report.unchanged, 1);

        let mut check = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut check).unwrap();
        assert!(check.findings.is_empty(), "{:?}", check.findings);

        let custom = content
            .replace("title: UC-001", "title: Mein Use Case")
            .replace("status: approved", "status: draft");
        std::fs::write(&index_path, &custom).unwrap();
        let report = sync_knowledge(project.path(), knowledge).unwrap();
        assert!(report.written.is_empty());
        assert_eq!(report.unchanged, 1);

        let drifted = custom.replace("- cap-one", "- other");
        std::fs::write(&index_path, &drifted).unwrap();
        let mut check = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut check).unwrap();
        assert!(
            check.findings.iter().any(|finding| {
                finding.contains("capabilities differ from givn/specs/uc-001/usecase.md")
                    && finding.contains("missing: cap-one")
                    && finding.contains("extra: other")
            }),
            "{:?}",
            check.findings
        );
        let report = sync_knowledge(project.path(), knowledge).unwrap();
        assert_eq!(report.written.len(), 1);
        let restored = std::fs::read_to_string(&index_path).unwrap();
        assert!(restored.contains("title: Mein Use Case"), "{restored}");
        assert!(restored.contains("status: draft"), "{restored}");
        assert!(restored.contains("- cap-one"), "{restored}");
    }

    #[test]
    fn context_relationship_pattern_must_be_one_of_the_enum_values() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "subdomains/SD-001.md",
            "---\nid: SD-001\ntype: Subdomain\ntitle: Bereich\nowner: kokomo\nstatus: reviewed\ndescription: Bereich.\nconfidence: assumed\nkind: core\n---\nBody.\n",
        );
        for bc in ["BC-001", "BC-002"] {
            write_record(
                dir.path(),
                &format!("bounded-contexts/{bc}.md"),
                &format!(
                    "---\nid: {bc}\ntype: BoundedContext\ntitle: Kontext {bc}\nowner: kokomo\nstatus: reviewed\ndescription: Kontext.\nconfidence: assumed\nkind: internal\nsubdomain: \"[[SD-001]]\"\n---\nBody.\n"
                ),
            );
        }
        write_record(
            dir.path(),
            "context-relationships/CM-001.md",
            "---\nid: CM-001\ntype: ContextRelationship\ntitle: Beziehung\nowner: kokomo\nstatus: reviewed\ndescription: Beziehung.\nconfidence: assumed\nupstream: \"[[BC-001]]\"\ndownstream: \"[[BC-002]]\"\npattern: conformist\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        write_record(
            dir.path(),
            "context-relationships/CM-001.md",
            "---\nid: CM-001\ntype: ContextRelationship\ntitle: Beziehung\nowner: kokomo\nstatus: reviewed\ndescription: Beziehung.\nconfidence: assumed\nupstream: \"[[BC-001]]\"\ndownstream: \"[[BC-002]]\"\npattern: OHS/PL\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("field `pattern` value `OHS/PL` must be one of")),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn process_trigger_only_accepts_events() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "commands/CMD-001.md",
            "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Termin buchen.\nconfidence: assumed\n---\nBody.\n",
        );
        write_record(
            dir.path(),
            "processes/PROC-001.md",
            "---\nid: PROC-001\ntype: Process\ntitle: Termin buchen\nowner: kokomo\nstatus: reviewed\ndescription: Ablauf.\nconfidence: assumed\ntrigger: [\"[[CMD-001]]\"]\ncommands: [\"[[CMD-001]]\"]\n---\nBody.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains(
                    "relation `trigger` points to `CMD-001` of type `Command` (allowed: Event)",
                )
            }),
            "{:?}",
            report.findings
        );
    }

    #[test]
    fn use_case_and_change_index_bodies_stay_empty() {
        let dir = tempfile::tempdir().unwrap();
        write_vault_basics(dir.path());
        write_record(
            dir.path(),
            "usecases/UC-001.md",
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\n---\nProsa im Index.\n",
        );
        write_record(
            dir.path(),
            "changes/CHG-001.md",
            "---\nid: CHG-001\ntype: Change\ntitle: Change\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nchange_id: demo\n---\nChange-ID: demo, setzt MS-001 um.\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("index record `UseCase` must keep its body empty")),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.contains("index record `Change` must keep its body empty")),
            "{:?}",
            report.findings
        );
    }
}
