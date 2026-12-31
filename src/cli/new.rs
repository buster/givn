use crate::config::overlay::load_effective;
use crate::config::user_interfaces::UserInterfaceDeclaration;
use anyhow::{Context, Result, bail};

/// Create a new change scaffold under `givn/changes/<id>/`.
///
/// If `skip` is non-empty, each named artifact id is validated against the
/// effective manifest, written to `.givn-skip` (one per line), and its
/// `generates` output is not scaffolded. `givn status` shows skipped artifacts
/// as ⊘ skipped (not pending), so `next_required` skips them.
pub fn run(id: &str, skip: &[String]) -> Result<()> {
    let project_root = std::env::current_dir()?;
    let change_dir = crate::state::resolve_change_dir(&project_root, id)?;

    if change_dir.exists() {
        bail!("change '{}' already exists at {}", id, change_dir.display());
    }

    // Check givn/ is initialised.
    if !project_root.join("givn").exists() {
        bail!("givn/ not found. Run `givn init` first.");
    }

    // Validate the project configuration and declaration before creating the
    // change directory, so a refused declaration leaves no partial scaffold.
    let manifest = load_effective()?;
    if manifest.addons.knowledge {
        crate::cli::knowledge::verify_project(&project_root, None)
            .context("knowledge check failed")?;
    }
    let user_interfaces = UserInterfaceDeclaration::load(&project_root)?;
    let visual_approval =
        crate::config::visual_approval::VisualApprovalPolicy::load(&project_root)?;

    // Validate skip ids against the effective manifest (if any skip requested).
    if !skip.is_empty() {
        let known: std::collections::HashSet<&str> =
            manifest.artifacts.iter().map(|a| a.id.as_str()).collect();
        for s in skip {
            if !known.contains(s.as_str()) {
                let mut ids: Vec<&str> = known.iter().copied().collect();
                ids.sort();
                bail!(
                    "unknown artifact '{}' in --skip. Known artifacts: {}",
                    s,
                    ids.join(", ")
                );
            }
        }
    }

    let created_branch = if manifest.addons.clean_trunk {
        Some(crate::clean_trunk::StartGuard::prepare(
            &project_root,
            &manifest,
            id,
        )?)
    } else {
        None
    };

    std::fs::create_dir_all(&change_dir)?;

    // Record the operator-owned add-on configuration, the frozen user
    // interface declaration, and the frozen visual approval policy for this
    // change.
    crate::config::lock::write_for_change(
        &change_dir,
        &manifest,
        &user_interfaces,
        visual_approval,
    )?;

    // Write proposal stub from cascade, unless skipped.
    let skip_set: std::collections::HashSet<&str> = skip.iter().map(|s| s.as_str()).collect();
    if let Some(branch) = &created_branch {
        println!("Created branch '{branch}'");
    }

    if !skip_set.contains("proposal") {
        let proposal = crate::config::cascade::resolve_template("proposal", "proposal.md")?;
        let addons: Vec<(&str, bool)> = crate::skills::render::KNOWN_ADDON_KEYS
            .iter()
            .map(|key| {
                (
                    *key,
                    crate::skills::render::manifest_addon_enabled(&manifest, key),
                )
            })
            .collect();
        let proposal = crate::skills::render::render_conditionals(&proposal, &addons)?;
        let proposal_path = change_dir.join("proposal.md");
        std::fs::write(&proposal_path, proposal)?;
        println!("Created change '{id}'");
        println!("  {}", proposal_path.display());
        println!("\nNext: fill in proposal.md, then run:");
        println!("  givn instructions proposal --change {id}");
    } else {
        println!("Created change '{id}' (proposal skipped)");
    }

    // Write the skip file if any artifacts were skipped.
    if !skip.is_empty() {
        let skip_path = change_dir.join(crate::state::SKIP_FILE);
        let content = skip.join("\n") + "\n";
        std::fs::write(&skip_path, content)?;
        println!("  {} (skipped: {})", skip_path.display(), skip.join(", "));
    }

    Ok(())
}
