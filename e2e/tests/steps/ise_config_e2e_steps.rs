//! E2E step definitions for the `ise-config` capability.
//!
//! The scenario drives the real `givn lint` against a project-owned Ise
//! configuration and reads its recorded output; it never imports
//! `config::ise`.

use crate::harness as common;
use crate::steps::{GivnWorld, stderr};
use cucumber::{given, then};

const ISE_CONFIG_PATH: &str = "givn/ise.yaml";

const DECLARED_ENTRIES: &str = "\
keep: [\"givn/specs/**\", \"docs/glossary.md\", \"docs/reference.md\", \"docs/arc42/02-architecture-constraints.md\"]
e2e: [\"tests/e2e\"]
source: [\"src/**\", \"tests/**\"]
";

#[given(
    "an ise-enabled project selecting opencode with an Ise configuration naming keep and e2e entries and two source roots"
)]
fn ise_enabled_project_with_declared_entries(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let enable = common::run_givn(&env, &["addons", "enable", "ise"]);
    assert!(
        enable.status.success(),
        "givn addons enable ise failed: {}",
        String::from_utf8_lossy(&enable.stderr)
    );
    std::fs::write(env.path(ISE_CONFIG_PATH), DECLARED_ENTRIES)
        .expect("write the Ise configuration fixture");
    world.env = Some(env);
}

#[then("stderr contains no Ise-configuration error")]
fn stderr_contains_no_ise_config_error(world: &mut GivnWorld) {
    let observed = stderr(world);
    assert!(
        !observed.lines().any(|line| line.starts_with("ISE  ")),
        "stderr reports an Ise-configuration schema error:\n{observed}"
    );
}

#[then("stderr contains the declared-path advisory for the keep entry")]
fn stderr_contains_the_keep_entry_advisory(world: &mut GivnWorld) {
    let observed = stderr(world);
    let expected = "the 'keep' entry declares 'docs/reference.md', which matches no path in \
                    the project";
    assert!(
        observed
            .lines()
            .any(|line| line.starts_with("[ISE  ] advisory") && line.ends_with(expected)),
        "stderr reports no keep-entry advisory:\n{observed}"
    );
}
