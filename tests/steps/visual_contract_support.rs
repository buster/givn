//! Shared fixture builders for the declared visual interface contract scenarios.
//!
//! Each builder writes the project files a scenario reads through the compiled
//! `givn` binary. The builders never call product internals for the assertion;
//! they only seed declared projects, durable design artifacts, change
//! contracts, delta specs, canonical references, and visual evidence.

use std::path::{Path, PathBuf};

use crate::common;
use crate::steps::GivnWorld;

/// Scenario state recorded by the visual contract fixtures.
#[derive(Debug, Default)]
pub(crate) struct VisualContractState {
    /// The `givn/config.yaml` bytes recorded before a refusal scenario.
    pub(crate) recorded_config_bytes: Option<Vec<u8>>,
    /// The `docs/design/tokens.json` bytes recorded before a refusal scenario.
    pub(crate) recorded_tokens_bytes: Option<Vec<u8>>,
    /// The most recent visual-change fixture created by these steps.
    pub(crate) last_change_id: Option<String>,
    /// Canonical reference bytes recorded before an archive that must keep
    /// them frozen.
    pub(crate) recorded_canonical: Option<(String, Vec<u8>)>,
    /// Fresh rebuild evidence bytes recorded before an archive so the archived
    /// change still carries the same bytes after promotion or discard.
    pub(crate) recorded_fresh_evidence: Option<(String, Vec<u8>)>,
    /// The canonical path most recently compared with change evidence.
    pub(crate) last_canonical_checked: Option<String>,
}

pub(crate) fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

pub(crate) fn project_root(world: &mut GivnWorld) -> &common::TestEnv {
    world.env.get_or_insert_with(common::make_init_root)
}

pub(crate) fn change_dir(env: &common::TestEnv, id: &str) -> PathBuf {
    env.path(&format!("givn/changes/{id}"))
}

/// Set the top-level `visual-approval` policy in `givn/config.yaml`,
/// preserving the rest of the configuration.
pub(crate) fn set_visual_approval_policy(env: &common::TestEnv, value: &str) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let updated = common::replace_top_level_key(
        &content,
        "visual-approval",
        &format!("visual-approval: {value}"),
    );
    std::fs::write(&path, updated).expect("write givn/config.yaml");
}

/// Read the frozen `visual-approval` policy from a change lock.
pub(crate) fn lock_visual_approval(env: &common::TestEnv, id: &str) -> Option<String> {
    let path = env.path(&format!("givn/changes/{id}/config-lock.yaml"));
    let yaml = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("read {}: {error}", path.display());
    });
    let document: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&yaml).expect("parse config-lock.yaml");
    document
        .as_mapping()?
        .get("visual-approval")?
        .as_str()
        .map(str::to_string)
}

/// The pending visual approval request file inside a change directory.
pub(crate) fn approval_request_path(change_dir: &Path) -> PathBuf {
    change_dir.join("verification/visual-approval-request.json")
}

/// The visual approval receipt file inside a change directory.
pub(crate) fn approval_receipt_path(change_dir: &Path) -> PathBuf {
    change_dir.join("verification/visual-approval-receipt.json")
}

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

/// Replace the fixture's declaration with the given top-level line, preserving
/// the rest of `givn/config.yaml` byte for byte.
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

/// Read the declared `user-interfaces` value as written in `givn/config.yaml`.
pub(crate) fn declared_interfaces(env: &common::TestEnv) -> Option<Vec<String>> {
    let yaml = std::fs::read_to_string(env.path("givn/config.yaml")).expect("read config.yaml");
    let document: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&yaml).expect("parse givn/config.yaml");
    let value = document.as_mapping()?.get("user-interfaces")?;
    yaml_interface_values(value)
}

/// Read the frozen `user-interfaces` value from a change lock.
pub(crate) fn lock_interfaces(env: &common::TestEnv, id: &str) -> Option<Vec<String>> {
    let path = env.path(&format!("givn/changes/{id}/config-lock.yaml"));
    let yaml = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("read {}: {error}", path.display());
    });
    let document: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&yaml).expect("parse config-lock.yaml");
    let value = document.as_mapping()?.get("user-interfaces")?;
    yaml_interface_values(value)
}

fn yaml_interface_values(value: &serde_yaml_ng::Value) -> Option<Vec<String>> {
    match value {
        serde_yaml_ng::Value::String(text) => Some(vec![text.clone()]),
        serde_yaml_ng::Value::Sequence(items) => items
            .iter()
            .map(|item| match item {
                serde_yaml_ng::Value::String(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

/// Create a change through `givn new` and return its directory.
pub(crate) fn start_change(env: &common::TestEnv, id: &str) -> PathBuf {
    let out = common::run_givn(env, &["new", id]);
    assert!(
        out.status.success(),
        "givn new {id} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    change_dir(env, id)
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
        "# Design: fixture\n\n## Visual Design Contract\n\n- Interface: {interface}\n- Screens: {screens}\n\nFixture contract.\n\n## Notes\n\nFollow-up context.\n"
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
        "color": {
            "surface": "#ffffff",
            "text": "#14171c",
            "paper": "#FFF",
            "ink": "#000",
        },
        "spacing": [4, 8, 12, 16],
        "typography": [12, 14, 16, 20],
        "motion": {"duration_ms": 120, "easing": "ease-out", "reduced_motion": "none"},
        "contrast": [
            {"foreground": "text", "background": "surface", "minimum": 4.5},
            {"foreground": "ink", "background": "paper", "minimum": 4.5},
        ],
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
    let mut links: String = references
        .iter()
        .map(|reference| format!("![{state}]({reference})\n", state = reference))
        .collect();
    links.push_str("[design notes](https://example.com/design)\n");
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

/// Write a non-empty `docs/design/design-system.md`.
pub(crate) fn write_design_system(root: &Path) {
    let path = root.join("docs/design/design-system.md");
    std::fs::create_dir_all(path.parent().expect("design system parent"))
        .expect("create design dir");
    std::fs::write(path, "# Design system\n\nGlobal design rules.\n").expect("write design system");
}

/// Split `<width>x<height>` into its numeric pair.
pub(crate) fn size_dimensions(size: &str) -> (u32, u32) {
    let (width, height) = size.split_once('x').expect("a screen capture size");
    (
        width.parse().expect("width"),
        height.parse().expect("height"),
    )
}

/// Write a canonical reference file with image bytes matching its size.
pub(crate) fn write_canonical_for_size(root: &Path, relative: &str) {
    let filename = relative.rsplit('/').next().expect("canonical filename");
    let size = filename
        .split_once("--")
        .map(|(size, _)| size)
        .expect("canonical `<size>--<state>` filename");
    let (width, height) = size_dimensions(size);
    if filename.ends_with(".svg") {
        write_canonical_reference(root, relative, svg_bytes(width, height).as_bytes());
    } else {
        write_canonical_reference(root, relative, &png_bytes(width, height));
    }
}

/// A screen description with the six required sections except one omitted.
pub(crate) fn screen_description_without_section(
    screen: &str,
    omitted: &str,
    references: &[&str],
) -> String {
    let sections = [
        ("Hierarchy", "Primary content first."),
        ("Layout", "Single column at every size."),
        ("Overlays", "No overlay."),
        ("Focus and keymap", "Focus starts on the primary action."),
        ("Motion", "Reduced motion removes transitions."),
        ("References", ""),
    ];
    let mut content = format!("# Screen: {screen}\n\n");
    for (heading, body) in sections {
        if heading == omitted {
            continue;
        }
        content.push_str(&format!("## {heading}\n\n"));
        if heading == "References" {
            for reference in references {
                content.push_str(&format!("![{reference}]({reference})\n"));
            }
            content.push('\n');
        } else {
            content.push_str(&format!("{body}\n\n"));
        }
    }
    content
}

/// Write a permanent corpus feature containing a visual reference step for
/// each canonical reference.
pub(crate) fn write_permanent_reader_corpus(env: &common::TestEnv, references: &[String]) {
    let dir = env.path("givn/specs/reader");
    std::fs::create_dir_all(&dir).expect("create permanent reader corpus directory");
    let steps: String = references
        .iter()
        .map(|reference| {
            format!("    Then record visual reference \"docs/design/screens/{reference}\"\n")
        })
        .collect();
    let feature = format!(
        "Feature: Reader\n\n  @e2e\n  Scenario: Reader renders its screen states\n    Given a screen state is prepared\n{steps}"
    );
    std::fs::write(dir.join("reader.feature"), feature).expect("write permanent reader feature");
    let usecase = givn::gherkin::usecase_md::usecase_md_template()
        .replace("<usecase-id>", "reader")
        .replace("<capability-id>", "reader")
        .replace("<scenario title>", "Reader renders its screen states")
        .replace("<consumer action>", "observe the reader screen")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the reader visual contract.");
    std::fs::write(dir.join("usecase.md"), usecase).expect("write permanent reader usecase");
}

/// Write the complete durable visual contract for a declared web and/or tui
/// project, including its permanent reference step.
pub(crate) fn write_complete_visual_contract(env: &common::TestEnv, web: bool, tui: bool) {
    let declaration = match (web, tui) {
        (true, false) => "user-interfaces: [web]",
        (false, true) => "user-interfaces: [tui]",
        _ => "user-interfaces: [tui, web]",
    };
    replace_config_declaration(env, declaration);
    write_tokens(&env.root(), &tokens_document(web, tui));
    write_design_system(&env.root());
    let mut references: Vec<String> = Vec::new();
    if web {
        references.push("reader/360x780--default.png".to_string());
        references.push("reader/1920x1080--default.png".to_string());
    }
    if tui {
        references.push("reader/80x24--default.svg".to_string());
        references.push("reader/120x40--default.svg".to_string());
    }
    let reference_refs: Vec<&str> = references.iter().map(String::as_str).collect();
    write_screen_description(
        &env.root(),
        "reader",
        &screen_description("reader", &reference_refs),
    );
    for reference in &references {
        write_canonical_for_size(&env.root(), reference);
    }
    write_permanent_reader_corpus(env, &references);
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

/// Write valid evidence bytes for a `<screen>/<size>--<state>.<ext>` reference.
pub(crate) fn write_evidence_for_size(change_dir: &Path, relative: &str) {
    let filename = relative.rsplit('/').next().expect("evidence filename");
    let size = filename
        .split_once("--")
        .map(|(size, _)| size)
        .expect("`<size>--<state>` evidence filename");
    let (width, height) = size_dimensions(size);
    if filename.ends_with(".svg") {
        write_evidence(change_dir, relative, svg_bytes(width, height).as_bytes());
    } else {
        write_evidence(change_dir, relative, &png_bytes(width, height));
    }
}

/// The `<screen>/<size>--<state>.<ext>` canonical references currently on disk.
pub(crate) fn canonical_relative_references(root: &Path) -> Vec<String> {
    let screens = root.join("docs/design/screens");
    let mut references = Vec::new();
    collect_canonical_files(&screens, &screens, &mut references);
    references.retain(|relative| {
        let Some((screen, filename)) = relative.split_once('/') else {
            return false;
        };
        !screen.is_empty()
            && !filename.contains('/')
            && filename.contains("--")
            && (filename.ends_with(".png") || filename.ends_with(".svg"))
    });
    references.sort();
    references
}

fn collect_canonical_files(root: &Path, directory: &Path, references: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_canonical_files(root, &path, references);
        } else if path.is_file()
            && let Ok(relative) = path.strip_prefix(root)
        {
            references.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Create the project persona file the declared visual fixtures name.
pub(crate) fn ensure_fixture_persona(root: &Path) {
    let personas = root.join("givn/personas");
    std::fs::create_dir_all(&personas).expect("create personas directory");
    let path = personas.join("fixture-persona.md");
    if !path.is_file() {
        std::fs::write(path, "# Persona: fixture\n").expect("write fixture persona");
    }
}

/// Add a reference to an existing screen description's References section.
pub(crate) fn embed_reference_in_screen_description(root: &Path, screen: &str, relative: &str) {
    let path = root.join(format!("docs/design/screens/{screen}.md"));
    let Ok(mut content) = std::fs::read_to_string(&path) else {
        return;
    };
    if content.contains(&format!("]({relative})")) {
        return;
    }
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&format!("![{relative}]({relative})\n"));
    std::fs::write(path, content).expect("write screen description");
}

/// Drop a reference line from a screen description without listing it removed.
pub(crate) fn drop_reference_from_screen_description(root: &Path, screen: &str, relative: &str) {
    let path = root.join(format!("docs/design/screens/{screen}.md"));
    let content = std::fs::read_to_string(&path).expect("read screen description");
    let target = format!("]({relative})");
    let filtered: Vec<&str> = content
        .lines()
        .filter(|line| !line.contains(&target))
        .collect();
    let mut updated = filtered.join("\n");
    updated.push('\n');
    std::fs::write(path, updated).expect("write screen description");
}

/// Write one clean permanent use case and feature with no `@e2e` scenario.
pub(crate) fn write_clean_corpus(env: &common::TestEnv) {
    let dir = env.path("givn/specs/clean");
    std::fs::create_dir_all(&dir).expect("create clean corpus directory");
    let document = givn::gherkin::usecase_md::usecase_md_template()
        .replace("<usecase-id>", "clean")
        .replace("<capability-id>", "clean")
        .replace("<scenario title>", "Clean feature")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the fixture behavior.")
        .replace(
            "## Interactions\n\n| Capability | Consumer action | E2E scenario |\n|---|---|---|\n| clean | <consumer action> | Clean feature |\n",
            "## Interactions\n\n- none\n",
        );
    std::fs::write(dir.join("usecase.md"), document).expect("write usecase.md");
    std::fs::write(
        dir.join("clean.feature"),
        "Feature: clean\n\n  Scenario: Clean feature\n    Given a thing\n    Then it works\n",
    )
    .expect("write clean feature");
}

/// The deterministic change id of the visual migration change prepared by
/// `givn upgrade` below Givn 1.1.0.
pub(crate) const VISUAL_MIGRATION_CHANGE_ID: &str = "migrate-visual-contract-1-1-0";

/// Seed a legacy project's prepared visual migration change with metadata,
/// proposal, and config lock. Returns the change directory.
pub(crate) fn write_prepared_visual_migration_change(
    env: &common::TestEnv,
    id: &str,
    source_version: &str,
    target_version: &str,
    upgrade_commit: &str,
) -> PathBuf {
    let dir = change_dir(env, id);
    std::fs::create_dir_all(&dir).expect("create prepared visual migration change directory");
    std::fs::write(
        dir.join("visual-migration.yaml"),
        format!(
            "schema_version: 1\nkind: visual-contract\nsource_version: \"{source_version}\"\ntarget_version: \"{target_version}\"\ntool_version: \"{target_version}\"\nupgrade_commit: \"{upgrade_commit}\"\n"
        ),
    )
    .expect("write visual migration metadata");
    std::fs::write(
        dir.join("proposal.md"),
        format!(
            "# Proposal: {id}\n\nPrepare the visual contract migration from {source_version} to {target_version} after managed upgrade commit {upgrade_commit}. Derive project-specific tasks from the project; do not import legacy screenshots.\n"
        ),
    )
    .expect("write visual migration proposal");
    std::fs::write(
        dir.join("config-lock.yaml"),
        "version: 1\naddons: {}\noverrides: []\nvisual-approval: optional\n",
    )
    .expect("write visual migration config lock");
    dir
}

/// Seed malformed `visual-migration.yaml` bytes under an active change and
/// return the path and recorded bytes.
pub(crate) fn write_malformed_visual_migration_metadata(
    env: &common::TestEnv,
    id: &str,
) -> (PathBuf, Vec<u8>) {
    let dir = change_dir(env, id);
    std::fs::create_dir_all(&dir).expect("create malformed metadata change directory");
    let path = dir.join("visual-migration.yaml");
    let bytes = b"schema_version: [unclosed\n".to_vec();
    std::fs::write(&path, &bytes).expect("write malformed visual migration metadata");
    (path, bytes)
}

/// Declare a web project with project-authored visual contract files and
/// return the recorded project-relative paths and bytes.
pub(crate) fn write_declared_web_visual_contract_files(
    env: &common::TestEnv,
) -> Vec<(String, Vec<u8>)> {
    replace_config_declaration(env, "user-interfaces: [web]");
    write_tokens(&env.root(), &tokens_document(true, false));
    write_design_system(&env.root());
    let references = [
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ];
    write_screen_description(
        &env.root(),
        "reader",
        &screen_description("reader", &references),
    );
    for reference in references {
        write_canonical_for_size(&env.root(), reference);
    }
    [
        "docs/design/tokens.json",
        "docs/design/design-system.md",
        "docs/design/screens/reader.md",
        "docs/design/screens/reader/360x780--default.png",
        "docs/design/screens/reader/1920x1080--default.png",
    ]
    .into_iter()
    .map(|path| {
        (
            path.to_string(),
            std::fs::read(env.path(path)).expect("read project-authored visual contract file"),
        )
    })
    .collect()
}

/// Install a Git pre-commit hook that rejects the prepared visual migration
/// change commit while allowing the managed upgrade revision.
pub(crate) fn fail_visual_migration_publication(env: &common::TestEnv) {
    let hook = env.path(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().expect("git hooks directory"))
        .expect("create git hooks directory");
    std::fs::write(
        &hook,
        "#!/bin/sh\nif git diff --cached --name-only | grep -q '^givn/changes/migrate-visual-contract-1-1-0/'; then\n  exit 1\nfi\nexit 0\n",
    )
    .expect("write rejecting pre-commit hook");
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = std::fs::metadata(&hook)
        .expect("hook metadata")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&hook, permissions).expect("make hook executable");
}
