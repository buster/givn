//! Step definitions for the durable retained-path archive guard
//! (`require-durable-retained-paths`, regular scenarios).
//!
//! The Ise configurations are project-owned `givn/ise.yaml` files; the
//! fixtures enable `ise` after `ready_change`, which removed the change's
//! add-on lock, so no operator override is needed. The generic archive step in
//! `steps::user_runs` commits the fixture and refreshes the change receipt.

use super::archive_proof_support as support;
use crate::harness as common;
use crate::steps::GivnWorld;
use cucumber::given;
use std::fs;

fn env(world: &GivnWorld) -> &common::TestEnv {
    support::env(world)
}

fn enable_ise(world: &GivnWorld) {
    let output = common::run_givn(env(world), &["addons", "enable", "ise"]);
    assert!(
        output.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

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

#[given(regex = r#"^an effective Ise configuration whose (\w+) entry names "([^"]+)"$"#)]
fn effective_ise_config_naming_one_entry(world: &mut GivnWorld, entry_key: String, entry: String) {
    let entry_key = ise_config_entry_key(&entry_key);
    enable_ise(world);
    write_ise_config(env(world), &ise_config_naming(entry_key, &[entry]));
}
