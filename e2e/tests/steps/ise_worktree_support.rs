//! Fixture builders shared by the working-tree rebuild scenarios.
//!
//! The builders create real Git and Fossil projects, declarations, revisions,
//! and dirty states; the steps drive the built binary and read the fixture
//! tree. No builder imports the `ise` module.

use cucumber::given;

use crate::harness as common;
use crate::steps::GivnWorld;

/// The tracked declaration every fixture writes.
pub(crate) const ISE_CONFIG_PATH: &str = "givn/ise.yaml";
/// The standard Git declaration's retained feature.
pub(crate) const DEMO_FEATURE_PATH: &str = "givn/specs/demo.feature";
pub(crate) const DEMO_FEATURE_CONTENT: &str =
    "Feature: demo\n  Scenario: demo\n    Given nothing\n";

/// Per-scenario state for the working-tree rebuild fixtures.
#[derive(Debug, Default)]
pub(crate) struct IseWorktreeState {
    /// The revision the base check passes to `--since`.
    pub(crate) base_revision: Option<String>,
}

impl IseWorktreeState {
    pub(crate) fn base_revision(&self) -> &str {
        self.as_revision()
    }

    fn as_revision(&self) -> &str {
        self.base_revision
            .as_deref()
            .expect("the Given committed a revision")
    }
}

/// The standard Git declaration: a retained feature, one definition, one
/// End-to-end runner, and `src/**` as the replaceable source.
pub(crate) const GIT_ISE_CONFIG: &str = "keep: [\"givn/specs/**\", \"docs/glossary.md\"]\n\
e2e: [\"tests/e2e\"]\n\
source: [\"src/**\"]\n";

pub(crate) const DEFINITIONS_ISE_CONFIG: &str = "keep: [\"docs/glossary.md\"]\n\
e2e: []\n\
source: [\"src/**\"]\n";

/// The declaration whose `e2e` and `source:` entries overlap.
pub(crate) const OVERLAP_ISE_CONFIG: &str = "keep: []\n\
e2e: [\"tests/e2e\"]\n\
source: [\"tests/**\"]\n";

/// The Fossil declaration: a retained feature, the End-to-end runner, and
/// `service/**` as the replaceable source.
pub(crate) const FOSSIL_ISE_CONFIG: &str = "keep: [\"givn/specs/**\"]\n\
e2e: [\"tests/e2e\"]\n\
source: [\"service/**\"]\n";

/// A bare Git project with `ise` enabled and the given declaration written but
/// uncommitted.
pub(crate) fn git_project(declaration: &str) -> common::TestEnv {
    let env = common::make_bare_root();
    common::git_init(&env);
    std::fs::write(env.path(".git/info/exclude"), "givn/config.yaml\n")
        .expect("write the Git exclude fixture");
    prepare(&env, declaration, true);
    env
}

/// A bare Git project with `ise` enabled and no declaration at all.
pub(crate) fn git_project_without_ise_config() -> common::TestEnv {
    let env = common::make_bare_root();
    common::git_init(&env);
    std::fs::write(env.path(".git/info/exclude"), "givn/config.yaml\n")
        .expect("write the Git exclude fixture");
    std::fs::create_dir_all(env.path("givn")).expect("create givn/");
    std::fs::write(
        env.path("givn/config.yaml"),
        format!(
            "givn_config_version: \"{}\"\naddons:\n  ise: true\n  clean-trunk: false\n",
            common::binary::product_version()
        ),
    )
    .expect("write the fixture config");
    env
}

/// A bare Fossil checkout with `ise` enabled and the given declaration written
/// but uncommitted.
pub(crate) fn fossil_project(declaration: &str) -> common::TestEnv {
    let env = common::make_fossil_root_bare();
    prepare(&env, declaration, true);
    env
}

/// Write the add-on config and the declaration; `ise` is the only variable so
/// the refusal fixtures stay attributable.
pub(crate) fn prepare(env: &common::TestEnv, declaration: &str, ise: bool) {
    std::fs::create_dir_all(env.path("givn")).expect("create givn/");
    std::fs::write(
        env.path("givn/config.yaml"),
        format!(
            "givn_config_version: \"{}\"\naddons:\n  ise: {ise}\n  clean-trunk: false\n",
            common::binary::product_version()
        ),
    )
    .expect("write the fixture config");
    std::fs::write(env.path(ISE_CONFIG_PATH), declaration).expect("write the declaration fixture");
}

/// Write one fixture file, creating its parent directories.
pub(crate) fn write_file(env: &common::TestEnv, path: &str, content: &str) {
    let target = env.path(path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).expect("create the fixture parent directory");
    }
    std::fs::write(&target, content).expect("write the fixture file");
}

/// Write every fixture file, commit them all, and record the base revision.
pub(crate) fn commit_files(world: &mut GivnWorld, files: &[(&str, &str)]) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    for (path, content) in files {
        write_file(env, path, content);
    }
    let revision = match env.backend() {
        common::BackendKind::Git => {
            common::git_commit_all(env, "fixture: working-tree rebuild");
            git_head(env)
        }
        common::BackendKind::Fossil => {
            common::fossil_commit_all(env, "fixture: working-tree rebuild");
            fossil_head(env)
        }
    };
    world.ise_worktree.base_revision = Some(revision);
}

/// The current Git revision.
pub(crate) fn git_head(env: &common::TestEnv) -> String {
    let output = common::git(env, &["rev-parse", "HEAD"]);
    assert!(
        output.status.success(),
        "git rev-parse HEAD failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// The current Fossil check-in.
pub(crate) fn fossil_head(env: &common::TestEnv) -> String {
    let output = common::fossil(env, &["info"]);
    assert!(
        output.status.success(),
        "fossil info failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.lines()
        .find_map(|line| line.strip_prefix("checkout:"))
        .and_then(|rest| rest.split_whitespace().next())
        .expect("fossil info reports the checkout")
        .to_string()
}

/// The literal directory of the declaration's first `source:` entry.
pub(crate) fn source_root(env: &common::TestEnv) -> String {
    let declaration =
        std::fs::read_to_string(env.path(ISE_CONFIG_PATH)).expect("read the declaration");
    let after = declaration
        .split_once("source:")
        .expect("the declaration has a source key")
        .1;
    let start = after.find('"').expect("the source entry is quoted") + 1;
    let end = after[start..]
        .find('"')
        .expect("the source entry is quoted")
        + start;
    after[start..end]
        .trim_end_matches("/**")
        .trim_end_matches('/')
        .to_string()
}

/// Delete every file under the declaration's first `source:` root and write
/// one replacement, simulating a rebuild in the working tree.
pub(crate) fn rebuild_source(env: &common::TestEnv) {
    let root = source_root(env);
    let directory = env.path(&root);
    if directory.is_dir() {
        std::fs::remove_dir_all(&directory).expect("remove the replaceable source");
    }
    write_file(
        env,
        &format!("{root}/rebuilt.py"),
        "def rebuilt():\n    return 2\n",
    );
}

/// The quoted values of a step's path list.
pub(crate) fn quoted_paths(rest: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut remaining = rest;
    while let Some(start) = remaining.find('"') {
        let after = &remaining[start + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        paths.push(after[..end].to_string());
        remaining = &after[end + 1..];
    }
    paths
}

// --- Given -----------------------------------------------------------------

#[given(regex = r#"^the committed revision holds (.+)$"#)]
fn committed_revision_holds(world: &mut GivnWorld, list: String) {
    let paths = quoted_paths(&list);
    let files: Vec<(String, String)> = paths
        .into_iter()
        .map(|path| {
            let content = if path.ends_with(".feature") {
                DEMO_FEATURE_CONTENT.to_string()
            } else if path.ends_with(".md") {
                "glossary\n".to_string()
            } else {
                "fixture content\n".to_string()
            };
            (path, content)
        })
        .collect();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, content)| (path.as_str(), content.as_str()))
        .collect();
    commit_files(world, &borrowed);
}

#[given(regex = r#"^the developer edits "([^"]+)" in the working tree$"#)]
fn developer_edits(world: &mut GivnWorld, path: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let target = env.path(&path);
    let mut content = std::fs::read_to_string(&target).expect("read the edited file");
    content.push_str("\n# edited in the working tree\n");
    std::fs::write(&target, content).expect("write the edited file");
}

// --- support reused by the capability modules -------------------------------

/// The fixture project root.
pub(crate) fn project_env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

/// Whether a path exists under the fixture root.
pub(crate) fn exists(env: &common::TestEnv, path: &str) -> bool {
    std::fs::symlink_metadata(env.path(path)).is_ok()
}

/// The build-input Ise configuration used by the `ise-config`
/// scenarios.
pub(crate) fn build_input_ise_config(e2e: &str) -> String {
    format!(
        "keep: [\"givn/specs/**\", \"assets/instructions/ise.md\", \
         \"assets/templates/glossary.md\", \"Cargo.toml\", \"Cargo.lock\", \
         \"rust-toolchain.toml\"]\n\
         e2e: [{e2e}]\n\
         source: [\"src/**\"]\n"
    )
}

/// Write the six build-input files the declaration retains.
pub(crate) fn write_build_inputs(env: &common::TestEnv) {
    for (path, content) in [
        (
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
        ),
        ("Cargo.lock", "version = 4\n"),
        ("rust-toolchain.toml", "[toolchain]\nchannel = \"1.97.1\"\n"),
        ("assets/templates/glossary.md", "glossary template\n"),
        ("assets/instructions/ise.md", "ise instruction\n"),
        (DEMO_FEATURE_PATH, DEMO_FEATURE_CONTENT),
        ("src/main.rs", "fn main() {}\n"),
    ] {
        write_file(env, path, content);
    }
}
