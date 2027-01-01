//! Knowledge record resolution for the `--knowledge <ID>` coverage selector.
//!
//! The resolver is an internal helper of the `ScenarioCoverage` component. It
//! reads the project knowledge vault through the vault engine
//! (`vaultdb_core::Vault`), projects every record to the wikilinks of the
//! relation fields its vault schema marks `coverage_trace: true`, builds a
//! `LinkGraph` over those projections, and answers every resolution hop from
//! the typed edge set the projection recorded. Body prose, code blocks, and
//! frontmatter fields without the schema mark create no edge.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use vaultdb_core::links::extract_links;
use vaultdb_core::{Direction, LinkGraph, Record, Value, Vault as VaultEngine};

use crate::config::manifest::Manifest;

/// Deepest canonical knowledge chain: `Subdomain` -> `BoundedContext` ->
/// `Epic` -> `Story` -> `AcceptanceCriterion`, plus the `Rule` and `Process`
/// detours of the per-type transition table.
const MAX_TRACE_DEPTH: usize = 5;

/// The embedded addon schema, the relation metadata source for a vault that
/// carries no `vaultdb-schema.yaml`.
const EMBEDDED_SCHEMA: &str = include_str!("../../assets/addons/knowledge/vaultdb-schema.yaml");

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

/// Record type -> the relation fields that contribute a coverage edge.
type RelationFields = BTreeMap<String, Vec<String>>;

/// Typed relation edges: `(source record ID, relation field)` -> linked record
/// IDs.
type RelationEdges = BTreeMap<(String, String), BTreeSet<String>>;

/// The schema keys the resolver reads: a collection's record type from
/// `fields.type.enum`, and each field's `targets` plus `coverage_trace` mark.
#[derive(Deserialize)]
struct SchemaDocument {
    #[serde(default)]
    collections: BTreeMap<String, CollectionDocument>,
}

#[derive(Deserialize)]
struct CollectionDocument {
    #[serde(default)]
    fields: BTreeMap<String, FieldDocument>,
}

#[derive(Deserialize)]
struct FieldDocument {
    #[serde(default, rename = "enum")]
    enum_values: Vec<String>,
    #[serde(default)]
    targets: Vec<String>,
    #[serde(default)]
    coverage_trace: bool,
}

/// Load the coverage-trace relation fields of every record type.
///
/// The schema is `<knowledge>/vaultdb-schema.yaml` when the project vault
/// carries one, otherwise the embedded addon schema. A collection's record
/// type is the single value of its `fields.type.enum` list; every field marked
/// `coverage_trace: true` contributes a coverage edge and names the record
/// types it links in `targets`.
fn relation_fields(knowledge_root: &Path) -> Result<RelationFields> {
    let path = knowledge_root.join("vaultdb-schema.yaml");
    let (source, origin) = if path.is_file() {
        let source =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        (source, path.display().to_string())
    } else {
        (
            EMBEDDED_SCHEMA.to_string(),
            "the embedded knowledge schema".to_string(),
        )
    };
    let document: SchemaDocument =
        serde_yaml_ng::from_str(&source).with_context(|| format!("parse {origin}"))?;
    let mut fields_by_type = RelationFields::new();
    for (collection, definition) in &document.collections {
        let mut traced = Vec::new();
        for (name, field) in &definition.fields {
            if !field.coverage_trace {
                continue;
            }
            if field.targets.is_empty() {
                bail!(
                    "{origin}: collection `{collection}` field `{name}` marks coverage_trace \
                     without targets"
                );
            }
            traced.push(name.clone());
        }
        if traced.is_empty() {
            continue;
        }
        let Some(record_type) = definition
            .fields
            .get("type")
            .map(|field| field.enum_values.as_slice())
            .and_then(|values| match values {
                [record_type] => Some(record_type.clone()),
                _ => None,
            })
        else {
            bail!(
                "{origin}: collection `{collection}` marks coverage_trace fields but declares \
                 no single `type` enum value"
            );
        };
        fields_by_type.insert(record_type, traced);
    }
    Ok(fields_by_type)
}

/// The records of the project knowledge vault indexed by ID and filename stem,
/// plus the relation-only link graph and the typed edge set built over them.
struct Vault {
    /// Filename stem -> record ID.
    id_by_stem: BTreeMap<String, String>,
    /// Record ID -> filename stem.
    stem_by_id: BTreeMap<String, String>,
    /// Records by ID.
    records: BTreeMap<String, Record>,
    /// `(source record ID, relation field)` -> linked record IDs.
    edges: RelationEdges,
    /// Link graph over the relation-only record projections.
    graph: LinkGraph,
}

impl Vault {
    fn read(root: &Path) -> Result<Self> {
        if !root.is_dir() {
            bail!(
                "knowledge vault not found: expected a knowledge/ directory at {}",
                root.display()
            );
        }
        let relation_fields = relation_fields(root)?;
        let engine = VaultEngine::with_root(root.to_path_buf());
        let loaded = engine
            .load_records_with_content(root, true, false)
            .with_context(|| format!("read knowledge vault {}", root.display()))?;
        if let Some(error) = loaded.parse_errors.first() {
            bail!(
                "parse frontmatter in {}: {}",
                error.file.display(),
                error.message
            );
        }
        let mut id_by_stem = BTreeMap::new();
        let mut stem_by_id = BTreeMap::new();
        let mut records: BTreeMap<String, Record> = BTreeMap::new();
        let mut paths_by_id: BTreeMap<String, PathBuf> = BTreeMap::new();
        for record in &loaded.records {
            if unclosed_frontmatter(record) {
                bail!(
                    "parse frontmatter in {}: frontmatter block is not closed",
                    record.path.display()
                );
            }
            let Some(id) = string_field(record, "id") else {
                continue;
            };
            if let Some(previous) = paths_by_id.get(&id) {
                bail!(
                    "knowledge record {id} is defined in both {} and {}",
                    previous.display(),
                    record.path.display()
                );
            }
            if let Some(stem) = record.path.file_stem().and_then(|stem| stem.to_str()) {
                id_by_stem.insert(stem.to_string(), id.clone());
                stem_by_id.insert(id.clone(), stem.to_string());
            }
            paths_by_id.insert(id.clone(), record.path.clone());
            records.insert(id, record.clone());
        }
        let (edges, projected) = project_relations(&records, &id_by_stem, &relation_fields);
        let graph = LinkGraph::build_with_root(&projected, Some(root));
        Ok(Self {
            id_by_stem,
            stem_by_id,
            records,
            edges,
            graph,
        })
    }

    /// Resolve a requested ID through the record index or the filename stem.
    fn lookup(&self, requested: &str) -> Option<&Record> {
        if let Some(record) = self.records.get(requested) {
            return Some(record);
        }
        let id = self.id_by_stem.get(requested)?;
        self.records.get(id)
    }

    fn record_type(&self, record_id: &str) -> String {
        self.records
            .get(record_id)
            .map(record_type)
            .unwrap_or_default()
    }

    /// File stem of a record ID; the ID itself when the record has no file.
    fn stem<'a>(&'a self, record_id: &'a str) -> &'a str {
        self.stem_by_id
            .get(record_id)
            .map(String::as_str)
            .unwrap_or(record_id)
    }

    /// Record IDs linked by one relation field of one record.
    fn linked(&self, record_id: &str, field: &str) -> BTreeSet<String> {
        self.edges
            .get(&(record_id.to_string(), field.to_string()))
            .cloned()
            .unwrap_or_default()
    }

    /// Record IDs of the given types whose `field` links one of `targets`.
    ///
    /// The graph's backlink index answers the hop (its keys are the projected
    /// relation targets, so the file stem and the record ID are both asked),
    /// and a candidate counts only when its record type, its typed edge for
    /// `field`, and its position inside the bounded incoming envelope all
    /// match.
    fn linking_any(
        &self,
        types: &[&str],
        field: &str,
        targets: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        if targets.is_empty() {
            return BTreeSet::new();
        }
        let envelope = self.incoming_envelope(targets);
        let mut out = BTreeSet::new();
        for target in targets {
            for node in [self.stem(target), target.as_str()] {
                for source in self.graph.incoming_links(node) {
                    let candidate = self
                        .id_by_stem
                        .get(source)
                        .cloned()
                        .unwrap_or_else(|| source.to_string());
                    if !types.contains(&self.record_type(&candidate).as_str()) {
                        continue;
                    }
                    if !self.linked(&candidate, field).contains(target) {
                        continue;
                    }
                    if !envelope.contains(self.stem(&candidate)) {
                        continue;
                    }
                    out.insert(candidate);
                }
            }
        }
        out
    }

    /// Acceptance criteria whose `field` links one of `targets`.
    fn criteria_linking_any(&self, field: &str, targets: &BTreeSet<String>) -> BTreeSet<String> {
        self.linking_any(&["AcceptanceCriterion"], field, targets)
    }

    /// Nodes reachable from any target by following incoming edges within the
    /// canonical chain depth.
    fn incoming_envelope(&self, targets: &BTreeSet<String>) -> BTreeSet<String> {
        let mut envelope = BTreeSet::new();
        for target in targets {
            for start in [target.as_str(), self.stem(target)] {
                envelope.extend(
                    self.graph
                        .traverse(start, MAX_TRACE_DEPTH, Direction::Incoming)
                        .into_iter()
                        .map(|(node, _)| node),
                );
            }
        }
        envelope
    }
}

/// Record type from the frontmatter `type` field.
fn record_type(record: &Record) -> String {
    string_field(record, "type").unwrap_or_default()
}

fn string_field(record: &Record, key: &str) -> Option<String> {
    record
        .fields
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Project every record to its coverage-trace relation fields: the typed edge
/// set keyed by `(record ID, relation field)` plus a copy of the record whose
/// content is the resolved relation targets as `[[target]]` lines.
fn project_relations(
    records: &BTreeMap<String, Record>,
    id_by_stem: &BTreeMap<String, String>,
    relation_fields: &RelationFields,
) -> (RelationEdges, Vec<Record>) {
    let mut edges: RelationEdges = BTreeMap::new();
    let mut projected = Vec::with_capacity(records.len());
    for (id, record) in records {
        let mut linked = BTreeSet::new();
        let fields = relation_fields
            .get(&record_type(record))
            .map(Vec::as_slice)
            .unwrap_or_default();
        for field in fields {
            let targets = relation_targets(record, field, id_by_stem);
            if targets.is_empty() {
                continue;
            }
            linked.extend(targets.iter().cloned());
            edges.insert((id.clone(), field.clone()), targets);
        }
        let mut projection = record.clone();
        projection.raw_content = Some(
            linked
                .iter()
                .map(|target| format!("[[{target}]]\n"))
                .collect(),
        );
        projected.push(projection);
    }
    (edges, projected)
}

/// Record IDs one relation field links, resolved through the filename-stem
/// index.
fn relation_targets(
    record: &Record,
    field: &str,
    id_by_stem: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let mut targets = BTreeSet::new();
    for value in relation_values(record, field) {
        for target in extract_links(&value) {
            targets.insert(resolve_target(&target, id_by_stem));
        }
    }
    targets
}

/// The wikilink-bearing texts of one relation field: a scalar string or a
/// sequence of strings.
fn relation_values(record: &Record, field: &str) -> Vec<String> {
    match record.fields.get(field) {
        Some(Value::String(text)) => vec![text.clone()],
        Some(Value::List(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

/// Resolve one extracted wikilink target to a record ID: last path segment,
/// then the filename-stem index, then the raw stem.
fn resolve_target(target: &str, id_by_stem: &BTreeMap<String, String>) -> String {
    let stem = target.rsplit('/').next().unwrap_or(target);
    id_by_stem
        .get(stem)
        .cloned()
        .unwrap_or_else(|| stem.to_string())
}

/// The engine loads a file it cannot read frontmatter from as a field-less
/// record; a `.md` file that opens a `---` block without closing it is the
/// unclosed case the resolver refuses.
fn unclosed_frontmatter(record: &Record) -> bool {
    if !record.fields.is_empty() {
        return false;
    }
    let Some(content) = record.raw_content.as_deref() else {
        return false;
    };
    let mut lines = content.lines();
    if lines.next().map(str::trim) != Some("---") {
        return false;
    }
    !lines.any(|line| line.trim() == "---")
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
        let record_id = string_field(record, "id").unwrap_or_else(|| requested_id.clone());
        let resolved = resolve_record(record, &record_id, &vault);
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

/// Resolve one record through the canonical per-type transition table. Record
/// types outside the table resolve to no acceptance criteria.
fn resolve_record(record: &Record, id: &str, vault: &Vault) -> BTreeSet<String> {
    match record_type(record).as_str() {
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
            let stories = vault.linked(id, "implements");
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
    fn deduplicates_repeatedly_requested_records() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        let requested = ["ST-001", "ST-001"];
        let requested: Vec<String> = requested.iter().map(|id| id.to_string()).collect();
        let trace = resolve(temp.path(), &manifest(true), &requested).unwrap();
        assert_eq!(trace.records, vec!["ST-001"]);
        assert_eq!(trace.acceptance_criteria, vec!["AC-001"]);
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

    #[test]
    fn body_wikilinks_create_no_relation_edges() {
        let temp = tempfile::TempDir::new().unwrap();
        write_file(
            temp.path(),
            "stories/ST-001.md",
            "---\nid: ST-001\ntype: Story\n---\nBody.\n",
        );
        write_file(
            temp.path(),
            "acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\n---\n\
             The body mentions [[ST-001]] without a relation field.\n",
        );
        let requested = vec!["ST-001".to_string()];
        let error = resolve(temp.path(), &manifest(true), &requested).unwrap_err();
        let message = error.to_string();
        assert!(
            message.contains("no linked acceptance criteria"),
            "a body wikilink must not resolve: {message}"
        );
    }

    /// The coverage-trace relation fields the embedded schema annotates, in
    /// schema key order.
    const EMBEDDED_TRACE_FIELDS: &[(&str, &[&str])] = &[
        ("AcceptanceCriterion", &["story", "uses", "verifies"]),
        ("Aggregate", &["context"]),
        ("BoundedContext", &["subdomain"]),
        ("Change", &["implements"]),
        ("Command", &["process"]),
        ("ContextInterface", &["relationship"]),
        ("ContextRelationship", &["downstream", "upstream"]),
        ("Epic", &["context"]),
        ("Event", &["process"]),
        ("Policy", &["process"]),
        ("Process", &["context"]),
        ("ReadModel", &["source_events"]),
        ("Rule", &["constrains", "context"]),
        ("Story", &["epic", "milestone", "processes"]),
    ];

    #[test]
    fn embedded_schema_declares_the_coverage_trace_relation_fields() {
        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("vaultdb-schema.yaml");
        std::fs::write(&path, EMBEDDED_SCHEMA).unwrap();
        vaultdb_core::schema::load_schema(&path)
            .expect("the embedded vaultdb-schema.yaml must load through vaultdb-core");

        let mut expected = RelationFields::new();
        for (record_type, fields) in EMBEDDED_TRACE_FIELDS {
            expected.insert(
                (*record_type).to_string(),
                fields.iter().map(|field| (*field).to_string()).collect(),
            );
        }
        let knowledge = tempfile::TempDir::new().unwrap();
        assert_eq!(relation_fields(knowledge.path()).unwrap(), expected);
    }

    #[test]
    fn project_schema_overrides_the_embedded_coverage_trace_fields() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        write_file(
            temp.path(),
            "vaultdb-schema.yaml",
            "collections:\n\
             \x20 acceptance-criteria:\n\
             \x20   folder: acceptance-criteria\n\
             \x20   fields:\n\
             \x20     type: {type: string, enum: [AcceptanceCriterion]}\n\
             \x20     story: {type: wikilink, targets: [Story], coverage_trace: true}\n\
             \x20     verifies: {type: list, targets: [Rule]}\n\
             \x20     uses: {type: list, targets: [Command], coverage_trace: true}\n\
             \x20 stories:\n\
             \x20   folder: stories\n\
             \x20   fields:\n\
             \x20     type: {type: string, enum: [Story]}\n\
             \x20     epic: {type: wikilink, targets: [Epic], coverage_trace: true}\n\
             \x20     depends_on: {type: list, targets: [Story], coverage_trace: true}\n",
        );
        let loaded = relation_fields(&temp.path().join("knowledge")).unwrap();
        let traced = |record_type: &str| -> Vec<&str> {
            loaded
                .get(record_type)
                .map(|fields| fields.iter().map(String::as_str).collect())
                .unwrap_or_default()
        };
        assert_eq!(traced("AcceptanceCriterion"), ["story", "uses"]);
        assert_eq!(traced("Story"), ["depends_on", "epic"]);
        assert!(traced("Rule").is_empty());

        // `RULE-001` is only linked through `AcceptanceCriterion.verifies`,
        // which the project schema no longer traces.
        let requested = vec!["RULE-001".to_string()];
        let error = resolve(temp.path(), &manifest(true), &requested).unwrap_err();
        assert!(
            error.to_string().contains("no linked acceptance criteria"),
            "{error}"
        );
        assert_eq!(criteria(temp.path(), &["ST-001"]), vec!["AC-001"]);
    }

    #[test]
    fn schema_marks_without_targets_refuse_naming_the_schema() {
        let temp = tempfile::TempDir::new().unwrap();
        write_vault(temp.path());
        write_file(
            temp.path(),
            "vaultdb-schema.yaml",
            "collections:\n\
             \x20 rules:\n\
             \x20   folder: rules\n\
             \x20   fields:\n\
             \x20     type: {type: string, enum: [Rule]}\n\
             \x20     context: {type: wikilink, coverage_trace: true}\n",
        );
        let error = relation_fields(&temp.path().join("knowledge")).unwrap_err();
        let rendered = format!("{error:#}");
        assert!(
            rendered.contains("collection `rules` field `context`"),
            "{rendered}"
        );
        assert!(rendered.contains("vaultdb-schema.yaml"), "{rendered}");
    }
}
