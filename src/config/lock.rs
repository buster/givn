//! Add-on configuration lock recorded when a change starts.
//!
//! New changes record the effective add-on values in
//! `givn/changes/<id>/config-lock.yaml`. Static review and archive compare the
//! current project configuration with that record. Changes created before the
//! lock existed have no file and are left unaffected.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::config::user_interfaces::UserInterfaces;
use crate::config::visual_approval::VisualApprovalPolicy;

pub const LOCK_FILE: &str = "config-lock.yaml";

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct AddonLock {
    pub version: u32,
    pub addons: BTreeMap<String, bool>,
    #[serde(default)]
    pub overrides: Vec<AddonOverride>,
    /// The user interface declaration frozen when the change started. Omitted
    /// for the legacy path and for changes created before the key existed.
    #[serde(
        default,
        rename = "user-interfaces",
        skip_serializing_if = "Option::is_none"
    )]
    pub user_interfaces: Option<Vec<String>>,
    /// The visual approval policy frozen when the change started. Omitted for
    /// changes created before the key existed.
    #[serde(
        default,
        rename = "visual-approval",
        skip_serializing_if = "Option::is_none"
    )]
    pub visual_approval: Option<VisualApprovalPolicy>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AddonOverride {
    pub addon: String,
    pub from: bool,
    pub to: bool,
    pub reason: String,
    pub timestamp: String,
}

/// Write a new lock for a freshly created change.
///
/// An off `ise` addon is omitted: the missing key reads as `false`, so a later
/// project-wide enable leaves the change opted out. Every other effective
/// addon is recorded.
pub fn write_for_change(
    change_dir: &Path,
    manifest: &crate::config::manifest::Manifest,
    declaration: &UserInterfaces,
    visual_approval: VisualApprovalPolicy,
) -> Result<()> {
    let mut addons = effective_addons(manifest);
    for opt_in in ["ise", "knowledge"] {
        if !crate::config::addons::AddonSpec::declared_default(opt_in).unwrap_or(false)
            && !manifest.addons.get(opt_in).unwrap_or(false)
        {
            addons.remove(opt_in);
        }
    }
    let lock = AddonLock {
        version: 1,
        addons,
        overrides: Vec::new(),
        user_interfaces: declaration.canonical_names(),
        visual_approval: Some(visual_approval),
    };
    write(change_dir, &lock)
}

/// The effective add-on values in registry order.
pub fn effective_addons(manifest: &crate::config::manifest::Manifest) -> BTreeMap<String, bool> {
    crate::config::manifest::Addons::NAMES
        .iter()
        .map(|name| {
            (
                (*name).to_string(),
                manifest.addons.get(name).unwrap_or(true),
            )
        })
        .collect()
}

/// The add-on values a fresh init or a forced re-init would write: each
/// addon's declared default, or `false` for every addon under `--no-addons`.
pub fn proposed_addons(
    no_addons: bool,
    preserved: Option<&[(String, bool)]>,
) -> BTreeMap<String, bool> {
    let mut proposed: BTreeMap<String, bool> = crate::config::manifest::Addons::NAMES
        .iter()
        .map(|name| {
            (
                (*name).to_string(),
                !no_addons
                    && crate::config::addons::AddonSpec::declared_default(name).unwrap_or(false),
            )
        })
        .collect();
    if let Some(preserved) = preserved {
        for (name, enabled) in preserved {
            proposed.insert(name.clone(), *enabled);
        }
    }
    proposed
}

/// Differences between a recorded baseline and the current effective values.
pub fn differences(
    recorded: &BTreeMap<String, bool>,
    current: &BTreeMap<String, bool>,
) -> Vec<String> {
    let mut changes = Vec::new();
    for (name, before) in recorded {
        let after = current.get(name).copied().unwrap_or(*before);
        if after != *before {
            changes.push(format!(
                "  {name}: {} -> {}",
                if *before { "enabled" } else { "disabled" },
                if after { "enabled" } else { "disabled" }
            ));
        }
    }
    changes
}

/// Read a change's lock, or `None` for a change created before locking.
pub fn read(change_dir: &Path) -> Result<Option<AddonLock>> {
    let path = change_dir.join(LOCK_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("read add-on lock '{}'", path.display()))?;
    let lock: AddonLock = serde_yaml_ng::from_str(&content)
        .with_context(|| format!("parse add-on lock '{}'", path.display()))?;
    if lock.version != 1 {
        bail!(
            "unsupported add-on lock version {} in '{}'",
            lock.version,
            path.display()
        );
    }
    Ok(Some(lock))
}

/// Whether `ise` governs this change.
///
/// A project-wide off dominates every lock: a recorded `ise: true` cannot
/// revive an Ise function after the project disables the addon. While the
/// project keeps `ise` enabled, the lock is authoritative: `ise: false` or an
/// omitted `ise` key keeps the boundary gate off even if the project later
/// enables `ise`, and a recorded `true` keeps it on. A change created before
/// locking has no lock and follows the project's current setting.
pub fn ise_effective_for_change(
    change_dir: &Path,
    manifest: &crate::config::manifest::Manifest,
) -> Result<bool> {
    if !manifest.addons.ise {
        return Ok(false);
    }
    match read(change_dir)? {
        Some(lock) => Ok(lock.addons.get("ise").copied().unwrap_or(false)),
        None => Ok(true),
    }
}

/// The drift findings for one locked change.
///
/// A project-wide off dominates the lock. The recorded opt-in addon is dropped
/// from the comparison so the operator's deliberate disable is not reported as
/// drift; every other recorded addon keeps its comparison.
fn drift_differences(
    recorded: &BTreeMap<String, bool>,
    current: &BTreeMap<String, bool>,
    ise_enabled: bool,
) -> Vec<String> {
    let mut recorded = recorded.clone();
    if !ise_enabled {
        recorded.remove("ise");
    }
    differences(&recorded, current)
}

fn write(change_dir: &Path, lock: &AddonLock) -> Result<()> {
    let path = change_dir.join(LOCK_FILE);
    let content = serde_yaml_ng::to_string(lock)
        .with_context(|| format!("serialize add-on lock '{}'", path.display()))?;
    std::fs::write(&path, content)
        .with_context(|| format!("write add-on lock '{}'", path.display()))
}

/// Refuse when the current effective configuration differs from the change's
/// recorded lock.
pub fn check(project_root: &Path, change_id: &str) -> Result<()> {
    let change_dir = crate::state::resolve_change_dir(project_root, change_id)?;
    let Some(lock) = read(&change_dir)? else {
        return Ok(());
    };
    let manifest = crate::config::overlay::load_effective()?;
    let current = effective_addons(&manifest);
    let changes = drift_differences(&lock.addons, &current, manifest.addons.ise);
    if !changes.is_empty() {
        bail!(
            "add-on configuration changed during change '{change_id}':\n{}\n\
             Recorded in {}.\n\
             Add-on configuration is operator-owned. Restore the recorded values, or run the \
             add-on command with `--operator --reason \"<reason>\"` on an interactive terminal. \
             A missing dependency must be installed in an isolated environment or reported as an \
             environment failure; do not disable its gate.",
            changes.join("\n"),
            change_dir.join(LOCK_FILE).display()
        );
    }
    Ok(())
}

/// Active changes that carry an add-on lock.
pub fn locked_active_changes(project_root: &Path) -> Result<Vec<(String, PathBuf)>> {
    let manifest = crate::config::overlay::load_effective()?;
    let mut locked = Vec::new();
    for change in crate::state::list_changes(project_root, &manifest) {
        let dir = project_root.join("givn/changes").join(&change.id);
        if read(&dir)?.is_some() {
            locked.push((change.id, dir));
        }
    }
    Ok(locked)
}

/// Record an operator override after the add-on setting was changed.
pub fn record_override(
    change_dir: &Path,
    addon: &str,
    from: bool,
    to: bool,
    reason: &str,
) -> Result<()> {
    let Some(mut lock) = read(change_dir)? else {
        bail!(
            "change '{}' has no add-on lock; the override cannot be recorded",
            change_dir.display()
        );
    };
    lock.overrides.push(AddonOverride {
        addon: addon.to_string(),
        from,
        to,
        reason: reason.to_string(),
        timestamp: crate::subprocess::local_timestamp(),
    });
    lock.addons.insert(addon.to_string(), to);
    write(change_dir, &lock)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::manifest::Manifest;

    fn fixture() -> (
        tempfile::TempDir,
        PathBuf,
        crate::config::manifest::Manifest,
    ) {
        let directory = tempfile::tempdir().unwrap();
        let change = directory.path().join("givn/changes/locked");
        std::fs::create_dir_all(&change).unwrap();
        std::fs::create_dir_all(directory.path().join("givn")).unwrap();
        std::fs::write(
            directory.path().join("givn/config.yaml"),
            "givn_config_version: \"0.9.16\"\n",
        )
        .unwrap();
        let manifest = crate::config::manifest::Manifest::load_embedded().unwrap();
        (directory, change, manifest)
    }

    #[test]
    fn a_new_lock_omits_an_off_opt_in_addon() {
        let (_dir, change, manifest) = fixture();
        write_for_change(
            &change,
            &manifest,
            &UserInterfaces::Legacy,
            VisualApprovalPolicy::Optional,
        )
        .unwrap();
        let lock = read(&change).unwrap().expect("lock");
        assert_eq!(lock.version, 1);
        assert_eq!(lock.addons.len(), 7);
        assert_eq!(lock.addons.get("ise"), None);
        assert_eq!(lock.addons.get("knowledge"), None);
        assert!(lock.addons.values().all(|enabled| *enabled));
        assert!(lock.overrides.is_empty());
    }

    #[test]
    fn a_new_lock_records_an_on_ise() {
        let (_dir, change, mut manifest) = fixture();
        manifest.addons.ise = true;
        write_for_change(
            &change,
            &manifest,
            &UserInterfaces::Legacy,
            VisualApprovalPolicy::Optional,
        )
        .unwrap();
        let lock = read(&change).unwrap().expect("lock");
        assert_eq!(lock.addons.get("ise"), Some(&true));
        assert_eq!(lock.addons.get("knowledge"), None);
        assert_eq!(lock.addons.len(), 8);
    }

    #[test]
    fn a_true_lock_cannot_revive_ise_in_an_off_project() {
        let (_dir, change, manifest) = fixture();
        write(&change, &lock_with_ise(true)).unwrap();
        assert!(!ise_effective_for_change(&change, &manifest).unwrap());
    }

    #[test]
    fn a_true_lock_stays_effective_while_the_project_is_on() {
        let (_dir, change, mut manifest) = fixture();
        manifest.addons.ise = true;
        write(&change, &lock_with_ise(true)).unwrap();
        assert!(ise_effective_for_change(&change, &manifest).unwrap());
    }

    #[test]
    fn a_false_lock_stays_off_while_the_project_is_on() {
        let (_dir, change, mut manifest) = fixture();
        manifest.addons.ise = true;
        write(&change, &lock_with_ise(false)).unwrap();
        assert!(!ise_effective_for_change(&change, &manifest).unwrap());
    }

    #[test]
    fn a_missing_lock_follows_the_project_setting() {
        let (_dir, change, mut manifest) = fixture();
        assert!(!ise_effective_for_change(&change, &manifest).unwrap());
        manifest.addons.ise = true;
        assert!(ise_effective_for_change(&change, &manifest).unwrap());
    }

    #[test]
    fn drift_omits_ise_while_the_project_is_off_and_keeps_other_addons() {
        let mut recorded = effective_addons(&Manifest::load_embedded().unwrap());
        recorded.insert("ise".to_string(), true);
        let mut current = recorded.clone();
        current.insert("ise".to_string(), false);
        current.insert("coverage".to_string(), false);

        let off = drift_differences(&recorded, &current, false);
        assert!(!off.iter().any(|change| change.contains("ise:")));
        assert!(off.iter().any(|change| change.contains("coverage:")));

        let on = drift_differences(&recorded, &current, true);
        assert!(on.iter().any(|change| change.contains("ise:")));
        assert!(on.iter().any(|change| change.contains("coverage:")));
    }

    fn lock_with_ise(ise: bool) -> AddonLock {
        let mut addons = effective_addons(&Manifest::load_embedded().unwrap());
        addons.insert("ise".to_string(), ise);
        AddonLock {
            version: 1,
            addons,
            overrides: Vec::new(),
            user_interfaces: None,
            visual_approval: None,
        }
    }

    #[test]
    fn a_fresh_proposal_follows_each_declared_default() {
        let proposed = proposed_addons(false, None);
        assert_eq!(proposed.get("ise"), Some(&false));
        assert_eq!(proposed.get("outline"), Some(&true));
        let none = proposed_addons(true, None);
        assert_eq!(none.len(), 9);
        assert_eq!(none.get("knowledge"), Some(&false));
        assert!(none.values().all(|enabled| !enabled));
    }

    #[test]
    fn a_new_lock_records_the_visual_approval_policy() {
        let (_dir, change, manifest) = fixture();
        write_for_change(
            &change,
            &manifest,
            &UserInterfaces::Legacy,
            VisualApprovalPolicy::Required,
        )
        .unwrap();
        let lock = read(&change).unwrap().expect("lock");
        assert_eq!(lock.visual_approval, Some(VisualApprovalPolicy::Required));
        let content = std::fs::read_to_string(change.join(LOCK_FILE)).unwrap();
        assert!(content.contains("visual-approval: required"), "{content}");
    }

    #[test]
    fn a_new_lock_records_the_declaration_and_omits_it_for_legacy() {
        let (_dir, change, manifest) = fixture();
        let declared = UserInterfaces::Declared(vec![
            crate::config::user_interfaces::UserInterface::Cli,
            crate::config::user_interfaces::UserInterface::Web,
        ]);
        write_for_change(
            &change,
            &manifest,
            &declared,
            VisualApprovalPolicy::Optional,
        )
        .unwrap();
        let lock = read(&change).unwrap().expect("lock");
        assert_eq!(
            lock.user_interfaces.as_deref(),
            Some(["cli".to_string(), "web".to_string()].as_slice())
        );

        write_for_change(
            &change,
            &manifest,
            &UserInterfaces::Legacy,
            VisualApprovalPolicy::Optional,
        )
        .unwrap();
        let lock = read(&change).unwrap().expect("lock");
        assert_eq!(lock.user_interfaces, None);
        let content = std::fs::read_to_string(change.join(LOCK_FILE)).unwrap();
        assert!(!content.contains("user-interfaces"), "{content}");
    }

    #[test]
    fn a_lock_is_optional_for_old_changes() {
        let (_dir, change, _manifest) = fixture();
        assert!(read(&change).unwrap().is_none());
    }

    #[test]
    fn an_override_updates_the_baseline_and_records_the_reason() {
        let (_dir, change, manifest) = fixture();
        write_for_change(
            &change,
            &manifest,
            &UserInterfaces::Legacy,
            VisualApprovalPolicy::Optional,
        )
        .unwrap();
        record_override(&change, "coverage", true, false, "dependency unavailable").unwrap();
        let lock = read(&change).unwrap().expect("lock");
        assert_eq!(lock.addons.get("coverage"), Some(&false));
        let entry = lock.overrides.last().expect("override");
        assert_eq!(entry.addon, "coverage");
        assert!(entry.from);
        assert!(!entry.to);
        assert_eq!(entry.reason, "dependency unavailable");
    }
}
