//! Fixture builders for the declared `e2e` boundary scenarios.
//!
//! Every fixture is a real initialized Givn project with one committed change
//! whose `config-lock.yaml` records `ise: true`. The scenario drives the built
//! binary with `givn check tasks`; no step imports a Givn module.

use crate::common;
use crate::steps::GivnWorld;

pub(crate) const CHANGE_ID: &str = "ise-boundary";

/// What the scenario's Given wrote, for the assertion steps to name.
#[derive(Debug, Default)]
pub(crate) struct FixtureState {
    pub(crate) declared_entry: Option<String>,
    pub(crate) source_roots: Vec<String>,
}

pub(crate) fn env(world: &GivnWorld) -> &common::TestEnv {
    world
        .env
        .as_ref()
        .expect("a fixture project is required first")
}

/// The fixture's recorded state; every Given installs one.
pub(crate) fn state(world: &GivnWorld) -> &FixtureState {
    world
        .ise_boundary
        .as_ref()
        .expect("an ise boundary fixture is required first")
}

/// An initialized Git project with one change whose lock has `ise` effective,
/// a proposal, and a delta feature with no `@wip` scenario, so the change
/// check reaches its boundary preflight.
pub(crate) fn ise_change(world: &mut GivnWorld) {
    let env = common::make_init_root();
    world.env = Some(env);
    // The lock records the change-time value; the project must also keep the
    // addon enabled, because a project-wide off now dominates the lock.
    crate::steps::template_conditional_rendering_support::set_addon(world, "ise", true);
    let env = world.env.as_ref().expect("the fixture project");
    let change = env.path(&format!("givn/changes/{CHANGE_ID}"));
    std::fs::create_dir_all(change.join("specs/verify-change")).expect("create the delta specs");
    std::fs::write(
        change.join("config-lock.yaml"),
        "version: 1\naddons:\n  ise: true\noverrides: []\n",
    )
    .expect("write the change lock");
    std::fs::write(
        change.join("proposal.md"),
        "# Proposal: ise boundary fixture\n\n## Behavior change:\n\n- The boundary is checked.\n",
    )
    .expect("write the proposal");
    std::fs::write(
        change.join("specs/verify-change/givn-workflow-enforcement.feature"),
        "@givn.delta @gvn-workflow-enforcement\nFeature: givn Workflow Enforcement\n\n  \
         @givn.added\n  Scenario: A fixture delta scenario passes\n    Given a fixture precondition\n    \
         Then a fixture result\n",
    )
    .expect("write the delta feature");
    world.ise_boundary = Some(FixtureState::default());
}

/// Write the Ise configuration and record the entries the assertions name.
pub(crate) fn declare(world: &mut GivnWorld, e2e: &[&str], source: &[&str]) {
    let list = |values: &[&str]| {
        values
            .iter()
            .map(|value| format!("\"{value}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    std::fs::write(
        env(world).path("givn/ise.yaml"),
        format!(
            "keep: []\ne2e: [{}]\nsource: [{}]\n",
            list(e2e),
            list(source),
        ),
    )
    .expect("write the Ise configuration");
    let state = world
        .ise_boundary
        .as_mut()
        .expect("an ise boundary fixture is required first");
    state.declared_entry = e2e.first().map(|entry| (*entry).to_string());
    state.source_roots = source.iter().map(|root| (*root).to_string()).collect();
}

pub(crate) fn write_file(world: &GivnWorld, relative: &str, content: &str) {
    let path = env(world).path(relative);
    std::fs::create_dir_all(path.parent().expect("a fixture file has a parent"))
        .expect("create the fixture directory");
    std::fs::write(path, content).expect("write the fixture file");
}

/// Commit every file the Given wrote, so the fixture is the committed state a
/// developer runs the change check from.
pub(crate) fn commit(world: &GivnWorld) {
    common::commit_fixture(env(world));
}

/// The change directory of the fixture project.
pub(crate) fn change_path(world: &GivnWorld) -> std::path::PathBuf {
    env(world).path(&format!("givn/changes/{CHANGE_ID}"))
}

/// Write an executable fixture script at the project root.
pub(crate) fn write_executable(world: &GivnWorld, relative: &str, content: &str) {
    let path = env(world).path(relative);
    std::fs::write(&path, content).expect("write the fixture script");
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = std::fs::metadata(&path)
        .expect("fixture script metadata")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&path, permissions).expect("make the fixture script executable");
}

/// Point both verify commands at the fixture runner and record the E2E
/// command.
fn write_verify_commands(world: &mut GivnWorld, command: &str, e2e_command: &str) {
    common::write_commands_yaml(
        &env(world).path("givn/commands.yaml"),
        &format!("verify:\n  command: \"{command}\"\n  e2e_command: \"{e2e_command}\"\n"),
    );
}

/// A fixture runner that writes one passing scenario.
const PASSING_RUNNER: &str = "#!/bin/sh\n\
     printf '{\"total\":1,\"passed\":1,\"failed\":0,\"skipped\":0}\\n' \
     > \"$GIVN_RESULT_FILE\"\n";

/// Point both verify commands at fake runners: the regular command writes one
/// passing scenario. The E2E command is never invoked by these fixtures.
pub(crate) fn write_scoped_runners(world: &mut GivnWorld) {
    write_executable(world, "emit-change-result.sh", PASSING_RUNNER);
    write_verify_commands(
        world,
        "./emit-change-result.sh",
        "./emit-change-result.sh tests/e2e",
    );
}

/// A Python project with `e2e: ["tests/e2e"]`, `source: ["src/**"]`, and no
/// package manifest.
pub(crate) fn ise_python_change_ready_for_verification(world: &mut GivnWorld) {
    ise_change(world);
    declare(world, &["tests/e2e"], &["src/**"]);
    write_file(
        world,
        "tests/e2e/test_app.py",
        "def test_ok():\n    assert True\n",
    );
    write_file(world, "src/app.py", "print('app')\n");
    assert!(
        !env(world).path("Cargo.toml").exists(),
        "the Python fixture must not carry a Cargo manifest"
    );
    write_scoped_runners(world);
    commit(world);
}

/// An `ise`-effective change whose declared `e2e` entry matches no project
/// path.
pub(crate) fn ise_change_with_missing_e2e_path(world: &mut GivnWorld) {
    ise_change(world);
    declare(world, &["tests/e2e"], &[]);
    write_scoped_runners(world);
    commit(world);
}

/// An `ise`-effective change whose Ise configuration cannot be read.
pub(crate) fn ise_change_with_unreadable_ise_config(world: &mut GivnWorld) {
    ise_change(world);
    write_file(world, "givn/ise.yaml", "e2e: [\"tests/e2e\"\n");
    write_scoped_runners(world);
    commit(world);
}

/// An `ise`-effective change whose declared `e2e` path is the project root
/// and whose `source:` root sits beneath it.
pub(crate) fn ise_change_with_source_under_e2e(world: &mut GivnWorld) {
    ise_change(world);
    declare(world, &["."], &["src/**"]);
    write_file(world, "src/lib.py", "print('app')\n");
    write_scoped_runners(world);
    commit(world);
}

/// An `ise`-effective adopted rebuild whose retained corpus sits at the configured
/// `verify.features_path` instead of the default `givn/specs`.
pub(crate) fn ise_ship_change_with_features_path(world: &mut GivnWorld, features_path: &str) {
    ise_ship_change(world, "every");
    let env = env(world);
    let source = env.path("givn/specs/demo-cap/demo-cap.feature");
    let target = env.path(&format!("{features_path}/demo-cap/demo-cap.feature"));
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).expect("create the configured corpus directory");
    }
    std::fs::rename(&source, &target).expect("move the retained corpus");
    std::fs::remove_dir(env.path("givn/specs/demo-cap")).ok();
    let config =
        std::fs::read_to_string(env.path("givn/ise.yaml")).expect("read the Ise configuration");
    std::fs::write(
        env.path("givn/ise.yaml"),
        config.replace(
            "keep: [\"givn/specs/**\"]",
            &format!("keep: [\"{features_path}/**\"]"),
        ),
    )
    .expect("update the Ise configuration");
    let commands =
        std::fs::read_to_string(env.path("givn/commands.yaml")).expect("read the commands file");
    std::fs::write(
        env.path("givn/commands.yaml"),
        commands.replace(
            "e2e_command: \"./emit-component.sh tests/e2e\"\n",
            &format!(
                "e2e_command: \"./emit-component.sh tests/e2e\"\n  features_path: \"{features_path}\"\n"
            ),
        ),
    )
    .expect("configure the feature path");
    commit(world);
}

/// An `ise`-effective change that declares no behavior change, explicitly skips
/// specs, and has no `givn/ise.yaml`, so only the boundary preflight
/// can refuse it.
pub(crate) fn ise_change_without_behavior_change(world: &mut GivnWorld) {
    ise_change(world);
    let change = change_path(world);
    std::fs::write(
        change.join("proposal.md"),
        "# Proposal: ise-boundary\n\nBehavior change: none\n",
    )
    .expect("write the no-behavior-change proposal");
    std::fs::write(change.join(".givn-skip"), "specs\n").expect("write the specs skip");
    std::fs::remove_file(change.join("specs/verify-change/givn-workflow-enforcement.feature"))
        .expect("remove the delta feature");
    commit(world);
}

/// An `ise`-effective adopted rebuild: no behavior change, a specs skip,
/// `Rebuild outcome: adopt`, and two retained component scenarios under
/// `givn/specs`. `runner` selects what the fixture runner reports:
/// `every` (2), `one` (1), or `none` (exit 0 without a result file).
pub(crate) fn ise_ship_change(world: &mut GivnWorld, runner: &str) {
    ise_change(world);
    let change = change_path(world);
    std::fs::write(
        change.join("proposal.md"),
        "# Proposal: ise-boundary\n\n## Behavior Change\n\nBehavior change: none\n",
    )
    .expect("write the adopted-rebuild proposal");
    std::fs::write(change.join(".givn-skip"), "specs\n").expect("write the specs skip");
    std::fs::remove_file(change.join("specs/verify-change/givn-workflow-enforcement.feature"))
        .expect("remove the delta feature");
    std::fs::write(
        change.join("design.md"),
        "# Design\n\nRebuild scope: system\nRebuild access: working-tree\nRebuild outcome: adopt\n",
    )
    .expect("write the adopted-rebuild design");
    write_file(
        world,
        "givn/ise.yaml",
        "keep: [\"givn/specs/**\"]\ne2e: [\"tests/e2e\"]\nsource: []\n",
    );
    write_file(world, "tests/e2e/run.py", "print('acceptance')\n");
    write_file(
        world,
        "givn/specs/demo-cap/demo-cap.feature",
        "Feature: Retained corpus\n\n  Scenario: The first retained scenario\n    \
         Given a fixture precondition\n    Then a fixture result\n\n  \
         Scenario: The second retained scenario\n    Given a fixture precondition\n    \
         Then a fixture result\n",
    );
    let total = match runner {
        "every" => 2,
        "one" => 1,
        "none" => 0,
        other => panic!("unknown adopted-rebuild runner '{other}'"),
    };
    let script = format!(
        "#!/bin/sh\n\
         case \"${{GIVN_FEATURES:-}}\" in\n\
         \x20 *givn/changes/*) total=1 ;;\n\
         \x20 *) total={total} ;;\n\
         esac\n\
         if [ \"$total\" -gt 0 ]; then\n\
         \x20 printf '{{\"total\":%s,\"passed\":%s,\"failed\":0,\"skipped\":0}}\\n' \
         \"$total\" \"$total\" > \"$GIVN_RESULT_FILE\"\n\
         fi\n\
         exit 0\n"
    );
    write_executable(world, "emit-component.sh", &script);
    write_verify_commands(
        world,
        "./emit-component.sh",
        "./emit-component.sh tests/e2e",
    );
    commit(world);
}

/// An `ise`-effective adopted rebuild that keeps one delta scenario plus two
/// retained component scenarios. The runner reports one scenario for a path
/// under `givn/changes/` and two for `givn/specs`, so the two subjects are
/// distinct.
pub(crate) fn ise_ship_change_with_delta(world: &mut GivnWorld) {
    ise_change(world);
    std::fs::write(
        change_path(world).join("design.md"),
        "# Design\n\nRebuild scope: system\nRebuild access: working-tree\nRebuild outcome: adopt\n",
    )
    .expect("write the delta adopted-rebuild design");
    write_file(
        world,
        "givn/ise.yaml",
        "keep: [\"givn/specs/**\"]\ne2e: [\"tests/e2e\"]\nsource: []\n",
    );
    write_file(world, "tests/e2e/run.py", "print('acceptance')\n");
    write_file(
        world,
        "givn/specs/demo-cap/demo-cap.feature",
        "Feature: Retained corpus\n\n  Scenario: The first retained scenario\n    \
         Given a fixture precondition\n    Then a fixture result\n\n  \
         Scenario: The second retained scenario\n    Given a fixture precondition\n    \
         Then a fixture result\n",
    );
    write_executable(
        world,
        "emit-two-subjects.sh",
        "#!/bin/sh\n\
         case \"${GIVN_FEATURES:-}\" in\n\
         \x20 *givn/specs*) total=2 ;;\n\
         \x20 *) total=1 ;;\n\
         esac\n\
         printf '{\"total\":%s,\"passed\":%s,\"failed\":0,\"skipped\":0}\\n' \
         \"$total\" \"$total\" > \"$GIVN_RESULT_FILE\"\n",
    );
    write_verify_commands(
        world,
        "./emit-two-subjects.sh",
        "./emit-two-subjects.sh tests/e2e",
    );
    commit(world);
}

/// The same ready change with the lock recording `ise: false`, so no
/// Ise configuration is read and no boundary preflight runs.
pub(crate) fn change_ready_for_verification_without_ise(world: &mut GivnWorld) {
    ise_change(world);
    std::fs::write(
        change_path(world).join("config-lock.yaml"),
        "version: 1\naddons:\n  ise: false\noverrides: []\n",
    )
    .expect("write the ise-off lock");
    write_scoped_runners(world);
    commit(world);
}
