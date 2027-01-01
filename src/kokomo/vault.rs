//! Vault scaffolding: the embedded Kokomo suite under `kokomo/`, the
//! `knowledge/` contract documents, and the vault's collection directories.

use std::path::Path;

use anyhow::Result;

/// Refresh the embedded Kokomo suite under `kokomo/` from this binary. The
/// suite is vendor material (skills, integration notes, references); Kokomo
/// discovery state lives in `knowledge/`, so no `kokomo/state/` directory is
/// created.
pub fn sync_suite(project_root: &Path) -> Result<()> {
    let root = project_root.join("kokomo");
    for relative in crate::config::embedded::KokomoAssets::iter() {
        let relative = relative.as_ref();
        let Some(file) = crate::config::embedded::KokomoAssets::get(relative) else {
            continue;
        };
        let dest = root.join(relative);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let bytes = file.data.as_ref();
        if std::fs::read(&dest).is_ok_and(|current| current == bytes) {
            continue;
        }
        std::fs::write(&dest, bytes)?;
    }
    Ok(())
}

/// Refresh the embedded knowledge contract documents when the project has a
/// knowledge vault. Records stay project-owned; schema, conventions, and
/// templates follow the binary's contract.
pub fn refresh_contract_assets(project_root: &Path) -> Result<()> {
    let knowledge = project_root.join("knowledge");
    if !knowledge.is_dir() {
        return Ok(());
    }
    let assets = [
        (
            "knowledge/vaultdb-schema.yaml",
            "addons/kokomo/vaultdb-schema.yaml",
        ),
        ("knowledge/CONVENTIONS.md", "addons/kokomo/CONVENTIONS.md"),
    ];
    for (relative, asset) in assets {
        let Some(expected) = crate::config::embedded::Assets::get_str(asset) else {
            continue;
        };
        let dest = project_root.join(relative);
        if std::fs::read_to_string(&dest).is_ok_and(|current| current == expected) {
            continue;
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(dest, expected)?;
    }
    let templates = knowledge.join(".templates");
    std::fs::create_dir_all(&templates)?;
    for name in crate::kokomo::KNOWLEDGE_TEMPLATES {
        let asset = format!("addons/kokomo/templates/{name}");
        let Some(expected) = crate::config::embedded::Assets::get_str(&asset) else {
            continue;
        };
        let dest = templates.join(name);
        if std::fs::read_to_string(&dest).is_ok_and(|current| current == expected) {
            continue;
        }
        std::fs::write(&dest, expected)?;
    }
    Ok(())
}

/// Scaffold or refresh the embedded Kokomo suite and the vault's collection
/// directories. Existing directories and records are preserved.
pub fn scaffold_vault() -> Result<()> {
    let project_root = std::env::current_dir()?;
    sync_suite(&project_root)?;
    refresh_contract_assets(&project_root)?;
    for folder in crate::kokomo::KNOWLEDGE_FOLDERS {
        std::fs::create_dir_all(project_root.join("knowledge").join(folder))?;
    }
    let templates = project_root.join("knowledge/.templates");
    std::fs::create_dir_all(&templates)?;
    for name in crate::kokomo::KNOWLEDGE_TEMPLATES {
        let dest = templates.join(name);
        if dest.exists() {
            continue;
        }
        let asset = format!("addons/kokomo/templates/{name}");
        if let Some(content) = crate::config::embedded::Assets::get_str(&asset) {
            std::fs::write(dest, content)?;
        }
    }
    Ok(())
}
