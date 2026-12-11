//! Step definitions for the durable retained-path archive guard
//! (`require-durable-retained-paths`, regular scenarios).
//!
//! The Ise configurations are project-owned `givn/ise.yaml` files; the
//! fixtures enable `ise` after `ready_change`, which removed the change's
//! add-on lock, so no operator override is needed. The generic archive step in
//! `steps::user_runs` commits the fixture and refreshes the change receipt.

use std::fs;

use cucumber::{given, then};

use super::archive_proof_support as support;
use crate::common;
use crate::steps::GivnWorld;

fn env(world: &GivnWorld) -> &common::TestEnv {
    support::env(world)
}

fn change_id(world: &GivnWorld) -> String {
    world
        .last_change_id
        .clone()
        .expect("a change id is required")
}

/// Enable `ise` in the fixture (which also scaffolds the Ise configuration).
fn enable_ise(world: &GivnWorld) {
    let output = common::run_givn(env(world), &["addons", "enable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A complete three-key Ise configuration, empty except for one populated entry.
fn ise_config_naming(entry_key: &str, entries: &[String]) -> String {
    let mut text = String::from("# fixture Ise configuration\n");
    for key in ["keep", "e2e"] {
        if key == entry_key {
            text.push_str(&format!("{key}:\n"));
            for entry in entries {
                text.push_str(&format!("  - \"{entry}\"\n"));
            }
        } else {
            text.push_str(&format!("{key}: []\n"));
        }
    }
    text.push_str("source:\n  - \"src/**\"\n");
    text
}

fn ise_config_entry_key(entry_key: &str) -> &str {
    match entry_key {
        "keep" | "e2e" => entry_key,
        other => panic!("unknown Ise-configuration entry '{other}'"),
    }
}

fn write_ise_config(env: &common::TestEnv, content: &str) {
    fs::write(env.path("givn/ise.yaml"), content).expect("write the Ise configuration");
}

// ─── Given: Ise configurations ───────────────────────────────────────────────────

#[given(regex = r#"^an effective Ise configuration whose (\w+) entry names "([^"]+)"$"#)]
fn effective_ise_config_naming_one_entry(world: &mut GivnWorld, entry_key: String, entry: String) {
    let entry_key = ise_config_entry_key(&entry_key);
    enable_ise(world);
    write_ise_config(env(world), &ise_config_naming(entry_key, &[entry]));
}

#[given(
    regex = r#"^an effective Ise configuration whose keep entry names 21 paths under "([^"]+)"$"#
)]
fn effective_ise_config_naming_twenty_one_paths(world: &mut GivnWorld, directory: String) {
    enable_ise(world);
    let mut entries = Vec::new();
    for index in 1..=21 {
        let path = format!("{directory}limit-{index:02}.md");
        let target = support::project_base(world).join(&path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("create the limit directory");
        }
        fs::write(&target, format!("limit {index}\n")).expect("write the limit file");
        entries.push(path);
    }
    write_ise_config(env(world), &ise_config_naming("keep", &entries));
}

/// An Ise configuration whose `e2e` entry and `source:` root overlap.
fn ise_config_overlapping(e2e: &str, source: &str) -> String {
    let mut text = String::from("# fixture Ise configuration\nkeep: []\n");
    text.push_str(&format!("e2e:\n  - \"{e2e}\"\n"));
    text.push_str(&format!("source:\n  - \"{source}\"\n"));
    text
}

#[given("the change enables ise and the Ise configuration is removed")]
fn ise_enabled_without_ise_config(world: &mut GivnWorld) {
    enable_ise(world);
    fs::remove_file(env(world).path("givn/ise.yaml")).expect("remove the Ise configuration");
}

#[given(
    regex = r#"^an effective Ise configuration that declares "([^"]+)" and replaces "([^"]+)"$"#
)]
fn effective_ise_config_overlapping(world: &mut GivnWorld, e2e: String, source: String) {
    enable_ise(world);
    write_ise_config(env(world), &ise_config_overlapping(&e2e, &source));
    let target = env(world).path(&format!("{e2e}/case.py"));
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).expect("create the e2e directory");
    }
    fs::write(target, "print('e2e')\n").expect("write the e2e test");
}

#[given("an effective but malformed Ise configuration")]
fn effective_but_malformed_ise_config(world: &mut GivnWorld) {
    enable_ise(world);
    let text = "keep: []\ne2e: []\nsource: []\nunknown_key: []\n";
    write_ise_config(env(world), text);
}

#[given(regex = r#"^an Ise configuration whose (\w+) entry names "([^"]+)" while ise is off$"#)]
fn ise_config_while_ise_is_off(world: &mut GivnWorld, entry_key: String, entry: String) {
    let entry_key = ise_config_entry_key(&entry_key);
    write_ise_config(env(world), &ise_config_naming(entry_key, &[entry]));
}

#[given("the change's add-on lock records ise true")]
fn change_lock_records_ise_true(world: &mut GivnWorld) {
    let id = change_id(world);
    fs::write(
        env(world).path(&format!("givn/changes/{id}/config-lock.yaml")),
        "version: 1\naddons:\n  ise: true\noverrides: []\n",
    )
    .expect("write the change's add-on lock");
}

// ─── Then: refusal shape ───────────────────────────────────────────────────

#[then("stderr says the archive moves a declared retained path")]
fn stderr_says_a_declared_retained_path_moves(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    assert!(
        stderr.contains("a declared retained path is moved by this archive"),
        "stderr does not say a declared retained path moves: {stderr}"
    );
}

#[then("stderr lists 20 declared retained paths")]
fn stderr_lists_twenty_retained_paths(world: &mut GivnWorld) {
    let stderr = crate::steps::stderr(world);
    let listed = stderr
        .lines()
        .filter(|line| line.trim_start().starts_with("- keep entry '"))
        .count();
    assert_eq!(
        listed, 20,
        "stderr lists {listed} declared retained paths, not 20: {stderr}"
    );
}

#[then("the change directory has no pending archive receipt")]
fn change_directory_has_no_pending_receipt(world: &mut GivnWorld) {
    let id = change_id(world);
    let receipt = support::project_base(world)
        .join(format!("givn/changes/{id}"))
        .join(givn::proof::RECEIPT_FILE);
    assert!(
        !receipt.exists(),
        "the change directory carries a pending archive receipt: {}",
        receipt.display()
    );
}
