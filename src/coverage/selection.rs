//! Scenario selection: path, tag expression, title, and knowledge selectors.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::config::manifest::Manifest;
use crate::coverage::knowledge::{KnowledgeTrace, resolve as resolve_knowledge};
use crate::coverage::tag_expr::TagExpression;

/// The test level required by the selected scenarios.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CoverageLevel {
    #[serde(rename = "non-e2e")]
    NonE2e,
    #[serde(rename = "e2e")]
    E2e,
    #[serde(rename = "both")]
    Both,
}

impl CoverageLevel {
    fn from_matched(has_non_e2e: bool, has_e2e: bool) -> Self {
        match (has_non_e2e, has_e2e) {
            (true, false) => Self::NonE2e,
            (false, true) => Self::E2e,
            _ => Self::Both,
        }
    }
}

impl fmt::Display for CoverageLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::NonE2e => "non-e2e",
            Self::E2e => "e2e",
            Self::Both => "both",
        };
        formatter.write_str(label)
    }
}

/// One scenario matched by the selector input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SelectedScenario {
    pub feature: String,
    pub title: String,
    pub level: CoverageLevel,
}

/// The matched scenarios, their combined coverage level, and the knowledge
/// trace when a knowledge selector was used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioSelection {
    pub level: CoverageLevel,
    pub scenarios: Vec<SelectedScenario>,
    pub knowledge: Option<KnowledgeTrace>,
}

/// Selector input kept separate from the command-line adapter.
#[derive(Debug, Clone, Default)]
pub struct CoverageSelector {
    pub paths: Vec<String>,
    pub tags: Option<String>,
    pub titles: Vec<String>,
    pub knowledge: Vec<String>,
}

impl CoverageSelector {
    /// At least one of `PATH...`, `--tags`, `--title`, or `--knowledge` is
    /// required.
    pub fn validate(&self) -> Result<()> {
        if self.paths.is_empty()
            && self.tags.is_none()
            && self.titles.is_empty()
            && self.knowledge.is_empty()
        {
            bail!(
                "missing selector: provide at least one of PATH... (a .feature file or \
                 directory), --tags <EXPR>, --title <TEXT>, or --knowledge <ID>"
            );
        }
        Ok(())
    }

    fn describe(&self, knowledge: Option<&KnowledgeTrace>) -> String {
        let mut parts = Vec::new();
        if !self.paths.is_empty() {
            parts.push(format!("paths [{}]", self.paths.join(", ")));
        }
        if let Some(tags) = &self.tags {
            parts.push(format!("--tags \"{tags}\""));
        }
        if !self.titles.is_empty() {
            let titles: Vec<String> = self
                .titles
                .iter()
                .map(|title| format!("\"{title}\""))
                .collect();
            parts.push(format!("--title {}", titles.join(", ")));
        }
        if let Some(knowledge) = knowledge {
            parts.push(knowledge.describe());
        }
        parts.join("; ")
    }
}

pub(crate) fn select(
    project_root: &Path,
    manifest: &Manifest,
    selector: &CoverageSelector,
) -> Result<ScenarioSelection> {
    selector.validate()?;
    let knowledge = if selector.knowledge.is_empty() {
        None
    } else {
        Some(resolve_knowledge(
            project_root,
            manifest,
            &selector.knowledge,
        )?)
    };
    let knowledge_tags: BTreeSet<&str> = knowledge
        .as_ref()
        .map(|trace| {
            trace
                .acceptance_criteria
                .iter()
                .map(String::as_str)
                .collect()
        })
        .unwrap_or_default();
    let root = project_root
        .canonicalize()
        .with_context(|| format!("resolve the project root {}", project_root.display()))?;
    let tag_expression = match &selector.tags {
        Some(expression) => Some(TagExpression::parse(expression)?),
        None => None,
    };
    let lowered_titles: Vec<String> = selector
        .titles
        .iter()
        .map(|title| title.to_lowercase())
        .collect();
    let feature_files = candidate_feature_files(&root, manifest, selector)?;
    let mut scenarios = Vec::new();
    for (relative, path) in &feature_files {
        let source = std::fs::read_to_string(path)
            .with_context(|| format!("read feature file {}", path.display()))?;
        let feature = crate::gherkin::parse::parse_supported_source(&source, path)?;
        for scenario in &feature.scenarios {
            if crate::gherkin::delta::is_removed_placeholder(scenario) {
                continue;
            }
            let mut inherited_tags = feature.tags.clone();
            inherited_tags.extend(scenario.tags.iter().cloned());
            let tag_match = tag_expression
                .as_ref()
                .is_none_or(|expression| expression.eval(&inherited_tags));
            let title_match = lowered_titles.is_empty()
                || lowered_titles
                    .iter()
                    .any(|title| scenario.name.to_lowercase().contains(title));
            let knowledge_match = knowledge_tags.is_empty()
                || inherited_tags
                    .iter()
                    .any(|tag| knowledge_tags.contains(tag.as_str()));
            if !tag_match || !title_match || !knowledge_match {
                continue;
            }
            let level = if inherited_tags.iter().any(|tag| tag == "e2e") {
                CoverageLevel::E2e
            } else {
                CoverageLevel::NonE2e
            };
            scenarios.push(SelectedScenario {
                feature: relative.clone(),
                title: scenario.name.clone(),
                level,
            });
        }
    }
    if scenarios.is_empty() {
        bail!(
            "no scenarios matched: {}",
            selector.describe(knowledge.as_ref())
        );
    }
    let has_non_e2e = scenarios
        .iter()
        .any(|scenario| scenario.level == CoverageLevel::NonE2e);
    let has_e2e = scenarios
        .iter()
        .any(|scenario| scenario.level == CoverageLevel::E2e);
    Ok(ScenarioSelection {
        level: CoverageLevel::from_matched(has_non_e2e, has_e2e),
        scenarios,
        knowledge,
    })
}

fn candidate_feature_files(
    project_root: &Path,
    manifest: &Manifest,
    selector: &CoverageSelector,
) -> Result<BTreeMap<String, PathBuf>> {
    let mut files = BTreeMap::new();
    if selector.paths.is_empty() {
        let configured = &manifest.verify.features_path;
        let candidate = project_root.join(configured);
        if !candidate.exists() {
            bail!(
                "path selector \"{configured}\" does not exist: expected a .feature file or \
                 directory"
            );
        }
        let canonical = candidate
            .canonicalize()
            .with_context(|| format!("resolve the configured features path {configured}"))?;
        ensure_inside_project(project_root, &canonical, configured)?;
        collect_directory(project_root, &canonical, &mut files)?;
        return Ok(files);
    }
    for raw in &selector.paths {
        let path = Path::new(raw);
        let joined = if path.is_absolute() {
            path.to_path_buf()
        } else {
            project_root.join(path)
        };
        if !joined.exists() {
            bail!("path selector \"{raw}\" does not exist: expected a .feature file or directory");
        }
        let canonical = joined
            .canonicalize()
            .with_context(|| format!("resolve path selector \"{raw}\""))?;
        ensure_inside_project(project_root, &canonical, raw)?;
        if canonical.is_dir() {
            collect_directory(project_root, &canonical, &mut files)?;
        } else if canonical
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("feature"))
        {
            insert_feature(project_root, &canonical, &mut files)?;
        } else {
            bail!(
                "path selector \"{raw}\" is not a .feature file or directory: select a .feature \
                 file or directory"
            );
        }
    }
    Ok(files)
}

fn ensure_inside_project(project_root: &Path, candidate: &Path, raw: &str) -> Result<()> {
    if !candidate.starts_with(project_root) {
        bail!(
            "path selector \"{raw}\" is outside the project root ({}): selectors must stay \
             inside the project root",
            project_root.display()
        );
    }
    Ok(())
}

fn collect_directory(
    project_root: &Path,
    directory: &Path,
    files: &mut BTreeMap<String, PathBuf>,
) -> Result<()> {
    for path in crate::gherkin::parse::collect_feature_files(directory) {
        let canonical = path.canonicalize().unwrap_or(path);
        if canonical.starts_with(project_root) {
            insert_feature(project_root, &canonical, files)?;
        }
    }
    Ok(())
}

fn insert_feature(
    project_root: &Path,
    path: &Path,
    files: &mut BTreeMap<String, PathBuf>,
) -> Result<()> {
    let relative = path.strip_prefix(project_root).with_context(|| {
        format!(
            "path \"{}\" is outside the project root {}",
            path.display(),
            project_root.display()
        )
    })?;
    let key = relative.to_string_lossy().replace('\\', "/");
    files.insert(key, path.to_path_buf());
    Ok(())
}
