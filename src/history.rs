//! The development record (ADR-073): the append-only per-project store
//! `givn/history/events.jsonl`, scope resolution, bounded labels, pending
//! state for process-per-hook harnesses, and the per-process recorder.
//!
//! Best-effort by construction: a write that cannot happen warns and
//! continues, and never changes the outcome of the work it records.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// The record's schema version. A reader skips a line whose schema it does not
/// know.
pub const SCHEMA: u32 = 1;

/// The record's one vocabulary for a signal it does not have — missing data is
/// recorded as missing, never as a zero:
///
/// - an unmeasured duration is *absent* (no `duration_ms`),
/// - an outcome the harness did not report is [`OUTCOME_UNKNOWN`],
/// - a turn whose token usage the harness did not report carries
///   `data.usage: `[`USAGE_UNAVAILABLE`].
pub const OUTCOME_UNKNOWN: &str = "unknown";

/// The turn `data.usage` marker for a token usage the harness never reported.
pub const USAGE_UNAVAILABLE: &str = "unavailable";

/// One record line: `id`, `at`, `scope`, `source`, `kind`, `name`, `label`,
/// `duration_ms`, `outcome`, `parent`, `data`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Record schema version; a reader skips a line whose schema it does not
    /// know.
    pub schema: u32,
    /// Unique per project, minted at append time under the store's append
    /// lock.
    pub id: u64,
    /// RFC 3339 UTC end timestamp of the entry, millisecond precision.
    pub at: String,
    /// The exactly-one scope the entry belongs to.
    pub scope: Scope,
    /// `givn` (Givn recorded it) or `agent` (reported through the intake).
    pub source: String,
    /// `command`, `phase`, `hook`, `step`, `revision`, `session`, `turn`,
    /// `tool`, `subagent`, `question`, or `usage`.
    pub kind: String,
    /// Domain name of the entry.
    pub name: String,
    /// The bounded subject label (≤ 120 characters, truncation marked `…`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Measured duration; absent for a point entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// `ok`, `failed`, `skipped`, or `unknown`.
    pub outcome: String,
    /// The `id` of the enclosing entry, when the same process minted it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<u64>,
    /// The harness session the entry belongs to, when the reporter named one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// Only where the report needs a non-generic value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

/// The one scope an entry belongs to — `Change(id)`, `Ideation(id)`,
/// `Project(name)` — the exactly-one-scope rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Scope {
    /// The active change.
    Change { id: String },
    /// The unfinished ideation topic.
    Ideation { id: String },
    /// The project itself (the fallback).
    Project { id: String },
}

impl HistoryEntry {
    /// One entry the agent intake reports: `agent` as its source, the reported
    /// end timestamp, the intake's resolved scope, `unknown` until the mapping
    /// sets the reported outcome, and no `id` — the store mints it at append
    /// time. A caller sets `label` through [`bound_label`] (or
    /// [`bound_question_label`]), the record's one label path, so no raw
    /// subject can reach the store.
    pub fn reported(scope: Scope, kind: &str, name: &str, at: &str) -> Self {
        HistoryEntry {
            schema: SCHEMA,
            id: 0,
            at: at.to_string(),
            scope,
            source: "agent".to_string(),
            kind: kind.to_string(),
            name: name.to_string(),
            label: None,
            duration_ms: None,
            outcome: OUTCOME_UNKNOWN.to_string(),
            parent: None,
            session: None,
            data: None,
        }
    }
}

/// Append and read the project's `givn/history/events.jsonl` (one JSON object
/// per line, opened append-only, never rewritten, never reordered); owns the
/// schema and mints each `id` at append time under the append lock.
#[derive(Debug, Clone)]
pub struct HistoryStore {
    path: PathBuf,
}

impl HistoryStore {
    /// The store whose record file is `path`.
    pub fn at(path: PathBuf) -> Self {
        HistoryStore { path }
    }

    /// The record file this store owns.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The store's bytes, or `None` when the store does not exist yet.
    fn text(&self) -> std::io::Result<Option<String>> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Read every entry this reader knows, in file order. A line whose schema
    /// this reader does not know is skipped rather than guessed at, and a
    /// missing store reads as empty.
    pub fn read(&self) -> std::io::Result<Vec<HistoryEntry>> {
        Ok(self
            .text()?
            .unwrap_or_default()
            .lines()
            .filter(|line| !line.trim().is_empty())
            .filter_map(|line| serde_json::from_str::<HistoryEntry>(line).ok())
            .filter(|entry| entry.schema <= SCHEMA)
            .collect())
    }

    /// Append the entries in order as `append` does, resolving each entry's
    /// `parent` from the batch index of the entry it is nested in. Both the
    /// parent and the child are minted by this same append and written under
    /// the store's one append lock, so a recorded parent link always names an
    /// entry this process wrote and can never dangle.
    pub fn append_linked(
        &self,
        entries: &mut [HistoryEntry],
        parents: &[Option<usize>],
    ) -> std::io::Result<u64> {
        use std::io::{Read as _, Write as _};

        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&self.path)?;
        file.lock()?;
        let mut text = String::new();
        file.read_to_string(&mut text)?;
        let first_id = last_id(&text) + 1;
        for (offset, entry) in entries.iter_mut().enumerate() {
            entry.id = first_id + offset as u64;
            if let Some(parent) = parents.get(offset).copied().flatten() {
                entry.parent = Some(first_id + parent as u64);
            }
            let line = serde_json::to_string(entry).map_err(std::io::Error::other)?;
            writeln!(file, "{line}")?;
        }
        Ok(first_id)
    }

    /// Append the entries in order (creating the store's directory on first
    /// write), minting each `id` at append time under the store's exclusive
    /// append lock, from the store's current last line. Returns the first id
    /// minted, so a caller can parent its children to the entry it just wrote.
    ///
    /// One handle carries both halves: the lock is taken before the store's
    /// last line is read and released only after the lines are written, so two
    /// processes recording at the same time mint from different last lines and
    /// neither can interleave its lines with the other's.
    pub fn append(&self, entries: &mut [HistoryEntry]) -> std::io::Result<u64> {
        let parents = vec![None; entries.len()];
        self.append_linked(entries, &parents)
    }
}

/// The id of a store's current last line (`0` when the store is empty).
fn last_id(text: &str) -> u64 {
    text.lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| serde_json::from_str::<HistoryEntry>(line).ok())
        .map(|entry| entry.id)
        .unwrap_or(0)
}

/// The one place a store that cannot be written is reported: a warning naming
/// the store path, never an error to the caller. Both writers of the record —
/// the recorder that writes Givn's own run and the agent intake that writes a
/// reporter's payload — read the same way, so the agent's caller is never
/// failed by a full or read-only disk.
pub fn warn_unwritten(store: &HistoryStore, error: &std::io::Error) {
    eprintln!(
        "warning: the development record could not be written to {}: {error}",
        store.path().display()
    );
}

/// The process's recorder for this invocation: the runtime command name and
/// label are only known here, so the cell is installed rather than derived from
/// a fixed initializer.
static RECORDER: OnceLock<HistoryRecorder> = OnceLock::new();

/// Install the process-wide recorder for one `givn` invocation and return it.
/// The first installation wins: there is one recorder per process.
pub fn install(name: &str, label: &str) -> &'static HistoryRecorder {
    RECORDER.get_or_init(|| HistoryRecorder::start(name, label))
}

/// The process's recorder, when this process records at all (the read-only
/// commands do not).
pub fn current() -> Option<&'static HistoryRecorder> {
    RECORDER.get()
}

/// Per-process recorder: the store handle, the scope resolved once, `record`,
/// and a `span(name)` guard that measures `Instant::now()..drop`. It never
/// returns an error to its caller.
#[derive(Debug)]
pub struct HistoryRecorder {
    root: PathBuf,
    store: HistoryStore,
    scope: Scope,
    command: String,
    label: String,
    started: Instant,
    pending: Mutex<Vec<HistoryEntry>>,
    /// The ideation topic the intake's payload named, when it named one: the
    /// observation override that lets `givn history ingest` record marker
    /// entries for a topic the process's start-resolved scope does not name.
    topic_override: Mutex<Option<String>>,
    /// One process-local correlation minted by the first targeted evidence
    /// write. Only commands that record targeted evidence carry it, so the
    /// baseline command entry is unchanged.
    invocation: Mutex<Option<String>>,
}

impl HistoryRecorder {
    /// Start the recorder for one command in the current project.
    pub fn start(name: &str, label: &str) -> Self {
        let root = std::env::current_dir().unwrap_or_default();
        HistoryRecorder {
            store: HistoryStore::at(store_path(&root)),
            scope: resolve_scope(&root),
            root,
            command: name.to_string(),
            label: label.to_string(),
            started: Instant::now(),
            pending: Mutex::new(Vec::new()),
            topic_override: Mutex::new(None),
            invocation: Mutex::new(None),
        }
    }

    /// Name the ideation topic this run's artifact observation covers: the
    /// intake sets it when its payload names a topic, so the marker observation
    /// reads a scope the process's start-resolved scope may not carry. Exactly
    /// one observation topic exists per run, and the command's own entry keeps
    /// the start-resolved scope.
    pub fn observe_topic(&self, topic: &str) {
        if let Ok(mut current) = self.topic_override.lock() {
            *current = Some(topic.to_string());
        }
    }

    /// A fresh entry in this process's scope: the values every entry starts
    /// with — the schema version, its end timestamp, `givn` as the source, no
    /// parent, and no measured duration. The store mints the `id` at append
    /// time. Every label a caller hands in is bounded here.
    fn entry(&self, kind: &str, name: &str, label: Option<String>) -> HistoryEntry {
        HistoryEntry {
            schema: SCHEMA,
            id: 0,
            at: rfc3339_ms(SystemTime::now()),
            scope: self.scope.clone(),
            source: "givn".to_string(),
            kind: kind.to_string(),
            name: name.to_string(),
            label: label.map(|label| bound_label(&label)),
            duration_ms: None,
            outcome: OUTCOME_UNKNOWN.to_string(),
            parent: None,
            session: None,
            data: None,
        }
    }

    /// Record one entry under this process's command entry: it is written by
    /// the flush, after the command entry, which is this process's parent. A
    /// caller-built entry's label is bounded here too, so no raw subject can
    /// reach the store.
    pub fn record(&self, mut entry: HistoryEntry) {
        entry.label = entry.label.map(|label| bound_label(&label));
        if let Ok(mut pending) = self.pending.lock() {
            pending.push(entry);
        }
    }

    /// A guard that measures one action's wall time (`Instant::now()..drop`)
    /// and records the entry it measured.
    pub fn span(&self, name: &str) -> Span<'_> {
        Span {
            recorder: self,
            kind: "step".to_string(),
            name: name.to_string(),
            label: None,
            started: Instant::now(),
            outcome: OUTCOME_UNKNOWN.to_string(),
        }
    }

    /// Whether this process may write to the development record under the
    /// project's current record mode and engagement rule.
    pub fn recording_enabled(&self) -> bool {
        should_record(&self.root) && engages(&self.root)
    }

    /// The active change directory for this process, when its start-resolved
    /// scope is one change. A project- or ideation-scoped run gets `None`.
    pub fn change_dir(&self) -> Option<PathBuf> {
        match &self.scope {
            Scope::Change { id } => Some(self.root.join("givn").join("changes").join(id)),
            Scope::Ideation { .. } | Scope::Project { .. } => None,
        }
    }

    /// Append one targeted evidence entry immediately, outside the pending
    /// command flush, so the caller can create its change-instance token only
    /// after a successful append. Best-effort: a write failure returns false
    /// and never fails the command.
    pub fn record_evidence(&self, name: &str, label: &str, data: serde_json::Value) -> bool {
        if !self.recording_enabled() {
            return false;
        }
        let invocation = {
            let mut slot = self.invocation.lock().expect("invocation lock");
            slot.get_or_insert_with(random_invocation).clone()
        };
        let mut data = data;
        if let Some(object) = data.as_object_mut() {
            object.insert(
                "invocation".to_string(),
                serde_json::Value::String(invocation),
            );
        }
        let mut entry = self.entry("step", name, Some(label.to_string()));
        entry.outcome = "ok".to_string();
        entry.data = Some(data);
        let mut entries = [entry];
        self.store.append(&mut entries).is_ok()
    }

    /// Write this process's `command` entry: the command name, its resolved
    /// scope, its measured duration, its outcome, and its exit code. Every
    /// entry recorded during the run follows it, parented to its id — the ids
    /// are all minted by this process, so every parent link names an entry of
    /// this process's run.
    ///
    /// Best-effort by construction: a store that cannot be written warns and
    /// continues, and the outcome of the command itself is untouched.
    pub fn finish(&self, outcome: &str, exit_code: i32, error: Option<&str>) {
        // `off` is absolute: no store append, no pending state, and no
        // record-side ignore write. The mode is resolved before anything is
        // created, so a disabled project gains no file from its own commands.
        if !should_record(&self.root) {
            return;
        }
        // The engagement rule, checked before anything is created: a root with
        // no Givn scaffold receives no record, no ignore block, and no
        // directory.
        if !engages(&self.root) {
            return;
        }
        // The record's ignore entry is re-asserted on every write, before the
        // store is touched: a store that predates the repository still becomes
        // ignored, and no destination this writes can dirty the worktree.
        ensure_ignored(&self.root);
        let mut command = self.entry("command", &self.command, Some(self.label.clone()));
        command.duration_ms = Some(self.started.elapsed().as_millis() as u64);
        command.outcome = outcome.to_string();
        let mut data = serde_json::Map::new();
        data.insert("exit_code".to_string(), serde_json::Value::from(exit_code));
        if let Some(error) = error {
            data.insert(
                "error".to_string(),
                serde_json::Value::String(bound_error(error)),
            );
        }
        if let Some(invocation) = self.invocation.lock().expect("invocation lock").clone() {
            data.insert(
                "invocation".to_string(),
                serde_json::Value::String(invocation),
            );
        }
        command.data = Some(serde_json::Value::Object(data));
        let command_id = match self.store.append(std::slice::from_mut(&mut command)) {
            Ok(first_id) => first_id,
            Err(error) => return warn_unwritten(&self.store, &error),
        };
        let mut pending = self.take_pending();
        for entry in &mut pending {
            if entry.parent.is_none() {
                entry.parent = Some(command_id);
            }
        }
        if let Err(error) = self.store.append(&mut pending) {
            warn_unwritten(&self.store, &error);
        }
    }

    /// Record the artifact-appearance transitions of this command: one `phase`
    /// entry per artifact the change has never been observed to reach `Done`
    /// before, labelled with that artifact's [`STAGE_ARTIFACTS`] filename, at
    /// the end of the first recorded command that observes it.
    ///
    /// The observation is the post-command state re-resolved from the root —
    /// `givn new` creates the change (and its `proposal.md`) during the
    /// command, when the recorder's start-resolved scope was still the project.
    /// An ambiguous root resolves to no change and emits nothing. Deduplication
    /// is per artifact and label-based, never a state diff: an artifact whose
    /// filename label the change's record already carries emits nothing, and no
    /// entry is ever rewritten or backfilled. A gate phase keeps its artifact
    /// id label and can neither dedupe away nor stand in for a transition.
    ///
    /// Best-effort by construction: a store or state that cannot be read emits
    /// nothing, and the command's outcome and exit code are untouched.
    pub fn observe_artifacts(&self) {
        if !should_record(&self.root) || !engages(&self.root) {
            return;
        }
        self.observe_change_transitions();
        self.observe_ideation_markers();
    }

    /// The change half: the artifact transitions the command's post-command
    /// state observes. `givn new` creates the change (and its `proposal.md`)
    /// during the command, when the recorder's start-resolved scope was still
    /// the project, so this half keeps its post-command resolution.
    fn observe_change_transitions(&self) {
        let scope = resolve_scope(&self.root);
        let Scope::Change { id } = scope.clone() else {
            return;
        };
        let change_dir = self.root.join("givn").join("changes").join(&id);
        if !change_dir.is_dir() {
            return;
        }
        let Ok(manifest) = crate::config::overlay::load_effective() else {
            return;
        };
        let Ok(recorded) = self.store.read() else {
            return;
        };
        let state = crate::state::ChangeState::from_manifest(&change_dir, &manifest);
        let mut transitions: Vec<&'static str> = state
            .artifacts
            .iter()
            .filter(|artifact| artifact.status == crate::state::ArtifactStatus::Done)
            .filter_map(|artifact| crate::cli::timeline::artifact_transition_label(&artifact.id))
            .filter(|label| {
                !recorded.iter().any(|entry| {
                    entry.kind == "phase"
                        && entry.scope == scope
                        && entry.label.as_deref() == Some(*label)
                })
            })
            .collect();
        transitions.sort_by_key(|label| crate::cli::timeline::artifact_workflow_rank(label));
        transitions.dedup();
        for label in transitions {
            let mut entry = self.entry("phase", label, Some(label.to_string()));
            // The transition belongs to the change whose post-command state
            // observed the artifact; the command's own entry keeps the
            // start-resolved scope.
            entry.scope = scope.clone();
            entry.outcome = "ok".to_string();
            self.record(entry);
        }
    }

    /// The ideation half: one `phase` entry per marker the observed topic first
    /// shows, labelled with the phase the marker starts. The observed topic is
    /// the intake's override when it set one, else this process's
    /// start-resolved ideation scope — never a post-command re-resolution and
    /// never a directory sweep of every topic. A change- or project-scoped
    /// command therefore records no marker, so a finished or historical topic
    /// is never backfilled.
    ///
    /// Deduplication is per label in the topic's scope (the store read, never a
    /// state diff): a marker the topic's record already carries emits nothing,
    /// and a later marker emits its own entry. The entry is parented by the
    /// flush exactly as a change transition is.
    fn observe_ideation_markers(&self) {
        let Some(topic) = self.observation_topic() else {
            return;
        };
        let topic_dir = self.root.join("givn").join("ideation").join(&topic);
        if !topic_dir.is_dir() {
            return;
        }
        let Ok(recorded) = self.store.read() else {
            return;
        };
        let scope = Scope::Ideation { id: topic.clone() };
        for marker in ideation_markers(&self.root, &topic_dir, &topic) {
            if recorded.iter().any(|entry| {
                entry.kind == "phase"
                    && entry.scope == scope
                    && entry.label.as_deref() == Some(marker)
            }) {
                continue;
            }
            let mut entry = self.entry("phase", marker, Some(marker.to_string()));
            // The marker belongs to the observed topic; the command's own entry
            // keeps the start-resolved scope.
            entry.scope = scope.clone();
            entry.outcome = "ok".to_string();
            self.record(entry);
        }
    }

    /// The ideation topic this run observes markers for: the intake's override,
    /// else the start-resolved ideation scope. Read once, never re-resolved.
    fn observation_topic(&self) -> Option<String> {
        if let Ok(override_topic) = self.topic_override.lock()
            && let Some(topic) = override_topic.as_ref()
        {
            return Some(topic.clone());
        }
        match &self.scope {
            Scope::Ideation { id } => Some(id.clone()),
            Scope::Change { .. } | Scope::Project { .. } => None,
        }
    }

    /// The entries recorded during this run, in the order they were recorded.
    fn take_pending(&self) -> Vec<HistoryEntry> {
        self.pending
            .lock()
            .map(|mut pending| std::mem::take(&mut *pending))
            .unwrap_or_default()
    }
}

/// A measured span: it measures `Instant::now()..drop` and records the entry it
/// measured when it drops, so an early return still records what ran.
#[derive(Debug)]
pub struct Span<'a> {
    recorder: &'a HistoryRecorder,
    kind: String,
    name: String,
    label: Option<String>,
    started: Instant,
    outcome: String,
}

impl Span<'_> {
    /// The entry kind this span records (`step`, `phase`, `hook`, `revision`).
    pub fn kind(mut self, kind: &str) -> Self {
        self.kind = kind.to_string();
        self
    }

    /// The bounded subject the entry keeps (a shell command's text, a
    /// question's first line).
    pub fn label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }

    /// The outcome the entry carries; an unmarked span records `unknown`.
    pub fn mark(mut self, outcome: &str) -> Self {
        self.outcome = outcome.to_string();
        self
    }
}

impl Drop for Span<'_> {
    fn drop(&mut self) {
        let mut entry = self
            .recorder
            .entry(&self.kind, &self.name, self.label.clone());
        entry.duration_ms = Some(self.started.elapsed().as_millis() as u64);
        entry.outcome = self.outcome.clone();
        self.recorder.record(entry);
    }
}

/// The scope every entry of this project resolves to: the first unambiguous
/// candidate in the recorder's order — the active change, then the unfinished
/// ideation topic — or the project itself. A candidate yields `None` when the
/// project's own state is ambiguous; a recorder never guesses between
/// candidates.
pub fn resolve_scope(root: &Path) -> Scope {
    let candidates: [fn(&Path) -> Option<Scope>; 2] = [change_scope, topic_scope];
    candidates
        .into_iter()
        .find_map(|candidate| candidate(root))
        .unwrap_or_else(|| Scope::Project {
            id: project_name(root),
        })
}

/// The change scope, when exactly one change is active. Several active changes
/// are ambiguous, and a recorder never guesses between them.
fn change_scope(root: &Path) -> Option<Scope> {
    let manifest = crate::config::overlay::load_effective().ok()?;
    let changes = crate::state::list_changes(root, &manifest);
    single(changes.into_iter().map(|change| change.id)).map(|id| Scope::Change { id })
}

/// The ideation scope, when exactly one topic's session is unfinished — the
/// topic a project that has no active change is still working on. Several
/// unfinished topics are ambiguous, and a recorder never guesses between them.
fn topic_scope(root: &Path) -> Option<Scope> {
    let unfinished = std::fs::read_dir(root.join("givn").join("ideation"))
        .ok()?
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter(|entry| topic_is_unfinished(&entry.path()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned());
    single(unfinished).map(|id| Scope::Ideation { id })
}

/// Whether a topic is still in flight: `givn/ideation/<topic>/session.md`
/// exists and carries no `## Completion` section — the section the handoff
/// step appends beside its own phase line.
fn topic_is_unfinished(topic_dir: &Path) -> bool {
    let Ok(session) = std::fs::read_to_string(topic_dir.join("session.md")) else {
        return false;
    };
    !session
        .lines()
        .any(|line| line.trim_start().starts_with("## Completion"))
}

/// The ideation start markers `topic_dir` shows, in the ideation workflow's own
/// order: the phase each first appearance starts. A marker names the phase it
/// **starts** (unlike a change artifact, which concludes a stage), so the
/// label is the phase name itself. `frame.md` is not a marker — Frame is the
/// opening stage every entry before the first marker belongs to.
///
/// Only presence is observed: one marker per phase however many files the
/// phase produced, and never a directory sweep beyond the topic the run is
/// recorded under.
fn ideation_markers(root: &Path, topic_dir: &Path, topic: &str) -> Vec<&'static str> {
    let mut markers = Vec::new();
    if first_markdown(&topic_dir.join("personas")).is_some() {
        markers.push("personas");
    }
    if topic_dir.join("eventstorming.md").is_file() {
        markers.push("event-storming");
    }
    if topic_dir.join("use-case-definitions.md").is_file() {
        markers.push("use-case-definition");
    }
    if first_markdown(&topic_dir.join("use-cases")).is_some() {
        markers.push("use-case-elaboration");
    }
    let published = root
        .join("docs")
        .join("ideation")
        .join(format!("{topic}.md"))
        .is_file();
    if first_markdown(&topic_dir.join("changes")).is_some() || published {
        markers.push("handoff");
    }
    markers
}

/// The first markdown file directly inside `dir`, or `None` when the directory
/// holds none. Only the first file's existence matters: the marker table names
/// the phase, not the artifact that started it.
fn first_markdown(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .find(|path| path.extension().is_some_and(|extension| extension == "md"))
}

/// The exactly-one rule every scope case applies: exactly one candidate
/// resolves the scope, zero or several candidates fall through to the next
/// case.
fn single<T>(mut candidates: impl Iterator<Item = T>) -> Option<T> {
    let only = candidates.next()?;
    candidates.next().is_none().then_some(only)
}

/// The project's own name: the name of its root directory.
fn project_name(root: &Path) -> String {
    root.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("project")
        .to_string()
}

/// The longest label the record keeps, in characters (never bytes).
pub const LABEL_LIMIT: usize = 120;

/// The longest short descriptive text the record keeps, in characters: a
/// session title, a subagent name/description, notification text, and other
/// short metadata (design §Capture completeness bounds table).
pub const TEXT_METADATA_LIMIT: usize = 240;

/// The longest error text the record keeps, in characters: a failed tool or
/// turn error string, first line only.
pub const ERROR_TEXT_LIMIT: usize = 1_000;

/// Cut `subject` to at most `limit` characters, marking the cut with `…` so the
/// marked value is itself within the limit.
fn bound_chars(subject: &str, limit: usize) -> String {
    let mut chars = subject.chars();
    let mut bounded: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        bounded.pop();
        bounded.push('…');
    }
    bounded
}

/// The bounded subject label (≤ 120 characters, truncation marked with `…`) —
/// the only place raw subjects are touched. A subject at or under the limit is
/// kept verbatim; a longer one keeps the first `LABEL_LIMIT - 1` characters and
/// marks the truncation, so the marked label is itself within the limit.
pub fn bound_label(subject: &str) -> String {
    bound_chars(subject, LABEL_LIMIT)
}

/// The bounded short descriptive text: the first three lines, then at most
/// [`TEXT_METADATA_LIMIT`] characters with the truncation marked.
pub fn bound_text_metadata(subject: &str) -> String {
    let lines: Vec<&str> = subject.lines().take(3).collect();
    bound_chars(&lines.join("\n"), TEXT_METADATA_LIMIT)
}

/// The bounded error text: the first line only, then at most
/// [`ERROR_TEXT_LIMIT`] characters with the truncation marked.
pub fn bound_error(subject: &str) -> String {
    bound_chars(subject.lines().next().unwrap_or_default(), ERROR_TEXT_LIMIT)
}

/// The bounded `result_meta`: an object whose string values are cut to the
/// text-metadata bound and whose scalars are kept; any other value is cut as a
/// text value, so a stale reporter cannot dump a payload into the record here.
pub fn bound_result_meta(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => serde_json::Value::Object(
            map.iter()
                .map(|(key, value)| {
                    let key = bound_text_metadata(key);
                    let value = match value {
                        serde_json::Value::String(text) => {
                            serde_json::Value::String(bound_text_metadata(text))
                        }
                        other => other.clone(),
                    };
                    (key, value)
                })
                .collect(),
        ),
        other => serde_json::Value::String(bound_text_metadata(&other.to_string())),
    }
}

/// The bounded subject label of a reported event: the record's one label path,
/// so every reported subject is bounded the same way and each kind's own rule
/// lives here — only a question's first line is kept, because the complete
/// question text is never stored (D2).
pub fn reported_label(kind: &str, subject: &str) -> String {
    let subject = match kind {
        "question" => subject.lines().next().unwrap_or_default(),
        _ => subject,
    };
    bound_label(subject)
}

/// The project's capture mode: what the record stores for new activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordMode {
    /// Nothing new: no store append, no pending state, no ignore write.
    Off,
    /// Every available metadata field, bounded; no LLM-facing content.
    On,
    /// `on` plus the complete content set, under the content caps.
    Full,
}

impl RecordMode {
    /// The mode's own label, as `givn history settings` reports it.
    pub fn label(self) -> &'static str {
        match self {
            RecordMode::Off => "off",
            RecordMode::On => "on",
            RecordMode::Full => "full",
        }
    }

    /// The mode a `record.mode` word names, or `None` when it names none.
    fn parse(value: &str) -> Option<Self> {
        match value {
            "off" => Some(RecordMode::Off),
            "on" => Some(RecordMode::On),
            "full" => Some(RecordMode::Full),
            _ => None,
        }
    }
}

/// Where the resolved mode came from: the project's own key, or the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordModeSource {
    /// The `record.mode` key supplied the mode.
    Config,
    /// No valid key supplied it; the default (`on`) applies.
    Default,
}

impl RecordModeSource {
    /// The source's own label, as `givn history settings` reports it.
    pub fn label(self) -> &'static str {
        match self {
            RecordModeSource::Config => "config",
            RecordModeSource::Default => "default",
        }
    }
}

/// The resolved capture mode and where it came from — the one value every
/// capture point and `givn history settings` read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordSetting {
    /// The resolved mode.
    pub mode: RecordMode,
    /// Whether the project's key supplied it.
    pub source: RecordModeSource,
}

/// Resolve the project's capture mode from `givn/config.yaml` through the
/// lenient `record:` block (`src/config/overlay.rs::OverlayDoc`).
///
/// An absent key, or no config at all, resolves to `on`/`default` silently.
/// A `record` block that is not a mapping, a `mode` that is not a string, and
/// an unknown mode word all resolve to `on`/`default` with one warning per
/// process naming the key and the fallback — a broken value never fails the
/// config parse or stops the work being recorded.
pub fn record_setting(root: &Path) -> RecordSetting {
    let default = RecordSetting {
        mode: RecordMode::On,
        source: RecordModeSource::Default,
    };
    let Some(record) = crate::config::overlay::load_record_block(root) else {
        return default;
    };
    match record.get("mode") {
        Some(value) => match value.as_str().and_then(RecordMode::parse) {
            Some(mode) => RecordSetting {
                mode,
                source: RecordModeSource::Config,
            },
            None => {
                warn_invalid_record_mode(value);
                default
            }
        },
        None => {
            // A `record:` scalar or sequence is a value the key cannot mean;
            // an empty mapping simply carries no `mode` and keeps the default.
            if record.as_mapping().is_none() {
                warn_invalid_record_mode(&record);
            }
            default
        }
    }
}

/// The one warning an invalid `record.mode` prints per process: it names the
/// key, the offending value, and the fallback, and never refuses anything.
fn warn_invalid_record_mode(value: &serde_yaml_ng::Value) {
    use std::sync::Once;
    static WARNED: Once = Once::new();
    let rendered = match value {
        serde_yaml_ng::Value::String(text) => text.clone(),
        other => format!("{other:?}"),
    };
    WARNED.call_once(|| {
        eprintln!(
            "warning: invalid record.mode value `{rendered}` in givn/config.yaml; the record falls back to the default mode (on)"
        );
    });
}

/// A process-local correlation for the command entry and its targeted
/// evidence. It is not a token and never leaves the active targeted path.
fn random_invocation() -> String {
    use std::hash::{BuildHasher, Hasher};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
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

/// Whether this process may append to the record: every capture point — the
/// command recorder, the agent intake, and the process-per-hook mapper — asks
/// this before it touches the store, the pending state, or an ignore file.
pub fn should_record(root: &Path) -> bool {
    record_setting(root).mode != RecordMode::Off
}

/// The one line an enforcement site prints when the project's mode is `off`:
/// the command still exits `0`, because the record never changes the outcome
/// of the work it observes.
pub fn warn_record_off() {
    eprintln!("warning: the development record is off for this project; nothing was recorded");
}

/// The always-captured question text's cap, in characters: the one content
/// value stored even when the effective mode is `on`.
pub const QUESTION_TEXT_LIMIT: usize = 4_000;

/// The per-field cap for one `data.content` field, in bytes.
pub const CONTENT_FIELD_LIMIT: usize = 64 * 1024;

/// The per-entry cap across an entry's whole `data.content` bundle, in bytes.
pub const CONTENT_ENTRY_LIMIT: usize = 256 * 1024;

/// The `data.content` fields the record knows, in the order the per-entry
/// aggregate cap is applied.
pub const CONTENT_FIELDS: [&str; 9] = [
    "tool_input",
    "tool_output",
    "assistant_text",
    "thinking_text",
    "user_prompt",
    "compaction_summary",
    "plan_content",
    "draft_text",
    "subagent_transcript",
];

/// One bounded text value on the wire: the reporter's `{text, truncated,
/// bytes}` shape, and the intake's own output for `data.question` and each
/// `data.content` field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundedText {
    /// The kept text.
    pub text: String,
    /// Whether a bound cut the text.
    #[serde(default)]
    pub truncated: bool,
    /// The original text's UTF-8 byte length, kept through any cut.
    #[serde(default)]
    pub bytes: usize,
}

impl BoundedText {
    /// `text` capped at `limit` bytes on a UTF-8 character boundary, recording
    /// whether the cut happened and the original byte length.
    fn clipped(text: &str, limit: usize) -> Self {
        if text.len() <= limit {
            return BoundedText {
                text: text.to_string(),
                truncated: false,
                bytes: text.len(),
            };
        }
        let mut end = limit;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        BoundedText {
            text: text[..end].to_string(),
            truncated: true,
            bytes: text.len(),
        }
    }

    /// Re-apply a byte cap to a reporter's value: the text is capped again,
    /// and a truncation the reporter already marked survives with its original
    /// size.
    fn reclip(&self, limit: usize) -> Self {
        let mut bounded = BoundedText::clipped(&self.text, limit);
        bounded.truncated |= self.truncated;
        bounded.bytes = bounded.bytes.max(self.bytes);
        bounded
    }
}

/// The always-captured question text: every question and option label the
/// reporter joined, capped at [`QUESTION_TEXT_LIMIT`] characters (never bytes),
/// with the truncation mark and the original byte length kept.
pub fn bound_question(value: &BoundedText) -> BoundedText {
    let mut chars = value.text.chars();
    let text: String = chars.by_ref().take(QUESTION_TEXT_LIMIT).collect();
    let cut = chars.next().is_some();
    BoundedText {
        text,
        truncated: cut || value.truncated,
        bytes: value.bytes.max(value.text.len()),
    }
}

/// Re-apply the content caps to one entry's reported content: each documented
/// field at [`CONTENT_FIELD_LIMIT`] bytes in [`CONTENT_FIELDS`] order, then the
/// whole bundle at [`CONTENT_ENTRY_LIMIT`] bytes. Returns `None` when the
/// payload carried no documented field. The object marks `truncated` when any
/// field or the aggregate was cut.
pub fn bound_content(fields: &BTreeMap<String, BoundedText>) -> Option<serde_json::Value> {
    let mut bundle = serde_json::Map::new();
    let mut remaining = CONTENT_ENTRY_LIMIT;
    let mut any = false;
    let mut truncated = false;
    for name in CONTENT_FIELDS {
        let Some(reported) = fields.get(name) else {
            continue;
        };
        any = true;
        let bounded = reported.reclip(CONTENT_FIELD_LIMIT.min(remaining));
        truncated |= bounded.truncated;
        remaining = remaining.saturating_sub(bounded.text.len());
        bundle.insert(name.to_string(), serde_json::to_value(&bounded).ok()?);
    }
    if !any {
        return None;
    }
    if truncated {
        bundle.insert("truncated".to_string(), serde_json::Value::Bool(true));
    }
    Some(serde_json::Value::Object(bundle))
}

/// The project's store path: `givn/history/events.jsonl`.
pub fn store_path(root: &Path) -> PathBuf {
    root.join("givn").join("history").join("events.jsonl")
}

/// One process-per-hook session's pending state:
/// `givn/history/pending/<harness>-<session-id>.json` — the harness's own
/// session id names the file, so two sessions never share start stamps.
pub fn pending_path(root: &Path, harness: &str, session_id: &str) -> PathBuf {
    root.join("givn")
        .join("history")
        .join("pending")
        .join(format!("{harness}-{session_id}.json"))
}

/// The current instant as the record's RFC 3339 UTC timestamp (millisecond
/// precision) — the stamp a process-per-hook reporter writes into its pending
/// state, and the `at` of the entries its mapper produces.
pub fn now_rfc3339() -> String {
    rfc3339_ms(SystemTime::now())
}

/// The current instant as milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

/// The age after which a pending start is dropped: a start whose end never
/// arrived cannot produce a duration forever.
pub const PENDING_MAX_AGE_MS: i64 = 24 * 60 * 60 * 1000;

/// The fence of the record's own managed block. The record is development
/// data, not a generated rule, so it never shares the `# givn:begin:rules`
/// block.
pub const HISTORY_BLOCK_BEGIN: &str = "# givn:begin:history";
/// The line that closes the record's managed block.
pub const HISTORY_BLOCK_END: &str = "# givn:end:history";

/// The record's entry in a Git destination: the store's directory.
pub const GIT_IGNORE_ENTRY: &str = "givn/history/";

/// The record's entry in a Fossil ignore list. A Fossil glob must match the
/// whole path and `*` crosses `/`, so a bare directory path matches nothing.
pub const FOSSIL_IGNORE_ENTRY: &str = "givn/history/*";

/// Whether the recorder engages in this project: only a root that carries the
/// Givn scaffold (`givn/`) records.
///
/// Before the scaffold exists the recorder writes nothing and creates no
/// directory, so a refused command in a bare root — `givn init` with no agent
/// target, or a root a backend preflight refuses — leaves that root exactly as
/// it was. The rule keys on the scaffold, never on the VCS markers: once
/// `givn/` exists, every command records, refusals and failures included.
fn engages(root: &Path) -> bool {
    root.join("givn").is_dir()
}

/// Keep the store out of repository history, re-asserted on every record
/// write.
///
/// The recorder never writes a versioned file: with a Git worktree it
/// re-asserts the record's block in the worktree-local exclude file, with a
/// Fossil checkout it writes the repository-level `ignore-glob` setting only
/// while no managed file overrides it, and it uses `.gitignore` only before a
/// repository exists (the scaffold-time safety net). Owning commands
/// (`givn init`, `givn skills sync`, `givn upgrade`) additionally carry the
/// same block in the tracked `.gitignore` of a Git project, so a fresh clone
/// inherits the ignore without depending on its local exclude. The
/// destinations and the backend decision come from the ignore writer's one
/// table. Best effort by construction: a destination that cannot be written
/// leaves the store exactly as ignored as the project's own configuration
/// made it.
pub fn ensure_ignored(root: &Path) {
    for write in crate::skills::rules::record_writes(root) {
        let _ = crate::skills::rules::apply_write(root, &write);
    }
}

/// Report a local recording path that is still tracked or present in reachable
/// history. Ignoring a path does not remove tracked files or historical
/// recordings; the reporter installation/synchronization report says so and
/// never claims the history is clean. No automatic history rewrite is
/// performed.
pub fn warn_tracked_recordings(root: &Path) {
    let Ok(backend) = crate::scm::select(root) else {
        return;
    };
    let Ok(entries) = backend.content_paths() else {
        return;
    };
    let mut tracked: Vec<String> = entries
        .into_iter()
        .map(|entry| entry.path.to_string_lossy().into_owned())
        .filter(|path| path == "givn/history" || path.starts_with("givn/history/"))
        .collect();
    tracked.sort();
    tracked.dedup();
    if tracked.is_empty() {
        return;
    }
    println!("  recording: ignoring a path does not remove tracked files or historical recordings");
    for path in &tracked {
        println!("    - tracked local recording: {path}");
    }
    match backend.history_occurrences(&tracked) {
        Ok(occurrences) if !occurrences.is_empty() => {
            let revisions: usize = occurrences.iter().map(|(_, count)| count).sum();
            println!(
                "  recording: {revisions} reachable revision(s) still contain a local recording; history is not clean"
            );
            println!("  recording: no automatic history rewrite was performed");
        }
        _ => {
            println!(
                "  recording: the tracked recording is present in the current revision; history is not clean"
            );
        }
    }
}

/// Start timestamps for process-per-hook harnesses, keyed by the harness's own
/// call id: written atomically, pruned by age and at session end, no payload
/// content.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PendingState {
    starts: BTreeMap<String, PendingStart>,
}

impl PendingState {
    /// The state one session recorded, or an empty state when the file is
    /// missing, unreadable, or not the state's shape: losing the file costs a
    /// duration, never an entry.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Open one start at the harness's own call id, replacing a stale start for
    /// the same id: a re-stamped call measures from its latest start.
    pub fn open(&mut self, id: &str, start: PendingStart) {
        self.starts.insert(id.to_string(), start);
    }

    /// Consume the start `id` names, so one start produces at most one
    /// duration.
    pub fn take(&mut self, id: &str) -> Option<PendingStart> {
        self.starts.remove(id)
    }

    /// Consume the first start of the given keys, in order: the harness's own
    /// call id first, then the wait keys a completion can close.
    pub fn take_first(&mut self, ids: &[String]) -> Option<PendingStart> {
        ids.iter().find_map(|id| self.take(id))
    }

    /// Drop every start older than the record's pending age, and any start
    /// whose stamp is unreadable.
    pub fn prune(&mut self, now_ms: i64) {
        self.starts.retain(|_, start| {
            parse_rfc3339_ms(&start.started_at)
                .is_some_and(|at| now_ms.saturating_sub(at) <= PENDING_MAX_AGE_MS)
        });
    }

    /// Forget every start: session end prunes the whole file.
    pub fn clear(&mut self) {
        self.starts.clear();
    }

    /// Write the state atomically (one temp file, then a rename), so a reader
    /// never sees half a file. An empty state removes the file instead of
    /// leaving an empty one behind.
    pub fn store(&self, path: &Path) -> std::io::Result<()> {
        if self.starts.is_empty() {
            return match std::fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            };
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let temporary = path.with_extension("tmp");
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, path)
    }
}

/// One pending start: when it began, the entry kind it will produce, and the
/// bounded label it keeps.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingStart {
    /// RFC 3339 UTC start timestamp of the tool call or question.
    pub started_at: String,
    /// The entry kind the matching end event produces.
    pub kind: String,
    /// The bounded subject label.
    pub label: Option<String>,
}

/// `time` as an RFC 3339 UTC timestamp with millisecond precision.
fn rfc3339_ms(time: SystemTime) -> String {
    let elapsed = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let seconds = elapsed.as_secs() as i64;
    let millis = elapsed.subsec_millis();
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    let second_of_day = seconds.rem_euclid(86_400);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        second_of_day / 3_600,
        second_of_day % 3_600 / 60,
        second_of_day % 60,
    )
}

/// Days since 1970-01-01 → `(year, month, day)`, after Howard Hinnant's
/// `civil_from_days` (the inverse of `days_from_civil`), valid for every date
/// a record can carry.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_position = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_position + 2) / 5 + 1) as u32;
    let month = if month_position < 10 {
        month_position + 3
    } else {
        month_position - 9
    } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// A reported `at` as milliseconds since the Unix epoch, or `None` when the
/// text is not an RFC 3339 UTC timestamp (`YYYY-MM-DDThh:mm:ss[.fff]Z`, the
/// form every reporter produces). This is the record's one timestamp parser:
/// the intake validates each reported `at` through it and measures a reported
/// span by subtracting two of them.
pub fn parse_rfc3339_ms(at: &str) -> Option<i64> {
    let (date, time) = at.split_once('T')?;
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: u32 = date_parts.next()?.parse().ok()?;
    let day: u32 = date_parts.next()?.parse().ok()?;
    if date_parts.next().is_some() || month == 0 || month > 12 || day == 0 {
        return None;
    }
    if day > days_in_month(year, month) {
        return None;
    }
    let time = time.strip_suffix('Z')?;
    let (clock, fraction) = match time.split_once('.') {
        Some((clock, fraction)) => (clock, Some(fraction)),
        None => (time, None),
    };
    let mut clock_parts = clock.split(':');
    let hour: u32 = clock_parts.next()?.parse().ok()?;
    let minute: u32 = clock_parts.next()?.parse().ok()?;
    let second: u32 = clock_parts.next()?.parse().ok()?;
    if clock_parts.next().is_some() || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let millis = match fraction {
        None => 0,
        Some(fraction) => {
            if fraction.is_empty()
                || fraction.len() > 9
                || !fraction.bytes().all(|byte| byte.is_ascii_digit())
            {
                return None;
            }
            let mut millis = 0u32;
            for byte in fraction.bytes().chain(std::iter::repeat(b'0')).take(3) {
                millis = millis * 10 + u32::from(byte - b'0');
            }
            millis
        }
    };
    let days = days_from_civil(year, month, day);
    Some(
        ((days * 24 + i64::from(hour)) * 60 + i64::from(minute)) * 60 * 1_000
            + i64::from(second) * 1_000
            + i64::from(millis),
    )
}

/// The measured duration between two reported timestamps, or `None` when
/// either is unparsable or the span runs backwards — a negative span is never
/// recorded as a duration.
pub fn reported_duration_ms(start_at: &str, end_at: &str) -> Option<u64> {
    let start = parse_rfc3339_ms(start_at)?;
    let end = parse_rfc3339_ms(end_at)?;
    u64::try_from(end - start).ok()
}

/// Days since 1970-01-01 for a civil date, after Howard Hinnant's
/// `days_from_civil` — the exact inverse of [`civil_from_days`].
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_position = i64::from(month) + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * month_position + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The number of days in `month` of `year`, so a reported date is validated
/// against the calendar rather than a flat `1..=31` range.
fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    }
}
