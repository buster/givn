//! Canonical screen-reference paths and their change evidence paths.

use std::fmt;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

/// Project-relative prefix for canonical screen references.
pub const CANONICAL_SCREEN_PREFIX: &str = "docs/design/screens/";

/// The pattern named in every malformed reference refusal.
pub const CANONICAL_PATTERN_HINT: &str =
    "docs/design/screens/<screen>/<screen-capture-size>--<state>.<ext>";

/// The image extension of a canonical screen reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReferenceExtension {
    Png,
    Svg,
}

impl ReferenceExtension {
    /// Whether this extension is expected for a `web` or `tui` interface.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Svg => "svg",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "png" => Some(Self::Png),
            "svg" => Some(Self::Svg),
            _ => None,
        }
    }
}

/// A parsed `<width>x<height>` screen capture size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScreenCaptureSize {
    pub width: u32,
    pub height: u32,
}

impl ScreenCaptureSize {
    /// Parse a positive `<width>x<height>` size.
    pub fn parse(text: &str) -> Option<Self> {
        let (width, height) = text.split_once('x')?;
        Some(Self {
            width: parse_positive_component(width)?,
            height: parse_positive_component(height)?,
        })
    }
}

impl fmt::Display for ScreenCaptureSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}x{}", self.width, self.height)
    }
}

fn parse_positive_component(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if text.len() > 1 && text.starts_with('0') {
        return None;
    }
    let value: u32 = text.parse().ok()?;
    (value > 0).then_some(value)
}

/// Whether `value` is a non-empty lowercase kebab-case identifier.
pub fn is_kebab_case(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// A canonical `<screen>/<screen-capture-size>--<state>.<ext>` reference.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CanonicalReference {
    pub screen: String,
    pub size: ScreenCaptureSize,
    pub state: String,
    pub extension: ReferenceExtension,
}

impl CanonicalReference {
    /// Parse a project-relative canonical reference path.
    pub fn parse_project_relative(path: &str) -> Result<Self> {
        let Some(relative) = path.strip_prefix(CANONICAL_SCREEN_PREFIX) else {
            bail!("screen reference '{path}' does not match {CANONICAL_PATTERN_HINT}");
        };
        Self::parse_relative(relative)
    }

    /// Parse a reference target relative to `docs/design/screens/`.
    pub fn parse_relative(relative: &str) -> Result<Self> {
        let mut parts = relative.split('/');
        let Some(screen) = parts.next() else {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        };
        let Some(filename) = parts.next() else {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        };
        if parts.next().is_some() || !is_kebab_case(screen) {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        }
        let Some((stem, extension_text)) = filename.rsplit_once('.') else {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        };
        let Some(extension) = ReferenceExtension::parse(extension_text) else {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        };
        let Some((size_text, state)) = stem.split_once("--") else {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        };
        let Some(size) = ScreenCaptureSize::parse(size_text) else {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        };
        if !is_kebab_case(state) {
            bail!("screen reference '{relative}' does not match {CANONICAL_PATTERN_HINT}");
        }
        Ok(Self {
            screen: screen.to_string(),
            size,
            state: state.to_string(),
            extension,
        })
    }

    /// The `<width>x<height>--<state>.<ext>` filename.
    pub fn filename(&self) -> String {
        format!("{}--{}.{}", self.size, self.state, self.extension.as_str())
    }

    /// The `<screen>/<filename>` path relative to `docs/design/screens/`.
    pub fn relative(&self) -> String {
        format!("{}/{}", self.screen, self.filename())
    }

    /// The project-relative canonical path.
    pub fn project_relative(&self) -> String {
        format!("{CANONICAL_SCREEN_PREFIX}{}", self.relative())
    }

    /// The change evidence path relative to the change directory.
    pub fn evidence_relative(&self) -> String {
        format!("evidence/visual/screens/{}", self.relative())
    }

    /// The project-relative canonical path.
    pub fn project_path(&self, project_root: &Path) -> PathBuf {
        project_root.join(self.project_relative())
    }

    /// The change evidence path.
    pub fn evidence_path(&self, change_dir: &Path) -> PathBuf {
        change_dir.join(self.evidence_relative())
    }
}

/// Every valid canonical reference file under `docs/design/screens/`.
pub fn canonical_references(project_root: &Path) -> Vec<CanonicalReference> {
    let screens = project_root.join("docs/design/screens");
    let mut references = Vec::new();
    collect_references(&screens, &screens, &mut references);
    references.sort_by_key(CanonicalReference::project_relative);
    references
}

fn collect_references(root: &Path, directory: &Path, references: &mut Vec<CanonicalReference>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_references(root, &path, references);
        } else if path.is_file()
            && let Ok(relative) = path.strip_prefix(root)
        {
            let relative = relative.to_string_lossy().replace('\\', "/");
            if let Ok(reference) = CanonicalReference::parse_relative(&relative) {
                references.push(reference);
            }
        }
    }
}

/// The files under the change's `evidence/visual/screens/` directory, relative
/// to that directory, sorted deterministically.
pub fn evidence_relative_files(change_dir: &Path) -> Vec<String> {
    let root = change_dir.join("evidence/visual/screens");
    let mut files = Vec::new();
    collect_files(&root, &root, &mut files);
    files.sort();
    files
}

fn collect_files(root: &Path, directory: &Path, files: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_files(root, &path, files);
        } else if path.is_file()
            && let Ok(relative) = path.strip_prefix(root)
        {
            files.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// The project-relative path of a screen description.
pub fn screen_description_path(screen: &str) -> String {
    format!("{CANONICAL_SCREEN_PREFIX}{screen}.md")
}

/// Deterministic scenario-title slug: lowercase ASCII; every run of
/// non-alphanumeric characters becomes one `-`; leading/trailing `-` removed.
/// "Consumer opens the dashboard" -> "consumer-opens-the-dashboard".
pub fn scenario_slug(title: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;
    for character in title.chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(character);
        } else {
            pending_dash = true;
        }
    }
    slug
}
