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
    "definitions",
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
    "releases",
    "features",
    "stages",
    "scenarios",
    "questions",
    "decisions",
    "evidence",
    "usecases",
    "changes",
    "feedback",
];

const KOKOMO_TYPES: &[&str] = &[
    "Vision",
    "Persona",
    "Actor",
    "Term",
    "Definition",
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
    "Release",
    "Feature",
    "Stage",
    "Scenario",
];

const GIVN_TYPES: &[&str] = &["UseCase", "Change", "Feedback"];
const SHARED_TYPES: &[&str] = &["Question", "Decision", "Evidence", "Convention"];

const EXPECTED_FOLDER_TYPES: &[(&str, &str)] = &[
    ("vision", "Vision"),
    ("personas", "Persona"),
    ("actors", "Actor"),
    ("terms", "Term"),
    ("definitions", "Definition"),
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
    ("releases", "Release"),
    ("features", "Feature"),
    ("stages", "Stage"),
    ("scenarios", "Scenario"),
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
    ("Definition", "DEF-"),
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
    ("Release", "REL-"),
    ("Feature", "F-"),
    ("Stage", "F-"),
    ("Scenario", "SC-"),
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
    ("stage", &["Stage"]),
    ("verifies", &["Rule"]),
    (
        "uses",
        &["Command", "Policy", "ReadModel", "ContextInterface"],
    ),
    ("feature", &["Feature"]),
    ("release", &["Release"]),
    ("processes", &["Process"]),
    ("rules", &["Rule"]),
    ("scenarios", &["Scenario"]),
    ("actor", &["Actor"]),
    ("upstream", &["BoundedContext"]),
    ("downstream", &["BoundedContext"]),
    ("from", &["BoundedContext"]),
    ("to", &["BoundedContext"]),
    ("subdomain", &["Subdomain"]),
    ("interfaces", &["ContextInterface"]),
    ("commands", &["Command"]),
    ("policies", &["Policy"]),
    ("goals", &["Goal"]),
    ("resolves", &["Question"]),
    (
        "affects",
        &[
            "Term",
            "Rule",
            "Persona",
            "Actor",
            "BoundedContext",
            "Feature",
            "Stage",
        ],
    ),
    ("usecases", &["UseCase"]),
    ("implements", &["Stage", "Feature"]),
    ("change", &["Change"]),
    ("delivers", &["Stage", "Feature"]),
    ("targets", &[]),
    ("see_also", &[]),
    ("data", &["Definition", "Term"]),
    ("next", &["Event"]),
    ("trigger", &["Event", "Command"]),
    ("result", &["Event", "Command"]),
    (
        "supports",
        &[
            "Vision",
            "Goal",
            "Persona",
            "Actor",
            "Term",
            "Definition",
            "BoundedContext",
            "Rule",
            "Feature",
            "Stage",
            "Scenario",
            "Question",
            "Decision",
        ],
    ),
];

/// Typed relation fields that accept only a YAML list of wikilinks.
const WIKILINK_LIST_RELATIONS: &[(&str, &[&str])] = &[
    ("Policy", &["trigger", "result"]),
    ("Event", &["data", "next"]),
    ("Evidence", &["supports"]),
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
        &["aggregates", "rules", "processes", "interfaces"],
    ),
    ("Command", &["rules"]),
    ("Aggregate", &["rules"]),
    ("Stage", &["scenarios"]),
    ("Feature", &["stages"]),
    ("Release", &["stages"]),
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
        let status = string_field(&frontmatter, "status");
        let confidence = string_field(&frontmatter, "confidence");
        let description = string_field(&frontmatter, "description");
        let title = string_field(&frontmatter, "title");
        for (field, value) in [
            ("id", id.as_deref()),
            ("type", typ.as_deref()),
            ("title", title.as_deref()),
            ("description", description.as_deref()),
            ("owner", owner.as_deref()),
            ("status", status.as_deref()),
            ("confidence", confidence.as_deref()),
        ] {
            if value.is_none_or(str::is_empty) {
                report.findings.push(format!(
                    "{}: required frontmatter field `{field}` is missing or empty",
                    relative.display()
                ));
            }
        }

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
    let Some(spec) = collection else {
        return;
    };
    if let Some(required) = spec
        .get("required")
        .and_then(serde_yaml_ng::Value::as_sequence)
    {
        for item in required {
            let Some(field) = item.as_str() else {
                continue;
            };
            if [
                "id",
                "type",
                "title",
                "description",
                "owner",
                "status",
                "confidence",
            ]
            .contains(&field)
            {
                continue;
            }
            if frontmatter.get(field).is_none() {
                report.findings.push(format!(
                    "{}: required schema field `{field}` is missing",
                    relative.display()
                ));
            }
        }
    }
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
    for name in [
        "RULE.md",
        "PERSONA.md",
        "SCENARIO.md",
        "USECASE.md",
        "FEEDBACK.md",
        "EVIDENCE.md",
    ] {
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
struct FeatureScenario {
    title: String,
    relations: BTreeSet<String>,
    file: PathBuf,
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

fn check_givn_contracts(
    project_root: &Path,
    root: &Path,
    active_change: Option<&str>,
    report: &mut Report,
) -> Result<()> {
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

    let mut contracts_by_uc: BTreeMap<String, Vec<ContractCandidate>> = BTreeMap::new();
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

    let mut features: BTreeMap<String, FeatureScenario> = BTreeMap::new();
    let mut feature_origins: BTreeMap<String, Option<String>> = BTreeMap::new();
    for spec_root in &spec_roots {
        if !spec_root.specs.is_dir() {
            continue;
        }
        for (id, scenario) in collect_feature_scenarios(&spec_root.specs)? {
            if let Some(previous_change) = feature_origins.get(&id).cloned() {
                match (previous_change.as_deref(), spec_root.change.as_deref()) {
                    (None, Some(_)) | (Some(_), None) => {
                        // An active change delta overrides the permanent spec.
                    }
                    (previous, current) => {
                        let context = if previous == current {
                            "within one spec root"
                        } else {
                            "across active changes"
                        };
                        let previous_file = features
                            .get(&id)
                            .map(|feature| relative_to(project_root, &feature.file))
                            .unwrap_or_default();
                        report.findings.push(format!(
                            "scenario @{id} is defined more than once {context}: {previous_file} and {}",
                            relative_to(project_root, &scenario.file)
                        ));
                    }
                }
            }
            feature_origins.insert(id.clone(), spec_root.change.clone());
            features.insert(id, scenario);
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
        let contract = std::fs::read_to_string(contract_path)
            .with_context(|| format!("read {}", contract_path.display()))?;
        let index_actors = linked_ids(frontmatter, "actors", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("ACT-"))
            .collect::<BTreeSet<_>>();
        let index_rules = linked_ids(frontmatter, "rules", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("RULE-"))
            .collect::<BTreeSet<_>>();
        let index_capabilities = string_list_field(frontmatter, "capabilities");
        let index_scenarios = linked_ids(frontmatter, "scenarios", &id_by_stem)
            .into_iter()
            .filter(|id| id.starts_with("SC-"))
            .collect::<BTreeSet<_>>();

        let contract_actors = extract_prefixed_ids(&contract, "ACT-");
        let contract_rules = extract_prefixed_ids(&contract, "RULE-");
        let contract_capabilities = usecase_capabilities(&contract);
        let contract_dirs = candidates
            .iter()
            .map(|candidate| candidate.directory.as_path())
            .collect::<Vec<_>>();
        let contract_scenarios = features
            .iter()
            .filter(|(_, scenario)| {
                contract_dirs
                    .iter()
                    .any(|directory| scenario.file.starts_with(directory))
            })
            .map(|(id, _)| id.clone())
            .collect::<BTreeSet<_>>();

        let context = relative_to(project_root, contract_path);
        compare_sets(
            report,
            &source,
            "actors",
            &index_actors,
            &contract_actors,
            &context,
        );
        compare_sets(
            report,
            &source,
            "rules",
            &index_rules,
            &contract_rules,
            &context,
        );
        compare_sets(
            report,
            &source,
            "capabilities",
            &index_capabilities,
            &contract_capabilities,
            &context,
        );
        compare_sets(
            report,
            &source,
            "scenarios",
            &index_scenarios,
            &contract_scenarios,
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

    if !features.is_empty() {
        let scenario_ids = records
            .iter()
            .filter(|(_, frontmatter)| {
                string_field(frontmatter, "type").as_deref() == Some("Scenario")
            })
            .filter_map(|(_, frontmatter)| string_field(frontmatter, "id"))
            .collect::<BTreeSet<_>>();
        for (path, frontmatter) in &records {
            if string_field(frontmatter, "type").as_deref() != Some("Scenario") {
                continue;
            }
            let Some(id) = string_field(frontmatter, "id") else {
                continue;
            };
            let source = relative_to(root, path);
            let Some(feature) = features.get(&id) else {
                report.findings.push(format!(
                    "{source}: scenario has no feature tag @{id} in the Givn spec corpus"
                ));
                continue;
            };
            let verifies = linked_ids(frontmatter, "verifies", &id_by_stem)
                .into_iter()
                .filter(|target| target.starts_with("RULE-"))
                .collect::<BTreeSet<_>>();
            let uses = linked_ids(frontmatter, "uses", &id_by_stem)
                .into_iter()
                .filter(|target| {
                    ["CMD-", "POL-", "RM-", "IF-"]
                        .iter()
                        .any(|prefix| target.starts_with(prefix))
                })
                .collect::<BTreeSet<_>>();
            let feature_rules = feature
                .relations
                .iter()
                .filter(|tag| tag.starts_with("RULE-"))
                .cloned()
                .collect::<BTreeSet<_>>();
            let feature_uses = feature
                .relations
                .iter()
                .filter(|tag| !tag.starts_with("RULE-"))
                .cloned()
                .collect::<BTreeSet<_>>();
            let context = relative_to(project_root, &feature.file);
            compare_sets(
                report,
                &source,
                "verifies",
                &verifies,
                &feature_rules,
                &format!("feature {context}"),
            );
            compare_sets(
                report,
                &source,
                "uses",
                &uses,
                &feature_uses,
                &format!("feature {context}"),
            );
            if feature.title != string_field(frontmatter, "title").unwrap_or_default() {
                report.findings.push(format!(
                    "{source}: title differs from feature {context}: `{}`",
                    feature.title
                ));
            }
        }
        for id in features.keys() {
            if !scenario_ids.contains(id) {
                let context = features
                    .get(id)
                    .map(|feature| relative_to(project_root, &feature.file))
                    .unwrap_or_default();
                report.findings.push(format!(
                    "feature scenario @{id} in {context} has no knowledge scenario record"
                ));
            }
        }
    }

    check_stage_contracts(&records, &id_by_stem, root, report)?;

    let mut change_ids: BTreeMap<String, String> = BTreeMap::new();
    for (path, frontmatter) in &records {
        if string_field(frontmatter, "type").as_deref() != Some("Change") {
            continue;
        }
        let source = relative_to(root, path);
        match string_field(frontmatter, "change_id") {
            Some(change_id) if !change_id.trim().is_empty() => {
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
            _ => report
                .findings
                .push(format!("{source}: Change index record has no `change_id`")),
        }
    }
    Ok(())
}

fn check_stage_contracts(
    records: &[(PathBuf, serde_yaml_ng::Value)],
    id_by_stem: &BTreeMap<String, String>,
    root: &Path,
    report: &mut Report,
) -> Result<()> {
    let mut stage_scenarios: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut scenario_verifies: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut scenario_uses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut scenario_bodies: BTreeMap<String, String> = BTreeMap::new();
    for (path, frontmatter) in records {
        if string_field(frontmatter, "type").as_deref() != Some("Scenario") {
            continue;
        }
        let Some(id) = string_field(frontmatter, "id") else {
            continue;
        };
        let stages = linked_ids(frontmatter, "stage", id_by_stem);
        for stage in stages {
            stage_scenarios.entry(stage).or_default().insert(id.clone());
        }
        scenario_verifies.insert(
            id.clone(),
            linked_ids(frontmatter, "verifies", id_by_stem)
                .into_iter()
                .filter(|target| target.starts_with("RULE-"))
                .collect(),
        );
        scenario_uses.insert(
            id.clone(),
            linked_ids(frontmatter, "uses", id_by_stem)
                .into_iter()
                .filter(|target| {
                    ["CMD-", "POL-", "RM-", "IF-"]
                        .iter()
                        .any(|prefix| target.starts_with(prefix))
                })
                .collect(),
        );
        let content = std::fs::read_to_string(path)?;
        scenario_bodies.insert(id, body_after_frontmatter(&content));
    }

    for (path, frontmatter) in records {
        if string_field(frontmatter, "type").as_deref() != Some("Stage") {
            continue;
        }
        let Some(id) = string_field(frontmatter, "id") else {
            continue;
        };
        let source = path.strip_prefix(root).unwrap_or(path).display();
        let content = std::fs::read_to_string(path)?;
        let body = body_after_frontmatter(&content);
        let mut section = "";
        let mut lines = body.lines().peekable();
        while let Some(line) = lines.next() {
            let trimmed = line.trim();
            if let Some(heading) = trimmed.strip_prefix("## ") {
                section = match heading {
                    "Szenarien" => "scenarios",
                    "Abdeckung" => "coverage",
                    _ => "",
                };
                continue;
            }
            if section == "scenarios"
                && line.starts_with("- [[")
                && let Some(target) = line
                    .split("[[")
                    .nth(1)
                    .and_then(|rest| rest.split("]]").next())
                && let Some(scenario_id) =
                    id_by_stem.get(target.rsplit('/').next().unwrap_or(target))
            {
                let expected = scenario_bodies
                    .get(scenario_id)
                    .map(|body| format!("  - Akzeptanzintention: {body}"));
                let actual = lines.peek().map(|line| line.to_string());
                if expected.as_deref() != actual.as_deref() {
                    report.findings.push(format!(
                        "{source}: scenario {scenario_id} acceptance intention differs from its Scenario body"
                    ));
                }
            }
        }

        let scs = stage_scenarios.get(&id).cloned().unwrap_or_default();
        let rules = linked_ids(frontmatter, "rules", id_by_stem)
            .into_iter()
            .filter(|target| target.starts_with("RULE-"))
            .collect::<BTreeSet<_>>();
        let mut expected: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for rule in &rules {
            let matching = scs
                .iter()
                .filter(|scenario| {
                    scenario_verifies
                        .get(*scenario)
                        .is_some_and(|verifies| verifies.contains(rule))
                })
                .cloned()
                .collect();
            expected.insert(rule.clone(), matching);
        }
        let mut elements = BTreeSet::new();
        for scenario in &scs {
            if let Some(uses) = scenario_uses.get(scenario) {
                elements.extend(uses.iter().cloned());
            }
        }
        for element in &elements {
            let matching = scs
                .iter()
                .filter(|scenario| {
                    scenario_uses
                        .get(*scenario)
                        .is_some_and(|uses| uses.contains(element))
                })
                .cloned()
                .collect();
            expected.insert(element.clone(), matching);
        }

        let mut actual: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut coverage_section = false;
        for line in body.lines() {
            let trimmed = line.trim();
            if let Some(heading) = trimmed.strip_prefix("## ") {
                coverage_section = heading == "Abdeckung";
                continue;
            }
            if !coverage_section || !trimmed.starts_with('|') {
                continue;
            }
            let cells = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>();
            if cells.len() < 2 || cells[0].starts_with("---") || cells[0] == "Element" {
                continue;
            }
            let Some(target) = cells[0]
                .split("[[")
                .nth(1)
                .and_then(|rest| rest.split("]]").next())
            else {
                continue;
            };
            let stem = target.rsplit('/').next().unwrap_or(target);
            let Some(element) = id_by_stem.get(stem) else {
                continue;
            };
            let scenarios = cells[1]
                .split([' ', ','])
                .filter(|token| token.starts_with("SC-") && token.contains('-'))
                .map(|token| token.trim_end_matches([',', ';']).to_string())
                .collect();
            actual.insert(element.clone(), scenarios);
        }
        if actual != expected {
            report.findings.push(format!(
                "{source}: stage coverage table differs from scenario relations (expected: {}; actual: {})",
                format_coverage(&expected),
                format_coverage(&actual)
            ));
        }
    }
    Ok(())
}

fn format_coverage(map: &BTreeMap<String, BTreeSet<String>>) -> String {
    if map.is_empty() {
        return "none".to_string();
    }
    map.iter()
        .map(|(element, scenarios)| {
            format!(
                "{element} -> {}",
                scenarios.iter().cloned().collect::<Vec<_>>().join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn collect_feature_scenarios(specs: &Path) -> Result<Vec<(String, FeatureScenario)>> {
    let mut features = Vec::new();
    let mut files = crate::gherkin::parse::collect_feature_files(specs);
    files.sort();
    for file in files {
        let text =
            std::fs::read_to_string(&file).with_context(|| format!("read {}", file.display()))?;
        let mut pending_tags: Vec<String> = Vec::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('@') {
                pending_tags = trimmed
                    .split_whitespace()
                    .map(|tag| tag.trim_start_matches('@').to_string())
                    .collect();
                continue;
            }
            let title = trimmed
                .strip_prefix("Scenario:")
                .or_else(|| trimmed.strip_prefix("Scenario Outline:"));
            if let Some(title) = title {
                if let Some(scenario_id) = pending_tags.iter().find(|tag| tag.starts_with("SC-")) {
                    let relations = pending_tags
                        .iter()
                        .filter(|tag| is_scenario_relation_tag(tag))
                        .cloned()
                        .collect();
                    features.push((
                        scenario_id.clone(),
                        FeatureScenario {
                            title: title.trim().to_string(),
                            relations,
                            file: file.clone(),
                        },
                    ));
                }
                pending_tags.clear();
                continue;
            }
            if trimmed.starts_with("Feature:") {
                pending_tags.clear();
            }
        }
    }
    Ok(features)
}

fn is_scenario_relation_tag(tag: &str) -> bool {
    ["RULE-", "CMD-", "POL-", "RM-", "IF-"]
        .iter()
        .any(|prefix| tag.starts_with(prefix))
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

fn usecase_capabilities(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            inside = heading.trim().eq_ignore_ascii_case("Capabilities");
            continue;
        }
        if !inside {
            continue;
        }
        if let Some(item) = trimmed.strip_prefix("- ") {
            let capability = item
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches('`');
            if !capability.is_empty() && !capability.eq_ignore_ascii_case("none") {
                out.insert(capability.to_string());
            }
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
            "bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Termine\nowner: kokomo\nstatus: draft\ndescription: Termine verwalten.\nconfidence: assumed\nkind: internal\n---\nbody\n",
        );
        let report = check_vault(dir.path(), false).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        assert_eq!(report.records, 3);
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
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: [\"[[ACT-001]]\"]\ncapabilities: [cap-one]\nrules: [\"[[RULE-001]]\"]\nscenarios: [\"[[SC-001.1-01]]\"]\ndelivers: []\n---\n",
        );
        write_record(
            knowledge,
            "scenarios/SC-001.1-01.md",
            "---\nid: SC-001.1-01\ntype: Scenario\ntitle: Titel\nowner: kokomo\nstatus: reviewed\ndescription: Ein Szenario.\nconfidence: assumed\nstage: \"[[F-001.1]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\nkind: command\nassumed: false\n---\nText.\n",
        );
        let contract_dir = project.path().join("givn/specs/uc-001");
        std::fs::create_dir_all(&contract_dir).unwrap();
        std::fs::write(
            contract_dir.join("usecase.md"),
            "# Use case: uc-001\n\n## Actors\n\n- ACT-001 Actor\n\n## Capabilities\n\n- cap-one\n\n## Rules\n\n- RULE-001\n",
        )
        .unwrap();
        std::fs::write(
            contract_dir.join("demo.feature"),
            "Feature: Demo\n\n  @SC-001.1-01 @RULE-001 @CMD-001\n  Scenario: Titel\n    Given something\n",
        )
        .unwrap();

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        std::fs::write(
            contract_dir.join("usecase.md"),
            "# Use case: uc-001\n\n## Actors\n\n- ACT-002 Actor\n\n## Capabilities\n\n- cap-one\n\n## Rules\n\n- RULE-001\n",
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
        std::fs::write(unreferenced.join("usecase.md"), "# Use case: uc-002\n").unwrap();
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
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: [\"[[ACT-001]]\"]\ncapabilities: [cap-one]\nrules: [\"[[RULE-001]]\"]\nscenarios: [\"[[SC-001.1-01]]\"]\ndelivers: []\n---\n",
        );
        write_record(
            knowledge,
            "scenarios/SC-001.1-01.md",
            "---\nid: SC-001.1-01\ntype: Scenario\ntitle: Titel\nowner: kokomo\nstatus: reviewed\ndescription: Ein Szenario.\nconfidence: assumed\nstage: \"[[F-001.1]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\nkind: command\nassumed: false\n---\nText.\n",
        );
        let delta = project.path().join("givn/changes/demo/specs/uc-001");
        std::fs::create_dir_all(&delta).unwrap();
        std::fs::write(
            delta.join("usecase.md"),
            "# Use case: uc-001\n\n## Actors\n\n- ACT-001 Actor\n\n## Capabilities\n\n- cap-one\n\n## Rules\n\n- RULE-001\n",
        )
        .unwrap();
        std::fs::write(
            delta.join("demo.feature"),
            "Feature: Demo\n\n  @SC-001.1-01 @RULE-001 @CMD-001\n  Scenario: Titel\n    Given something\n",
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

    fn records_in(root: &Path) -> Vec<(PathBuf, serde_yaml_ng::Value)> {
        let mut files = Vec::new();
        collect_markdown(root, &mut files).unwrap();
        files.sort();
        files
            .into_iter()
            .filter_map(|path| {
                let content = std::fs::read_to_string(&path).ok()?;
                let frontmatter = parse_frontmatter(&content).ok()??;
                Some((path, frontmatter))
            })
            .collect()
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
        for name in [
            "RULE.md",
            "PERSONA.md",
            "SCENARIO.md",
            "USECASE.md",
            "FEEDBACK.md",
            "EVIDENCE.md",
        ] {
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
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: [\"[[ACT-001]]\"]\ncapabilities: [cap-one]\nrules: [\"[[RULE-001]]\"]\nscenarios: []\ndelivers: []\n---\n",
        );
        let contract = "# Use case: uc-001\n\n## Actors\n\n- ACT-001 Actor\n\n## Capabilities\n\n- cap-one\n\n## Rules\n\n- RULE-001\n";
        for change in ["one", "two"] {
            write_record(
                project.path(),
                &format!("givn/changes/{change}/specs/uc-001/usecase.md"),
                contract,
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
    fn feature_tag_findings_use_the_corpus_and_one_scenario_prefix() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        let knowledge = root.as_path();
        for folder in KNOWLEDGE_FOLDERS {
            std::fs::create_dir_all(knowledge.join(folder)).unwrap();
        }
        write_record(
            project.path(),
            "givn/specs/demo/demo.feature",
            "Feature: Demo\n\n  @SC-001.1-01 @RULE-001\n  Scenario: Titel\n    Given something\n\n  @SC-001.1-01 @RULE-001\n  Scenario: Titel zwei\n    Given something else\n",
        );

        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains("feature scenario @SC-001.1-01")
                    && finding.contains("has no knowledge scenario record")
                    && finding.contains("givn/specs/demo/demo.feature")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report.findings.iter().any(|finding| {
                finding.contains(
                    "scenario @SC-001.1-01 is defined more than once within one spec root",
                ) && finding.contains("givn/specs/demo/demo.feature")
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.contains("@SC-SC-")),
            "{:?}",
            report.findings
        );

        write_record(
            knowledge,
            "scenarios/SC-001.1-02.md",
            "---\nid: SC-001.1-02\ntype: Scenario\ntitle: Anderes Szenario\nowner: kokomo\nstatus: reviewed\ndescription: Ein Szenario.\nconfidence: assumed\nstage: \"[[F-001.1]]\"\nverifies: []\nuses: []\nkind: command\nassumed: false\n---\nWenn etwas passiert, dann passiert das.\n",
        );
        let mut report = Report::default();
        check_givn_contracts(project.path(), knowledge, None, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| {
                finding
                    == "scenarios/SC-001.1-02.md: scenario has no feature tag @SC-001.1-02 in the Givn spec corpus"
            }),
            "{:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .filter(|finding| finding.contains("feature tag @"))
                .all(|finding| finding.contains("in the Givn spec corpus")),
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
            "# Use case: uc-002\n",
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
            "---\nid: UC-001\ntype: UseCase\ntitle: Use Case\nowner: givn\nstatus: approved\ndescription: Index.\nconfidence: assumed\nactors: []\ncapabilities: []\nrules: []\nscenarios: []\ndelivers: []\n---\n",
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
            report.findings.iter().any(|finding| {
                finding.contains("changes/CHG-004.md: Change index record has no `change_id`")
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
    fn stage_contract_checks_acceptance_intention_and_coverage_table() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().join("knowledge");
        write_record(
            &root,
            "scenarios/SC-001.1-01.md",
            "---\nid: SC-001.1-01\ntype: Scenario\ntitle: Titel\nowner: kokomo\nstatus: reviewed\ndescription: Ein Szenario.\nconfidence: assumed\nstage: \"[[F-001.1]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\nkind: command\nassumed: false\n---\nWenn etwas passiert, dann passiert das Ergebnis.\n",
        );
        let stage_header = "---\nid: F-001.1\ntype: Stage\ntitle: Stufe\nowner: kokomo\nstatus: approved\ndescription: Eine Stufe.\nconfidence: assumed\nfeature: \"[[F-001]]\"\nrelease: \"[[REL-001]]\"\nprocesses: []\nrules: [\"[[RULE-001]]\"]\nsize: S\n---\n";
        let stage_body = "## Szenarien\n\n- [[SC-001.1-01]] Titel\n  - Akzeptanzintention: Wenn etwas passiert, dann passiert das Ergebnis.\n\n## Abdeckung\n\n| Element | Szenarien | Hinweis |\n|---|---|---|\n| [[RULE-001]] Regel | SC-001.1-01 | verifiziert |\n| [[CMD-001]] Command | SC-001.1-01 | genutzt |\n";
        write_record(
            &root,
            "stages/F-001.1.md",
            &format!("{stage_header}{stage_body}"),
        );

        let records = records_in(&root);
        let mut id_by_stem = BTreeMap::new();
        for (path, frontmatter) in &records {
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            id_by_stem.insert(stem, string_field(frontmatter, "id").unwrap());
        }
        id_by_stem.insert("RULE-001".to_string(), "RULE-001".to_string());
        id_by_stem.insert("CMD-001".to_string(), "CMD-001".to_string());

        let mut report = Report::default();
        check_stage_contracts(&records, &id_by_stem, &root, &mut report).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        let changed_intention = stage_body.replace(
            "dann passiert das Ergebnis.",
            "dann passiert etwas anderes.",
        );
        write_record(
            &root,
            "stages/F-001.1.md",
            &format!("{stage_header}{changed_intention}"),
        );
        let mut report = Report::default();
        check_stage_contracts(&records, &id_by_stem, &root, &mut report).unwrap();
        assert!(
            report.findings.iter().any(|finding| finding.contains(
                "scenario SC-001.1-01 acceptance intention differs from its Scenario body"
            )),
            "{:?}",
            report.findings
        );

        let missing_command =
            stage_body.replace("| [[CMD-001]] Command | SC-001.1-01 | genutzt |\n", "");
        write_record(
            &root,
            "stages/F-001.1.md",
            &format!("{stage_header}{missing_command}"),
        );
        let mut report = Report::default();
        check_stage_contracts(&records, &id_by_stem, &root, &mut report).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding
                    .contains("stage coverage table differs from scenario relations")),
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
            "---\nid: POL-001\ntype: Policy\ntitle: Termin bestätigen\ndescription: Nach Buchung bestätigen.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\ntrigger: [\"[[EV-001]]\"]\nresult: [\"[[CMD-001]]\", \"[[EV-002]]\"]\n---\nBeschreibung.\n",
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
            "---\nid: EVID-001\ntype: Evidence\ntitle: Kundenantwort\ndescription: Kunde bestätigt die Annahme.\nowner: shared\nstatus: reviewed\nconfidence: assumed\nkind: customer_answer\nsupports: [\"[[EV-001]]\"]\n---\nBeschreibung.\n",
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
                .any(|f| f.contains("relation `data`") && f.contains("allowed: Definition, Term")),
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

        let chapter3 = crate::config::embedded::Assets::get_str(
            "addons/arc42-docs/chapters/03-context-and-scope.md",
        )
        .unwrap();
        assert!(chapter3.contains("## Bounded contexts"));
        assert!(chapter3.contains("knowledge/bounded-contexts/"));
        let chapter5 = crate::config::embedded::Assets::get_str(
            "addons/arc42-docs/chapters/05-building-block-view.md",
        )
        .unwrap();
        assert!(chapter5.contains("knowledge/bounded-contexts/"));
        let chapter12 =
            crate::config::embedded::Assets::get_str("addons/arc42-docs/chapters/12-glossary.md")
                .unwrap();
        assert!(chapter12.contains("../glossary.md"));
        assert!(chapter12.contains("knowledge/terms/TERM-*.md"));
        assert!(chapter12.contains("knowledge/definitions/DEF-*.md"));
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
}
