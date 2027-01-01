//! Knowledge record resolution for the `--knowledge <ID>` coverage selector.
//!
//! The resolver is an internal helper of the `ScenarioCoverage` component. It
//! mirrors the frontmatter and wikilink parsing of `givn knowledge check`
//! (`src/cli/knowledge.rs`) in process: frontmatter is the leading `---` YAML
//! block, wikilink targets strip aliases and fragments, path-qualified targets
//! resolve by their last path segment stem, and relation lists accept a scalar
//! or a sequence. No subprocess and no vaultdb call.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::config::manifest::Manifest;

/// Requested record IDs in first-request order plus the resolved acceptance
/// criteria sorted ascending.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnowledgeTrace {
    pub records: Vec<String>,
    pub acceptance_criteria: Vec<String>,
}

impl KnowledgeTrace {
    /// `--knowledge [<records>] -> [<criteria>]` selector description used by
    /// the selection diagnostics.
    pub fn describe(&self) -> String {
        format!(
            "--knowledge [{}] -> [{}]",
            self.records.join(", "),
            self.acceptance_criteria.join(", ")
        )
    }
}

/// One knowledge vault record with the frontmatter the resolver reads.
struct KnowledgeRecord {
    id: String,
    record_type: String,
    frontmatter: serde_yaml_ng::Value,
}

/// The records of the project knowledge vault indexed by ID and filename stem.
struct Vault {
    id_by_stem: BTreeMap<String, String>,
    records: BTreeMap<String, KnowledgeRecord>,
}

impl Vault {
    fn read(root: &Path) -> Result<Self> {
        if !root.is_dir() {
            bail!(
                "knowledge vault not found: expected a knowledge/ directory at {}",
                root.display()
            );
        }
        let mut files = Vec::new();
        collect_markdown(root, &mut files)?;
        files.sort();
        let mut id_by_stem = BTreeMap::new();
        let mut records: BTreeMap<String, KnowledgeRecord> = BTreeMap::new();
        let mut paths_by_id: BTreeMap<String, PathBuf> = BTreeMap::new();
        for path in files {
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("read knowledge record {}", path.display()))?;
            let Some(frontmatter) = parse_frontmatter(&content)
                .with_context(|| format!("parse frontmatter in {}", path.display()))?
            else {
                continue;
            };
            let Some(id) = string_field(&frontmatter, "id") else {
                continue;
            };
            if let Some(previous) = paths_by_id.get(&id) {
                bail!(
                    "knowledge record {id} is defined in both {} and {}",
                    previous.display(),
                    path.display()
                );
            }
            if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
                id_by_stem.insert(stem.to_string(), id.clone());
            }
            let record_type = string_field(&frontmatter, "type").unwrap_or_default();
            paths_by_id.insert(id.clone(), path);
            records.insert(
                id.clone(),
                KnowledgeRecord {
                    id,
                    record_type,
                    frontmatter,
                },
            );
        }
        Ok(Self {
            id_by_stem,
            records,
        })
    }

    /// Resolve a requested ID through the record index or the filename stem.
    fn lookup(&self, requested: &str) -> Option<&KnowledgeRecord> {
        if let Some(record) = self.records.get(requested) {
            return Some(record);
        }
        let id = self.id_by_stem.get(requested)?;
        self.records.get(id)
    }

    /// Record IDs linked by one relation field.
    fn linked(&self, record: &KnowledgeRecord, field: &str) -> BTreeSet<String> {
        linked_ids(&record.frontmatter, field, &self.id_by_stem)
    }

    /// Record IDs of the given types whose `field` links one of `targets`.
    fn linking_any(
        &self,
        types: &[&str],
        field: &str,
        targets: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        if targets.is_empty() {
            return BTreeSet::new();
        }
        self.records
            .values()
            .filter(|record| types.contains(&record.record_type.as_str()))
            .filter(|record| !self.linked(record, field).is_disjoint(targets))
            .map(|record| record.id.clone())
            .collect()
    }

    /// Acceptance criteria whose `field` links one of `targets`.
    fn criteria_linking_any(&self, field: &str, targets: &BTreeSet<String>) -> BTreeSet<String> {
        self.linking_any(&["AcceptanceCriterion"], field, targets)
    }
}

/// Resolve the requested knowledge IDs to their linked acceptance criteria.
///
/// The knowledge addon gate runs before any `knowledge/` access, every
/// requested record must exist, and every requested record must resolve to at
/// least one acceptance criterion.
pub(crate) fn resolve(
    project_root: &Path,
    manifest: &Manifest,
    requested: &[String],
) -> Result<KnowledgeTrace> {
    if !manifest.addons.knowledge {
        bail!(
            "knowledge addon is disabled: run `givn addons enable knowledge` before using \
             --knowledge selectors"
        );
    }
    let vault = Vault::read(&project_root.join("knowledge"))?;
    let mut records = Vec::new();
    let mut seen = BTreeSet::new();
    let mut criteria = BTreeSet::new();
    for requested_id in requested {
        if !seen.insert(requested_id.as_str()) {
            continue;
        }
        let Some(record) = vault.lookup(requested_id) else {
            bail!("knowledge record {requested_id} not found in knowledge/");
        };
        let resolved = resolve_record(record, &vault);
        if resolved.is_empty() {
            bail!("knowledge record {requested_id} has no linked acceptance criteria");
        }
        records.push(requested_id.clone());
        criteria.extend(resolved);
    }
    Ok(KnowledgeTrace {
        records,
        acceptance_criteria: criteria.into_iter().collect(),
    })
}

fn single(id: &str) -> BTreeSet<String> {
    BTreeSet::from([id.to_string()])
}

/// Resolve one record through the canonical relation table. Record types
/// outside the table resolve to no acceptance criteria.
fn resolve_record(record: &KnowledgeRecord, vault: &Vault) -> BTreeSet<String> {
    let id = record.id.as_str();
    match record.record_type.as_str() {
        "AcceptanceCriterion" => single(id),
        "Story" => vault.criteria_linking_any("story", &single(id)),
        "Epic" => resolve_via_story_field(vault, "epic", id),
        "Milestone" => resolve_via_story_field(vault, "milestone", id),
        "Rule" => vault.criteria_linking_any("verifies", &single(id)),
        "Command" | "Policy" | "ReadModel" | "ContextInterface" => {
            vault.criteria_linking_any("uses", &single(id))
        }
        "Aggregate" => {
            let rules = vault.linking_any(&["Rule"], "constrains", &single(id));
            vault.criteria_linking_any("verifies", &rules)
        }
        "Process" => resolve_process(vault, id),
        "BoundedContext" => resolve_bounded_context(vault, id),
        "Subdomain" => vault
            .linking_any(&["BoundedContext"], "subdomain", &single(id))
            .iter()
            .flat_map(|context| resolve_bounded_context(vault, context))
            .collect(),
        "Change" => {
            let stories = vault.linked(record, "implements");
            vault.criteria_linking_any("story", &stories)
        }
        _ => BTreeSet::new(),
    }
}

/// Criteria whose story links `target` through `field` (`epic`, `milestone`).
fn resolve_via_story_field(vault: &Vault, field: &str, target: &str) -> BTreeSet<String> {
    let stories = vault.linking_any(&["Story"], field, &single(target));
    vault.criteria_linking_any("story", &stories)
}

/// Criteria whose story lists the process plus criteria using a command or
/// policy whose `process` links it.
fn resolve_process(vault: &Vault, process_id: &str) -> BTreeSet<String> {
    let mut criteria = BTreeSet::new();
    let stories = vault.linking_any(&["Story"], "processes", &single(process_id));
    criteria.extend(vault.criteria_linking_any("story", &stories));
    let used = vault.linking_any(&["Command", "Policy"], "process", &single(process_id));
    criteria.extend(vault.criteria_linking_any("uses", &used));
    criteria
}

/// Criteria reachable from a bounded context through story epics, rules,
/// constrained aggregates, story processes, used commands or policies, used
/// read models, and used context interfaces.
fn resolve_bounded_context(vault: &Vault, context_id: &str) -> BTreeSet<String> {
    let context = single(context_id);
    let mut criteria = BTreeSet::new();

    let epics = vault.linking_any(&["Epic"], "context", &context);
    let stories = vault.linking_any(&["Story"], "epic", &epics);
    criteria.extend(vault.criteria_linking_any("story", &stories));

    let rules = vault.linking_any(&["Rule"], "context", &context);
    criteria.extend(vault.criteria_linking_any("verifies", &rules));

    let aggregates = vault.linking_any(&["Aggregate"], "context", &context);
    let constrained = vault.linking_any(&["Rule"], "constrains", &aggregates);
    criteria.extend(vault.criteria_linking_any("verifies", &constrained));

    let processes = vault.linking_any(&["Process"], "context", &context);
    let story_processes = vault.linking_any(&["Story"], "processes", &processes);
    criteria.extend(vault.criteria_linking_any("story", &story_processes));

    let used = vault.linking_any(&["Command", "Policy"], "process", &processes);
    criteria.extend(vault.criteria_linking_any("uses", &used));

    let events = vault.linking_any(&["Event"], "process", &processes);
    let read_models = vault.linking_any(&["ReadModel"], "source_events", &events);
    criteria.extend(vault.criteria_linking_any("uses", &read_models));

    let mut relationships = vault.linking_any(&["ContextRelationship"], "upstream", &context);
    relationships.extend(vault.linking_any(&["ContextRelationship"], "downstream", &context));
    let interfaces = vault.linking_any(&["ContextInterface"], "relationship", &relationships);
    criteria.extend(vault.criteria_linking_any("uses", &interfaces));

    criteria
}

fn collect_markdown(directory: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in
        std::fs::read_dir(directory).with_context(|| format!("read {}", directory.display()))?
    {
        let path = entry?.path();
        if path.is_dir() {
            let hidden = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with('.'));
            if hidden {
                continue;
            }
            collect_markdown(&path, out)?;
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

/// Leading `---` YAML block, identical to `cli::knowledge::parse_frontmatter`.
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

fn extract_wikilinks(content: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = content;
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
    out
}

/// Wikilink targets of one relation field resolved through the filename-stem
/// map, identical to `cli::knowledge::linked_ids`.
fn linked_ids(
    frontmatter: &serde_yaml_ng::Value,
    field: &str,
    id_by_stem: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(value) = frontmatter.get(field) else {
        return out;
    };
    let mut targets = BTreeSet::new();
    match value {
        serde_yaml_ng::Value::String(text) => targets.extend(extract_wikilinks(text)),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(knowledge: bool) -> Manifest {
        let mut manifest: Manifest = serde_yaml_ng::from_str("{}").unwrap();
        manifest.addons.knowledge = knowledge;
        manifest
    }

    fn write_file(root: &Path, relative: &str, content: &str) {
        let path = root.join("knowledge").join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn record(root: &Path, relative: &str, id: &str, record_type: &str, relations: &str) {
        let content = format!("---\nid: {id}\ntype: {record_type}\n{relations}---\nBody.\n");
        write_file(root, relative, &content);
    }

    /// The same vault the coverage scenarios use: all 14 record types plus the
    /// helper `EV-001` and `CM-001` records.
    fn write_vault(root: &Path) {
        record(
            root,
            "acceptance-criteria/AC-001.md",
            "AC-001",
            "AcceptanceCriterion",
            "story: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\n",
        );
        record(
            root,
            "acceptance-criteria/AC-002.md",
            "AC-002",
            "AcceptanceCriterion",
            "story: \"[[ST-002]]\"\nverifies: [\"[[RULE-002]]\"]\n\
             uses: [\"[[POL-001]]\", \"[[RM-001]]\", \"[[IF-001]]\"]\n",
        );
        record(
            root,
            "acceptance-criteria/AC-003.md",
            "AC-003",
            "AcceptanceCriterion",
            "story: \"[[ST-002]]\"\n",
        );
        record(
            root,
            "stories/ST-001.md",
            "ST-001",
            "Story",
            "epic: \"[[EP-001]]\"\nmilestone: \"[[MS-001]]\"\nprocesses: [\"[[PROC-001]]\"]\n",
        );
        record(root, "stories/ST-002.md", "ST-002", "Story", "");
        record(
            root,
            "epics/EP-001.md",
            "EP-001",
            "Epic",
            "context: \"[[BC-001]]\"\n",
        );
        record(root, "milestones/MS-001.md", "MS-001", "Milestone", "");
        record(
            root,
            "rules/RULE-001.md",
            "RULE-001",
            "Rule",
            "context: \"[[BC-001]]\"\nconstrains: [\"[[AGG-001]]\"]\n",
        );
        record(
            root,
            "rules/RULE-002.md",
            "RULE-002",
            "Rule",
            "context: \"[[BC-001]]\"\n",
        );
        record(
            root,
            "commands/CMD-001.md",
            "CMD-001",
            "Command",
            "process: \"[[PROC-001]]\"\n",
        );
        record(
            root,
            "policies/POL-001.md",
            "POL-001",
            "Policy",
            "process: \"[[PROC-001]]\"\n",
        );
        record(
            root,
            "read-models/RM-001.md",
            "RM-001",
            "ReadModel",
            "source_events: [\"[[EV-001]]\"]\n",
        );
        record(
            root,
            "interfaces/IF-001.md",
            "IF-001",
            "ContextInterface",
            "relationship: \"[[CM-001]]\"\n",
        );
        record(
            root,
            "aggregates/AGG-001.md",
            "AGG-001",
            "Aggregate",
            "context: \"[[BC-001]]\"\n",
        );
        record(
            root,
            "processes/PROC-001.md",
            "PROC-001",
            "Process",
            "context: \"[[BC-001]]\"\n",
        );
        record(
            root,
            "bounded-contexts/BC-001.md",
            "BC-001",
            "BoundedContext",
            "subdomain: \"[[SD-001]]\"\n",
        );
        record(root, "subdomains/SD-001.md", "SD-001", "Subdomain", "");
        record(
            root,
            "changes/CHG-001.md",
            "CHG-001",
            "Change",
            "implements: [\"[[ST-001]]\"]\n",
        );
        record(root, "terms/TERM-001.md", "TERM-001", "Term", "");
        record(
            root,
            "events/EV-001.md",
            "EV-001",
            "Event",
            "process: \"[[PROC-001]]\"\n",
        );
        record(
            root,
            "context-relationships/CM-001.md",
            "CM-001",
            "ContextRelationship",
            "upstream: \"[[BC-001]]\"\n",
        );
    }

    fn criteria(project_root: &Path, requested: &[&str]) -> Vec<String> {
        let requested: Vec<String> = requested.iter().map(|id| id.to_string()).collect();
        resolve(project_root, &manifest(true), &requested)
            .unwrap_or_else(|error| panic!("resolve failed: {error}"))
            .acceptance_criteria
    }

    #[test]
    fn resolves_every_record_type_through_the_relation_table() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        let expected: [(&str, &[&str]); 16] = [
            ("AC-001", &["AC-001"]),
            ("AC-002", &["AC-002"]),
            ("ST-001", &["AC-001"]),
            ("ST-002", &["AC-002", "AC-003"]),
            ("EP-001", &["AC-001"]),
            ("MS-001", &["AC-001"]),
            ("RULE-001", &["AC-001"]),
            ("RULE-002", &["AC-002"]),
            ("CMD-001", &["AC-001"]),
            ("POL-001", &["AC-002"]),
            ("RM-001", &["AC-002"]),
            ("IF-001", &["AC-002"]),
            ("AGG-001", &["AC-001"]),
            ("PROC-001", &["AC-001", "AC-002"]),
            ("BC-001", &["AC-001", "AC-002"]),
            ("SD-001", &["AC-001", "AC-002"]),
        ];
        for (id, want) in expected {
            assert_eq!(
                criteria(temp.path(), &[id]),
                want.iter().map(|id| id.to_string()).collect::<Vec<_>>(),
                "unexpected acceptance criteria for {id}"
            );
        }
        assert_eq!(criteria(temp.path(), &["CHG-001"]), vec!["AC-001"]);
    }

    #[test]
    fn refuses_records_without_linked_acceptance_criteria() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        let requested = vec!["TERM-001".to_string()];
        let error = resolve(temp.path(), &manifest(true), &requested).unwrap_err();
        assert_eq!(
            error.to_string(),
            "knowledge record TERM-001 has no linked acceptance criteria"
        );
        for id in ["EV-001", "CM-001"] {
            let requested = vec![id.to_string()];
            let error = resolve(temp.path(), &manifest(true), &requested).unwrap_err();
            assert!(
                error.to_string().contains("no linked acceptance criteria"),
                "record type outside the table must refuse: {error}"
            );
        }
    }

    #[test]
    fn keeps_first_request_order_and_deduplicates_requested_records() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        let requested = ["ST-001", "AC-002", "ST-001", "AC-002"];
        let requested: Vec<String> = requested.iter().map(|id| id.to_string()).collect();
        let trace = resolve(temp.path(), &manifest(true), &requested).unwrap();
        assert_eq!(trace.records, vec!["ST-001", "AC-002"]);
        assert_eq!(trace.acceptance_criteria, vec!["AC-001", "AC-002"]);
        assert_eq!(
            trace.describe(),
            "--knowledge [ST-001, AC-002] -> [AC-001, AC-002]"
        );
    }

    #[test]
    fn refuses_unknown_record_before_feature_selection() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        let requested = vec!["ST-999".to_string()];
        let error = resolve(temp.path(), &manifest(true), &requested).unwrap_err();
        assert_eq!(
            error.to_string(),
            "knowledge record ST-999 not found in knowledge/"
        );
    }

    #[test]
    fn refuses_when_the_knowledge_addon_is_disabled_without_touching_the_vault() {
        let temp = tempfile::TempDir::new().unwrap();
        // No `knowledge/` directory exists: the addon gate must fire first.
        let requested = vec!["ST-001".to_string()];
        let error = resolve(temp.path(), &manifest(false), &requested).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("knowledge addon is disabled"), "{message}");
        assert!(
            message.contains("givn addons enable knowledge"),
            "{message}"
        );
    }

    #[test]
    fn resolves_path_qualified_and_aliased_wikilinks_by_stem() {
        let temp = tempfile::TempDir::new().unwrap();
        write_file(
            temp.path(),
            "stories/ST-001-booking.md",
            "---\nid: ST-001\ntype: Story\n---\n",
        );
        write_file(
            temp.path(),
            "rules/RULE-001-double-booking.md",
            "---\nid: RULE-001\ntype: Rule\n---\n",
        );
        write_file(
            temp.path(),
            "commands/CMD-001-book.md",
            "---\nid: CMD-001\ntype: Command\n---\n",
        );
        write_file(
            temp.path(),
            "acceptance-criteria/AC-001-booking.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\nstory: \"[[stories/ST-001-booking|Booking story]]\"\n\
             verifies: [\"[[RULE-001#invariant]]\"]\nuses: [\"[[folder/CMD-001-book|Book]]\"]\n---\n",
        );
        assert_eq!(criteria(temp.path(), &["ST-001"]), vec!["AC-001"]);
        assert_eq!(criteria(temp.path(), &["RULE-001"]), vec!["AC-001"]);
        assert_eq!(criteria(temp.path(), &["CMD-001"]), vec!["AC-001"]);
        // A requested filename stem resolves to the same record.
        assert_eq!(criteria(temp.path(), &["ST-001-booking"]), vec!["AC-001"]);
    }

    #[test]
    fn malformed_frontmatter_names_the_record_file() {
        let temp = tempfile::TempDir::new().unwrap();
        write_file(
            temp.path(),
            "stories/ST-001.md",
            "---\nid: ST-001\ntype: Story\n",
        );
        let requested = vec!["ST-001".to_string()];
        let error = resolve(temp.path(), &manifest(true), &requested).unwrap_err();
        let rendered = format!("{error:#}");
        assert!(
            rendered.contains("ST-001.md"),
            "the error must name the record file: {rendered}"
        );
        assert!(
            rendered.contains("frontmatter"),
            "the error must name the malformed frontmatter: {rendered}"
        );
    }

    #[test]
    fn rejects_duplicate_record_ids() {
        let temp = tempfile::TempDir::new().unwrap();
        record(temp.path(), "stories/ST-001.md", "ST-001", "Story", "");
        record(temp.path(), "epics/ST-001-copy.md", "ST-001", "Epic", "");
        let requested = vec!["ST-001".to_string()];
        let error = resolve(temp.path(), &manifest(true), &requested).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("ST-001"), "{message}");
        assert!(message.contains("defined in both"), "{message}");
    }

    #[test]
    fn ignores_hidden_directories_and_files_without_frontmatter() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        write_file(
            temp.path(),
            ".obsidian/AC-999.md",
            "---\nid: AC-999\ntype: AcceptanceCriterion\n---\n",
        );
        write_file(temp.path(), "CONVENTIONS.md", "# Conventions\n");
        assert_eq!(criteria(temp.path(), &["ST-001"]), vec!["AC-001"]);
        let requested = vec!["AC-999".to_string()];
        assert!(resolve(temp.path(), &manifest(true), &requested).is_err());
    }
}
