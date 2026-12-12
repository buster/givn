use anyhow::{Result, bail};

pub fn run_duplicates(json: bool) -> Result<()> {
    // Deterministic path only: exact/structural matches from
    // the parsed AST + overlap fingerprint. No embeddings, no score.
    let root = std::env::current_dir()?;
    let matches = crate::spec::tree::duplicate_matches(&root)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&matches)?);
        return Ok(());
    }
    println!(
        "scanned permanent corpus: {} exact/structural match(es)",
        matches.len()
    );
    for m in &matches {
        let qualification = if m.kind == "exact_duplicate" {
            ""
        } else {
            " (advisory: structural match, not proof of equivalent behavior)"
        };
        println!(
            "  [{}]{} '{}' ({}) <> '{}' ({})",
            m.kind, qualification, m.left_title, m.left_file, m.right_title, m.right_file
        );
    }
    Ok(())
}

pub fn run_route(change: Option<&str>, file: Option<&std::path::Path>) -> Result<()> {
    if change.is_some() == file.is_some() {
        bail!("spec route requires exactly one input: use --change or --file");
    }
    let root = std::env::current_dir()?;
    let proposal_path = match (change, file) {
        (Some(id), _) => {
            let change_dir = crate::state::resolve_change_dir(&root, id)?;
            change_dir.join("proposal.md")
        }
        (_, Some(path)) => path.to_path_buf(),
        _ => bail!("unreachable"),
    };
    let proposal_text = std::fs::read_to_string(&proposal_path)
        .map_err(|e| anyhow::anyhow!("failed to read proposal {}: {e}", proposal_path.display()))?;
    let report = crate::spec::route::route(&root, &proposal_text)?;
    crate::spec::route::print_report(&report);
    Ok(())
}

/// `givn spec find <query>` — lexical search over the parsed AST.
pub fn run_find(query: &str) -> Result<()> {
    let hits = crate::spec::tree::find_scenarios(&std::env::current_dir()?, query)?;
    if hits.is_empty() {
        println!("no scenarios match '{query}'");
        return Ok(());
    }
    println!("{} scenario(s) match '{query}':", hits.len());
    for hit in &hits {
        println!(
            "  [{}] {} / {} — {}",
            if hit.e2e { "e2e" } else { "   " },
            hit.usecase,
            hit.capability,
            hit.scenario
        );
    }
    Ok(())
}

/// `givn spec tree` — deterministic corpus discovery.
pub fn run_tree(json: bool) -> Result<()> {
    let rows = crate::spec::tree::build_tree(&std::env::current_dir()?)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&rows)?);
    } else {
        crate::spec::tree::print_tree(&rows);
    }
    Ok(())
}
