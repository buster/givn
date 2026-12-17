//! Shared fixture builders for the declared visual interface contract `@e2e`
//! scenarios.
//!
//! The package links no product crate; every builder writes project files
//! directly so the scenario drives the compiled `givn` binary through
//! `GIVN_BIN`.

use std::path::{Path, PathBuf};

use crate::harness as common;

/// Append one top-level declaration line verbatim to `givn/config.yaml`.
pub(crate) fn append_config_line(env: &common::TestEnv, line: &str) {
    let path = env.path("givn/config.yaml");
    let mut content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(line);
    content.push('\n');
    std::fs::write(&path, content).expect("write givn/config.yaml");
}

/// Replace the fixture's declaration with the given top-level line.
pub(crate) fn replace_config_declaration(env: &common::TestEnv, declaration: &str) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let mut kept: Vec<&str> = content
        .lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            !trimmed.starts_with("user-interfaces:") && !trimmed.starts_with("interfaces:")
        })
        .collect();
    while kept.last().is_some_and(|line| line.trim().is_empty()) {
        kept.pop();
    }
    let mut updated = kept.join("\n");
    updated.push('\n');
    updated.push_str(declaration);
    updated.push('\n');
    std::fs::write(&path, updated).expect("write givn/config.yaml");
}

pub(crate) fn change_dir(env: &common::TestEnv, id: &str) -> PathBuf {
    env.path(&format!("givn/changes/{id}"))
}

/// Write a design that omits the Visual Design Contract section.
pub(crate) fn write_design_without_contract(change_dir: &Path) {
    std::fs::write(
        change_dir.join("design.md"),
        "# Design: fixture\n\nNo visual contract in this design.\n",
    )
    .expect("write design.md");
}

/// Write a design document with the given contract text.
pub(crate) fn write_design(change_dir: &Path, content: &str) {
    std::fs::write(change_dir.join("design.md"), content).expect("write design.md");
}

/// Build a Visual Design Contract design document.
pub(crate) fn design_with_contract(interface: &str, screens: &str) -> String {
    format!(
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: {interface}\n- Screens: {screens}\n\nFixture contract.\n"
    )
}

/// Write a delta feature file for one capability.
pub(crate) fn write_delta_feature(change_dir: &Path, capability: &str, content: &str) {
    let dir = change_dir.join("specs").join(capability);
    std::fs::create_dir_all(&dir).expect("create delta specs directory");
    std::fs::write(dir.join(format!("{capability}.feature")), content)
        .expect("write delta feature");
}

/// A valid tokens document for the declared visual interfaces.
pub(crate) fn tokens_document(web: bool, tui: bool) -> String {
    let mut sizes = serde_json::Map::new();
    if web {
        sizes.insert(
            "web".to_string(),
            serde_json::json!(["360x780", "1920x1080"]),
        );
    }
    if tui {
        sizes.insert("tui".to_string(), serde_json::json!(["80x24", "120x40"]));
    }
    let document = serde_json::json!({
        "color": {"surface": "#ffffff", "text": "#14171c"},
        "spacing": [4, 8, 12, 16],
        "typography": [12, 14, 16, 20],
        "motion": {"duration_ms": 120, "easing": "ease-out", "reduced_motion": "none"},
        "contrast": [{"foreground": "text", "background": "surface", "minimum": 4.5}],
        "screen_capture_sizes": sizes,
    });
    serde_json::to_string_pretty(&document).expect("serialize tokens")
}

/// Write `docs/design/tokens.json`.
pub(crate) fn write_tokens(root: &Path, document: &str) {
    let path = root.join("docs/design/tokens.json");
    std::fs::create_dir_all(path.parent().expect("tokens parent")).expect("create design dir");
    std::fs::write(path, document).expect("write tokens.json");
}

/// A screen description carrying the six required sections and its references.
pub(crate) fn screen_description(screen: &str, references: &[&str]) -> String {
    let links: String = references
        .iter()
        .map(|reference| format!("![{reference}]({reference})\n"))
        .collect();
    format!(
        "# Screen: {screen}\n\n## Hierarchy\n\nPrimary content first.\n\n## Layout\n\nSingle column at every size.\n\n## Overlays\n\nNo overlay.\n\n## Focus and keymap\n\nFocus starts on the primary action.\n\n## Motion\n\nReduced motion removes transitions.\n\n## References\n\n{links}"
    )
}

/// Write `docs/design/screens/<screen>.md`.
pub(crate) fn write_screen_description(root: &Path, screen: &str, content: &str) {
    let path = root.join(format!("docs/design/screens/{screen}.md"));
    std::fs::create_dir_all(path.parent().expect("screen description parent"))
        .expect("create screens dir");
    std::fs::write(path, content).expect("write screen description");
}

/// A minimal PNG carrying a valid signature and IHDR dimensions.
pub(crate) fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    bytes
}

/// A minimal SVG declaring its width, height, and viewBox.
pub(crate) fn svg_bytes(width: u32, height: u32) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"></svg>\n"
    )
}

/// Write a canonical screen reference under `docs/design/screens/`.
pub(crate) fn write_canonical_reference(root: &Path, relative: &str, bytes: &[u8]) {
    let path = root.join("docs/design/screens").join(relative);
    std::fs::create_dir_all(path.parent().expect("canonical reference parent"))
        .expect("create canonical reference directory");
    std::fs::write(path, bytes).expect("write canonical reference");
}

/// Write change evidence under `evidence/visual/screens/`.
pub(crate) fn write_evidence(change_dir: &Path, relative: &str, bytes: &[u8]) {
    let path = change_dir.join("evidence/visual/screens").join(relative);
    std::fs::create_dir_all(path.parent().expect("evidence parent"))
        .expect("create evidence directory");
    std::fs::write(path, bytes).expect("write evidence");
}
