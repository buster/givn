//! Fixtures for the enforced default-rebuild @e2e scenarios.
//!
//! The package links no product crate. These helpers write the project,
//! change, Ise configuration, lock, design, and review records, then drive the
//! built binary through the shared harness.

use std::fs;
use std::path::{Path, PathBuf};

use crate::harness as common;
use crate::steps::{GivnWorld, workflow_enforcement_steps};

pub(crate) const CHANGE: &str = "enforced-change";

#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(crate) change: String,
}

pub(crate) fn ensure(world: &mut GivnWorld, phrase: &str) {
    if world.default_rebuild.is_some() {
        return;
    }
    workflow_enforcement_steps::scaffold_init_root_change(world, CHANGE);
    workflow_enforcement_steps::set_verify_true(world);
    workflow_enforcement_steps::disable_outline_addon(world);
    write_project_config(world);
    write_lock(world, CHANGE);
    write_ise_config(world, phrase);
    write_design(world, CHANGE, phrase);
    let change = change_dir(world);
    fs::write(change.join("design-review.md"), "").unwrap();
    fs::write(change.join("review.md"), "").unwrap();
    world.default_rebuild = Some(State {
        change: CHANGE.to_string(),
    });
}

pub(crate) fn change_dir(world: &GivnWorld) -> PathBuf {
    project_root(world).join("givn/changes").join(CHANGE)
}

pub(crate) fn project_root(world: &GivnWorld) -> PathBuf {
    world.env.as_ref().expect("a fixture project").path("")
}

fn write_project_config(world: &GivnWorld) {
    let path = project_root(world).join("givn/config.yaml");
    let content = fs::read_to_string(&path).unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    let mut skipping = false;
    for line in content.lines() {
        if line.trim() == "addons:" {
            skipping = true;
            continue;
        }
        if skipping && line.starts_with("  ") {
            continue;
        }
        skipping = false;
        out.push(line.to_string());
    }
    let block = "addons:\n  arc42: true\n  communication_policy: true\n  coverage: true\n  domain_modeling: true\n  ise: true\n  outline: false\n  readme: true\n  clean-trunk: false\n";
    out.insert(0, block.to_string());
    fs::write(path, format!("{}\n", out.join("\n"))).unwrap();
}

fn write_lock(world: &GivnWorld, change: &str) {
    let path = project_root(world)
        .join("givn/changes")
        .join(change)
        .join("config-lock.yaml");
    let addons = [
        ("arc42", true),
        ("communication_policy", true),
        ("coverage", true),
        ("domain_modeling", true),
        ("ise", true),
        ("outline", false),
        ("readme", true),
    ]
    .iter()
    .map(|(name, value)| format!("  {name}: {value}"))
    .collect::<Vec<_>>()
    .join("\n");
    fs::write(
        path,
        format!("version: 1\naddons:\n{addons}\noverrides: []\n"),
    )
    .unwrap();
}

fn write_ise_config(world: &GivnWorld, phrase: &str) {
    let source = quoted_after(phrase, "source \"").unwrap_or_else(|| "src/**".to_string());
    let config = format!(
        "keep:\n  - \"givn/specs/**\"\ne2e:\n  - \"tests/e2e\"\nsource:\n  - \"{source}\"\nguidance:\n  scope: component\n  access: working-tree\n  outcome: adopt\n  fresh_subagent: false\n  default_rebuild: true\n"
    );
    fs::write(project_root(world).join("givn/ise.yaml"), config).unwrap();
}

fn write_design(world: &GivnWorld, change: &str, phrase: &str) {
    let path = project_root(world)
        .join("givn/changes")
        .join(change)
        .join("design.md");
    let mut design = String::from("# Design\n\n## Decisions\n\n");
    if phrase.contains("design has no Ise rebuild decision") {
        design.push_str("No rebuild decision is recorded.\n");
    } else if phrase.contains("design records `Rebuild decision: rebuild`") {
        let targets =
            quoted_after(phrase, "`Rebuild targets: ").unwrap_or_else(|| "src/parser".to_string());
        design.push_str(&format!(
            "Rebuild decision: rebuild\nRebuild targets: {targets}\n"
        ));
        if phrase.contains("Rebuild execution:") {
            design.push_str("Rebuild execution: same context\n");
        }
    }
    fs::write(path, design).unwrap();
}

fn quoted_after(phrase: &str, marker: &str) -> Option<String> {
    let start = phrase.find(marker)? + marker.len();
    let rest = &phrase[start..];
    let end = rest.find(['`', '"'])?;
    Some(rest[..end].to_string())
}

pub(crate) fn append(path: &Path, text: &str) {
    let mut content = fs::read_to_string(path).unwrap_or_default();
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(text);
    if !content.ends_with('\n') {
        content.push('\n');
    }
    fs::write(path, content).unwrap();
}

pub(crate) fn otherwise_passes_review(world: &mut GivnWorld) {
    let id = CHANGE.to_string();
    let old_review = fs::read_to_string(change_dir(world).join("review.md")).unwrap_or_default();
    workflow_enforcement_steps::declare_fixture_review_baseline(world, &id);
    if !old_review.is_empty() {
        append(&change_dir(world).join("review.md"), &old_review);
    }
    workflow_enforcement_steps::write_fixture_change_receipt(world, &id);
    append(
        &change_dir(world).join("design-review.md"),
        "DESIGN-REVIEW: PASS",
    );
    fs::write(
        change_dir(world).join("tasks.md"),
        "- [x] COMMIT: a1b2c3d4 -- fixture batch\n",
    )
    .unwrap();
    let _ = common::git(world.env.as_ref().unwrap(), &["add", "-A"]);
    let _ = common::git(
        world.env.as_ref().unwrap(),
        &["commit", "-m", "fixture review baseline"],
    );
}

pub(crate) fn backticks(phrase: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut rest = phrase;
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else {
            break;
        };
        values.push(rest[..end].to_string());
        rest = &rest[end + 1..];
    }
    values
}
