//! Preparation and reporting for the visual migration change created by upgrade.
//!
//! `VisualMigrationPreparation` owns the staged, atomic change creation, the
//! separate preparation commit after the managed upgrade revision, the strong
//! action-required hint, and honest partial-failure reporting. It never writes
//! design content or project specifications.

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

use crate::config::user_interfaces::UserInterfaceDeclaration;
use crate::config::visual_approval::VisualApprovalPolicy;
use crate::visual::migration::{
    VISUAL_MIGRATION_METADATA_FILE, VisualMigrationChange, VisualMigrationMetadata,
};

/// The `VisualMigrationPreparation` Component interface.
pub struct VisualMigrationPreparation;

impl VisualMigrationPreparation {
    /// Detect an existing prepared visual migration change or deterministic
    /// change directory, refusing malformed metadata.
    pub fn existing_change(project_root: &Path, change_id: &str) -> Result<Option<String>> {
        VisualMigrationChange::existing(project_root, change_id)
    }

    /// Report that the prepared visual migration change already exists.
    pub fn report_existing(change_id: &str) {
        println!(
            "Visual migration change '{change_id}' already exists; project is already prepared for migration."
        );
    }

    /// Report declared-project preservation advisories without rewriting any
    /// project-authored file. Only a declared `web` or `tui` project is
    /// checked; `none`, `cli`, and the legacy absence state create no
    /// `docs/design/` scaffold and receive no advisory.
    pub fn report_declared_project_advisories(project_root: &Path) -> Result<()> {
        let interfaces = UserInterfaceDeclaration::load(project_root)
            .context("read the user interface declaration for upgrade advisories")?;
        if !interfaces.has_visual_interface() {
            return Ok(());
        }

        let manifest = crate::config::overlay::load_effective_at(project_root)
            .context("read the effective addon set for upgrade advisories")?;
        if crate::config::ise::IseConfig::is_effective(&manifest) {
            match crate::config::ise::IseConfig::load(project_root) {
                Ok(Some(config)) => {
                    if let Some(advisory) =
                        crate::visual::retention::VisualRetention::keep_coverage_advisory(
                            project_root,
                            &config,
                        )
                    {
                        println!("{advisory}");
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    println!(
                        "advisory: givn/ise.yaml could not be read to check docs/design/** \
                         retention: {error}"
                    );
                }
            }
        }

        Self::report_missing_visual_artifact_advisories(project_root);
        Ok(())
    }

    fn report_missing_visual_artifact_advisories(project_root: &Path) {
        use crate::visual::screens::{DESIGN_SYSTEM_PATH, SCREENS_DIR, ScreenDescriptions};
        use crate::visual::tokens::TOKENS_PATH;

        if !project_root.join(TOKENS_PATH).is_file() {
            println!(
                "advisory: {TOKENS_PATH} is missing for the declared visual interface; upgrade did not create it"
            );
        }
        if !project_root.join(DESIGN_SYSTEM_PATH).is_file() {
            println!(
                "advisory: {DESIGN_SYSTEM_PATH} is missing for the declared visual interface; upgrade did not create it"
            );
        }
        match ScreenDescriptions::load(project_root) {
            Ok(descriptions) if descriptions.screens.is_empty() => println!(
                "advisory: no screen descriptions under {SCREENS_DIR} for the declared visual interface; upgrade did not create any"
            ),
            Ok(_) => {}
            Err(error) => println!(
                "advisory: screen descriptions under {SCREENS_DIR} could not be read: {error}"
            ),
        }
    }

    /// Write the prepared change in a staging directory, atomically rename it
    /// into `givn/changes/<id>`, and commit it separately from the managed
    /// upgrade revision. On failure, reports the published managed revision,
    /// partial change files, pending work, and checkpoint recovery.
    pub fn prepare(
        project_root: &Path,
        source_version: &str,
        target_version: &str,
        tool_version: &str,
        upgrade_commit: &str,
        checkpoint: &str,
        change_id: &str,
    ) -> Result<String> {
        let changes_dir = project_root.join("givn/changes");
        let change_dir = changes_dir.join(change_id);
        if change_dir.exists() {
            bail!(
                "visual migration change '{change_id}' already exists at givn/changes/{change_id}"
            );
        }
        std::fs::create_dir_all(&changes_dir)
            .context("create givn/changes for the prepared visual migration change")?;
        let staging = changes_dir.join(format!(".{change_id}.tmp-{}", std::process::id()));
        if staging.exists() {
            std::fs::remove_dir_all(&staging).with_context(|| {
                format!(
                    "remove stale visual migration staging directory '{}'",
                    staging.display()
                )
            })?;
        }
        std::fs::create_dir(&staging).with_context(|| {
            format!(
                "create visual migration staging directory '{}'",
                staging.display()
            )
        })?;

        if let Err(error) = Self::write_change_files(
            project_root,
            &staging,
            change_id,
            source_version,
            target_version,
            tool_version,
            upgrade_commit,
        ) {
            std::fs::remove_dir_all(&staging).ok();
            let operation = "write the prepared visual migration change";
            Self::report_failure(
                project_root,
                checkpoint,
                upgrade_commit,
                change_id,
                &change_dir,
                operation,
                &error,
            );
            return Err(error.context(operation));
        }

        if let Err(error) = std::fs::rename(&staging, &change_dir).with_context(|| {
            format!(
                "publish prepared visual migration change directory '{}'",
                change_dir.display()
            )
        }) {
            std::fs::remove_dir_all(&staging).ok();
            let operation = "publish the prepared visual migration change directory";
            Self::report_failure(
                project_root,
                checkpoint,
                upgrade_commit,
                change_id,
                &change_dir,
                operation,
                &error,
            );
            return Err(error.context(operation));
        }

        let operation = "publish the prepared visual migration change commit";
        match Self::commit_prepared_change(project_root, &change_dir, change_id) {
            Ok(commit) => Ok(commit),
            Err(error) => {
                Self::report_failure(
                    project_root,
                    checkpoint,
                    upgrade_commit,
                    change_id,
                    &change_dir,
                    operation,
                    &error,
                );
                Err(error.context(operation))
            }
        }
    }

    /// Print the strong action-required hint after the prepared change is
    /// committed.
    pub fn print_action_required(change_id: &str, target_version: &str, commit: &str) {
        println!();
        println!("ACTION REQUIRED: Givn {target_version} rejects the legacy visual path.");
        println!(
            "Prepared visual migration change '{change_id}' at givn/changes/{change_id} in commit {commit}."
        );
        println!(
            "Complete it through the normal change lifecycle; visual checks refuse until it is finished."
        );
        println!("Next: run `givn status --change {change_id}`.");
    }

    fn write_change_files(
        project_root: &Path,
        staging: &Path,
        change_id: &str,
        source_version: &str,
        target_version: &str,
        tool_version: &str,
        upgrade_commit: &str,
    ) -> Result<()> {
        let metadata = VisualMigrationMetadata::new(
            source_version,
            target_version,
            tool_version,
            upgrade_commit,
        );
        std::fs::write(
            staging.join(VISUAL_MIGRATION_METADATA_FILE),
            metadata.render()?,
        )
        .context("write visual-migration.yaml")?;
        std::fs::write(
            staging.join("proposal.md"),
            VisualMigrationChange::render_proposal(
                change_id,
                source_version,
                target_version,
                upgrade_commit,
            )?,
        )
        .context("write proposal.md")?;
        let manifest = crate::config::overlay::load_effective_at(project_root)
            .context("read the effective addon set for the prepared visual migration change")?;
        let declaration = UserInterfaceDeclaration::load(project_root).context(
            "read the user interface declaration for the prepared visual migration change",
        )?;
        let visual_approval = VisualApprovalPolicy::load(project_root)
            .context("read the visual approval policy for the prepared visual migration change")?;
        crate::config::lock::write_for_change(staging, &manifest, &declaration, visual_approval)
            .context("write the prepared visual migration config lock")?;
        Ok(())
    }

    fn commit_prepared_change(
        project_root: &Path,
        change_dir: &Path,
        change_id: &str,
    ) -> Result<String> {
        let backend = crate::scm::select(project_root).context(
            "select the version-control backend for the prepared visual migration change",
        )?;
        let relative = change_dir
            .strip_prefix(project_root)
            .map(Path::to_path_buf)
            .with_context(|| {
                format!(
                    "prepared change '{}' is outside project root '{}'",
                    change_dir.display(),
                    project_root.display()
                )
            })?;
        backend
            .stage_paths(&[relative], true)
            .context("stage the prepared visual migration change")?;
        backend
            .commit_staged(&format!(
                "docs(upgrade): prepare visual migration change {change_id}"
            ))
            .context("commit the prepared visual migration change")?;
        backend
            .revision()
            .context("read the prepared visual migration change revision")
    }

    fn report_failure(
        project_root: &Path,
        checkpoint: &str,
        upgrade_commit: &str,
        change_id: &str,
        change_dir: &Path,
        operation: &str,
        error: &anyhow::Error,
    ) {
        eprintln!("\nVisual migration preparation failed: {operation}: {error}");
        eprintln!("  managed upgrade revision: {upgrade_commit}");
        eprintln!("  checkpoint: {checkpoint}");
        let files = relative_files(project_root, change_dir);
        eprintln!("  partial change files:");
        if files.is_empty() {
            eprintln!("    none");
        } else {
            for file in &files {
                eprintln!("    - {file}");
            }
        }
        eprintln!(
            "  pending work: visual migration change '{change_id}' was not committed; review the partial change files, commit or remove the change manually, and rerun the upgrade from the checkpoint."
        );
        eprintln!(
            "  recovery: restore from checkpoint {checkpoint} manually (for example `git restore` / `fossil update`) or fix forward from that checkpoint. Givn performed no automatic reset, clean, or history rewrite and promises no complete rollback."
        );
    }
}

fn relative_files(project_root: &Path, change_dir: &Path) -> Vec<String> {
    fn walk(root: &Path, directory: &Path, files: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                walk(root, &path, files);
            } else if path.is_file() {
                let display = path
                    .strip_prefix(root)
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|_| path.clone());
                files.push(display.display().to_string());
            }
        }
    }
    let mut files = Vec::new();
    walk(project_root, change_dir, &mut files);
    files
}
