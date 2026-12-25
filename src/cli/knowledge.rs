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
const SHARED_TYPES: &[&str] = &["Question", "Decision", "Convention"];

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

/// Run the full vault contract check as a gate for `givn check` and
/// `givn archive` while the `knowledge` addon is enabled. The explicit
/// `givn knowledge check` command keeps the detailed report output.
pub fn verify_project(project_root: &Path, change: Option<&str>) -> Result<()> {
    let root = project_root.join("knowledge");
    if !root.is_dir() {
        bail!("knowledge/ not found; run `givn addons enable knowledge` first");
    }
    let mut report = check_vault(&root, true)?;
    check_embedded_contract(project_root, &root, &mut report)?;
    check_givn_contracts(project_root, &root, change, &mut report)?;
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
                    previous.display(),
                    path.display()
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
                    previous.display(),
                    path.display()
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
    Ok(())
}

#[derive(Debug)]
struct FeatureScenario {
    title: String,
    relations: BTreeSet<String>,
    file: PathBuf,
}

fn check_givn_contracts(
    project_root: &Path,
    root: &Path,
    active_change: Option<&str>,
    report: &mut Report,
) -> Result<()> {
    let mut spec_roots = vec![project_root.join("givn/specs")];
    let changes_root = project_root.join("givn/changes");
    if let Some(change) = active_change {
        let delta = changes_root.join(change).join("specs");
        if delta.is_dir() {
            spec_roots.push(delta);
        }
    } else if changes_root.is_dir() {
        let mut deltas = Vec::new();
        for entry in std::fs::read_dir(&changes_root)? {
            let entry = entry?;
            let delta = entry.path().join("specs");
            if delta.is_dir() {
                deltas.push(delta);
            }
        }
        deltas.sort();
        spec_roots.extend(deltas);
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

    let mut features = BTreeMap::new();
    for specs_root in &spec_roots {
        if !specs_root.is_dir() {
            continue;
        }
        for (id, scenario) in collect_feature_scenarios(specs_root)? {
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
        let contract_path = spec_roots
            .iter()
            .rev()
            .map(|specs_root| specs_root.join(&directory).join("usecase.md"))
            .find(|candidate| candidate.is_file());
        let source = path.strip_prefix(root).unwrap_or(path).display();
        let Some(contract_path) = contract_path else {
            report.findings.push(format!(
                "{source}: canonical use-case contract givn/specs/{directory}/usecase.md is missing"
            ));
            continue;
        };
        let contract = std::fs::read_to_string(&contract_path)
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
        let contract_dirs = spec_roots
            .iter()
            .map(|specs_root| specs_root.join(&directory))
            .filter(|directory| directory.is_dir())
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

        let context = contract_path
            .strip_prefix(project_root)
            .unwrap_or(&contract_path)
            .display()
            .to_string();
        compare_sets(
            report,
            &source.to_string(),
            "actors",
            &index_actors,
            &contract_actors,
            &context,
        );
        compare_sets(
            report,
            &source.to_string(),
            "rules",
            &index_rules,
            &contract_rules,
            &context,
        );
        compare_sets(
            report,
            &source.to_string(),
            "capabilities",
            &index_capabilities,
            &contract_capabilities,
            &context,
        );
        compare_sets(
            report,
            &source.to_string(),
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
    for specs_root in &spec_roots {
        if !specs_root.is_dir() {
            continue;
        }
        let mut entries = std::fs::read_dir(specs_root)?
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
            let index_id = name.to_ascii_uppercase();
            if !uc_index_ids.contains(&index_id) {
                report.findings.push(format!(
                    "{}: canonical use-case contract has no knowledge usecase index record `{index_id}`",
                    directory.join("usecase.md").display()
                ));
            }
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
            let source = path.strip_prefix(root).unwrap_or(path).display();
            let Some(feature) = features.get(&id) else {
                report.findings.push(format!(
                    "{source}: scenario has no feature tag @{id} in givn/specs"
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
            let context = feature
                .file
                .strip_prefix(project_root)
                .unwrap_or(&feature.file)
                .display()
                .to_string();
            compare_sets(
                report,
                &source.to_string(),
                "verifies",
                &verifies,
                &feature_rules,
                &format!("feature {context}"),
            );
            compare_sets(
                report,
                &source.to_string(),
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
                report.findings.push(format!(
                    "feature scenario @SC-{id} has no knowledge scenario record"
                ));
            }
        }
    }

    check_stage_contracts(&records, &id_by_stem, root, report)?;

    let changes_dir = project_root.join("givn/changes");
    let archive_dir = project_root.join("givn/archive");
    for (path, frontmatter) in &records {
        if string_field(frontmatter, "type").as_deref() != Some("Change") {
            continue;
        }
        let source = path.strip_prefix(root).unwrap_or(path).display();
        match string_field(frontmatter, "change_id") {
            Some(change_id) if !change_id.trim().is_empty() => {
                if !changes_dir.join(&change_id).is_dir() && !archive_dir.join(&change_id).is_dir()
                {
                    report.findings.push(format!(
                        "{source}: change_id `{change_id}` has no directory under givn/changes or givn/archive"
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

fn collect_feature_scenarios(specs: &Path) -> Result<BTreeMap<String, FeatureScenario>> {
    let mut features = BTreeMap::new();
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
                    features.insert(
                        scenario_id.clone(),
                        FeatureScenario {
                            title: title.trim().to_string(),
                            relations,
                            file: file.clone(),
                        },
                    );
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
}
