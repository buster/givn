//! Gherkin step definitions for givn's executable specs.
//!
//! These bindings are executed by the `features_runner` test binary against
//! the `.feature` files under `givn/specs/`. The `.feature` file is the sole
//! source of scenario identity — there is no parallel `#[test]` file.

use std::process::Output;

use cucumber::{World, gherkin::Step, given, then, when};

use crate::common;

pub mod addon_artifact_report_steps;
pub mod adr_qualification_gate_steps;
pub mod agent_activity_reporting_steps;
pub mod arc42_review_alignment_steps;
pub mod archive_proof_steps;
pub mod archive_proof_support;
/// Per-scenario state for the cucumber runner. A fresh `Default` instance is
/// constructed for each scenario.
pub mod change_strategy_steps;
pub mod choose_project_license_steps;
pub mod clean_replaceable_source_steps;
pub mod clean_trunk_archive_steps;
pub mod clean_trunk_new_steps;
pub mod config_version_gate_steps;
pub mod coverage_readme_example_steps;
pub mod coverage_script_workflow_steps;
pub mod deduplicate_change_dir_detection_steps;
pub mod default_all_addons_steps;
pub mod default_rebuild_steps;
pub mod default_rebuild_support;
pub mod development_record_steps;
pub mod development_report_steps;
// Fixture vocabulary shared with the `e2e` acceptance package: a helper no
// component scenario reaches is retained so both tiers keep one vocabulary and
// the fixture builders stay comparable line for line. The scenarios, not the
// item list, are the acceptance authority.
pub mod check_frozen_specification_steps;
pub mod claude_settings_support;
#[allow(dead_code)]
pub mod development_timeline_support;
pub mod enable_optional_addons_ise_steps;
pub mod enforce_post_merge_e2e_gate_steps;
pub mod extract_coverage_gate_steps;
pub mod fix_domain_modeling_skill_trigger_steps;
pub mod fix_uppercase_checkbox_parsing_steps;
pub mod grouped_merge_steps;
pub mod init_agent_target_selection_steps;
pub mod initialize_a_project_steps;
pub mod instruction_extension_steps;
pub mod instruction_integrity_steps;
pub mod interaction_projection_steps;
pub mod ise_boundary_support;
pub mod ise_config_health_steps;
pub mod ise_config_steps;
#[allow(dead_code)]
pub mod ise_worktree_support;
pub mod knowledge_ideation_isolation_steps;
pub mod knowledge_vault_steps;
#[allow(dead_code)]
pub mod llm_attribution_e2e_steps;
#[allow(dead_code)]
pub mod llm_attribution_installation_steps;
pub mod llm_attribution_steps;
pub mod local_only_rules_steps;
pub mod outline_report_steps;
pub mod outline_report_support;
pub mod preserve_docstrings_on_archive_steps;
pub mod prose_consolidation_steps;
pub mod readme_coverage_badge_steps;
pub mod readme_enforcement_steps;
pub mod rebuild_finding_steps;
pub mod release_0_3_0_steps;
#[allow(dead_code)]
pub mod release_steps;
pub mod remove_dead_skip_list_code_steps;
pub mod repository_ownership_fixtures_steps;
pub mod repository_ownership_fixtures_support;
pub mod require_durable_retained_paths_steps;
pub mod require_merged_step_definitions_steps;
pub mod review_disposition_gates_steps;
pub mod run_command_steps;
pub mod run_declaration_fixtures_support;
pub mod run_execution_steps;
pub mod run_execution_support;
pub mod run_readme_steps;
pub mod run_upgrade_steps;
pub mod scenario_coverage_steps;
pub mod scm_backend_selection_steps;
pub mod screen_descriptions_steps;
pub mod screen_reference_promotion_steps;
pub mod serve_extended_rules_steps;
pub mod skill_rewrites_steps;
pub mod spec_discovery_deterministic_steps;
pub mod spec_overlap_gates_steps;
pub mod template_conditional_rendering_steps;
pub mod template_conditional_rendering_support;
pub mod user_interface_declaration_steps;
pub mod validate_artifact_id_input_steps;
pub mod validate_change_id_input_steps;
pub mod verify_rebuild_visuals_steps;
pub mod visual_approval_steps;
pub mod visual_contract_migration_steps;
#[allow(dead_code)]
pub mod visual_contract_support;
pub mod visual_design_contract_steps;
pub mod visual_diff_report_steps;
pub mod visual_reference_step_steps;
pub mod visual_review_gate_steps;
pub mod visual_tokens_steps;
pub mod workflow_enforcement_steps;

#[derive(Debug, Default, World)]
pub struct GivnWorld {
    /// The scenario currently executing, set by the runner's before hook.
    pub(crate) scenario_title: Option<String>,
    /// The temp project root (init'd or bare) for this scenario.
    env: Option<common::TestEnv>,
    /// State for the commit-attribution scenarios.
    pub(crate) git_attribution: Option<llm_attribution_steps::GitAttributionState>,
    /// State for the generated OpenCode attribution integration scenario.
    /// State for the generated Claude attribution integration scenario.
    /// State for the generated omp attribution integration scenarios.
    /// State for the generated Maki attribution integration scenarios.
    /// State for the generated agent-integration scenarios.
    pub(crate) opencode_plugin: Option<llm_attribution_e2e_steps::OpencodePluginState>,
    /// State for the generated agent-integration scenarios.
    pub(crate) claude_attribution: Option<llm_attribution_e2e_steps::ClaudeAttributionState>,
    /// State for the generated agent-integration scenarios.
    pub(crate) omp_attribution: Option<llm_attribution_e2e_steps::OmpAttributionState>,
    /// State for the generated agent-integration scenarios.
    pub(crate) maki_attribution: Option<llm_attribution_e2e_steps::MakiAttributionState>,
    /// Captured stdout/stderr/exit of the last `givn` invocation.
    last_output: Option<Output>,
    /// Git index bytes recorded before a read-only clean-state check.
    pub(crate) recorded_git_index: Option<Vec<u8>>,
    /// Output from the previous command in a parity scenario.
    pub(crate) previous_output: Option<Output>,
    /// The change id parsed from the last `givn new <id>` command, for steps
    /// that refer to "the proposal.md" without naming the path.
    last_change_id: Option<String>,
    /// The command name of the last `givn` invocation (`status`, `new`, …),
    /// for steps that assert on "that command".
    last_command: Option<String>,
    /// Override content written by the override Given step, for the
    /// "equals the project override content byte for byte" step.
    override_content: Option<String>,
    /// Successful overlay result (for config-overlay characterization).
    overlay_manifest: Option<givn::config::manifest::Manifest>,
    /// Overlay error message (for config-overlay characterization).
    overlay_error: Option<String>,
    /// Real project root for license check scenarios.
    project_root: Option<std::path::PathBuf>,
    /// License check state.
    license_state: choose_project_license_steps::LicenseState,
    /// Combined output captured by a multi-command guidance scenario.
    pub(crate) additional_output: Option<String>,
    /// Instruction-reference check state: the graded served texts, the
    /// findings, the fixture's manifest artifact ids, and its active change.
    pub(crate) instruction_sources: Vec<common::instruction_references::InstructionSource>,
    pub(crate) instruction_findings: Vec<common::instruction_references::IdFinding>,
    pub(crate) instruction_artifacts: std::collections::BTreeSet<String>,
    pub(crate) instruction_change: Option<String>,
    /// Findings from the last run-declaration validation.
    pub(crate) run_findings: Vec<givn::cli::run_block::RunFinding>,
    /// Reserved fixed port written into the fixture's run declaration.
    pub(crate) run_fixed_port: Option<u16>,
    /// Caller-provided port handed to `givn run --port`.
    pub(crate) run_caller_port: Option<u16>,
    /// The start command declared by the fixture's run declaration.
    pub(crate) run_declared_command: Option<String>,
    /// In-flight readiness probe for the in-process probe scenarios.
    pub(crate) run_probe: Option<ProbeJob>,
    /// Canned HTTP responder for the probe scenarios.
    pub(crate) run_responder: Option<run_execution_support::Responder>,
    /// In-process `givn run` execution for the SIGTERM scenario.
    pub(crate) run_inproc: Option<run_execution_support::InProcStart>,
    /// Marker file the fixture writes when it receives a signal.
    /// The run managed block text produced by the render step.
    pub(crate) run_rendered_block: Option<String>,
    /// Commands-file content captured before the backfill ran.
    pub(crate) run_commands_before: Option<String>,
    /// Whether the backfill applied a change to the commands file.
    pub(crate) run_backfill_applied: Option<bool>,
    /// Git commit hash captured before a second upgrade.
    /// Git commit hash captured before a second upgrade.
    pub(crate) run_prev_commit: Option<String>,
    /// Working directory override for the next `givn` invocation (nested
    /// project scenario); `None` means the fixture root.
    pub(crate) cwd_override: Option<std::path::PathBuf>,
    /// Fixture state for the declared e2e boundary scenarios.
    pub(crate) ise_boundary: Option<ise_boundary_support::FixtureState>,
    /// Skip the generic archive auto-commit for fixtures that intentionally
    /// present a dirty or hook-rejecting worktree.
    pub(crate) skip_auto_commit: bool,
    /// Take the tree snapshot right before the next invocation, after every
    /// Given has finished writing, for the no-mutation assertion.
    pub(crate) snapshot_on_run: bool,
    /// State for the SCM backend selection scenarios.
    pub(crate) scm_fixture: scm_backend_selection_steps::ScmFixture,
    /// State for the release-truth changelog and guard scenarios.
    pub(crate) release: release_steps::ReleaseState,
    /// State for the `development-record` scenarios (record fixtures read
    /// through `development_timeline_support`).
    // Skeleton (tasks.md S3): the slot exists before the capability's first
    // step reads it; that scenario removes this allowance.
    #[allow(dead_code)]
    pub(crate) development_record: Option<development_record_steps::DevelopmentRecordState>,
    /// State for the `agent-activity-reporting` scenarios (reporter payloads
    /// handed to the intake).
    #[allow(dead_code)]
    pub(crate) agent_activity_reporting:
        Option<agent_activity_reporting_steps::AgentActivityReportingState>,
    /// State for the `development-report` scenarios (the generated report and
    /// the record its Given seeded).
    pub(crate) development_report: Option<development_report_steps::DevelopmentReportState>,
    /// State for the `@e2e` `development-record` scenarios: the parsed
    /// machine-readable record the scenario's own read printed.
    /// State for the `@e2e` `agent-activity-reporting` scenarios: the output of
    /// the reporter run the scenario drove through its real entry point.
    /// Snapshot of a pending receipt taken by a fixture, for the
    /// "receipt is unchanged" assertion.
    pub(crate) archive_receipt_snapshot: Option<String>,
    /// Keep a deliberately missing or stale change-scoped review receipt.
    pub(crate) skip_receipt_autowrite: bool,
    /// Number of change-suite invocations recorded before a review/archive run.
    pub(crate) verification_invocations_before: Option<usize>,
    /// The tested-content boundary a stale-receipt outline example changed.
    pub(crate) changed_boundary: Option<String>,
    /// The verification invocation log before an archive run.
    pub(crate) verification_log_before: Option<String>,
    /// State for the `@e2e` `development-report` scenarios: the generated
    /// report and the browser the browser scenarios drive.
    #[allow(dead_code)] // Tasks E5–E9 read it.
    /// State for the `ise-config` scenarios.
    pub(crate) ise_config: ise_config_steps::IseConfigState,
    /// State for the working-tree rebuild scenarios.
    pub(crate) ise_worktree: ise_worktree_support::IseWorktreeState,
    /// State for the enforced default-rebuild scenarios.
    pub(crate) default_rebuild: Option<default_rebuild_support::State>,
    /// State for the declared visual interface contract scenarios.
    pub(crate) visual_contract: visual_contract_support::VisualContractState,
    /// State for the scenario-coverage scenarios.
    pub(crate) scenario_coverage: scenario_coverage_steps::ScenarioCoverageState,
}

/// A readiness probe running on a background thread.
#[derive(Debug)]
pub(crate) struct ProbeJob {
    pub(crate) port: u16,
    pub(crate) handle: std::thread::JoinHandle<givn::cli::run::ProbeOutcome>,
}

impl GivnWorld {
    /// Record the output of a command run outside the shared `the user runs`
    /// step (for example a When phrased for one capability).
    pub(crate) fn set_last_output(&mut self, out: Output) {
        self.last_output = Some(out);
    }
}

// --- helpers ---------------------------------------------------------------

/// A completed-change fixture proposal that records a `NEW in <cap>` routing
/// decision for the given capability. Since the fail-closed archive rule
/// blocks new capabilities without a routing decision, every fixture that
/// archives a brand-new capability must declare one. Declaring the group as
/// the capability name reproduces the delta's own specs layout.
pub(crate) fn fixture_routing_proposal(cap: &str) -> String {
    format!(
        "# Proposal: fixture\n\n\
         ## Capability Routing\n\n\
         | Proposed capability | Route's recommendation | Decision | Rationale |\n\
         |---|---|---|---|\n\
         | {cap} | (fixture) | `NEW in {cap}` | fixture |\n"
    )
}

pub(crate) fn output(world: &GivnWorld) -> &Output {
    world
        .last_output
        .as_ref()
        .expect("no `givn` command has been run yet")
}

pub(crate) fn stdout(world: &GivnWorld) -> String {
    String::from_utf8_lossy(&output(world).stdout).into_owned()
}

pub(crate) fn stderr(world: &GivnWorld) -> String {
    String::from_utf8_lossy(&output(world).stderr).into_owned()
}

/// Parse a command string captured from `the user runs `...`` into argv,
/// dropping the leading program name (`givn`). Double quotes delimit a single
/// argument (which may be empty or contain spaces); unquoted whitespace
/// separates arguments.
pub(crate) fn parse_command(raw: &str) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    for ch in raw.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    args.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            c => {
                current.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        args.push(current);
    }
    if args.first().map(|s| s == "givn").unwrap_or(false) {
        args.remove(0);
    }
    args
}

/// The change id from a `new` argv: the last positional argument, skipping a
/// lone `--`.
fn change_id_from_args(args: &[String]) -> Option<String> {
    if args.first()?.as_str() != "new" {
        return None;
    }
    args.iter().skip(1).rfind(|a| a.as_str() != "--").cloned()
}

// --- Given -----------------------------------------------------------------

#[given("a project root with givn/ initialised")]
fn init_root(world: &mut GivnWorld) {
    world.env = Some(common::make_init_root());
}

#[given("a project root with givn/ initialised without addons")]
fn init_root_no_addons(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    let out = common::run_givn(&env, &["init", "--no-addons", "--agents", "opencode"]);
    assert!(
        out.status.success(),
        "givn init --no-addons failed: {}",
        String::from_utf8_lossy(&out.stderr),
    );
    world.env = Some(env);
}

#[given("a placeholder step")]
fn placeholder_step(_world: &mut GivnWorld) {
    // No-op: used by @givn.removed scenarios that need a single step to parse.
}

#[given("placeholder")]
fn removed_scenario_placeholder(_world: &mut GivnWorld) {
    // No-op: a @givn.removed scenario carries exactly one placeholder step so
    // the parser accepts it; the scenario is deleted at archive.
}

#[given("a project root without a givn/ directory")]
fn bare_root(world: &mut GivnWorld) {
    world.env = Some(common::make_bare_root());
}

#[given(regex = r#"^no existing change named "([^"]+)"$"#)]
fn no_existing_change(_world: &mut GivnWorld, _id: String) {
    // A fresh init root has no changes; nothing to pre-create.
}

#[given(regex = r#"^an existing change named "([^"]+)"$"#)]
fn existing_change(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    std::fs::create_dir_all(env.path(&format!("givn/changes/{id}")))
        .expect("pre-create change dir");
}

#[given("a project override file at givn/artifacts/proposal/proposal.md with custom content")]
fn override_proposal(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = "# Custom Proposal\nThis is a test override.\n";
    common::write_override(env, "proposal", "proposal.md", content);
    world.override_content = Some(content.to_string());
}

#[given(regex = r#"^a \.feature file at "([^"]+)" with:$"#)]
fn feature_file_at(world: &mut GivnWorld, path: String, step: &Step) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = step
        .docstring
        .as_ref()
        .expect("docstring content for .feature file step");
    let file_path = env.path(&path);
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).expect("create parent dirs for .feature file");
    }
    std::fs::write(&file_path, content).expect("write .feature file");
    ensure_fixture_usecase(env, &path, content);
    if let Some(change) = path
        .strip_prefix("givn/changes/")
        .and_then(|rest| rest.split_once("/specs/"))
        .map(|(change, _)| change)
    {
        common::clear_no_behavior_fixture(env, change);
        common::declare_fixture_routing(env, change);
    }
}

fn ensure_fixture_usecase(env: &common::TestEnv, feature_path: &str, content: &str) {
    let Some(relative) = feature_path.strip_prefix("givn/specs/") else {
        return;
    };
    let Some(parent) = std::path::Path::new(relative).parent() else {
        return;
    };
    let Some(usecase) = parent.file_name().and_then(|name| name.to_str()) else {
        return;
    };
    let Some(capability) = std::path::Path::new(relative)
        .file_stem()
        .and_then(|name| name.to_str())
    else {
        return;
    };
    let is_fragment = usecase == "fragments";
    let path = env.path(&format!(
        "givn/specs/{usecase}/{}",
        if is_fragment {
            "fragment.md"
        } else {
            "usecase.md"
        }
    ));
    if path.exists() {
        return;
    }
    let e2e_titles: Vec<String> =
        match gherkin::Feature::parse(content, gherkin::GherkinEnv::default()) {
            Ok(feature) => {
                let inherited = feature.tags.iter().any(|tag| tag == "e2e");
                feature
                    .scenarios
                    .iter()
                    .filter(|scenario| inherited || scenario.tags.iter().any(|tag| tag == "e2e"))
                    .map(|scenario| scenario.name.clone())
                    .collect()
            }
            Err(_) => Vec::new(),
        };
    let table = "| Capability | Consumer action | E2E scenario |\n|---|---|---|\n";
    let rows = e2e_titles
        .iter()
        .map(|title| format!("| {capability} | exercise the capability | {title} |\n"))
        .collect::<String>();
    let mut document = if is_fragment {
        givn::gherkin::usecase_md::fragment_md_template()
            .replace("<fragment-id>", usecase)
            .replace("<capability-id>", capability)
    } else {
        givn::gherkin::usecase_md::usecase_md_template()
            .replace("<usecase-id>", usecase)
            .replace("<capability-id>", capability)
            .replace("<actor role>", "Fixture operator")
            .replace("<the domain goal>", "Exercise the fixture behavior.")
            .replace("<consumer action>", "exercise the capability")
            .replace(
                "<scenario title>",
                e2e_titles
                    .first()
                    .map(String::as_str)
                    .unwrap_or("No E2E interaction"),
            )
    };
    if is_fragment {
        if !e2e_titles.is_empty() {
            document = document.replace("- none\n", &format!("{table}{rows}"));
        }
    } else {
        let original_row = format!(
            "| {capability} | exercise the capability | {} |\n",
            e2e_titles
                .first()
                .map(String::as_str)
                .unwrap_or("No E2E interaction")
        );
        if e2e_titles.is_empty() {
            document = document.replace(&format!("{table}{original_row}"), "- none\n");
        } else {
            document =
                document.replace(&format!("{table}{original_row}"), &format!("{table}{rows}"));
        }
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create fixture use-case directory");
    }
    std::fs::write(path, document).expect("write fixture use-case document");
}

#[given(regex = r#"^a change seed at "([^"]+)" with:$"#)]
fn change_seed_at(world: &mut GivnWorld, path: String, step: &Step) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = step
        .docstring
        .as_ref()
        .expect("docstring content for change seed step");
    let file_path = env.path(&path);
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).expect("create parent dirs for change seed");
    }
    std::fs::write(&file_path, content).expect("write change seed");
}

#[given(regex = r#"^a feature file with a removed-wip placeholder at "([^"]+)"$"#)]
fn feature_file_removed_wip_placeholder(world: &mut GivnWorld, path: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content =
        "@givn.delta @foo\nFeature: Foo\n\n  @givn.removed @wip\n  Scenario: Old\n    Given x\n";
    let file_path = env.path(&path);
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).expect("create parent dirs");
    }
    std::fs::write(&file_path, content).expect("write .feature file");
    ensure_fixture_usecase(env, &path, content);
    if let Some(change) = path
        .strip_prefix("givn/changes/")
        .and_then(|rest| rest.split_once("/specs/"))
        .map(|(change, _)| change)
    {
        common::clear_no_behavior_fixture(env, change);
        common::declare_fixture_routing(env, change);
    }
}

#[given(
    regex = r#"^a feature file with a removed scenario and a separate wip scenario at "([^"]+)"$"#
)]
fn feature_file_removed_and_wip(world: &mut GivnWorld, path: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = "@givn.delta @foo\nFeature: Foo\n\n  @givn.removed\n  Scenario: Old\n    Given x\n\n  @wip\n  Scenario: NewNotDone\n    Given y\n";
    let file_path = env.path(&path);
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).expect("create parent dirs");
    }
    std::fs::write(&file_path, content).expect("write .feature file");
    ensure_fixture_usecase(env, &path, content);
    if let Some(change) = path
        .strip_prefix("givn/changes/")
        .and_then(|rest| rest.split_once("/specs/"))
        .map(|(change, _)| change)
    {
        common::clear_no_behavior_fixture(env, change);
        common::declare_fixture_routing(env, change);
    }
}

/// Extra environment overrides for the current subprocess. The
/// deterministic binary needs none; the helper exists so step definitions
/// share one subprocess-invocation path.
pub(crate) fn world_envs(_world: &GivnWorld) -> Vec<(&'static str, &'static str)> {
    Vec::new()
}

#[given("the change-instance token matches both step entries")]
fn default_rebuild_token_matches(world: &mut GivnWorld) {
    let token = std::fs::read_to_string(
        crate::steps::default_rebuild_support::change_dir(world).join(".ise-rebuild-instance"),
    )
    .unwrap_or_else(|_| panic!("missing change-instance token file"))
    .trim()
    .to_string();
    let entries = crate::steps::default_rebuild_support::read_events(world);
    let steps: Vec<_> = entries
        .iter()
        .filter(|entry| entry["kind"] == "step")
        .collect();
    assert!(steps.len() >= 2, "missing step entries: {entries:?}");
    assert!(
        steps.iter().all(|entry| entry["data"]["instance"] == token),
        "token mismatch: {entries:?}"
    );
}

#[given("the change-instance evidence token matches both step entries")]
fn default_rebuild_evidence_token_matches(world: &mut GivnWorld) {
    default_rebuild_token_matches(world);
}

#[then("the change-instance token matches both step entries")]
fn default_rebuild_token_matches_then(world: &mut GivnWorld) {
    default_rebuild_token_matches(world);
}

#[then("the change-instance evidence token matches both step entries")]
fn default_rebuild_evidence_token_matches_then(world: &mut GivnWorld) {
    default_rebuild_token_matches(world);
}

// --- When ------------------------------------------------------------------

#[when(regex = r#"^the user runs "([^"]+)"$"#)]
pub(crate) fn user_runs_quoted(world: &mut GivnWorld, cmd: String) {
    user_runs(world, cmd);
}

#[when(regex = r"^the user runs `([^`]+)`$")]
pub(crate) fn user_runs(world: &mut GivnWorld, cmd: String) {
    let args = parse_command(&cmd);
    world.last_command = args.first().cloned();
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    // The archive starts from a committed project state; generic fixtures
    // emulate the developer's commit. Dirty-tree scenarios use a dedicated
    // step that skips this.
    if world.snapshot_on_run {
        let root = world.cwd_override.clone().unwrap_or_else(|| env.root());
        world.scm_fixture.snapshot = Some(scm_backend_selection_steps::snapshot_tree(&root));
        world.snapshot_on_run = false;
    }
    if args.first().is_some_and(|arg| arg == "check")
        && args.get(1).is_some_and(|arg| arg == "tasks")
        && !world.skip_auto_commit
    {
        common::commit_fixture(env);
    }
    if args.first().is_some_and(|arg| arg == "archive") && !world.skip_auto_commit {
        common::commit_fixture(env);
        if let Some(id) = world.last_change_id.clone() {
            archive_proof_support::refresh_change_receipt(world, &id);
        }
    }
    if args.first().is_some_and(|arg| arg == "check")
        && args.get(1).is_some_and(|arg| arg == "review")
        && !world.skip_receipt_autowrite
        && let Some(id) = world.last_change_id.clone()
    {
        archive_proof_support::refresh_change_receipt(world, &id);
    }
    let argv: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let environments = world_envs(world);
    let out = match world.cwd_override.clone() {
        Some(cwd) => common::run_givn_with_envs_in(env, &cwd, &argv, &environments),
        None => common::run_givn_with_envs(env, &argv, &environments),
    };
    if let Some(id) = change_id_from_args(&args) {
        world.last_change_id = Some(id);
    }
    world.last_output = Some(out);
}

#[when(regex = r"^the user invokes `([^`]+)`$")]
fn user_invokes(world: &mut GivnWorld, cmd: String) {
    user_runs(world, cmd);
}

// --- Then: exit codes ------------------------------------------------------

#[then("the command exits 0")]
fn exits_zero(world: &mut GivnWorld) {
    let out = output(world);
    assert!(
        out.status.success(),
        "expected exit 0, got {:?}: stderr={}",
        out.status.code(),
        stderr(world),
    );
}

#[then("the command exits 1")]
fn exits_one(world: &mut GivnWorld) {
    let out = output(world);
    assert_eq!(out.status.code(), Some(1), "stderr={}", stderr(world));
}

#[then("the command exits 2")]
fn exits_two_generic(world: &mut GivnWorld) {
    let out = output(world);
    assert_eq!(out.status.code(), Some(2), "stderr={}", stderr(world));
}

#[then("the command fails")]
fn command_fails(world: &mut GivnWorld) {
    let out = output(world);
    assert!(
        !out.status.success(),
        "expected failure, got exit {:?}: stdout={}",
        out.status.code(),
        stdout(world),
    );
}

#[then("the command succeeds")]
fn command_succeeds(world: &mut GivnWorld) {
    exits_zero(world);
}

#[then("the command exits non-zero")]
fn command_exits_nonzero(world: &mut GivnWorld) {
    command_fails(world);
}

// --- Then: e2e output assertions ------------------------------------------

#[then(regex = r#"^stdout confirms integrity checks passed$"#)]
fn stdout_confirms_integrity_passed(world: &mut GivnWorld) {
    let s = stdout(world);
    assert!(
        s.contains("integrity") && (s.contains("passed") || s.contains("PASS")),
        "stdout missing integrity passed confirmation: {}",
        s,
    );
}

#[then("the command exits with the argument-parsing exit code 2")]
fn exits_two(world: &mut GivnWorld) {
    let out = output(world);
    assert_eq!(out.status.code(), Some(2), "stderr={}", stderr(world));
}

// --- Then: filesystem existence -------------------------------------------

#[then(regex = r"^the directory (givn/changes/[^/]+/) exists$")]
fn directory_exists(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let p = env.path(&rel);
    assert!(p.is_dir(), "directory not created: {:?}", p);
}

#[then(regex = r"^the file (givn/changes/[^/]+/proposal\.md) exists$")]
fn file_exists(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let p = env.path(&rel);
    assert!(p.is_file(), "file not created: {:?}", p);
}

#[then("no change directory has been created")]
fn no_change_created(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let changes = env.path("givn/changes");
    if changes.is_dir() {
        let count = std::fs::read_dir(&changes)
            .expect("read givn/changes")
            .filter_map(|e| e.ok())
            .count();
        assert_eq!(count, 0, "givn/changes is not empty: {:?}", changes);
    }
    // If givn/changes does not exist (bare root), nothing was created.
}

#[then(regex = r"^no directory (givn/changes/[^/]+/) has been created$")]
fn no_directory_created(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let p = env.path(&rel);
    assert!(!p.exists(), "directory unexpectedly created: {:?}", p);
}

// --- Then: stdout assertions ----------------------------------------------

#[then(regex = r#"^stdout contains a line "(.*)"$"#)]
fn stdout_contains_line(world: &mut GivnWorld, needle: String) {
    let s = stdout(world);
    assert!(
        s.lines().any(|l| l.trim() == needle),
        "stdout missing line {:?}: {}",
        needle,
        s,
    );
}

#[then(regex = r"^stdout contains the absolute path to (.+)$")]
fn stdout_contains_abs_path(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let abs = env.path(rel.trim()).to_string_lossy().into_owned();
    let s = stdout(world);
    assert!(
        s.contains(&abs),
        "stdout missing absolute path {}: {}",
        abs,
        s
    );
}

#[then(regex = r#"^stdout contains a line beginning with "(.*)"$"#)]
fn stdout_line_beginning_with(world: &mut GivnWorld, prefix: String) {
    let s = stdout(world);
    assert!(
        s.lines().any(|l| l.starts_with(&prefix)),
        "stdout missing a line beginning with {:?}: {}",
        prefix,
        s,
    );
}

#[then(regex = r#"^stdout contains "(.*)"$"#)]
fn stdout_contains_quoted_then(world: &mut GivnWorld, needle: String) {
    let s = stdout(world);
    assert!(s.contains(&needle), "stdout missing {:?}: {}", needle, s);
}

#[then(regex = r#"^stdout mentions "(.*)"$"#)]
fn stdout_mentions(world: &mut GivnWorld, needle: String) {
    let s = stdout(world);
    // Gherkin step text escapes " as \", so unescape for comparison.
    let unescaped = needle.replace("\\\"", "\"");
    assert!(s.contains(&unescaped), "stdout missing {:?}: {}", needle, s);
}
#[allow(dead_code)]
fn stdout_contains_quoted(world: &mut GivnWorld, needle: String) {
    let s = stdout(world);
    let unescaped = needle.replace("\\\"", "\"");
    assert!(s.contains(&unescaped), "stdout missing {:?}: {}", needle, s);
}

// --- Then: stderr assertions ----------------------------------------------

#[then(regex = r#"^stderr contains "(.*)"$"#)]
fn stderr_contains(world: &mut GivnWorld, needle: String) {
    let s = stderr(world);
    assert!(s.contains(&needle), "stderr missing {:?}: {}", needle, s);
}

#[then(regex = r#"^stderr does not contain "(.*)"$"#)]
fn stderr_does_not_contain(world: &mut GivnWorld, needle: String) {
    let s = stderr(world);
    assert!(
        !s.contains(&needle),
        "expected stderr to not contain {:?}\nactual stderr:\n{}",
        needle,
        s,
    );
}

#[then(regex = r"^the (\w+) finding appears before the (\w+) finding on stderr$")]
fn stderr_finding_order(world: &mut GivnWorld, needle_a: String, needle_b: String) {
    let s = stderr(world);
    let idx_a = s.lines().position(|l| l.contains(&needle_a));
    let idx_b = s.lines().position(|l| l.contains(&needle_b));
    let (idx_a, idx_b) = match (idx_a, idx_b) {
        (Some(a), Some(b)) => (a, b),
        (a, b) => panic!(
            "stderr missing a finding line: {:?} at {:?}, {:?} at {:?}: {}",
            needle_a, a, needle_b, b, s,
        ),
    };
    assert!(
        idx_a < idx_b,
        "expected {:?} finding before {:?} finding, got indices {} and {}: {}",
        needle_a,
        needle_b,
        idx_a,
        idx_b,
        s,
    );
}

#[then("stderr mentions an unexpected argument")]
fn stderr_unexpected_argument(world: &mut GivnWorld) {
    let s = stderr(world);
    assert!(
        s.to_lowercase().contains("unexpected"),
        "stderr missing 'unexpected': {}",
        s,
    );
}

#[then("stderr mentions running init first")]
fn stderr_mentions_init(world: &mut GivnWorld) {
    let s = stderr(world);
    assert!(s.contains("init"), "stderr missing 'init': {}", s);
}

#[then("stderr mentions coverage gate failure")]
fn stderr_mentions_coverage_failure(world: &mut GivnWorld) {
    let s = stderr(world);
    assert!(
        s.contains("coverage") && (s.contains("fail") || s.contains("blocked")),
        "stderr missing coverage failure: {}",
        s,
    );
}

#[then(regex = r"^stderr contains the absolute path to (.+)$")]
fn stderr_contains_abs_path(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let abs = env.path(rel.trim()).to_string_lossy().into_owned();
    let s = stderr(world);
    assert!(
        s.contains(&abs),
        "stderr missing absolute path {}: {}",
        abs,
        s
    );
}

// --- e2e Then steps -------------------------------------------------------

#[then(regex = r#"^stdout shows (.+) as skipped$"#)]
fn stdout_shows_as_skipped(world: &mut GivnWorld, artifact: String) {
    let s = stdout(world);
    // givn status renders skipped artifacts as "⊘ <name>" (U+2298)
    assert!(
        s.contains(&format!("\u{2298} {}", artifact)),
        "stdout missing '{} as skipped': {}",
        artifact,
        s,
    );
}

#[then(regex = r#"^stderr reports the placeholder hash as invalid$"#)]
fn stderr_reports_invalid_hash(world: &mut GivnWorld) {
    let s = stderr(world);
    assert!(
        s.contains("hash") && (s.contains("invalid") || s.contains("placeholder")),
        "stderr missing hash validity report: {}",
        s,
    );
}

#[then("the README.md contains a coverage summary fence")]
fn readme_has_coverage_fence(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let readme = std::fs::read_to_string(env.path("README.md")).expect("read README.md");
    assert!(
        readme.contains("<!-- givn:begin:coverage -->"),
        "README.md missing coverage fence: {}",
        readme,
    );
}

// --- Then: change directory contents --------------------------------------

#[then(
    regex = r"^the change directory (givn/changes/[^/]+/) contains exactly the files proposal\.md and config-lock\.yaml$"
)]
fn change_dir_exactly_proposal_and_lock(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let dir = env.path(&rel);
    let mut entries: Vec<String> = std::fs::read_dir(&dir)
        .expect("read change dir")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        vec!["config-lock.yaml".to_string(), "proposal.md".to_string()],
        "change dir entries: {:?}",
        entries,
    );
}

#[then(regex = r"^no subdirectory named specs/ exists inside (givn/changes/[^/]+)/$")]
fn no_specs_subdir(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let p = env.path(&format!("{rel}/specs"));
    assert!(!p.exists(), "specs/ unexpectedly exists: {:?}", p);
}

// --- Then: proposal.md content --------------------------------------------

#[then(
    regex = r"^the file (givn/changes/[^/]+/proposal\.md) equals the built-in proposal template byte for byte$"
)]
fn equals_builtin_template(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let actual = std::fs::read_to_string(env.path(&rel)).expect("read proposal.md");
    let template = include_str!("../../assets/templates/proposal.md");
    let manifest =
        givn::config::overlay::load_effective_at(&env.root()).expect("load the fixture manifest");
    let addons: Vec<(&str, bool)> = givn::skills::render::KNOWN_ADDON_KEYS
        .iter()
        .map(|key| {
            (
                *key,
                givn::skills::render::manifest_addon_enabled(&manifest, key),
            )
        })
        .collect();
    let expected = givn::skills::render::render_conditionals(template, &addons)
        .expect("render the built-in proposal template");
    assert_eq!(
        actual, expected,
        "proposal.md does not equal the built-in template",
    );
}

#[then(regex = r#"^the proposal\.md heading contains the literal text "\{\{CHANGE_ID\}\}"$"#)]
fn proposal_heading_has_change_id(world: &mut GivnWorld) {
    let id = world
        .last_change_id
        .clone()
        .expect("no change id was recorded from a `givn new` command");
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = std::fs::read_to_string(env.path(&format!("givn/changes/{id}/proposal.md")))
        .expect("read proposal.md");
    assert!(
        content.contains("{{CHANGE_ID}}"),
        "proposal.md missing {{{{CHANGE_ID}}}} placeholder: {}",
        content,
    );
}

#[then(
    regex = r"^the file (givn/changes/[^/]+/proposal\.md) equals the project override content byte for byte$"
)]
fn equals_override(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let actual = std::fs::read(env.path(&rel)).expect("read proposal.md");
    let expected = world
        .override_content
        .clone()
        .expect("no project override content was recorded");
    assert_eq!(
        actual.as_slice(),
        expected.as_bytes(),
        "proposal.md does not equal the project override content",
    );
}

#[then(regex = r#"^the file (givn/changes/[^/]+/proposal\.md) does not contain "(.*)"$"#)]
fn file_does_not_contain(world: &mut GivnWorld, rel: String, needle: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = std::fs::read_to_string(env.path(&rel)).expect("read proposal.md");
    assert!(
        !content.contains(&needle),
        "proposal.md should not contain {:?}: {}",
        needle,
        content,
    );
}

// --- Steps for optional addons ----------------------------------------------

#[then(regex = r#"^the file "([^"]+)" exists$"#)]
fn file_quoted_exists(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    assert!(env.path(&rel).exists(), "expected file {:?} to exist", rel,);
}

#[then(regex = r#"^the file "([^"]+)" does not exist$"#)]
fn file_quoted_does_not_exist(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    assert!(
        !env.path(&rel).exists(),
        "expected file {:?} to not exist",
        rel,
    );
}

#[then(regex = r#"^the directory "([^"]+)" does not exist$"#)]
fn dir_quoted_does_not_exist(world: &mut GivnWorld, rel: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    assert!(
        !env.path(&rel).exists(),
        "expected directory {:?} to not exist",
        rel,
    );
}

#[given(regex = r#"^givn addon "([^"]+)" is "([^"]+)"$"#)]
fn givn_addon_key_is_set(world: &mut GivnWorld, name: String, value: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    crate::common::remove_addon_locks(env);
    let path = env.path("givn/config.yaml");
    let config = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let target_line = format!("  {name}: {value}");
    let mut lines: Vec<String> = config.lines().map(|l| l.to_string()).collect();
    let mut found = false;
    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with(&format!("{name}:")) && !line.trim_start().starts_with('#') {
            *line = target_line.clone();
            found = true;
            break;
        }
    }
    if !found {
        // Insert inside the addons block or add it.
        let mut inserted = false;
        for i in 0..lines.len() {
            if lines[i].trim() == "addons:" {
                lines.insert(i + 1, target_line.clone());
                inserted = true;
                break;
            }
        }
        if !inserted {
            lines.push("addons:".to_string());
            lines.push(target_line);
        }
    }
    std::fs::write(&path, lines.join("\n") + "\n").expect("write givn/config.yaml");
}

#[then(regex = r#"^givn addon "([^"]+)" is "([^"]+)"$"#)]
fn givn_addon_key_is(world: &mut GivnWorld, name: String, value: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let config =
        std::fs::read_to_string(env.path("givn/config.yaml")).expect("read givn/config.yaml");
    let found = config.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == format!("{name}: {value}")
    });
    assert!(
        found,
        "expected givn/config.yaml to contain '  {name}: {value}'",
    );
}

#[then(regex = r#"^stdout does not contain "([^"]+)"$"#)]
fn stdout_does_not_contain(world: &mut GivnWorld, needle: String) {
    let out = stdout(world);
    assert!(
        !out.contains(&needle),
        "expected stdout to not contain {:?}\nactual stdout:\n{}",
        needle,
        out,
    );
}

#[given(regex = r#"^the skill "([^"]+)" exists in all targets$"#)]
fn skill_exists_in_all_targets(world: &mut GivnWorld, skill: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    for target in &[".agents", ".claude", ".opencode"] {
        let dir = env.path(&format!("{target}/skills/{skill}"));
        std::fs::create_dir_all(&dir).expect("create skill dir");
        std::fs::write(dir.join("SKILL.md"), "# stub\n").expect("write stub");
    }
}

#[given(regex = r#"^the command "([^"]+)" exists in \.opencode/commands$"#)]
fn command_exists_in_opencode(world: &mut GivnWorld, cmd: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let p = env.path(&format!(".opencode/commands/{cmd}.md"));
    std::fs::create_dir_all(p.parent().unwrap()).expect("create commands dir");
    std::fs::write(&p, "# stub\n").expect("write stub");
}

#[given(regex = r#"^the command "([^"]+)" exists in \.omp/commands$"#)]
fn command_exists_in_omp(world: &mut GivnWorld, cmd: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let p = env.path(&format!(".omp/commands/{cmd}.md"));
    std::fs::create_dir_all(p.parent().unwrap()).expect("create commands dir");
    std::fs::write(&p, "# stub\n").expect("write stub");
}

#[given(regex = r#"^a change "([^"]+)" exists with artifact "([^"]+)"$"#)]
fn change_exists_with_artifact(world: &mut GivnWorld, id: String, file: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    // Create the change via givn new if it doesn't exist yet.
    let change_dir = env.path(&format!("givn/changes/{}", id));
    if !change_dir.exists() {
        let out = common::run_givn(env, &["new", &id]);
        assert!(
            out.status.success(),
            "givn new {} failed: {}",
            id,
            String::from_utf8_lossy(&out.stderr),
        );
    }
    // Create the specified artifact file under the change dir.
    let artifact_path = env.path(&format!("givn/changes/{}/{}", id, file));
    if let Some(parent) = artifact_path.parent() {
        std::fs::create_dir_all(parent).expect("create parent dir for artifact");
    }
    std::fs::write(&artifact_path, "").expect("write artifact file");
}

#[given(regex = r#"^a change "([^"]+)" exists in archive$"#)]
fn change_exists_in_archive(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let dir = env.path(&format!("givn/archive/{}", id));
    std::fs::create_dir_all(&dir).expect("create archive dir");
    // list_archived only checks directory existence, not contents —
    // but having a file ensures it's not mistaken for an empty dir edge case.
    std::fs::write(dir.join(".gitkeep"), "").expect("write archive marker");
}

#[then(regex = r#"^stdout line (\d+) matches "([^"]+)"$"#)]
fn stdout_line_matches(world: &mut GivnWorld, n: usize, needle: String) {
    let s = stdout(world);
    let line = s.lines().nth(n.saturating_sub(1)).unwrap_or("");
    assert!(
        line.contains(&needle),
        "stdout line {} expected to contain {:?}, got: {:?}",
        n,
        needle,
        line,
    );
}

#[given(regex = r#"^a change "([^"]+)" exists with all required artifacts complete$"#)]
fn change_all_required_done(world: &mut GivnWorld, id: String) {
    let env = world.env.get_or_insert_with(common::make_init_root);
    let change_dir = env.path(&format!("givn/changes/{}", id));
    if !change_dir.exists() {
        let out = common::run_givn(env, &["new", &id]);
        assert!(out.status.success(), "givn new failed");
    }
    let change_dir = env.path(&format!("givn/changes/{}", id));
    // Write all manifest artifacts. Uses the default manifest artifact list.
    for file in &[
        "proposal.md",
        "design.md",
        "design-review.md",
        "tasks.md",
        "review.md",
    ] {
        if *file == "proposal.md" {
            std::fs::write(change_dir.join(file), fixture_routing_proposal("example"))
                .expect("write proposal");
            continue;
        }
        std::fs::write(change_dir.join(file), "").expect("write artifact");
    }
    // Write DESIGN-REVIEW: PASS marker.
    std::fs::write(change_dir.join("design-review.md"), "DESIGN-REVIEW: PASS\n").unwrap();
    // Write all-checked tasks.md.
    std::fs::write(change_dir.join("tasks.md"), "- [x] done\n").unwrap();
    // Write REVIEW: PASS marker.
    std::fs::write(
        change_dir.join("review.md"),
        "README-IMPACT: none\n\nREVIEW: PASS",
    )
    .unwrap();
    // Create specs dir + feature for specs artifact Done status.
    let specs_dir = change_dir.join("specs").join("example");
    std::fs::create_dir_all(&specs_dir).expect("create specs dir");
    std::fs::write(specs_dir.join("example.feature"), "Feature: example\n").unwrap();
    // Write STATUS: DONE marker for arc42-docs — `givn init` enables the
    // arc42 addon by default, which gates archive, so a genuinely
    // "all required done" fixture must include it.
    std::fs::write(change_dir.join("arc42.md"), "## Status\n\nSTATUS: DONE\n").unwrap();
}

#[given(regex = r#"^the change "([^"]+)" has "\.givn-skip" listing "([^"]+)"$"#)]
fn change_has_skip_file(world: &mut GivnWorld, id: String, ids: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let skip_path = env.path(&format!("givn/changes/{}/.givn-skip", id));
    let content = ids.replace(',', "\n");
    std::fs::write(&skip_path, content).expect("write .givn-skip");
}

#[given(regex = r#"^the effective manifest has an optional artifact "([^"]+)"$"#)]
fn manifest_has_optional_artifact(world: &mut GivnWorld, _id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    common::remove_addon_locks(env);
    let out = common::run_givn(env, &["addons", "enable", "arc42"]);
    assert!(
        out.status.success(),
        "givn addons enable arc42 failed: {}",
        String::from_utf8_lossy(&out.stderr),
    );
}

// --- Config overlay steps (module-boundary characterization) ----------------

use givn::config::manifest::Manifest;
use givn::config::overlay;
#[when(regex = r#"^the overlay "(.*)" is applied to the default manifest$"#)]
fn apply_overlay(world: &mut GivnWorld, yaml: String) {
    let base = Manifest::load_embedded().expect("load default manifest");
    let yaml = yaml.replace("\\n", "\n");
    match overlay::apply(base, &yaml) {
        Ok(m) => {
            world.overlay_manifest = Some(m);
        }
        Err(e) => {
            world.overlay_error = Some(e.to_string());
        }
    }
}

#[when(regex = r#"^the overlay "(.*)" is applied twice to the default manifest$"#)]
fn apply_overlay_twice(world: &mut GivnWorld, yaml: String) {
    let base = Manifest::load_embedded().expect("load default manifest");
    let yaml = yaml.replace("\\n", "\n");
    let after = overlay::apply(base, &yaml).expect("first apply");
    match overlay::apply(after, &yaml) {
        Ok(m) => {
            world.overlay_manifest = Some(m);
        }
        Err(e) => {
            world.overlay_error = Some(e.to_string());
        }
    }
}

#[then("the effective manifest equals the default manifest")]
fn manifest_equals_default(world: &mut GivnWorld) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    let default = Manifest::load_embedded().expect("load default manifest");
    assert_eq!(
        m.artifacts.len(),
        default.artifacts.len(),
        "artifact count differs"
    );
    assert_eq!(
        m.verify.command, default.verify.command,
        "verify.command differs"
    );
    assert_eq!(
        m.apply.requires, default.apply.requires,
        "apply.requires differs"
    );
    assert_eq!(
        m.addons.domain_modeling, default.addons.domain_modeling,
        "addons.domain_modeling differs"
    );
    assert_eq!(
        m.addons.outline, default.addons.outline,
        "addons.outline differs"
    );
    assert_eq!(
        m.addons.communication_policy, default.addons.communication_policy,
        "addons.communication_policy differs"
    );
}

#[then(regex = r#"^the effective manifest has verify command "([^"]+)"$"#)]
fn manifest_verify_command(world: &mut GivnWorld, cmd: String) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    assert_eq!(m.verify.command, cmd);
}

#[then(regex = r#"^the effective manifest has apply requires exactly "([^"]+)"$"#)]
fn manifest_apply_requires(world: &mut GivnWorld, req: String) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    assert_eq!(m.apply.requires, vec![req]);
}

#[then(regex = r#"^the effective manifest has an artifact "([^"]+)" that requires "([^"]+)"$"#)]
fn manifest_artifact_requires(world: &mut GivnWorld, id: String, dep: String) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    let a = m
        .artifacts
        .iter()
        .find(|a| a.id == id)
        .unwrap_or_else(|| panic!("artifact '{}' not found", id));
    assert!(
        a.requires.contains(&dep),
        "artifact '{}' requires {:?}, expected '{}'",
        id,
        a.requires,
        dep
    );
}

#[then(regex = r#"^the effective manifest does not have an artifact "([^"]+)"$"#)]
fn manifest_no_artifact(world: &mut GivnWorld, id: String) {
    if let Some(err) = &world.overlay_error {
        panic!("overlay application failed (expected success): {}", err);
    }
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    assert!(
        m.artifacts.iter().all(|a| a.id != id),
        "artifact '{}' should not exist",
        id
    );
}
#[then(regex = r#"^the effective manifest has an artifact "([^"]+)" that is optional$"#)]
fn manifest_artifact_optional(world: &mut GivnWorld, id: String) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    let a = m
        .artifacts
        .iter()
        .find(|a| a.id == id)
        .unwrap_or_else(|| panic!("artifact '{}' not found", id));
    assert!(a.optional, "artifact '{}' should be optional", id);
}

#[then(regex = r#"^the effective manifest has an artifact "([^"]+)" that generates "([^"]+)"$"#)]
fn manifest_artifact_generates(world: &mut GivnWorld, id: String, generates: String) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    let a = m
        .artifacts
        .iter()
        .find(|a| a.id == id)
        .unwrap_or_else(|| panic!("artifact '{}' not found", id));
    assert!(
        a.generates.contains(&generates),
        "artifact '{}' generates {:?}, expected '{}'",
        id,
        a.generates,
        generates
    );
}

#[then(regex = r#"^the effective manifest has exactly one artifact "([^"]+)"$"#)]
fn manifest_exactly_one(world: &mut GivnWorld, id: String) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    let count = m.artifacts.iter().filter(|a| a.id == id).count();
    assert_eq!(
        count, 1,
        "expected exactly one artifact '{}', found {}",
        id, count
    );
}

#[then("the effective manifest has the skill addons enabled")]
fn manifest_skill_addons_enabled(world: &mut GivnWorld) {
    let m = world.overlay_manifest.as_ref().expect("no overlay result");
    assert!(
        m.addons.domain_modeling,
        "expected domain_modeling addon to be enabled"
    );
    assert!(
        m.addons.communication_policy,
        "expected communication_policy addon to be enabled"
    );
}

#[then(regex = r#"^the overlay application fails with "([^"]+)"$"#)]
fn overlay_fails_with(world: &mut GivnWorld, needle: String) {
    let err = world
        .overlay_error
        .as_ref()
        .expect("expected overlay to fail");
    assert!(
        err.contains(&needle),
        "error '{}' does not contain '{}'",
        err,
        needle
    );
}

// --- persona-identity-reuse: fixture Givens --------------------------------

#[given(regex = r#"^a change use-case document at "([^"]+)" records the persona "([^"]+)"$"#)]
fn change_usecase_document_records_persona(world: &mut GivnWorld, path: String, persona: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let document = givn::gherkin::usecase_md::usecase_md_template()
        .replace("<usecase-id>", "persona-change")
        .replace("<capability-id>", "persona-change")
        .replace("<scenario title>", "S")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the fixture behavior.")
        .replace(
            "## Personas\n\n- none\n",
            &format!("## Personas\n\n- {persona}\n"),
        );
    let table = "## Interactions\n\n| Capability | Consumer action | E2E scenario |\n|---|---|---|\n| persona-change | <consumer action> | S |\n";
    let document = document.replace(table, "## Interactions\n\n- none\n");
    let permanent = env.path("givn/specs/persona-change");
    std::fs::create_dir_all(&permanent).expect("create persona fixture directory");
    std::fs::write(
        permanent.join("persona-change.feature"),
        "Feature: Persona change\n  Scenario: Internal\n    Given x\n",
    )
    .expect("write persona fixture feature");
    let permanent_doc = givn::gherkin::usecase_md::usecase_md_template()
        .replace("<usecase-id>", "persona-change")
        .replace("<capability-id>", "persona-change")
        .replace("<scenario title>", "No E2E interaction")
        .replace("<actor role>", "Fixture operator")
        .replace("<the domain goal>", "Exercise the fixture behavior.")
        .replace(
            "| Capability | Consumer action | E2E scenario |\n|---|---|---|\n| persona-change | <consumer action> | No E2E interaction |",
            "- none",
        );
    std::fs::write(permanent.join("usecase.md"), permanent_doc)
        .expect("write persona fixture usecase");
    let file_path = env.path(&path);
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).expect("create parent dirs for use-case document");
    }
    std::fs::write(&file_path, document).expect("write use-case document");
}

#[given(regex = r#"^the change use-case document also records the persona "([^"]+)"$"#)]
fn change_usecase_document_also_records_persona(world: &mut GivnWorld, persona: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path("givn/changes/persona-change/specs/persona-change/usecase.md");
    let content = std::fs::read_to_string(&path).expect("read use-case document");
    let updated = content.replace("## Personas\n\n", &format!("## Personas\n\n- {persona}\n"));
    std::fs::write(&path, updated).expect("append persona to use-case document");
}

#[given(regex = r#"^a project persona file "([^"]+)" exists$"#)]
fn project_persona_file_exists(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path(&format!("givn/personas/{id}.md"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create personas dir");
    }
    std::fs::write(&path, format!("# Persona: {id}\n")).expect("write persona file");
}

#[given(regex = r#"^a topic persona file at "([^"]+)" exists$"#)]
fn topic_persona_file_exists(world: &mut GivnWorld, path: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let file_path = env.path(&path);
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).expect("create topic personas dir");
    }
    std::fs::write(&file_path, "# Persona: topic\n").expect("write topic persona file");
}

#[then(regex = r#"^the file "([^"]+)" contains "(.*)"$"#)]
fn file_contains(world: &mut GivnWorld, rel: String, needle: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content =
        std::fs::read_to_string(env.path(&rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    assert!(
        content.contains(&needle),
        "{rel} lacks {needle:?}:\n{content}"
    );
}

#[given("a git-managed project with givn initialised")]
fn git_managed_project(world: &mut GivnWorld) {
    let env = common::make_bare_root();
    let init = common::run_givn(&env, &["init", "--agents", "opencode"]);
    assert!(
        init.status.success(),
        "fixture init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );
    // The committed baseline predates the run declaration: the upgrade
    // scenarios strip it themselves, and `givn upgrade` demands a clean
    // worktree, so the strip must already be part of the baseline commit.
    let commands = std::fs::read_to_string(env.path("givn/commands.yaml"))
        .expect("read fixture commands.yaml");
    let stripped = common::remove_top_level_key(&commands, "run");
    std::fs::write(env.path("givn/commands.yaml"), stripped).expect("write commands.yaml");
    std::fs::write(
        env.path(".gitignore"),
        ".opencode/\nAGENTS.md\ngivn/history/\n",
    )
    .expect("ignore generated agent files and the development record");
    git_fixture(&env, &["init"]);
    git_fixture(&env, &["config", "user.name", "Givn Run Test"]);
    git_fixture(&env, &["config", "user.email", "givn-run@example.test"]);
    git_fixture(&env, &["add", "--all"]);
    let commit = git_fixture(&env, &["commit", "-m", "fixture: initialised project"]);
    assert!(
        commit.status.success(),
        "fixture commit failed: {}",
        String::from_utf8_lossy(&commit.stderr)
    );
    world.env = Some(env);
}

fn git_fixture(env: &common::TestEnv, args: &[&str]) -> std::process::Output {
    std::process::Command::new("git")
        .args(args)
        .current_dir(env.root())
        .output()
        .expect("run git fixture command")
}
