//! Clean-trunk branch policy.
//!
//! When the default-enabled `clean-trunk` addon is effective, `givn new`
//! starts a change on a clean default branch with no unarchived change and
//! creates `givn/<slug>`, while `givn archive` accepts only that change branch.
//! Givn performs no rebase or merge; the developer or agent rebases on the
//! default branch, archives on `givn/<slug>`, and fast-forward merges.

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use crate::config::manifest::Manifest;
use crate::scm::Backend;

const NEW_PREFIX: &str = "givn new is blocked by the clean-trunk addon:";
const ARCHIVE_PREFIX: &str = "givn archive is blocked by the clean-trunk addon:";

/// Start guard for the create-change use case.
pub struct StartGuard;

impl StartGuard {
    /// Validate the default branch, clean checkout, unarchived changes, and
    /// branch collision, then create and switch to `givn/<change_id>`.
    /// Returns the created branch name.
    pub fn prepare(project_root: &Path, manifest: &Manifest, change_id: &str) -> Result<String> {
        let backend = crate::scm::select(project_root).map_err(|error| {
            anyhow!(
                "{NEW_PREFIX} a Git or Fossil checkout is required to create a change branch; \
                 initialize version control or disable the clean-trunk addon. ({error})"
            )
        })?;
        let default = branch_call(NEW_PREFIX, &backend, "resolve the default branch", |b| {
            b.default_branch()
        })?;
        let current = branch_call(NEW_PREFIX, &backend, "resolve the current branch", |b| {
            b.current_branch()
        })?;
        let switch_hint = switch_hint(&default);
        match current.as_deref() {
            Some(branch) if branch == default => {}
            Some(branch) => bail!(
                "{NEW_PREFIX} current branch '{branch}' is not the default branch '{default}'. \
                 Switch to '{default}' and retry ({switch_hint}). Start each change on the default \
                 branch; let givn create its givn/<slug> branch."
            ),
            None => bail!(
                "{NEW_PREFIX} HEAD is detached; switch to the default branch '{default}' and \
                 retry ({switch_hint}). Start each change on the default branch; let givn create \
                 its givn/<slug> branch."
            ),
        }

        let dirty = branch_call(NEW_PREFIX, &backend, "inspect the working tree", |b| {
            b.dirty_entries()
        })?;
        if !dirty.is_empty() {
            let paths: Vec<String> = dirty
                .iter()
                .take(20)
                .map(|path| path.display().to_string())
                .collect();
            let remainder = dirty.len().saturating_sub(paths.len());
            let suffix = if remainder > 0 {
                format!(" (+{remainder} more)")
            } else {
                String::new()
            };
            bail!(
                "{NEW_PREFIX} the checkout has uncommitted changes: {}{suffix}. Commit or stash \
                 them so the new branch starts from the default branch '{default}' and retry.",
                paths.join(", ")
            );
        }

        let active: Vec<String> = crate::state::list_changes(project_root, manifest)
            .into_iter()
            .map(|change| change.id)
            .collect();
        let pending = crate::state::list_unproven_archives(project_root);
        if !active.is_empty() || !pending.is_empty() {
            let mut lines = Vec::new();
            for id in &active {
                lines.push(format!(
                    "  - active change '{id}': finish it on branch 'givn/{id}', run \
                     `givn archive --change {id}`, then fast-forward merge 'givn/{id}' into \
                     '{default}'"
                ));
            }
            for id in &pending {
                lines.push(format!(
                    "  - unproven archive candidate '{id}': resume `givn archive --change {id}` on \
                     branch 'givn/{id}', then fast-forward merge 'givn/{id}' into '{default}'"
                ));
            }
            bail!(
                "{NEW_PREFIX} the default branch '{default}' contains unarchived change(s). \
                 Finish and merge them before starting a new change:\n{}",
                lines.join("\n")
            );
        }

        let branch = format!("givn/{change_id}");
        if branch_call(NEW_PREFIX, &backend, "inspect branches", |b| {
            b.branch_exists(&branch)
        })? {
            bail!(
                "{NEW_PREFIX} branch '{branch}' already exists. Delete it after merging or \
                 choose another change id, then retry `givn new {change_id}`."
            );
        }
        branch_call(NEW_PREFIX, &backend, "create the change branch", |b| {
            b.create_branch(&branch, &default)
        })?;
        Ok(branch)
    }
}

/// Branch guard for the archive-change use case.
pub struct ArchiveGuard;

impl ArchiveGuard {
    /// Require the current branch to be `givn/<change_id>` before archive
    /// mutation.
    pub fn check(backend: &Backend, change_id: &str) -> Result<()> {
        let default = branch_call(ARCHIVE_PREFIX, backend, "resolve the default branch", |b| {
            b.default_branch()
        })?;
        let current = branch_call(ARCHIVE_PREFIX, backend, "resolve the current branch", |b| {
            b.current_branch()
        })?;
        let expected = format!("givn/{change_id}");
        if current.as_deref() == Some(expected.as_str()) {
            return Ok(());
        }
        let merge_hint = format!(
            "Switch to '{expected}', run `givn archive --change {change_id}`, then fast-forward \
             merge '{expected}' into '{default}'"
        );
        match current.as_deref() {
            None => bail!(
                "{ARCHIVE_PREFIX} HEAD is detached; change '{change_id}' must be archived on \
                 change branch '{expected}'. {merge_hint}."
            ),
            Some(branch) if branch == default => bail!(
                "{ARCHIVE_PREFIX} current branch '{branch}' is the default branch; change \
                 '{change_id}' must be archived on change branch '{expected}'. {merge_hint}."
            ),
            Some(branch) => bail!(
                "{ARCHIVE_PREFIX} current branch '{branch}' is not the change branch \
                 '{expected}'. {merge_hint}."
            ),
        }
    }
}

fn switch_hint(default_branch: &str) -> String {
    format!("`git switch {default_branch}` on Git or `fossil update {default_branch}` on Fossil")
}

fn branch_call<T>(
    prefix: &str,
    backend: &Backend,
    action: &str,
    call: impl FnOnce(&Backend) -> Result<T>,
) -> Result<T> {
    call(backend).map_err(|error| anyhow!("{prefix} could not {action}: {error}"))
}
