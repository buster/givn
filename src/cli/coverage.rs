//! `givn coverage` CLI adapter.
//!
//! Validates selector presence, loads the effective manifest, delegates to
//! `ScenarioCoverage`, and prints the text or JSON report. Selection and
//! measurement rules live in `crate::coverage`.

use anyhow::{Context, Result};

use crate::coverage::{CoverageSelector, ScenarioCoverage};

pub fn run(
    paths: Vec<String>,
    tags: Option<String>,
    title: Vec<String>,
    knowledge: Vec<String>,
    json: bool,
    dry_run: bool,
) -> Result<()> {
    let selector = CoverageSelector {
        paths,
        tags,
        titles: title,
        knowledge,
    };
    selector.validate()?;
    let project_root = std::env::current_dir().context("resolve the project root")?;
    let manifest = crate::config::overlay::load_effective_at(&project_root)?;
    let coverage = ScenarioCoverage::new(project_root, manifest);
    let rendered = coverage.run(&selector, json, dry_run)?;
    if json {
        println!("{rendered}");
    } else {
        print!("{rendered}");
    }
    Ok(())
}
