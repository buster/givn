//! The project's Ise configuration (`givn/ise.yaml`).
//!
//! A read-only loader for the `ise` addon's strict schema: the retained
//! `keep:` entries, the separately compared `e2e:` entries, the list of
//! replaceable `source:` roots, and an optional `guidance:` section holding the
//! rebuild guidance. Every path value is project-relative. The loader
//! never writes; the two managed writes live elsewhere: the one-time scaffold
//! in `cli::addons` and the append-only `givn upgrade` backfill in
//! `cli::migration`, both using `GUIDANCE_SCAFFOLD`.
//!
//! Strictness has two layers. Duplicate top-level keys are invisible after
//! deserialization, so the schema is scanned line by line first: an unknown key
//! is named before any entry comparison, which keeps a misspelled key from also
//! being reported as a missing one. The parse then holds the shape
//! (`deny_unknown_fields`, one string list per key, one field per guidance
//! axis). Nested `guidance` keys are indented in block form and sit at an inner
//! brace level in flow form, so the top-level scan never treats them as
//! top-level keys.

use std::path::{Component, Path};

use serde::Deserialize;

use crate::config::manifest::Manifest;

/// Project-relative location of the Ise configuration.
pub const ISE_CONFIG_PATH: &str = "givn/ise.yaml";

/// The key holding the replaceable roots. It is not a retained entry.
const SOURCE_KEY: &str = "source";

/// The complete top-level schema, in configuration order.
const KEYS: [&str; 4] = ["keep", "e2e", SOURCE_KEY, "guidance"];

/// The keys every configuration must declare. `guidance` is optional.
const REQUIRED_KEYS: [&str; 3] = ["keep", "e2e", SOURCE_KEY];

/// The guidance block the scaffold writes and the upgrade backfill appends.
///
/// The template ends with this text and the backfill appends it verbatim, so
/// the two managed writes cannot drift. It stands alone: it carries its own
/// comments and a trailing newline.
pub const GUIDANCE_SCAFFOLD: &str = "\
# guidance: the project's rebuild guidance served with `givn instructions
# design`, `givn instructions ise`, and `givn instructions steps`. The three
# axes are advisory; `default_rebuild: true` activates the enforced `Rebuild
# decision` gate while `ise` is effective.
#
# scope: \"component\" recommends a single-component rebuild; \"system\"
# recommends a whole-system rebuild.
# access: \"working-tree\" is the only supported access mode.
# outcome: \"adopt\" is the only supported outcome for feature-change guidance.
# fresh_subagent: the default rebuild context. `true` rebuilds in a fresh
# subagent with no prior implementation context; `false` rebuilds in the
# current context. A human request overrides the default in either direction;
# never edit this key to record a one-off request.
# default_rebuild: a project setting, not a per-change skip switch. `false`
# sets no project-wide rebuild expectation; `true` adds the enforced
# `Rebuild decision` check. Never edit it to avoid a decision.
guidance:
  scope: component
  access: working-tree
  outcome: adopt
  fresh_subagent: false
  default_rebuild: false
";

/// A project's Ise configuration: what stays, what may be replaced, and the
/// rebuild guidance.
#[derive(Debug, Clone)]
pub struct IseConfig {
    keep: Vec<String>,
    e2e: Vec<String>,
    source: Vec<String>,
    guidance: IseGuidance,
}

/// Why an Ise configuration was refused. Every message names the offending
/// key, entry, or path, and the file itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IseConfigError {
    UnknownKey {
        key: String,
    },
    RepeatedKey {
        key: String,
    },
    MissingKey {
        key: &'static str,
    },
    OutsideProject {
        path: String,
    },
    InvalidGuidance {
        field: &'static str,
        value: String,
        supported: String,
    },
    Malformed {
        reason: String,
    },
}

impl IseConfigError {
    /// The refusal reason without the file-path prefix, for a caller whose
    /// finding already carries the file as its location.
    pub fn detail(&self) -> String {
        match self {
            IseConfigError::UnknownKey { key } => {
                format!(
                    "unknown key '{key}': the Ise configuration holds only keep, e2e, source, and \
                     guidance"
                )
            }
            IseConfigError::RepeatedKey { key } => {
                format!("'{key}' is declared more than once")
            }
            IseConfigError::MissingKey { key } => format!("missing key '{key}'"),
            IseConfigError::OutsideProject { path } => {
                format!("'{path}' is outside the project")
            }
            IseConfigError::InvalidGuidance {
                field,
                value,
                supported,
            } => {
                format!("'{field}' value '{value}' is not supported; supported values: {supported}")
            }
            IseConfigError::Malformed { reason } => reason.clone(),
        }
    }
}

impl std::fmt::Display for IseConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{ISE_CONFIG_PATH}: {}", self.detail())
    }
}

impl std::error::Error for IseConfigError {}

impl IseConfig {
    /// Read the project's Ise configuration. `Ok(None)` means no configuration
    /// file is present; a present but unreadable file is an error.
    pub fn load(project_root: &Path) -> Result<Option<Self>, IseConfigError> {
        let content = match std::fs::read_to_string(project_root.join(ISE_CONFIG_PATH)) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(IseConfigError::Malformed {
                    reason: error.to_string(),
                });
            }
        };
        Self::from_content(&content).map(Some)
    }

    /// The declared retained entries, in configuration order.
    pub fn keep_entries(&self) -> &[String] {
        &self.keep
    }

    /// The declared End-to-end entries, in configuration order.
    pub fn e2e_entries(&self) -> &[String] {
        &self.e2e
    }

    /// The declared replaceable roots, in configuration order.
    pub fn source_roots(&self) -> &[String] {
        &self.source
    }

    /// The rebuild guidance, resolved from an optional section.
    pub fn guidance(&self) -> IseGuidance {
        self.guidance
    }

    /// Whether the Ise configuration applies to this project. The file is read
    /// only when the `ise` addon is effective.
    pub fn is_effective(manifest: &Manifest) -> bool {
        manifest.addons.ise
    }

    /// Parse an Ise configuration document. The one strict entry point for
    /// bytes: a revision's recorded configuration and a working-tree file share
    /// the key scan, the entry order, the normalizer, and every error variant.
    pub(crate) fn from_content(content: &str) -> Result<Self, IseConfigError> {
        let declared = scan_top_level_keys(content)?;
        for key in REQUIRED_KEYS {
            if !declared.iter().any(|declared_key| declared_key == key) {
                return Err(IseConfigError::MissingKey { key });
            }
        }

        let document: IseConfigDocument =
            serde_yaml_ng::from_str(content).map_err(|error| IseConfigError::Malformed {
                reason: error.to_string(),
            })?;
        let guidance = match document.guidance {
            Some(document) => document.resolve()?,
            None => IseGuidance::default(),
        };
        let mut config = IseConfig {
            keep: document.keep,
            e2e: document.e2e,
            source: document.source,
            guidance,
        };
        config.normalize_paths()?;
        Ok(config)
    }

    /// Store every declared value lexically normalized, so a reader that
    /// matches paths sees one spelling per path.
    fn normalize_paths(&mut self) -> Result<(), IseConfigError> {
        for paths in [&mut self.keep, &mut self.e2e, &mut self.source] {
            normalize_entries(paths)?;
        }
        Ok(())
    }
}

/// The comment and setting the nested backfill inserts into an existing
/// block-style guidance section. The comment names both directions and repeats
/// the wording in `GUIDANCE_SCAFFOLD`.
const DEFAULT_REBUILD_INSERTION: &str = concat!(
    "  # default_rebuild: a project setting, not a per-change skip switch. `false`\n",
    "  # sets no project-wide rebuild expectation; `true` adds the enforced\n",
    "  # `Rebuild decision` check. Never edit it to avoid a decision.\n",
    "  default_rebuild: false",
);

/// Append the default guidance block to an existing Ise configuration, or
/// insert the missing default rebuild setting into its block-style guidance
/// section.
///
/// The absent-`guidance:` path returns `None` when the document cannot take a
/// block append: a top-level flow mapping, a document the key scan refuses, or
/// a missing required key. Otherwise the final newline run is normalized and
/// the block is appended after one blank line.
///
/// A present `guidance:` section is touched only when the document parses, the
/// key line is a block-style `guidance:` with an empty value, and the block
/// omits `default_rebuild`. The comment and `  default_rebuild: false` are
/// inserted after the last recognized guidance key, and every other byte is
/// preserved. A flow-style section, a `null` or empty value, an unparsable
/// document, an already-declared setting, or a block without a locatable key
/// returns `None`.
pub fn backfill_guidance(existing: &str) -> Option<String> {
    let first_meaningful = existing
        .lines()
        .map(str::trim_start)
        .find(|line| !line.is_empty() && !line.starts_with('#'))?;
    if first_meaningful.starts_with('{') {
        return None;
    }
    let declared = scan_top_level_keys(existing).ok()?;
    if REQUIRED_KEYS
        .iter()
        .any(|key| !declared.iter().any(|declared_key| declared_key == key))
    {
        return None;
    }
    if !declared.iter().any(|key| key == "guidance") {
        return Some(format!(
            "{}\n\n{GUIDANCE_SCAFFOLD}",
            existing.trim_end_matches(['\n', '\r'])
        ));
    }

    IseConfig::from_content(existing).ok()?;
    if existing.lines().any(|line| {
        line.starts_with(char::is_whitespace) && line.trim_start().starts_with("default_rebuild:")
    }) {
        return None;
    }
    let (offset, line) = locate_guidance_insertion(existing)?;
    let ending = if line.ends_with("\r\n") {
        "\r\n"
    } else if line.ends_with('\n') {
        "\n"
    } else {
        ""
    };
    let separator = if ending.is_empty() { "\n" } else { ending };
    let mut insertion = String::new();
    if ending.is_empty() {
        insertion.push('\n');
    }
    insertion.push_str(&DEFAULT_REBUILD_INSERTION.replace('\n', separator));
    if !ending.is_empty() {
        insertion.push_str(ending);
    }
    Some(format!(
        "{}{insertion}{}",
        &existing[..offset],
        &existing[offset..]
    ))
}

/// The byte offset after the last recognized guidance key line and that line.
/// The guidance key must sit at column zero with an empty value; scanning stops
/// at the next column-zero line.
fn locate_guidance_insertion(content: &str) -> Option<(usize, &str)> {
    let mut offset = 0usize;
    let mut in_guidance = false;
    let mut insertion = None;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if !in_guidance {
            if let Some(value) = line.strip_prefix("guidance:") {
                if !value.trim().is_empty() {
                    return None;
                }
                in_guidance = true;
            }
        } else if line.starts_with(char::is_whitespace) {
            if ["scope:", "access:", "outcome:", "fresh_subagent:"]
                .iter()
                .any(|key| trimmed.starts_with(key))
            {
                insertion = Some((offset + line.len(), line));
            }
        } else if !trimmed.is_empty() {
            break;
        }
        offset += line.len();
    }
    insertion
}

/// The rebuild guidance: the recommended scope and access mode, the
/// outcome a feature change adopts, whether a rebuild runs in a fresh
/// subagent, and whether a new change rebuilds by default. Every field
/// defaults; the section is optional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IseGuidance {
    scope: IseGuidanceScope,
    access: IseGuidanceAccess,
    outcome: IseGuidanceOutcome,
    fresh_subagent: bool,
    default_rebuild: bool,
}

impl Default for IseGuidance {
    fn default() -> Self {
        Self {
            scope: IseGuidanceScope::Component,
            access: IseGuidanceAccess::WorkingTree,
            outcome: IseGuidanceOutcome::Adopt,
            fresh_subagent: false,
            default_rebuild: false,
        }
    }
}

impl IseGuidance {
    /// The recommended rebuild scope.
    pub fn scope(self) -> IseGuidanceScope {
        self.scope
    }

    /// The supported rebuild access mode.
    pub fn access(self) -> IseGuidanceAccess {
        self.access
    }

    /// The outcome a feature change adopts.
    pub fn outcome(self) -> IseGuidanceOutcome {
        self.outcome
    }

    /// Whether the rebuild should run in a fresh subagent.
    pub fn fresh_subagent(self) -> bool {
        self.fresh_subagent
    }

    /// Whether a new change is expected to rebuild by default.
    pub fn default_rebuild(self) -> bool {
        self.default_rebuild
    }
}

/// How much of the system a rebuild covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IseGuidanceScope {
    #[default]
    Component,
    System,
}

impl IseGuidanceScope {
    /// The configured spelling of the scope.
    pub fn as_str(self) -> &'static str {
        match self {
            IseGuidanceScope::Component => "component",
            IseGuidanceScope::System => "system",
        }
    }
}

/// How a rebuild reads the working tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IseGuidanceAccess {
    #[default]
    WorkingTree,
}

impl IseGuidanceAccess {
    /// The configured spelling of the access mode.
    pub fn as_str(self) -> &'static str {
        match self {
            IseGuidanceAccess::WorkingTree => "working-tree",
        }
    }
}

/// What a feature change does with the rebuilt component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IseGuidanceOutcome {
    #[default]
    Adopt,
}

impl IseGuidanceOutcome {
    /// The configured spelling of the outcome.
    pub fn as_str(self) -> &'static str {
        match self {
            IseGuidanceOutcome::Adopt => "adopt",
        }
    }
}

/// The deserialization shape: three required string lists, an optional
/// guidance section, nothing else.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IseConfigDocument {
    keep: Vec<String>,
    e2e: Vec<String>,
    source: Vec<String>,
    #[serde(default)]
    guidance: Option<IseGuidanceDocument>,
}

/// The guidance section before resolution. Each field is read as a raw value so
/// the resolver can name the field, the offending value, and the supported
/// values in one refusal.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IseGuidanceDocument {
    #[serde(default)]
    scope: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    access: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    outcome: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    fresh_subagent: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    default_rebuild: Option<serde_yaml_ng::Value>,
}

impl IseGuidanceDocument {
    /// Resolve the section to the guidance value. An absent field keeps the
    /// default; a value outside the supported set is refused by name.
    fn resolve(self) -> Result<IseGuidance, IseConfigError> {
        let defaults = IseGuidance::default();
        Ok(IseGuidance {
            scope: match self.scope {
                None => defaults.scope,
                Some(serde_yaml_ng::Value::String(value)) if value == "component" => {
                    IseGuidanceScope::Component
                }
                Some(serde_yaml_ng::Value::String(value)) if value == "system" => {
                    IseGuidanceScope::System
                }
                Some(value) => {
                    return Err(invalid_guidance(
                        "guidance.scope",
                        &value,
                        "component, system",
                    ));
                }
            },
            access: match self.access {
                None => defaults.access,
                Some(serde_yaml_ng::Value::String(value)) if value == "working-tree" => {
                    IseGuidanceAccess::WorkingTree
                }
                Some(value) => {
                    return Err(invalid_guidance("guidance.access", &value, "working-tree"));
                }
            },
            outcome: match self.outcome {
                None => defaults.outcome,
                Some(serde_yaml_ng::Value::String(value)) if value == "adopt" => {
                    IseGuidanceOutcome::Adopt
                }
                Some(value) => {
                    return Err(invalid_guidance("guidance.outcome", &value, "adopt"));
                }
            },
            fresh_subagent: match self.fresh_subagent {
                None => defaults.fresh_subagent,
                Some(serde_yaml_ng::Value::Bool(value)) => value,
                Some(value) => {
                    return Err(invalid_guidance(
                        "guidance.fresh_subagent",
                        &value,
                        "true, false",
                    ));
                }
            },
            default_rebuild: match self.default_rebuild {
                None => defaults.default_rebuild,
                Some(serde_yaml_ng::Value::Bool(value)) => value,
                Some(value) => {
                    return Err(invalid_guidance(
                        "guidance.default_rebuild",
                        &value,
                        "true, false",
                    ));
                }
            },
        })
    }
}

/// The refusal for one unsupported guidance value, naming the field path, the
/// value as a scalar, and the accepted values.
fn invalid_guidance(
    field: &'static str,
    value: &serde_yaml_ng::Value,
    supported: &str,
) -> IseConfigError {
    IseConfigError::InvalidGuidance {
        field,
        value: render_guidance_value(value),
        supported: supported.to_string(),
    }
}

/// A scalar rendering of a refused guidance value. Structure has no spelling,
/// so sequences and mappings are named by their shape.
fn render_guidance_value(value: &serde_yaml_ng::Value) -> String {
    match value {
        serde_yaml_ng::Value::Null => "null".to_string(),
        serde_yaml_ng::Value::Bool(value) => value.to_string(),
        serde_yaml_ng::Value::Number(value) => value.to_string(),
        serde_yaml_ng::Value::String(value) => value.clone(),
        serde_yaml_ng::Value::Sequence(_) => "<sequence>".to_string(),
        serde_yaml_ng::Value::Mapping(_) => "<mapping>".to_string(),
        serde_yaml_ng::Value::Tagged(tagged) => tagged.tag.to_string(),
    }
}

/// The top-level keys of the configuration, refusing an unknown or repeated
/// one. Block keys may carry trailing spaces before the colon, but only at
/// column zero; a top-level flow mapping (`{keep: [], e2e: [], source: []}`) is
/// read the same way, including comments and quoted braces across lines.
fn scan_top_level_keys(content: &str) -> Result<Vec<String>, IseConfigError> {
    let mut keys: Vec<String> = Vec::new();
    let mut flow = String::new();
    let mut in_flow = false;
    let mut brace_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for line in content.lines() {
        let trimmed = line.trim_start();
        if !in_flow {
            if !trimmed.starts_with('{') {
                if line.starts_with(char::is_whitespace) {
                    continue;
                }
                let Some((candidate, _)) = line.split_once(':') else {
                    continue;
                };
                let candidate = unquote_key(candidate.trim());
                if !is_key(candidate) {
                    continue;
                }
                push_key(&mut keys, candidate)?;
                continue;
            }
            in_flow = true;
            brace_depth = 0;
            bracket_depth = 0;
            quote = None;
            escaped = false;
        }

        let mut cleaned = String::new();
        let mut comment = false;
        let mut previous_whitespace = true;
        for character in line.chars() {
            if comment {
                break;
            }
            if let Some(active) = quote {
                cleaned.push(character);
                if escaped {
                    escaped = false;
                } else if character == '\\' {
                    escaped = true;
                } else if character == active {
                    quote = None;
                }
                previous_whitespace = false;
                continue;
            }
            match character {
                '"' | '\'' => {
                    quote = Some(character);
                    cleaned.push(character);
                    previous_whitespace = false;
                }
                '#' if previous_whitespace => comment = true,
                '{' => {
                    brace_depth += 1;
                    cleaned.push(character);
                    previous_whitespace = false;
                }
                '}' => {
                    brace_depth = brace_depth.saturating_sub(1);
                    cleaned.push(character);
                    previous_whitespace = false;
                }
                '[' => {
                    bracket_depth += 1;
                    cleaned.push(character);
                    previous_whitespace = false;
                }
                ']' => {
                    bracket_depth = bracket_depth.saturating_sub(1);
                    cleaned.push(character);
                    previous_whitespace = false;
                }
                _ => {
                    cleaned.push(character);
                    previous_whitespace = character.is_whitespace();
                }
            }
        }
        flow.push_str(&cleaned);
        flow.push('\n');
        if brace_depth == 0 && bracket_depth == 0 {
            in_flow = false;
        }
    }
    for candidate in flow_keys(&flow) {
        push_key(&mut keys, candidate)?;
    }
    Ok(keys)
}

fn push_key(keys: &mut Vec<String>, candidate: &str) -> Result<(), IseConfigError> {
    if !KEYS.contains(&candidate) {
        return Err(IseConfigError::UnknownKey {
            key: candidate.to_string(),
        });
    }
    if keys.iter().any(|key| key == candidate) {
        return Err(IseConfigError::RepeatedKey {
            key: candidate.to_string(),
        });
    }
    keys.push(candidate.to_string());
    Ok(())
}

/// The keys of a top-level flow mapping. Only outline commas and colons at the
/// outer brace level are structural; brackets and quoted values are skipped.
fn flow_keys(text: &str) -> Vec<&str> {
    let mut keys = Vec::new();
    let mut brace_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut expecting = false;
    let mut start: Option<usize> = None;
    for (index, character) in text.char_indices() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == active {
                quote = None;
            }
            continue;
        }
        match character {
            '"' | '\'' => {
                if expecting && start.is_none() {
                    start = Some(index);
                }
                quote = Some(character);
            }
            '{' => {
                brace_depth += 1;
                if brace_depth == 1 {
                    expecting = true;
                }
            }
            '}' => {
                brace_depth = brace_depth.saturating_sub(1);
                expecting = false;
            }
            '[' => bracket_depth += 1,
            ']' => bracket_depth = bracket_depth.saturating_sub(1),
            ',' if brace_depth == 1 && bracket_depth == 0 => {
                expecting = true;
                start = None;
            }
            ':' if brace_depth == 1 && bracket_depth == 0 && expecting => {
                if let Some(begin) = start.take() {
                    let key = unquote_key(text[begin..index].trim());
                    if !key.is_empty() {
                        keys.push(key);
                    }
                }
                expecting = false;
            }
            _ if brace_depth == 1
                && bracket_depth == 0
                && expecting
                && start.is_none()
                && !character.is_whitespace() =>
            {
                start = Some(index);
            }
            _ => {}
        }
    }
    keys
}

/// Strip one matching pair of quotes around a mapping key, if present.
fn unquote_key(candidate: &str) -> &str {
    if let Some(inner) = candidate
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    {
        inner
    } else if let Some(inner) = candidate
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
    {
        inner
    } else {
        candidate
    }
}

/// Whether a line prefix is a top-level key: an identifier at column zero.
fn is_key(candidate: &str) -> bool {
    let mut characters = candidate.chars();
    match characters.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    characters.all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
}

fn normalize_entries(paths: &mut [String]) -> Result<(), IseConfigError> {
    for path in paths.iter_mut() {
        match normalize_project_path(path) {
            Some(normalized) => *path = normalized,
            None => {
                return Err(IseConfigError::OutsideProject { path: path.clone() });
            }
        }
    }
    Ok(())
}

/// Resolve a command-line path argument to a project-relative forward-slash
/// path. Backslashes are separators, and an absolute path must lie inside
/// `project_root`. Empty, escaping, and non-UTF-8 values are refused.
pub(crate) fn normalize_argument_path(project_root: &Path, raw: &str) -> Option<String> {
    let unified = raw.replace('\\', "/");
    let path = Path::new(&unified);
    let relative = if path.is_absolute() {
        path.strip_prefix(project_root).ok()?
    } else {
        path
    };
    normalize_project_path(relative.to_str()?)
}

/// Resolve a declared value to a project-relative path: `.` and repeated
/// separators disappear, an inner `..` cancels the segment before it, and a
/// value that is empty, absolute (POSIX or Windows drive), or escapes the
/// project root is refused.
pub(crate) fn normalize_project_path(value: &str) -> Option<String> {
    if value.is_empty() || value.starts_with('/') || has_windows_prefix(value) {
        return None;
    }
    let mut segments: Vec<&str> = Vec::new();
    for component in Path::new(value).components() {
        match component {
            Component::Normal(segment) => segments.push(segment.to_str()?),
            Component::ParentDir => {
                segments.pop()?;
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(segments.join("/"))
}

fn has_windows_prefix(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(entries: &[(&str, &str)]) -> String {
        entries
            .iter()
            .map(|(key, value)| format!("{key}: {value}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn valid() -> Vec<(&'static str, &'static str)> {
        vec![
            ("keep", r#"["givn/specs/**", "docs/glossary.md"]"#),
            ("e2e", r#"["tests/e2e"]"#),
            ("source", r#"["src/**"]"#),
        ]
    }

    #[test]
    fn every_key_is_required() {
        for index in 0..3 {
            let mut entries = valid();
            let (key, _) = entries.remove(index);
            let error =
                IseConfig::from_content(&config(&entries)).expect_err("a missing key is refused");
            assert_eq!(error, IseConfigError::MissingKey { key });
        }
    }

    #[test]
    fn a_value_that_escapes_the_project_is_refused_by_name() {
        for escape in ["../other/crates/**", "/opt/specs/**", "C:/specs/**", ""] {
            let mut lines: Vec<String> = valid()
                .iter()
                .map(|(key, value)| format!("{key}: {value}"))
                .collect();
            lines[2] = format!("source: [\"{escape}\"]");
            let error = IseConfig::from_content(&lines.join("\n"))
                .expect_err("an outside-project value is refused");
            match error {
                IseConfigError::OutsideProject { path } => assert_eq!(path, escape),
                other => panic!("{escape} produced {other}"),
            }
        }
    }

    #[test]
    fn an_argument_path_accepts_inside_absolute_and_backslash_forms() {
        assert_eq!(
            normalize_argument_path(Path::new("/project"), "/project/src\\parser/one.py")
                .as_deref(),
            Some("src/parser/one.py")
        );
        assert_eq!(
            normalize_argument_path(Path::new("/project"), "./src//one.py").as_deref(),
            Some("src/one.py")
        );
        assert_eq!(
            normalize_argument_path(Path::new("/project"), "/outside/src"),
            None
        );
        assert_eq!(
            normalize_argument_path(Path::new("/project"), "../outside"),
            None
        );
    }

    #[test]
    fn a_declared_path_is_normalized_lexically() {
        assert_eq!(
            normalize_project_path("docs/../docs/glossary.md").as_deref(),
            Some("docs/glossary.md")
        );
        assert_eq!(
            normalize_project_path("./src/lib.rs").as_deref(),
            Some("src/lib.rs")
        );
        assert_eq!(
            normalize_project_path("src//lib.rs").as_deref(),
            Some("src/lib.rs")
        );
        assert_eq!(normalize_project_path("src/../../outside"), None);
    }

    #[test]
    fn the_key_scan_handles_bindestrich_spaced_and_flow_keys() {
        assert_eq!(
            scan_top_level_keys("keep : []\ne2e: []\nsource: []\n").unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
        assert_eq!(
            scan_top_level_keys("{keep: [], e2e: [], source: []}").unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
        let config =
            IseConfig::from_content("{keep: [\"docs/**\"], e2e: [], source: [\"src/**\"]}")
                .expect("a flow mapping parses");
        assert_eq!(config.keep_entries(), vec!["docs/**".to_string()]);

        assert_eq!(
            scan_top_level_keys("  {keep: [], e2e: [], source: []}").unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
        let config =
            IseConfig::from_content("  {keep: [\"docs/**\"], e2e: [], source: [\"src/**\"]}")
                .expect("an indented flow mapping parses");
        assert_eq!(config.keep_entries(), vec!["docs/**".to_string()]);

        assert_eq!(
            scan_top_level_keys("\"keep\": []\n'e2e': []\nsource: []\n").unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
        assert_eq!(
            scan_top_level_keys("{\"keep\": [], 'e2e': [], \"source\": []}").unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
        let error = IseConfig::from_content("\"keep-paths\": []\ne2e: []\nsource: []\n")
            .expect_err("a quoted unknown key is refused");
        assert_eq!(
            error,
            IseConfigError::UnknownKey {
                key: "keep-paths".to_string()
            }
        );

        let error = IseConfig::from_content("keep-paths: []\ne2e: []\nsource: []\n")
            .expect_err("an unknown hyphenated key is refused");
        assert_eq!(
            error,
            IseConfigError::UnknownKey {
                key: "keep-paths".to_string()
            }
        );
    }

    #[test]
    fn a_quoted_brace_does_not_close_a_multiline_flow_mapping() {
        assert_eq!(
            scan_top_level_keys(
                "{\n  keep: [\"docs/}/**\"],\n  e2e: [],\n  source: [\"src/**\"],\n}"
            )
            .unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
    }

    #[test]
    fn comments_inside_a_multiline_flow_mapping_are_skipped() {
        assert_eq!(
            scan_top_level_keys(
                "{\n  keep: [],\n  # e2e: [],\n  e2e: [],\n  # source: [],\n  source: [],\n}"
            )
            .unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
    }

    #[test]
    fn indented_block_lookalikes_are_not_top_level_keys() {
        assert_eq!(
            scan_top_level_keys("keep: |\n  keep: []\n  unknown: value\ne2e: []\nsource: []\n")
                .unwrap(),
            vec!["keep".to_string(), "e2e".to_string(), "source".to_string()]
        );
    }

    #[test]
    fn the_loader_stores_the_normalized_path() {
        let mut entries = valid();
        entries[0] = ("keep", r#"["docs/../docs/glossary.md"]"#);
        let config = IseConfig::from_content(&config(&entries))
            .expect("an inner parent segment stays inside");
        assert_eq!(config.keep_entries(), vec!["docs/glossary.md".to_string()]);
    }

    #[test]
    fn the_refusal_message_names_the_file_and_the_offending_element() {
        let error = IseConfigError::MissingKey { key: "keep" };
        assert_eq!(error.to_string(), "givn/ise.yaml: missing key 'keep'");
        assert_eq!(error.detail(), "missing key 'keep'");
    }

    #[test]
    fn the_retired_key_is_refused_and_names_the_new_keys() {
        let mut entries = valid();
        entries[0] = ("behavior", r#"["givn/specs/**"]"#);
        let error = IseConfig::from_content(&config(&entries))
            .expect_err("the retired behavior key is refused");
        let detail = error.detail();
        assert!(detail.contains("behavior"), "{detail}");
        assert!(detail.contains("keep"), "{detail}");
        assert!(detail.contains("e2e"), "{detail}");
    }

    #[test]
    fn an_empty_configuration_parses_but_declares_nothing() {
        let config = IseConfig::from_content("keep: []\ne2e: []\nsource: []\n").unwrap();
        assert!(config.keep_entries().is_empty());
        assert!(config.e2e_entries().is_empty());
        assert!(config.source_roots().is_empty());
    }

    fn valid_config() -> String {
        config(&valid())
    }

    #[test]
    fn an_absent_configuration_is_none() {
        let root = tempfile::TempDir::new().unwrap();
        assert!(IseConfig::load(root.path()).unwrap().is_none());
    }

    #[test]
    fn the_loader_reads_the_working_tree_configuration() {
        let root = tempfile::TempDir::new().unwrap();
        let givn = root.path().join("givn");
        std::fs::create_dir(&givn).unwrap();
        std::fs::write(givn.join("ise.yaml"), valid_config()).unwrap();
        let config = IseConfig::load(root.path())
            .expect("the configuration loads")
            .expect("the configuration exists");
        assert_eq!(config.keep_entries().len(), 2);
    }

    fn guidance_config(guidance: &str) -> String {
        format!("{}\nguidance:\n{guidance}\n", valid_config())
    }

    #[test]
    fn the_scaffold_ends_with_the_guidance_block() {
        let template = crate::config::embedded::Assets::get_str("ise.yaml.tmpl")
            .expect("the Ise configuration template is embedded");
        assert!(
            template.ends_with(GUIDANCE_SCAFFOLD),
            "assets/ise.yaml.tmpl does not end with GUIDANCE_SCAFFOLD"
        );
        assert!(
            GUIDANCE_SCAFFOLD
                .lines()
                .any(|line| line == "  default_rebuild: false"),
            "GUIDANCE_SCAFFOLD does not name the default rebuild setting"
        );
    }

    #[test]
    fn an_absent_guidance_section_resolves_to_the_defaults() {
        let config = IseConfig::from_content(&valid_config()).expect("the configuration loads");
        assert_eq!(config.guidance(), IseGuidance::default());
        assert_eq!(config.guidance().scope().as_str(), "component");
        assert_eq!(config.guidance().access().as_str(), "working-tree");
        assert_eq!(config.guidance().outcome().as_str(), "adopt");
        assert!(!config.guidance().fresh_subagent());
        assert!(!config.guidance().default_rebuild());
    }

    #[test]
    fn a_guidance_section_resolves_every_configured_value() {
        let config = IseConfig::from_content(&guidance_config(
            "  scope: system\n  access: working-tree\n  outcome: adopt\n  fresh_subagent: true\n  default_rebuild: true",
        ))
        .expect("the configuration loads");
        assert_eq!(config.guidance().scope(), IseGuidanceScope::System);
        assert_eq!(config.guidance().access(), IseGuidanceAccess::WorkingTree);
        assert_eq!(config.guidance().outcome(), IseGuidanceOutcome::Adopt);
        assert!(config.guidance().fresh_subagent());
        assert!(config.guidance().default_rebuild());
    }

    #[test]
    fn an_absent_default_rebuild_resolves_to_false() {
        let config = IseConfig::from_content(&guidance_config("  scope: system"))
            .expect("the configuration loads");
        assert!(!config.guidance().default_rebuild());
    }

    #[test]
    fn a_true_default_rebuild_resolves_to_true() {
        let config = IseConfig::from_content(&guidance_config("  default_rebuild: true"))
            .expect("the configuration loads");
        assert!(config.guidance().default_rebuild());
    }

    #[test]
    fn a_non_boolean_default_rebuild_is_refused_by_name() {
        let error = IseConfig::from_content(&guidance_config(r#"  default_rebuild: "yes""#))
            .expect_err("a non-boolean default rebuild is refused");
        assert_eq!(
            error,
            IseConfigError::InvalidGuidance {
                field: "guidance.default_rebuild",
                value: "yes".to_string(),
                supported: "true, false".to_string(),
            }
        );
        assert_eq!(
            error.detail(),
            "'guidance.default_rebuild' value 'yes' is not supported; supported values: true, false"
        );
    }

    #[test]
    fn unsupported_guidance_values_are_refused_by_field_and_value() {
        for (guidance, field, value, supported) in [
            (
                "  scope: module",
                "guidance.scope",
                "module",
                "component, system",
            ),
            (
                "  access: clean-room",
                "guidance.access",
                "clean-room",
                "working-tree",
            ),
            ("  outcome: discard", "guidance.outcome", "discard", "adopt"),
            (
                "  fresh_subagent: \"yes\"",
                "guidance.fresh_subagent",
                "yes",
                "true, false",
            ),
        ] {
            let error = IseConfig::from_content(&guidance_config(guidance))
                .expect_err("an unsupported guidance value is refused");
            assert_eq!(
                error,
                IseConfigError::InvalidGuidance {
                    field,
                    value: value.to_string(),
                    supported: supported.to_string(),
                }
            );
            assert_eq!(
                error.detail(),
                format!(
                    "'{field}' value '{value}' is not supported; supported values: {supported}"
                )
            );
        }
    }

    #[test]
    fn a_structured_guidance_value_is_refused_by_shape() {
        let error = IseConfig::from_content(&guidance_config("  access: [clean-room]"))
            .expect_err("a sequence is refused");
        assert_eq!(
            error.detail(),
            "'guidance.access' value '<sequence>' is not supported; supported values: working-tree"
        );

        let error = IseConfig::from_content(&guidance_config("  outcome: {mode: discard}"))
            .expect_err("a mapping is refused");
        assert_eq!(
            error.detail(),
            "'guidance.outcome' value '<mapping>' is not supported; supported values: adopt"
        );
    }

    #[test]
    fn a_second_backfill_is_none() {
        let backfilled =
            backfill_guidance(&valid_config()).expect("the default block is appended once");
        assert!(backfilled.ends_with(GUIDANCE_SCAFFOLD));
        assert_eq!(backfill_guidance(&backfilled), None);
    }

    #[test]
    fn the_backfill_preserves_every_other_byte() {
        let existing = "# project comment\nkeep: [\"docs/**\"]\ne2e: []\nsource: [\"src/**\"]\n\n";
        let backfilled = backfill_guidance(existing).expect("the default block is appended");
        assert_eq!(
            backfilled,
            format!(
                "# project comment\nkeep: [\"docs/**\"]\ne2e: []\nsource: [\"src/**\"]\n\n{GUIDANCE_SCAFFOLD}"
            )
        );
    }

    #[test]
    fn a_flow_mapping_is_not_backfilled() {
        for content in [
            "{keep: [], e2e: [], source: []}",
            "# project comment\n{keep: [], e2e: [], source: []}",
            "  {keep: [], e2e: [], source: []}",
        ] {
            assert_eq!(backfill_guidance(content), None, "{content}");
        }
    }

    #[test]
    fn a_guidance_block_without_default_rebuild_is_backfilled() {
        let existing = guidance_config(
            "  scope: system\n  access: working-tree\n  outcome: adopt\n  fresh_subagent: true",
        );
        let backfilled = backfill_guidance(&existing).expect("the nested setting is inserted");
        let expected = existing.replace(
            "  fresh_subagent: true\n",
            &format!("  fresh_subagent: true\n{DEFAULT_REBUILD_INSERTION}\n"),
        );
        assert_eq!(
            backfilled, expected,
            "the nested insertion did not preserve the surrounding bytes"
        );
    }

    #[test]
    fn the_nested_backfill_inserts_after_the_last_recognized_guidance_key() {
        let existing = "# project comment\nkeep: []\ne2e: []\nsource: []\nguidance:\n  access: working-tree\n\n  # scope: system is only a comment\n  scope: component\n  outcome: adopt\n  fresh_subagent: false\n";
        let backfilled = backfill_guidance(existing).expect("the nested setting is inserted");
        assert!(
            backfilled.contains(
                "  fresh_subagent: false\n  # default_rebuild: a project setting, not a per-change skip switch."
            ),
            "the insertion did not follow the last recognized guidance key:\n{backfilled}"
        );
        assert!(
            !backfilled.contains("  scope: component\n  # default_rebuild:"),
            "the insertion followed an earlier guidance key:\n{backfilled}"
        );
    }

    #[test]
    fn the_nested_backfill_preserves_every_other_byte() {
        let existing = "# header\nkeep: [\"docs/**\"]\ne2e: []\nsource: [\"src/**\"]\n# guidance follows\nguidance:\n  scope: component\n\n  # the access mode stays\n  access: working-tree\n# footer comment\n";
        let expected = existing.replace(
            "  access: working-tree\n",
            &format!("  access: working-tree\n{DEFAULT_REBUILD_INSERTION}\n"),
        );
        assert_eq!(
            backfill_guidance(existing).expect("the nested setting is inserted"),
            expected,
            "the nested insertion changed bytes outside the inserted block"
        );
    }

    #[test]
    fn a_second_nested_backfill_is_none() {
        let existing = guidance_config("  scope: system");
        let backfilled = backfill_guidance(&existing).expect("the nested setting is inserted once");
        assert_eq!(backfill_guidance(&backfilled), None);
    }

    #[test]
    fn a_flow_style_guidance_section_is_not_backfilled() {
        let existing = format!("{}\nguidance: {{scope: system}}\n", valid_config());
        assert_eq!(backfill_guidance(&existing), None);
    }

    #[test]
    fn a_null_guidance_section_is_not_backfilled() {
        let existing = format!("{}\nguidance: null\n", valid_config());
        assert_eq!(backfill_guidance(&existing), None);
    }

    #[test]
    fn an_empty_guidance_section_is_not_backfilled() {
        for suffix in ["guidance:\n", "guidance:\n  # no keys yet\n"] {
            let existing = format!("{}\n{suffix}", valid_config());
            assert_eq!(backfill_guidance(&existing), None, "{suffix}");
        }
    }

    #[test]
    fn an_unparsable_guidance_section_is_not_backfilled() {
        assert_eq!(backfill_guidance(&guidance_config("  scope: module")), None);
    }

    #[test]
    fn the_nested_backfill_comment_matches_the_scaffold() {
        for line in DEFAULT_REBUILD_INSERTION
            .lines()
            .filter(|line| line.trim_start().starts_with('#'))
        {
            assert!(
                GUIDANCE_SCAFFOLD.contains(line.trim_start()),
                "the nested insertion comment drifted from GUIDANCE_SCAFFOLD: {line}"
            );
        }
    }

    #[test]
    fn a_document_missing_a_required_key_is_not_backfilled() {
        assert_eq!(backfill_guidance("keep: []\ne2e: []\n"), None);
    }

    #[test]
    fn a_document_the_key_scan_refuses_is_not_backfilled() {
        assert_eq!(
            backfill_guidance("keep: []\ne2e: []\nsource: []\nbehavior: []\n"),
            None
        );
    }

    #[test]
    fn an_unknown_guidance_key_is_refused_by_name() {
        let error =
            IseConfig::from_content(&guidance_config("  scope: component\n  mode: explicit"))
                .expect_err("an unknown guidance key is refused");
        assert!(
            matches!(&error, IseConfigError::Malformed { .. }),
            "{error:?}"
        );
        assert!(error.detail().contains("mode"), "{}", error.detail());
    }
}
