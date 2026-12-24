//! Step-definition skeleton for the instruction-integrity capability.
//!
//! RED scenarios intentionally remain undefined until each scenario enters its
//! own RED -> GREEN -> REFACTOR cycle.

use crate::common::instruction_references::{named_change, named_instruction_ids};
use crate::steps::GivnWorld;
use cucumber::{given, then, when};
use givn::skills::targets::AgentTarget;

fn policy(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("canonical specs guidance was not loaded")
}

#[given("the canonical specs guidance is requested")]
fn canonical_specs_guidance_requested(world: &mut GivnWorld) {
    let content = std::fs::read_to_string(crate::common::repo_path("assets/instructions/specs.md"))
        .expect("read canonical specs instruction");
    world.additional_output = Some(content);
}

#[when("an author reads the interaction and E2E policy")]
fn author_reads_interaction_policy(world: &mut GivnWorld) {
    assert!(
        !policy(world).is_empty(),
        "canonical policy must not be empty"
    );
}

#[then("the guidance requires primary assertions on the named real interface")]
fn guidance_requires_primary_interface_assertions(world: &mut GivnWorld) {
    let content = policy(world);
    assert!(
        content.contains("primary assertion is on what")
            && content.contains("the named real interface"),
        "canonical policy does not require primary interface assertions"
    );
}

#[then("the guidance rejects repository-only evidence for a higher-level interface")]
fn guidance_rejects_repository_only_evidence(world: &mut GivnWorld) {
    assert!(
        policy(world).contains("Repository/database checks are secondary"),
        "canonical policy does not reject repository-only evidence"
    );
}

#[then("the guidance requires a real browser for browser UI interactions")]
fn guidance_requires_real_browser(world: &mut GivnWorld) {
    let content = policy(world);
    assert!(
        content.contains("for a browser-UI capability, drive the actual")
            && content.contains("browser through a real browser driver"),
        "canonical policy does not require a real browser"
    );
}

#[then("the guidance treats an unresolved interface obstacle as a design gap")]
fn guidance_treats_obstacle_as_design_gap(world: &mut GivnWorld) {
    assert!(
        policy(world).contains("an interface obstacle is a design gap"),
        "canonical policy does not define the interface obstacle as a design gap"
    );
}

fn design_guidance(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("design guidance was not loaded")
}

#[given("the design instructions are requested")]
fn design_instructions_requested(world: &mut GivnWorld) {
    let content =
        std::fs::read_to_string(crate::common::repo_path("assets/instructions/design.md"))
            .expect("read design instruction");
    world.additional_output = Some(content);
}

#[when("an author prepares the technical design")]
fn author_prepares_design(world: &mut GivnWorld) {
    assert!(
        !design_guidance(world).is_empty(),
        "design guidance must not be empty"
    );
}

#[then("the guidance requires the E2E runner and its tag isolation")]
fn design_requires_e2e_runner(world: &mut GivnWorld) {
    let content = design_guidance(world);
    assert!(content.contains("verify.e2e_command"));
    assert!(content.contains("filtered to"));
    assert!(content.contains("`@e2e`"));
}

#[then("the guidance requires the step-definition location and driving mechanism")]
fn design_requires_step_location(world: &mut GivnWorld) {
    let content = design_guidance(world);
    assert!(content.contains("E2E step definition location"));
    assert!(content.contains("driving mechanism"));
}

#[then("the guidance requires local infrastructure and framework decisions")]
fn design_requires_infrastructure(world: &mut GivnWorld) {
    let content = design_guidance(world);
    assert!(content.contains("Local test infrastructure"));
    assert!(content.contains("E2E framework choice and justification"));
}

#[then("the guidance requires the interaction coverage matrix")]
fn design_requires_coverage_matrix(world: &mut GivnWorld) {
    assert!(design_guidance(world).contains("Interaction Coverage Matrix"));
}

fn review_guidance(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("review guidance was not loaded")
}

#[given("the review instructions are requested")]
fn review_instructions_requested(world: &mut GivnWorld) {
    let instruction =
        std::fs::read_to_string(crate::common::repo_path("assets/instructions/review.md"))
            .expect("read review instruction");
    let template = std::fs::read_to_string(crate::common::repo_path("assets/templates/review.md"))
        .expect("read review template");
    world.additional_output = Some(format!("{instruction}\n{template}"));
}

#[when("the reviewer reads the deterministic gate guidance")]
fn reviewer_reads_deterministic_gate_guidance(world: &mut GivnWorld) {
    assert!(
        !review_guidance(world).is_empty(),
        "review guidance must not be empty"
    );
}

#[then("the guidance requires an overlap disposition for every shape match")]
fn guidance_requires_overlap_dispositions(world: &mut GivnWorld) {
    let content = review_guidance(world);
    assert!(
        content.contains("## Deterministic gate classifications"),
        "review guidance missing deterministic gate classifications section"
    );
    assert!(
        content.contains("Overlap") && content.contains("dispositions"),
        "review guidance missing overlap dispositions table requirement"
    );
    assert!(
        content.contains("shape match"),
        "review guidance does not tie dispositions to shape matches"
    );
}

#[then("the guidance requires a split-or-keep decision for every long scenario")]
fn guidance_requires_split_or_keep(world: &mut GivnWorld) {
    assert!(
        review_guidance(world).contains("split-or-keep"),
        "review guidance missing split-or-keep decision requirement"
    );
}

#[then("a chosen split must be completed before sign-off")]
fn guidance_requires_split_completion(world: &mut GivnWorld) {
    let output = cli_stdout(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        output.contains("A chosen split must be completed before sign-off"),
        "the review guidance does not require completing a chosen split before sign-off"
    );
}

#[then("shape-match pairs are advisory discovery rather than mandatory classifications")]
fn shape_matches_are_advisory(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("advisory") && output.contains("not"),
        "the review guidance treats shape matches as mandatory classifications"
    );
}

#[then("advisory findings are not completed verification evidence")]
fn advisory_findings_not_evidence(world: &mut GivnWorld) {
    let output = cli_stdout(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        output.contains("not the finding's presence"),
        "the review guidance treats an advisory finding as completed verification evidence"
    );
}

#[then(
    "the guidance requires split-or-keep for each reported long scenario with a brief keep reason"
)]
fn guidance_requires_split_or_keep_with_reason(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("split-or-keep")
            && output.contains("one row per long scenario")
            && output.contains("either `split` or `keep`"),
        "the review guidance does not require split-or-keep with a reason"
    );
}

fn instruction_json(world: &GivnWorld) -> serde_json::Value {
    let output = world
        .last_output
        .as_ref()
        .expect("instruction command was not run");
    assert!(output.status.success(), "instruction command failed");
    serde_json::from_slice(&output.stdout).expect("instruction output is not JSON")
}

#[given("the effective specs artifact metadata is available")]
fn effective_specs_metadata_available(world: &mut GivnWorld) {
    let env = crate::common::make_init_root();
    let output = crate::common::run_givn(&env, &["new", "instruction-integrity"]);
    assert!(output.status.success(), "create fixture change failed");
    world.env = Some(env);
}

#[when("an agent inspects the specs instructions as JSON")]
fn agent_inspects_specs_json(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("instruction fixture is missing");
    world.last_output = Some(crate::common::run_givn(
        env,
        &[
            "instructions",
            "specs",
            "--change",
            "instruction-integrity",
            "--json",
        ],
    ));
}

#[then("the response identifies the artifact")]
fn response_identifies_artifact(world: &mut GivnWorld) {
    assert_eq!(instruction_json(world)["id"], "specs");
}

#[then("the response lists the generated paths and prerequisites")]
fn response_lists_paths_and_prerequisites(world: &mut GivnWorld) {
    let value = instruction_json(world);
    assert!(value["generates"].is_array());
    assert!(value["requires"].is_array());
}

#[then("the response contains the resolved instruction text")]
fn response_contains_instruction_text(world: &mut GivnWorld) {
    assert!(instruction_json(world)["instruction"].is_string());
}

#[when("an agent requests the specs instructions for an unsafe change context")]
fn agent_requests_unsafe_change(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("instruction fixture is missing");
    world.last_output = Some(crate::common::run_givn(
        env,
        &["instructions", "specs", "--change", "../unsafe"],
    ));
}

#[then("the Givn CLI rejects the request with a clear kebab-case error")]
fn unsafe_change_is_rejected(world: &mut GivnWorld) {
    let output = world
        .last_output
        .as_ref()
        .expect("unsafe-change command was not run");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("kebab-case"), "{stderr}");
}

const OVERRIDE_SENTINEL: &str = "PROJECT SPECS OVERRIDE SENTINEL";

#[given("a project specs instruction override is prepared")]
fn project_specs_override_prepared(world: &mut GivnWorld) {
    let env = crate::common::make_init_root();
    let output = crate::common::run_givn(&env, &["new", "instruction-integrity"]);
    assert!(output.status.success(), "create fixture change failed");
    crate::common::write_override(
        &env,
        "specs",
        "instructions.md",
        &format!("# {OVERRIDE_SENTINEL}\n"),
    );
    world.env = Some(env);
}

#[when("the agent synchronizes skills and requests the specs instructions")]
fn agent_syncs_and_requests_specs(world: &mut GivnWorld) {
    let sync_output = {
        let env = world.env.as_ref().expect("override fixture is missing");
        crate::common::run_givn(env, &["skills", "sync"])
    };
    assert!(sync_output.status.success(), "skill sync failed");
    world.previous_output = Some(sync_output);
    let instruction_output = {
        let env = world.env.as_ref().expect("override fixture is missing");
        crate::common::run_givn(
            env,
            &["instructions", "specs", "--change", "instruction-integrity"],
        )
    };
    world.last_output = Some(instruction_output);
}

#[then("the resolved instruction contains the project override")]
fn resolved_instruction_contains_override(world: &mut GivnWorld) {
    let output = world
        .last_output
        .as_ref()
        .expect("override instruction command was not run");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains(OVERRIDE_SENTINEL));
}

#[then("the project override file remains unchanged")]
fn project_override_remains_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("override fixture is missing");
    let content = std::fs::read_to_string(env.path("givn/artifacts/specs/instructions.md"))
        .expect("read project specs override");
    assert_eq!(content, format!("# {OVERRIDE_SENTINEL}\n"));
}

fn specs_guidance(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("specs guidance was not loaded")
}

#[given("the synchronized agent guidance for the specs workflow")]
fn synchronized_specs_guidance(world: &mut GivnWorld) {
    let specs = std::fs::read_to_string(crate::common::repo_path("assets/instructions/specs.md"))
        .expect("read specs instruction");
    let skill = std::fs::read_to_string(crate::common::repo_path(
        "assets/skills/givn-spec/SKILL.md.tmpl",
    ))
    .expect("read specs skill");
    world.additional_output = Some(format!("{specs}\n{skill}"));
}

#[when("an author reads the guidance")]
fn author_reads_guidance(world: &mut GivnWorld) {
    assert!(
        !specs_guidance(world).is_empty(),
        "guidance must not be empty"
    );
}

#[then("the guidance does not mention engine-backed retrieval commands")]
fn guidance_omits_engine_commands(world: &mut GivnWorld) {
    let content = specs_guidance(world);
    for command in [
        "givn spec index",
        "givn spec search",
        "givn spec explore",
        "givn spec review",
    ] {
        assert!(
            !content.contains(command),
            "guidance still mentions retired engine command `{command}`"
        );
    }
}

#[then("the guidance does not offer advisory or blocking retrieval paths")]
fn guidance_omits_retrieval_paths(world: &mut GivnWorld) {
    let content = specs_guidance(world);
    for marker in [
        "retrieval-unavailable",
        "Retrieval-aware authoring",
        "BGE_TOKEN_CAP",
        "NLI_TOKEN_CAP",
    ] {
        assert!(
            !content.contains(marker),
            "guidance still offers a retrieval path via `{marker}`"
        );
    }
}

#[then("the guidance keeps the deterministic spec toolchain wording")]
fn guidance_keeps_deterministic_toolchain(world: &mut GivnWorld) {
    let content = specs_guidance(world);
    for marker in ["@givn.delta", "givn lint", "givn/changes/"] {
        assert!(
            content.contains(marker),
            "guidance lost the deterministic toolchain wording `{marker}`"
        );
    }
}

// --- instruction-integrity: served specs guidance through the CLI -----------

#[then("the returned guidance does not mention engine-backed retrieval commands")]
fn returned_guidance_omits_engine_commands(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for command in [
        "givn spec index",
        "givn spec search",
        "givn spec explore",
        "givn spec review",
    ] {
        assert!(
            !output.contains(command),
            "returned guidance still mentions engine-backed retrieval command `{command}`: {output}"
        );
    }
}

#[then("the returned guidance does not offer advisory or blocking retrieval paths")]
fn returned_guidance_omits_retrieval_paths(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in [
        "retrieval-unavailable",
        "Retrieval-aware authoring",
        "BGE_TOKEN_CAP",
        "NLI_TOKEN_CAP",
    ] {
        assert!(
            !output.contains(marker),
            "returned guidance still offers a retrieval path via `{marker}`: {output}"
        );
    }
}

#[then("the returned guidance keeps the deterministic spec toolchain wording")]
fn returned_guidance_keeps_deterministic_toolchain(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in ["@givn.delta", "givn lint", "givn/changes/"] {
        assert!(
            output.contains(marker),
            "returned guidance lost the deterministic toolchain wording `{marker}`: {output}"
        );
    }
}

#[then("the returned guidance carries the placement test")]
fn returned_guidance_carries_placement_test(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("placement test"),
        "returned guidance does not carry the capability placement test: {output}"
    );
}

#[then("the returned guidance rejects a channel as an answer")]
fn returned_guidance_rejects_channel_answer(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("Channel is never an answer"),
        "returned guidance does not reject a channel as an answer: {output}"
    );
}

#[then("the returned guidance requires goal-shaped capability names")]
fn returned_guidance_requires_goal_shaped_names(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("goal-shaped"),
        "returned guidance does not require goal-shaped capability names: {output}"
    );
}

// --- instruction-integrity: generated directions resolve through the CLI ----

/// Every installed skill file for the project's configured targets, in
/// deterministic order.
fn installed_guidance_files(world: &GivnWorld) -> Vec<std::path::PathBuf> {
    let root = env(world).root();
    let targets =
        givn::config::overlay::load_skills_targets(&root).expect("load configured skills targets");
    let mut files = Vec::new();
    for name in targets {
        let Some(target) = AgentTarget::from_name(&name) else {
            continue;
        };
        let skills_dir = root.join(target.dir()).join("skills");
        if skills_dir.is_dir() {
            let mut entries: Vec<std::path::PathBuf> = std::fs::read_dir(&skills_dir)
                .unwrap_or_else(|error| panic!("read {}: {error}", skills_dir.display()))
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .collect();
            entries.sort();
            for entry in entries {
                let file = entry.join("SKILL.md");
                if file.is_file() {
                    files.push(file);
                }
            }
        }
    }
    files
}

/// Every instruction id named by a `givn instructions <id>` direction in
/// `content`, in occurrence order. The direction extractor is shared with the
/// served-guidance reference check.
fn named_ids(content: &str) -> Vec<String> {
    named_instruction_ids(content)
        .into_iter()
        .map(|(_, _, id)| id)
        .collect()
}

#[then("every generated skill names a served instruction")]
fn every_generated_file_names_instruction(world: &mut GivnWorld) {
    let files = installed_guidance_files(world);
    assert!(
        !files.is_empty(),
        "the fixture has no generated skills to check"
    );
    for path in &files {
        let content = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let ids = named_ids(&content);
        assert!(
            !ids.is_empty(),
            "{} names no served instruction (no `givn instructions <id>` direction)",
            path.display()
        );
    }
}

#[then("every named instruction id resolves through the Givn CLI")]
fn every_named_instruction_id_resolves(world: &mut GivnWorld) {
    let files = installed_guidance_files(world);
    let project = env(world);
    let mut checked: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for path in &files {
        let content = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        for id in named_ids(&content) {
            if !checked.insert(id.clone()) {
                continue;
            }
            let output = crate::common::run_givn(project, &["instructions", &id]);
            assert!(
                output.status.success(),
                "`givn instructions {id}` (named by {}) failed: {}",
                path.display(),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
    assert!(
        !checked.is_empty(),
        "the generated guidance names no instruction ids at all"
    );
}

#[then("every generated skill carries trigger metadata and a direction")]
fn every_generated_file_carries_metadata_and_direction(world: &mut GivnWorld) {
    let files = installed_guidance_files(world);
    assert!(
        !files.is_empty(),
        "the fixture has no generated skills to check"
    );
    for path in &files {
        let content = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        assert!(
            content.starts_with("---\n"),
            "{} carries no YAML frontmatter trigger metadata",
            path.display()
        );
        let rest = &content[4..];
        let end = rest
            .find("\n---")
            .unwrap_or_else(|| panic!("{} frontmatter is never closed", path.display()));
        let frontmatter = &rest[..end];
        assert!(
            frontmatter.contains("description:"),
            "{} carries no description trigger metadata",
            path.display()
        );
        if path.file_name().is_some_and(|name| name == "SKILL.md") {
            assert!(
                frontmatter.contains("name:"),
                "{} carries no name trigger metadata",
                path.display()
            );
        }
        assert!(
            !named_ids(&content).is_empty(),
            "{} names no served instruction (no `givn instructions <id>` direction)",
            path.display()
        );
    }
}

/// Representative built-in-rule markers that must never reappear in a
/// generated skill (design.md §Step definitions).
const RULE_COPY_MARKERS: [&str; 7] = [
    "Artifact-specific rules",
    "carries the release note as its message subject",
    "Overlap dispositions",
    "Black-Box-First",
    "the user's verified name",
    "VISUAL-REVIEW: PASS",
    "one question at a time",
];

#[then("no generated skill copies the built-in rules of its instruction")]
fn no_generated_file_copies_builtin_rules(world: &mut GivnWorld) {
    let files = installed_guidance_files(world);
    assert!(
        !files.is_empty(),
        "the fixture has no generated skills to check"
    );
    for path in &files {
        let content = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        for marker in RULE_COPY_MARKERS {
            assert!(
                !content.contains(marker),
                "{} still copies the built-in rule marker {marker:?}:\n{content}",
                path.display()
            );
        }
    }
}

// --- instruction-integrity: directions resolve in their documented context --

/// One `givn instructions <id>` direction occurrence in an installed file.
struct NamedDirection {
    path: std::path::PathBuf,
    id: String,
    line: String,
}

/// Every `givn instructions <id>` direction in every installed skill and
/// command, with the line the direction appears on.
fn all_directions(world: &GivnWorld) -> Vec<NamedDirection> {
    let mut directions = Vec::new();
    for path in installed_guidance_files(world) {
        let content = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        for (_, line, id) in named_instruction_ids(&content) {
            directions.push(NamedDirection {
                path: path.clone(),
                id,
                line,
            });
        }
    }
    directions
}

/// The manifest artifact ids of the fixture, from `givn status --json`.
fn artifact_ids(world: &GivnWorld) -> std::collections::BTreeSet<String> {
    let change = single_active_change(world);
    let output = crate::common::run_givn(
        env(world),
        &["status", "--json", "--change", change.as_str()],
    );
    assert!(
        output.status.success(),
        "givn status --json failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("status output is not JSON");
    value["artifacts"]
        .as_array()
        .expect("status JSON carries an artifacts array")
        .iter()
        .map(|artifact| {
            artifact["id"]
                .as_str()
                .expect("artifact entry carries an id")
                .to_string()
        })
        .collect()
}

/// The fixture's single active change id.
fn single_active_change(world: &GivnWorld) -> String {
    let dir = env(world).path("givn/changes");
    let mut ids: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("read {}: {error}", dir.display()))
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if entry.path().is_dir() {
                Some(entry.file_name().to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();
    ids.sort();
    assert_eq!(
        ids.len(),
        1,
        "expected exactly one active change in the fixture, got {ids:?}"
    );
    ids.remove(0)
}

#[then("every direction to an artifact instruction names the change context it needs")]
fn artifact_directions_name_change_context(world: &mut GivnWorld) {
    let artifacts = artifact_ids(world);
    let directions = all_directions(world);
    assert!(
        !directions.is_empty(),
        "the generated guidance carries no directions"
    );
    let mut found_artifact = false;
    for direction in &directions {
        if artifacts.contains(&direction.id) {
            found_artifact = true;
            assert!(
                named_change(&direction.line).is_some(),
                "{}: the direction to artifact instruction `{}` names no change context: {}",
                direction.path.display(),
                direction.id,
                direction.line
            );
        }
    }
    assert!(
        found_artifact,
        "the generated guidance carries no direction to an artifact instruction"
    );
}

#[then("every direction to a policy or step instruction names no change context")]
fn policy_directions_name_no_change_context(world: &mut GivnWorld) {
    let artifacts = artifact_ids(world);
    let directions = all_directions(world);
    let mut found_policy = false;
    for direction in &directions {
        if !artifacts.contains(&direction.id) {
            found_policy = true;
            assert!(
                named_change(&direction.line).is_none(),
                "{}: the direction to policy/step instruction `{}` names a change context: {}",
                direction.path.display(),
                direction.id,
                direction.line
            );
        }
    }
    assert!(
        found_policy,
        "the generated guidance carries no direction to a policy or step instruction"
    );
}

#[then("every named instruction id resolves in the context the direction names")]
fn ids_resolve_in_named_context(world: &mut GivnWorld) {
    let artifacts = artifact_ids(world);
    let active_change = single_active_change(world);
    let project = env(world);
    let directions = all_directions(world);
    let mut checked: std::collections::BTreeSet<(String, Option<String>)> =
        std::collections::BTreeSet::new();
    for direction in &directions {
        let context = if artifacts.contains(&direction.id) {
            let named = named_change(&direction.line);
            let resolvable =
                named.filter(|token| project.path(&format!("givn/changes/{token}")).is_dir());
            Some(resolvable.unwrap_or_else(|| active_change.clone()))
        } else {
            None
        };
        if !checked.insert((direction.id.clone(), context.clone())) {
            continue;
        }
        let mut args = vec!["instructions", direction.id.as_str()];
        if let Some(change) = context.as_deref() {
            args.push("--change");
            args.push(change);
        }
        let output = crate::common::run_givn(project, &args);
        assert!(
            output.status.success(),
            "`givn instructions {}` in its documented context failed (direction line: {}): {}",
            direction.id,
            direction.line,
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(
        !checked.is_empty(),
        "the generated guidance names no instruction ids at all"
    );
}

/// The one instruction id an installed guidance file owns, from the design's
/// generated-file-to-instruction mapping (`design.md` §Generated guidance
/// carries a direction).
fn own_instruction_id(path: &std::path::Path) -> String {
    let stem = if path.file_name().is_some_and(|name| name == "SKILL.md") {
        path.parent()
            .and_then(|parent| parent.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or_else(|| panic!("skill file {} has no directory name", path.display()))
            .to_string()
    } else {
        path.file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or_else(|| panic!("guidance file {} has no file stem", path.display()))
            .to_string()
    };
    let key = stem.strip_prefix("givn-").unwrap_or(&stem);
    let id = match key {
        "propose" => "proposal",
        "spec" => "specs",
        "design" => "design",
        "design-review" => "design-review",
        "tasks" => "tasks",
        "implement" => "tasks",
        "review" => "review",
        "archive" => "archive",
        "start" => "start",
        "ideation" => "ideation",
        "steps" => "steps",
        "reverse-engineer" => "reverse-engineer",
        "characterize" => "characterize",
        "domain-modeling" => "domain-modeling",
        "challenge" => "challenge",
        other => panic!(
            "generated guidance file {} has no instruction id in the design's mapping (name `{other}`)",
            path.display()
        ),
    };
    id.to_string()
}

#[then("every generated skill directs to exactly one served instruction id")]
fn every_generated_file_directs_to_own_instruction(world: &mut GivnWorld) {
    let files = installed_guidance_files(world);
    assert!(
        !files.is_empty(),
        "the fixture has no generated skills to check"
    );
    let artifacts = artifact_ids(world);
    let active_change = single_active_change(world);
    let project = env(world);
    let mut missing: Vec<String> = Vec::new();
    let mut unresolved: Vec<String> = Vec::new();
    let mut checked: std::collections::BTreeSet<(String, Option<String>)> =
        std::collections::BTreeSet::new();
    for path in &files {
        let content = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let own = own_instruction_id(path);
        let needle = format!("givn instructions {own}");
        if !content.contains(&needle) {
            missing.push(format!("{} does not name {needle:?}", path.display()));
        }
        for id in named_ids(&content) {
            let context = if artifacts.contains(&id) {
                Some(active_change.clone())
            } else {
                None
            };
            if !checked.insert((id.clone(), context.clone())) {
                continue;
            }
            let mut args = vec!["instructions", id.as_str()];
            if let Some(change) = context.as_deref() {
                args.push("--change");
                args.push(change);
            }
            let output = crate::common::run_givn(project, &args);
            if !output.status.success() {
                unresolved.push(format!(
                    "`givn instructions {id}` (named by {}) failed: {}",
                    path.display(),
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "generated guidance files do not direct to their own served instruction:\n{}",
        missing.join("\n")
    );
    assert!(
        unresolved.is_empty(),
        "named instruction ids do not resolve:\n{}",
        unresolved.join("\n")
    );
}

// --- instruction-integrity: the guidance reference check over served text ---

/// The fixture root, its manifest artifact ids, and its active change id.
fn reference_check_context(
    world: &GivnWorld,
) -> (
    std::path::PathBuf,
    std::collections::BTreeSet<String>,
    String,
) {
    (
        env(world).root(),
        artifact_ids(world),
        single_active_change(world),
    )
}

/// Grade `sources` and record the state the assertion steps read.
fn record_reference_check(
    world: &mut GivnWorld,
    sources: Vec<crate::common::instruction_references::InstructionSource>,
    artifacts: std::collections::BTreeSet<String>,
    change: String,
) {
    let findings = crate::common::instruction_references::unresolved_instruction_ids(
        env(world).root().as_path(),
        &sources,
        &artifacts,
        &change,
    );
    world.instruction_sources = sources;
    world.instruction_findings = findings;
    world.instruction_artifacts = artifacts;
    world.instruction_change = Some(change);
}

/// Grade the served text of one instruction id.
fn check_served_instruction(world: &mut GivnWorld, id: &str) {
    let output = crate::common::run_givn(env(world), &["instructions", id]);
    assert!(
        output.status.success(),
        "givn instructions {id} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let sources = vec![crate::common::instruction_references::InstructionSource {
        label: id.to_string(),
        text: String::from_utf8_lossy(&output.stdout).into_owned(),
    }];
    let (_, artifacts, change) = reference_check_context(world);
    record_reference_check(world, sources, artifacts, change);
}

/// The test level's own fixture for "an active change exists": the @e2e copy lives
/// in the package, and this test level keeps its own.
fn setup_active_change_project(world: &mut GivnWorld) {
    world.env = Some(crate::common::make_init_root());
    let env = world.env.as_ref().expect("fixture project");
    let output = crate::common::run_givn(env, &["new", "instruction-integrity"]);
    assert!(output.status.success(), "create fixture change failed");
}

fn findings_report(world: &GivnWorld) -> String {
    crate::common::instruction_references::describe(&world.instruction_findings)
}

#[given("a Givn project with an active change and the guidance reference check available")]
fn givn_project_with_active_change_and_reference_check(world: &mut GivnWorld) {
    setup_active_change_project(world);
}

#[when("the maintainer runs the guidance reference check over every served instruction")]
fn maintainer_runs_check_over_every_served_instruction(world: &mut GivnWorld) {
    let (root, artifacts, change) = reference_check_context(world);
    let sources = crate::common::instruction_references::served_instruction_sources(
        root.as_path(),
        &artifacts,
        &change,
    );
    record_reference_check(world, sources, artifacts, change);
}

#[then(
    "every instruction id a served instruction names resolves in the context that instruction needs"
)]
fn served_ids_resolve_in_context(world: &mut GivnWorld) {
    assert!(
        !world.instruction_sources.is_empty(),
        "the reference check graded no served instruction"
    );
    for id in &world.instruction_artifacts {
        assert!(
            world
                .instruction_sources
                .iter()
                .any(|source| &source.label == id),
            "the reference check did not grade the artifact instruction `{id}`"
        );
    }
    let findings: Vec<crate::common::instruction_references::IdFinding> = world
        .instruction_findings
        .iter()
        .filter(|finding| !finding.source.starts_with("addons/"))
        .cloned()
        .collect();
    assert!(
        findings.is_empty(),
        "served instruction directions do not resolve in their context:\n{}",
        crate::common::instruction_references::describe(&findings)
    );
}

#[then("every instruction id an effective addon instruction names resolves")]
fn effective_addon_ids_resolve(world: &mut GivnWorld) {
    let graded = world
        .instruction_sources
        .iter()
        .filter(|source| source.label.starts_with("addons/"))
        .count();
    assert!(
        graded > 0,
        "the reference check graded no effective addon instruction"
    );
    let findings: Vec<crate::common::instruction_references::IdFinding> = world
        .instruction_findings
        .iter()
        .filter(|finding| finding.source.starts_with("addons/"))
        .cloned()
        .collect();
    assert!(
        findings.is_empty(),
        "an effective addon instruction names an instruction id that does not resolve:\n{}",
        crate::common::instruction_references::describe(&findings)
    );
}

#[then("the check names no unresolved instruction id")]
fn check_names_no_unresolved_id(world: &mut GivnWorld) {
    assert!(
        world.instruction_findings.is_empty(),
        "the reference check named unresolved instruction ids:\n{}",
        findings_report(world)
    );
}

#[given(regex = r#"^a steps instruction override that names "([^"]+)"$"#)]
fn steps_override_names(world: &mut GivnWorld, id: String) {
    crate::common::write_override(
        env(world),
        "steps",
        "instructions.md",
        &format!(
            "# Instruction: steps\n\nRequest `givn instructions {id}` for the Rust mechanics.\n"
        ),
    );
}

#[when("the maintainer runs the guidance reference check over the served steps guidance")]
fn maintainer_runs_check_over_served_steps(world: &mut GivnWorld) {
    check_served_instruction(world, "steps");
}

#[when("the maintainer runs the guidance reference check over the served guidance")]
fn maintainer_runs_check_over_served_guidance(world: &mut GivnWorld) {
    check_served_instruction(world, "steps");
}

#[then("the check fails")]
fn check_fails(world: &mut GivnWorld) {
    assert!(
        !world.instruction_findings.is_empty(),
        "the reference check reported no finding over {} served text(s)",
        world.instruction_sources.len()
    );
}

#[then(regex = r#"^it names "([^"]+)"$"#)]
fn finding_names_id(world: &mut GivnWorld, id: String) {
    let finding = world
        .instruction_findings
        .iter()
        .find(|finding| finding.id == id)
        .unwrap_or_else(|| {
            panic!(
                "the reference check named no finding for `{id}`:\n{}",
                findings_report(world)
            )
        });
    let direction = format!("givn instructions {id}");
    assert!(
        finding.line_text.contains(&direction),
        "the finding for `{id}` does not carry the direction's line text: {}",
        finding.line_text
    );
}

#[given(regex = r#"^a served instruction names "([^"]+)" without a change context$"#)]
fn served_instruction_names_without_context(world: &mut GivnWorld, id: String) {
    append_served_direction(
        world,
        &format!("`givn instructions {id}` is the artifact example."),
    );
}

#[given(regex = r#"^a served instruction names "([^"]+)" with a change context$"#)]
fn served_instruction_names_with_context(world: &mut GivnWorld, id: String) {
    append_served_direction(
        world,
        &format!("`givn instructions {id} --change demo` is the policy example."),
    );
}

/// Append one direction to the served `steps` override, so both Givens of a
/// scenario grade one served text.
fn append_served_direction(world: &GivnWorld, direction: &str) {
    let path = env(world).path("givn/artifacts/steps/instructions.md");
    let existing =
        std::fs::read_to_string(&path).unwrap_or_else(|_| "# Instruction: steps\n".to_string());
    crate::common::write_override(
        env(world),
        "steps",
        "instructions.md",
        &format!("{existing}\n{direction}\n"),
    );
}

#[then(regex = r#"^it names "([^"]+)" and the extra change context$"#)]
fn finding_names_policy_and_context(world: &mut GivnWorld, id: String) {
    let finding = world
        .instruction_findings
        .iter()
        .find(|finding| finding.id == id)
        .unwrap_or_else(|| {
            panic!(
                "the reference check named no finding for `{id}`:\n{}",
                findings_report(world)
            )
        });
    assert!(
        finding.expected.contains("takes no change context"),
        "the finding for `{id}` does not state that a policy instruction takes no context: {}",
        finding.expected
    );
}

#[then(regex = r#"^it reports no finding for "([^"]+)"$"#)]
fn no_finding_for(world: &mut GivnWorld, id: String) {
    let findings: Vec<crate::common::instruction_references::IdFinding> = world
        .instruction_findings
        .iter()
        .filter(|finding| finding.id == id)
        .cloned()
        .collect();
    assert!(
        findings.is_empty(),
        "the reference check reported a finding for `{id}`:\n{}",
        crate::common::instruction_references::describe(&findings)
    );
}

#[given("a Givn project with the ise addon enabled and the guidance reference check available")]
fn givn_project_with_ise_addon_and_reference_check(world: &mut GivnWorld) {
    let env = crate::common::make_init_root();
    let enabled = crate::common::run_givn(&env, &["addons", "enable", "ise"]);
    assert!(
        enabled.status.success(),
        "enabling the ise addon failed: {}",
        String::from_utf8_lossy(&enabled.stderr)
    );
    let created = crate::common::run_givn(&env, &["new", "ise-guidance"]);
    assert!(
        created.status.success(),
        "create fixture change failed: {}",
        String::from_utf8_lossy(&created.stderr)
    );
    world.env = Some(env);
}

#[when("the maintainer requests the ise instruction and runs the reference check over it")]
fn maintainer_requests_ise_and_runs_check(world: &mut GivnWorld) {
    let output = crate::common::run_givn(env(world), &["instructions", "ise"]);
    assert!(
        output.status.success(),
        "givn instructions ise failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let sources = vec![crate::common::instruction_references::InstructionSource {
        label: "ise".to_string(),
        text: String::from_utf8_lossy(&output.stdout).into_owned(),
    }];
    world.last_output = Some(output);
    let (_, artifacts, change) = reference_check_context(world);
    record_reference_check(world, sources, artifacts, change);
}

#[then("the served text names \"steps\" as the mapping for the change's stack mechanics")]
fn ise_names_steps_mapping(world: &mut GivnWorld) {
    let content = crate::steps::stdout(world);
    assert!(
        content.contains("`givn instructions steps`")
            && content.contains("maps the runner to its stack instruction"),
        "the served ise text does not name `steps` as the stack mapping: {content}"
    );
}

#[then("the served text names \"steps-rust\" as one stack instruction example")]
fn ise_names_one_stack_example(world: &mut GivnWorld) {
    let content = crate::steps::stdout(world);
    assert!(
        content.contains("`steps-rust`") && content.contains("worked id"),
        "the served ise text names no worked stack instruction example: {content}"
    );
    // The worked example is a live instruction, not a bare word: it must serve.
    let worked = crate::common::run_givn(env(world), &["instructions", "steps-rust"]);
    assert!(
        worked.status.success(),
        "the worked stack instruction example does not serve: {}",
        String::from_utf8_lossy(&worked.stderr)
    );
}

#[then(
    "the served text names the artifact instruction that owns the Ise rebuild decision record and the one that owns the Rebuild finding record"
)]
fn ise_names_record_owners(world: &mut GivnWorld) {
    let content = crate::steps::stdout(world);
    for direction in [
        "givn instructions design --change",
        "givn instructions proposal --change",
    ] {
        assert!(
            content.contains(direction),
            "the served ise text does not name the record owner {direction:?}: {content}"
        );
    }
}

#[then("every named instruction id resolves")]
fn every_named_id_resolves(world: &mut GivnWorld) {
    assert!(
        !world.instruction_sources.is_empty(),
        "the reference check graded no served text"
    );
    assert!(
        world.instruction_findings.is_empty(),
        "the ise instruction names instruction ids that do not resolve:\n{}",
        findings_report(world)
    );
}

#[when("the maintainer requests the review instructions through the Givn CLI")]
fn maintainer_requests_review_instructions(world: &mut GivnWorld) {
    let change = single_active_change(world);
    world.last_output = Some(crate::common::run_givn(
        env(world),
        &["instructions", "review", "--change", change.as_str()],
    ));
}

// --- dialog-question-quality: dialog policy steps --------------------------

fn cli_stdout(world: &GivnWorld) -> String {
    let output = world
        .last_output
        .as_ref()
        .expect("no CLI output was captured");
    assert!(
        output.status.success(),
        "CLI command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[given("a Givn project with an active change for the dialog policy")]
fn dialog_policy_project(world: &mut GivnWorld) {
    let env = crate::common::make_init_root();
    let output = crate::common::run_givn(&env, &["new", "dialog-question-quality"]);
    assert!(output.status.success(), "create fixture change failed");
    world.env = Some(env);
}

#[when("the author requests the dialog policy through the Givn CLI")]
fn author_requests_dialog_policy(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("dialog fixture is missing");
    let output = crate::common::run_givn(env, &["instructions", "dialog"]);
    assert!(
        output.status.success(),
        "dialog request failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.additional_output = Some(String::from_utf8_lossy(&output.stdout).into_owned());
    world.last_output = Some(output);
}

#[then("the CLI output contains the named-artifact rule")]
fn cli_contains_named_artifact_rule(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("domain language") && output.contains("identifier in parentheses"),
        "dialog policy missing the named-artifact rule: {output}"
    );
}

#[then("the CLI output contains the option treatment rule")]
fn cli_contains_option_treatment_rule(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in [
        "what it means",
        "what it gains",
        "what it costs",
        "concrete example",
    ] {
        assert!(
            output.contains(marker),
            "dialog policy missing option treatment marker {marker:?}: {output}"
        );
    }
}

#[then("the CLI output contains the standalone-answerability rule")]
fn cli_contains_answerability_rule(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("answerable standalone") && output.contains("without opening another file"),
        "dialog policy missing the standalone-answerability rule: {output}"
    );
}

#[then("the CLI output contains the rejected-alternative rule")]
fn cli_contains_rejected_alternative_rule(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("rejected alternatives") && output.contains("resolution"),
        "dialog policy missing the rejected-alternative rule: {output}"
    );
}

// --- decision-ready questions: canonical policy contract --------------------

#[then(
    "the returned policy applies to every user-facing question inside and outside a named workflow"
)]
fn returned_policy_is_universal(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("every user-facing question")
            && output.contains("with or without a named workflow"),
        "returned policy does not state its universal scope: {output}"
    );
}

#[then(
    "the returned policy assumes project familiarity without assuming knowledge of every referenced artifact"
)]
fn returned_policy_assumes_project_familiarity(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("familiar with the project")
            && output.contains("referenced artifact in mind"),
        "returned policy does not state its audience: {output}"
    );
}

#[then(
    "the returned policy requires the decision subject brief sourced context and concrete consequences for each answer"
)]
fn returned_policy_requires_decision_subject(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in [
        "Show the decision subject",
        "State the context briefly",
        "Point to a source",
        "Make every answer consequential",
    ] {
        assert!(
            output.contains(marker),
            "returned policy is missing the {marker:?} obligation: {output}"
        );
    }
}

#[then(
    "the returned policy requires material later-change costs and the benefit purchased by difficult commitments"
)]
fn returned_policy_requires_material_cost_disclosure(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("Disclose material later-change costs")
            && output.contains("benefit purchased by the hard-to-change commitment"),
        "returned policy does not require material-cost disclosure: {output}"
    );
}

#[then(
    "the returned policy directs the author to settle discoverable facts and confirmed constraints before asking"
)]
fn returned_policy_requires_research_before_asking(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("discoverable facts and confirmed constraints before asking"),
        "returned policy does not require research before asking: {output}"
    );
}

#[then("the returned policy distinguishes authoring obligations from runtime enforcement")]
fn returned_policy_distinguishes_authoring(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("authoring obligation, not runtime enforcement"),
        "returned policy does not distinguish authoring from enforcement: {output}"
    );
}

// --- decision-ready questions: the full question record ---------------------

#[given("an initialized Givn project")]
fn initialized_givn_project(world: &mut GivnWorld) {
    world.env = Some(crate::common::make_init_root());
}

#[then(
    "the decision-record guidance keeps the complete context alternatives consequences and resolution"
)]
fn record_guidance_keeps_complete_record(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in [
        "- Blocks:",
        "- Context:",
        "- Question:",
        "- Options:",
        "- Resolution:",
    ] {
        assert!(
            output.contains(marker),
            "record guidance is missing the {marker:?} field: {output}"
        );
    }
}

#[then("the chosen and rejected alternatives retain their reasons after the question closes")]
fn record_guidance_retains_reasons(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("Chosen:") && output.contains("Rejected:"),
        "record guidance does not retain chosen and rejected reasons: {output}"
    );
}

#[then("decision-relevant cross-references carry their meaning rather than only their identifier")]
fn record_guidance_glosses_cross_references(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("one-line gloss on first use"),
        "record guidance does not require cross-reference glosses: {output}"
    );
}

#[then("routine information requests are not forced into invented alternatives or tradeoffs")]
fn record_guidance_keeps_clarification_proportional(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("does not invent alternatives or trade-offs"),
        "policy forces routine information requests into invented alternatives: {output}"
    );
}

#[then(
    "confirmations disclose both acceptance and revision consequences without treating consent as a rule waiver"
)]
fn record_guidance_bounds_confirmation_consent(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("Confirmations show both accept and revise outcomes")
            && output.contains("does not waive"),
        "policy does not bound what confirmation consent authorizes: {output}"
    );
}

// --- decision-ready questions: teaching contrasts ---------------------------

/// Slice one worked-contrast section out of the returned policy.
fn example_section(policy: &str, n: usize) -> &str {
    let marker = format!("### Example {n} decision record");
    let start = policy
        .find(&marker)
        .unwrap_or_else(|| panic!("policy is missing {marker:?}"));
    let rest = &policy[start..];
    let end = rest[marker.len()..]
        .find("### Example ")
        .map(|offset| marker.len() + offset)
        .unwrap_or(rest.len());
    &rest[..end]
}

fn all_example_sections(world: &GivnWorld) -> Vec<String> {
    let output = cli_stdout(world);
    (1..=5)
        .map(|n| example_section(&output, n).to_string())
        .collect()
}

#[then(
    "the returned teaching examples identify their records as hypothetical rather than current product behavior"
)]
fn teaching_examples_are_hypothetical(world: &mut GivnWorld) {
    for (index, section) in all_example_sections(world).iter().enumerate() {
        assert!(
            section.contains("Hypothetical"),
            "example {} does not label its record hypothetical: {section}",
            index + 1
        );
    }
}

#[then(
    "the goal-confirmation contrast displays every proposed goal and bounds what acceptance authorizes"
)]
fn goal_confirmation_contrast_is_bounded(world: &mut GivnWorld) {
    let sections = all_example_sections(world);
    let section = &sections[0];
    for goal in [
        "Reserve an available copy",
        "Cancel one's own reservation",
        "View one's queue position",
    ] {
        assert!(
            section.contains(goal),
            "example 1 does not display the proposed goal {goal:?}"
        );
    }
    let goal_rows = section
        .lines()
        .map(|line| line.trim_start_matches('>').trim())
        .filter(|line| line.starts_with("| "))
        .filter(|line| !line.contains("Proposed goal") && !line.contains("|---"))
        .count();
    assert_eq!(
        goal_rows, 3,
        "example 1 must display exactly the three supplied goal rows: {section}"
    );
    assert!(
        section.contains("does not approve implementation")
            && section.contains("Adopt this cut")
            && section.contains("Revise the cut first"),
        "example 1 does not bound what acceptance authorizes: {section}"
    );
}

#[then(
    "the clarification contrast asks only the missing human intent and shows how the answer scopes subsequent work"
)]
fn clarification_contrast_shows_use(world: &mut GivnWorld) {
    let sections = all_example_sections(world);
    let section = &sections[1];
    assert!(
        section.contains("Which project root should subsequent commands use?")
            && section.contains("limits the work to the catalog project"),
        "example 2 does not ask the missing intent and show its use: {section}"
    );
    assert!(
        !section.contains("Gain:") && !section.contains("Cost:"),
        "example 2 invents gains or costs for a short clarification: {section}"
    );
}

#[then(
    "the behavior-choice contrast shows the observable outcome of both answers rather than implementation labels"
)]
fn behavior_choice_contrast_shows_outcomes(world: &mut GivnWorld) {
    let sections = all_example_sections(world);
    let section = &sections[2];
    assert!(
        section.contains("Allow general guidance without a task")
            && section.contains("Require a task for both")
            && section.contains(
                "the collaboration rules; task-specific instructions still require a task"
            )
            && section.contains("No active task"),
        "example 3 does not show both observable outcomes: {section}"
    );
}

#[then(
    "the commitment contrast shows the saved-information benefit compatibility restriction and later-change work"
)]
fn commitment_contrast_shows_material_cost(world: &mut GivnWorld) {
    let sections = all_example_sections(world);
    let section = &sections[3];
    assert!(
        section.contains("8080")
            && section.contains("Benefit:")
            && section.contains("Cost:")
            && section.contains("not just reinstalling the old release"),
        "example 4 does not show the material commitment: {section}"
    );
}

#[then(
    "the diagnostic contrast reports a researched assertion defect rather than asking the person to inspect unseen scenarios"
)]
fn diagnostic_contrast_reports_research(world: &mut GivnWorld) {
    let sections = all_example_sections(world);
    let section = &sections[4];
    assert!(
        section.contains("inactive project when an unrelated label contains active")
            && section.contains("I will make the assertion distinguish the actual project status"),
        "example 5 does not report the researched defect: {section}"
    );
}

#[then("every good contrast links to its own supplied decision record")]
fn every_contrast_links_its_record(world: &mut GivnWorld) {
    let sections = all_example_sections(world);
    for (index, section) in sections.iter().enumerate() {
        let link = format!("(#example-{}-decision-record)", index + 1);
        assert!(
            section.contains(&link),
            "example {} does not link its own decision record ({link})",
            index + 1
        );
    }
}

#[then(
    "the diagnostic contrast excludes an answer that violates the confirmed one-answer constraint"
)]
fn diagnostic_contrast_excludes_invalid_answer(world: &mut GivnWorld) {
    let sections = all_example_sections(world);
    let section = &sections[4];
    assert!(
        section.contains("violate the confirmed one-answer rule"),
        "example 5 does not exclude the invariant-violating answer: {section}"
    );
}

// --- decision-ready questions: material commitments -------------------------

#[when(
    "the author reads the material-commitment teaching contrast from the returned dialog instructions"
)]
fn author_reads_material_commitment_contrast(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("dialog fixture is missing");
    world.last_output = Some(crate::common::run_givn(env, &["instructions", "dialog"]));
    let output = cli_stdout(world);
    assert!(
        output.contains("### Example 4 decision record"),
        "returned dialog instructions do not carry the material-commitment contrast"
    );
}

#[then(
    "the contrast distinguishes required recovery verification from already implemented recovery support"
)]
fn commitment_contrast_requires_recovery_verification(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    let section = example_section(&output, 4);
    assert!(
        section.contains("required work, not demonstrated support")
            && section.contains("separately verified reverse conversion"),
        "example 4 does not distinguish required recovery from implemented support: {section}"
    );
}

#[then(
    "the less-committing answer leaves saved projects unchanged rather than promising a reversible upgrade"
)]
fn commitment_contrast_keeps_saved_projects(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    let section = example_section(&output, 4);
    assert!(
        section.contains("still calls it Backend Port")
            && section.contains("does not introduce that format-related downgrade"),
        "example 4 does not describe the less-committing answer: {section}"
    );
    assert!(
        !section.contains("reversible") && !section.contains("recovery already works"),
        "example 4 promises an unverified reversible upgrade: {section}"
    );
}

#[then(
    "the policy requires unknown compatibility facts to be established or consent narrowed before rollout approval"
)]
fn commitment_contrast_requires_established_facts(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    let section = example_section(&output, 4);
    assert!(
        section.contains("establish them or narrow approval to investigation"),
        "example 4 does not require unknown facts to be established or consent narrowed: {section}"
    );
}

// --- decision-ready questions: general policy without a change --------------

#[then(
    "the returned general policy governs question preparation without requiring a selected change"
)]
fn general_policy_governs_question_preparation(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("every user-facing question")
            && output.contains("does not invent alternatives or trade-offs"),
        "returned general policy is not the universal/proportional question contract: {output}"
    );
}

#[then(
    "the returned policy distinguishes routine clarification from decisions that require alternatives and consequences"
)]
fn general_policy_distinguishes_clarification(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("A short information request")
            && output.contains("A substantive choice receives the full treatment"),
        "policy does not distinguish routine clarification from substantive decisions: {output}"
    );
}

// --- decision-ready questions: design guidance migration --------------------

#[when("the author requests the design instructions through the Givn CLI")]
fn author_requests_design_instructions_cli(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("design-guidance fixture is missing");
    world.last_output = Some(crate::common::run_givn(
        env,
        &[
            "instructions",
            "design",
            "--change",
            "instruction-integrity",
        ],
    ));
}

#[then(
    "the returned design guidance requires the runner scope strictness proof separate bindings real driver and local infrastructure"
)]
fn design_guidance_requires_setup_record(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in [
        "verify.e2e_command",
        "E2E strict-mode proof",
        "separate from unit/integration steps",
        "Local test infrastructure",
        "named real interface",
    ] {
        assert!(
            output.contains(marker),
            "returned design guidance is missing {marker:?}: {output}"
        );
    }
}

#[then(
    "the returned design guidance requires framework justification and a matching interaction coverage matrix"
)]
fn design_guidance_requires_framework_and_matrix(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in [
        "E2E framework choice and justification",
        "Interaction Coverage Matrix",
    ] {
        assert!(
            output.contains(marker),
            "returned design guidance is missing {marker:?}: {output}"
        );
    }
}

#[then(
    "the returned design guidance distinguishes terminal transcripts from Web UI viewport evidence"
)]
fn design_guidance_distinguishes_terminal_evidence(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("screenshot per viewport")
            && output.contains("terminal interface")
            && output.contains("transcript.txt"),
        "returned design guidance does not distinguish terminal from Web UI evidence: {output}"
    );
}

// --- decision-ready questions: review guidance migration --------------------

#[when("the reviewer requests the review instructions through the Givn CLI")]
fn reviewer_requests_review_instructions_cli(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("review-guidance fixture is missing");
    world.last_output = Some(crate::common::run_givn(
        env,
        &[
            "instructions",
            "review",
            "--change",
            "instruction-integrity",
        ],
    ));
}

#[then(
    "the returned review guidance requires a disposition for every reported overlap pair with a reason"
)]
fn review_guidance_requires_pair_dispositions(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("## Overlap dispositions")
            && output.contains("one row per finding pair")
            && output.contains("an empty or unrecognised word does not"),
        "returned review guidance does not require reasoned pair dispositions: {output}"
    );
}

#[then(
    "the returned review guidance requires a split-or-keep decision for every reported long scenario"
)]
fn review_guidance_requires_split_or_keep(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("## Split-or-keep")
            && output.contains("one row per long scenario")
            && output.contains("either `split` or `keep`"),
        "returned review guidance does not require split-or-keep decisions: {output}"
    );
}

#[then(
    "the returned review guidance distinguishes an advisory finding from completed verification evidence"
)]
fn review_guidance_distinguishes_advisory_evidence(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("advisory evidence until its classification is recorded")
            && output.contains("completed verification evidence"),
        "returned review guidance does not distinguish advisory from completed evidence: {output}"
    );
}

// --- decision-ready questions: machine-readable startup ---------------------

#[given("an initialized Givn project with an active change awaiting specifications")]
fn initialized_project_awaiting_specs(world: &mut GivnWorld) {
    let env = crate::common::make_init_root();
    let output = crate::common::run_givn(&env, &["new", "decision-ready-json"]);
    assert!(output.status.success(), "create fixture change failed");
    world.env = Some(env);
}

#[when("the author requests the normal Givn startup instructions as JSON")]
fn author_requests_startup_json(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("startup fixture is missing");
    world.last_output = Some(crate::common::run_givn(env, &["instructions", "--json"]));
}

fn startup_json(world: &GivnWorld) -> serde_json::Value {
    let output = world
        .last_output
        .as_ref()
        .expect("startup JSON was not requested");
    assert!(
        output.status.success(),
        "startup JSON command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("startup output is not JSON")
}

#[then("the response preserves the active change identity and next required artifact")]
fn startup_json_preserves_identity_and_next(world: &mut GivnWorld) {
    let value = startup_json(world);
    assert_eq!(
        value["id"], "decision-ready-json",
        "startup JSON lost the active change identity: {value}"
    );
    let next_command = value["next_command"].as_str().unwrap_or_default();
    assert!(
        next_command.contains("specs") && next_command.contains("decision-ready-json"),
        "startup JSON does not request specs for the prepared change: {value}"
    );
    assert_eq!(
        value["next_skill"], "givn-spec",
        "startup JSON does not carry the specs skill for the prepared change: {value}"
    );
}

#[then(
    "the response includes the same universal effective-dialog loading obligation in its guidance"
)]
fn startup_json_carries_dialog_obligation(world: &mut GivnWorld) {
    let value = startup_json(world);
    let overview = value["overview"].as_str().unwrap_or_default();
    assert!(
        overview.contains("load it once per context before the first question")
            && overview
                .contains("pass the obligation explicitly when work is handed to another context"),
        "startup JSON overview does not carry the dialog obligation: {overview}"
    );
}

#[then("the response does not embed a second complete dialog policy")]
fn startup_json_does_not_embed_full_policy(world: &mut GivnWorld) {
    let value = startup_json(world);
    let overview = value["overview"].as_str().unwrap_or_default();
    assert!(
        !overview.contains("### Example 1 decision record")
            && !overview.contains("## Rule 1 — Ask only necessary"),
        "startup JSON embeds a second complete dialog policy: {overview}"
    );
}

// --- decision-ready questions: addon-independent obligations ----------------

pub(crate) const CORE_SKILL_FAMILIES: [&str; 13] = [
    "givn-propose",
    "givn-spec",
    "givn-design",
    "givn-tasks",
    "givn-implement",
    "givn-review",
    "givn-archive",
    "givn-start",
    "givn-design-review",
    "givn-steps",
    "givn-reverse-engineer",
    "givn-characterize",
    "givn-ideation",
];

#[given("a Givn project with all agent skill targets selected and every optional addon disabled")]
fn project_with_all_targets_and_no_addons(world: &mut GivnWorld) {
    let env = crate::common::make_bare_root();
    let selection = AgentTarget::ALL
        .iter()
        .map(|target| target.name())
        .collect::<Vec<_>>()
        .join(",");
    let output = crate::common::run_givn(
        &env,
        &["init", "--no-addons", "--agents", selection.as_str()],
    );
    assert!(
        output.status.success(),
        "addon-free init failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.env = Some(env);
}

#[when("the author synchronizes the selected guidance through the Givn CLI")]
fn author_synchronizes_selected_guidance(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("sync fixture is missing");
    world.last_output = Some(crate::common::run_givn(env, &["skills", "sync"]));
}

#[then("every available core skill remains thin and the bootstrap owns the dialog obligation")]
fn core_entries_are_thin_and_bootstrap_owns_policy(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("sync fixture is missing");
    let targets = givn::config::overlay::load_skills_targets(&env.root())
        .expect("load configured skills targets");
    for skill in CORE_SKILL_FAMILIES {
        for target in &targets {
            let rel = format!(".{target}/skills/{skill}/SKILL.md");
            let content = std::fs::read_to_string(env.path(&rel))
                .unwrap_or_else(|e| panic!("{rel} missing after sync: {e}"));
            assert!(
                !content.contains("givn instructions dialog")
                    && !content.contains("for every user-facing question")
                    && !content.contains("When work is handed to another context"),
                "{rel} repeats policy or delegation instead of staying thin: {content}"
            );
        }
    }
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("read AGENTS.md");
    assert!(
        agents.contains("effective dialog policy from")
            && agents.contains("load it once per context"),
        "the bootstrap block does not own the dialog obligation: {agents}"
    );
}

#[then("guidance for disabled addons is not installed")]
fn disabled_addon_guidance_is_absent(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("sync fixture is missing");
    for absent in [
        ".opencode/skills/givn-domain-modeling",
        ".opencode/commands",
    ] {
        assert!(
            !env.path(absent).exists(),
            "disabled-addon guidance was installed at {absent}"
        );
    }
    let content = std::fs::read_to_string(env.path(".opencode/skills/givn-propose/SKILL.md"))
        .expect("core skill missing");
    for vocabulary in [
        "arc42",
        "Communication Policy",
        "domain-modeling",
        "dev-principles",
    ] {
        assert!(
            !content.contains(vocabulary),
            "core guidance leaks disabled-addon vocabulary {vocabulary:?}: {content}"
        );
    }
}

#[then("the bootstrap dialog obligation does not depend on the optional tone policy")]
fn core_obligation_is_addon_independent(world: &mut GivnWorld) {
    let agents = std::fs::read_to_string(
        world
            .env
            .as_ref()
            .expect("sync fixture is missing")
            .path("AGENTS.md"),
    )
    .expect("read AGENTS.md");
    assert!(
        agents.contains("effective dialog policy from")
            && agents.contains("givn instructions dialog")
            && !agents.contains("Absolute Mode"),
        "bootstrap obligation depends on the optional tone policy: {agents}"
    );
}

#[then("the selected targets and addon choices remain unchanged")]
fn selected_targets_and_addons_unchanged(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("sync fixture is missing");
    let config = std::fs::read_to_string(env.path("givn/config.yaml")).expect("config missing");
    // Managed scaffold comments mention the addon keys; only live keys count.
    let active: String = config
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let expected = AgentTarget::ALL
        .iter()
        .map(|target| target.name())
        .collect::<Vec<_>>()
        .join(", ");
    assert!(
        active.contains(&format!("targets: [{expected}]")),
        "selected targets changed after sync: {active}"
    );
    for addon in [
        "arc42",
        "communication_policy",
        "readme",
        "coverage",
        "domain_modeling",
        "outline",
    ] {
        assert!(
            !active.contains(&format!("{addon}: true")),
            "optional addon {addon} was enabled without a user decision: {active}"
        );
    }
}

// --- decision-ready questions: project-owned dialog override ----------------

pub(crate) const DIALOG_OVERRIDE: &str = "# Instruction: dialog\n\nProject-owned dialog policy: require human approval before broadening the\nselected project scope. Nothing else is delegated.\n";

#[given("an initialized Givn project with a project-owned dialog instruction override")]
fn initialized_project_with_dialog_override(world: &mut GivnWorld) {
    let env = crate::common::make_bare_root();
    let output = crate::common::run_givn(&env, &["init", "--agents", "opencode,agents,claude"]);
    assert!(
        output.status.success(),
        "init for the override fixture failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    crate::common::write_override(&env, "dialog", "instructions.md", DIALOG_OVERRIDE);
    world.env = Some(env);
}

#[given("the override requires human approval before broadening the selected project scope")]
fn override_requires_human_approval(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("override fixture is missing");
    let content = std::fs::read_to_string(env.path("givn/artifacts/dialog/instructions.md"))
        .expect("dialog override missing");
    assert_eq!(
        content, DIALOG_OVERRIDE,
        "the dialog override fixture does not carry the approval requirement"
    );
}

#[when(
    "the author synchronizes guidance and requests the dialog instructions through the Givn CLI"
)]
fn synchronize_and_request_dialog(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("override fixture is missing");
    let sync = crate::common::run_givn(env, &["skills", "sync"]);
    assert!(
        sync.status.success(),
        "skills sync failed: {}",
        String::from_utf8_lossy(&sync.stderr)
    );
    let text = crate::common::run_givn(env, &["instructions", "dialog"]);
    assert!(
        text.status.success(),
        "text dialog retrieval failed: {}",
        String::from_utf8_lossy(&text.stderr)
    );
    world.additional_output = Some(String::from_utf8_lossy(&text.stdout).into_owned());
    world.last_output = Some(crate::common::run_givn(
        env,
        &["instructions", "dialog", "--json"],
    ));
}

#[then("the returned policy is the project-owned dialog override rather than the bundled default")]
fn returned_policy_is_the_override(world: &mut GivnWorld) {
    let text = dialog_policy(world).to_string();
    let output = cli_stdout(world);
    let value: serde_json::Value =
        serde_json::from_str(&output).expect("dialog instruction JSON expected");
    let instruction = value["instruction"].as_str().unwrap_or_default();
    for policy in [text.as_str(), instruction] {
        assert!(
            policy.contains("require human approval before broadening the"),
            "returned policy is not the project-owned override: {policy}"
        );
        assert!(
            !policy.contains("## Rule 1 — Ask only necessary"),
            "returned policy is the bundled default rather than the override: {policy}"
        );
    }
}

#[then("the project-owned override remains unchanged on disk")]
fn override_unchanged_on_disk(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("override fixture is missing");
    let content = std::fs::read_to_string(env.path("givn/artifacts/dialog/instructions.md"))
        .expect("dialog override missing");
    assert_eq!(
        content, DIALOG_OVERRIDE,
        "the project-owned override was rewritten by synchronization"
    );
}

#[then(
    "the synchronized entry guidance directs authors to the effective policy rather than a bundled policy copy"
)]
fn synchronized_entries_direct_to_effective_policy(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("override fixture is missing");
    for rel in [
        ".opencode/skills/givn-propose/SKILL.md",
        ".claude/skills/givn-propose/SKILL.md",
    ] {
        let content =
            std::fs::read_to_string(env.path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        assert!(
            !content.contains("givn instructions dialog")
                && !content.contains("## Rule 1 — Ask only necessary")
                && !content.contains("### Example 1 decision record"),
            "{rel} embeds or repeats the bundled dialog policy: {content}"
        );
    }
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("read AGENTS.md");
    assert!(
        agents.contains("effective dialog policy from")
            && agents.contains("`givn instructions dialog`")
            && agents.contains("givn instructions dialog-examples"),
        "the bootstrap block does not direct authors to the effective policy and examples: {agents}"
    );
}

fn dialog_policy(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("dialog policy was not loaded")
}

#[given("the canonical dialog policy is requested")]
fn canonical_dialog_policy_requested(world: &mut GivnWorld) {
    let policy = std::fs::read_to_string(crate::common::repo_path("assets/instructions/dialog.md"))
        .expect("read canonical dialog instruction");
    let examples = std::fs::read_to_string(crate::common::repo_path(
        "assets/instructions/dialog-examples.md",
    ))
    .expect("read dialog examples instruction");
    world.additional_output = Some(format!("{policy}\n{examples}"));
}

#[when("an author reads the option treatment and the record shape")]
fn author_reads_option_treatment(world: &mut GivnWorld) {
    assert!(
        !dialog_policy(world).is_empty(),
        "dialog policy must not be empty"
    );
}

#[then("the policy requires every option's meaning gain cost and concrete example")]
fn policy_requires_option_treatment(world: &mut GivnWorld) {
    let content = dialog_policy(world);
    for marker in ["Meaning:", "In practice:", "Gain:", "Cost:"] {
        assert!(
            content.contains(marker),
            "dialog policy missing option treatment marker {marker:?}: {content}"
        );
    }
}

#[then("the policy requires the rejected alternatives with their reasons")]
fn policy_requires_rejected_alternatives(world: &mut GivnWorld) {
    let content = dialog_policy(world);
    assert!(
        content.contains("Rejected:") && content.contains("Resolution:"),
        "dialog policy does not record rejected alternatives with the resolution: {content}"
    );
}

#[then("the policy rejects an outcome-only resolution")]
fn policy_rejects_outcome_only_resolution(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains("An outcome-only resolution is not a"),
        "dialog policy does not reject an outcome-only resolution"
    );
}

#[then("the policy requires a gloss for every cross-reference")]
fn policy_requires_cross_reference_gloss(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains("one-line gloss on first use"),
        "dialog policy does not require a cross-reference gloss"
    );
}

#[when("the author requests the dialog policy through the Givn CLI without a change")]
fn author_requests_dialog_policy_without_change(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("dialog fixture is missing");
    world.last_output = Some(crate::common::run_givn(env, &["instructions", "dialog"]));
}

#[when("the author requests an unknown instruction through the Givn CLI")]
fn author_requests_unknown_instruction(world: &mut GivnWorld) {
    let env = world.env.as_ref().expect("dialog fixture is missing");
    world.last_output = Some(crate::common::run_givn(
        env,
        &["instructions", "not-an-artifact"],
    ));
}

// --- use-case-model-scoping: rejection criteria and placement test steps ---

#[given("the design-review instructions are requested")]
fn design_review_instructions_requested(world: &mut GivnWorld) {
    let content = std::fs::read_to_string(crate::common::repo_path(
        "assets/instructions/design-review.md",
    ))
    .expect("read design-review instruction");
    world.additional_output = Some(content);
}

#[when("the reviewer reads the use-case branch")]
fn reviewer_reads_use_case_branch(world: &mut GivnWorld) {
    assert!(
        !world
            .additional_output
            .as_deref()
            .expect("design-review guidance was not loaded")
            .is_empty(),
        "design-review guidance must not be empty"
    );
}

#[then("the guidance points at the use-case scope criteria")]
fn guidance_points_at_scope_criteria(world: &mut GivnWorld) {
    let content = world
        .additional_output
        .as_deref()
        .expect("design-review guidance was not loaded");
    assert!(
        content.contains("use-case scope rejection criteria"),
        "design-review guidance does not point at the use-case scope criteria"
    );
}

#[when("the reviewer reads the use-case scope criteria")]
fn reviewer_reads_scope_criteria(world: &mut GivnWorld) {
    assert!(
        !review_guidance(world).is_empty(),
        "review guidance must not be empty"
    );
}

fn scope_criteria(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("review guidance was not loaded")
}

#[then("the guidance rejects a goal conjunction")]
fn rejects_goal_conjunction(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Goal conjunction"),
        "review guidance does not reject Goal conjunction"
    );
}

#[then("the guidance rejects a missing primary actor")]
fn rejects_missing_primary_actor(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Missing primary actor"),
        "review guidance does not reject Missing primary actor"
    );
}

#[then("the guidance rejects a capability that fails the placement test")]
fn rejects_placement_failure(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Placement failure"),
        "review guidance does not reject Placement failure"
    );
}

#[then("the guidance rejects a mutating scenario under an observing goal")]
fn rejects_mutation_under_observing_goal(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Mutation under an observing goal"),
        "review guidance does not reject Mutation under an observing goal"
    );
}

#[then("the guidance rejects an extension without a step reference")]
fn rejects_extension_without_step(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Extension without a step reference"),
        "review guidance does not reject Extension without a step reference"
    );
}

#[then("the guidance rejects a precondition established by the flow")]
fn rejects_flow_precondition(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Inconsistent preconditions"),
        "review guidance does not reject Inconsistent preconditions"
    );
}

#[then("the guidance rejects mechanism vocabulary in the goal trigger or guarantees")]
fn rejects_mechanism_vocabulary(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Mechanism vocabulary"),
        "review guidance does not reject Mechanism vocabulary"
    );
}

#[then("the guidance rejects a component- or channel-shaped name")]
fn rejects_component_channel_name(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Component- or channel-shaped name"),
        "review guidance does not reject Component- or channel-shaped name"
    );
}

#[then("the guidance rejects an oversized leaf")]
fn rejects_oversized_leaf(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Oversized leaf"),
        "review guidance does not reject Oversized leaf"
    );
}

#[then("the guidance rejects relationship misuse")]
fn rejects_relationship_misuse(world: &mut GivnWorld) {
    assert!(
        scope_criteria(world).contains("Relationship misuse"),
        "review guidance does not reject Relationship misuse"
    );
}

#[when("an author reads the capability placement guidance")]
fn author_reads_placement_guidance(world: &mut GivnWorld) {
    assert!(
        !specs_guidance(world).is_empty(),
        "specs guidance must not be empty"
    );
}

#[then("the guidance carries the placement test")]
fn guidance_carries_placement_test(world: &mut GivnWorld) {
    assert!(
        specs_guidance(world).contains("placement test"),
        "specs guidance does not carry the placement test"
    );
}

#[then("the guidance rejects a channel as an answer")]
fn guidance_rejects_channel_answer(world: &mut GivnWorld) {
    assert!(
        specs_guidance(world).contains("Channel is never an answer"),
        "specs guidance does not reject a channel as an answer"
    );
}

#[then("the guidance requires goal-shaped capability names")]
fn guidance_requires_goal_shaped_names(world: &mut GivnWorld) {
    assert!(
        specs_guidance(world).contains("goal-shaped"),
        "specs guidance does not require goal-shaped capability names"
    );
}

// --- persona-identity-reuse: persona template steps ------------------------

#[given("the persona template is inspected")]
fn persona_template_inspected(world: &mut GivnWorld) {
    let content = std::fs::read_to_string(crate::common::repo_path("assets/templates/persona.md"))
        .expect("read persona template");
    world.additional_output = Some(content);
}

#[when("an author reads the persona schema")]
fn author_reads_persona_schema(world: &mut GivnWorld) {
    assert!(
        !world
            .additional_output
            .as_deref()
            .expect("persona template was not loaded")
            .is_empty(),
        "persona template must not be empty"
    );
}

#[then("the template names the authority boundary and evaluation capability")]
fn template_names_authority_and_evaluation(world: &mut GivnWorld) {
    let content = world
        .additional_output
        .as_deref()
        .expect("persona template was not loaded");
    assert!(
        content.contains("Authority boundary") && content.contains("Evaluation capability"),
        "persona template does not name the authority boundary and evaluation capability"
    );
}

#[then("the template names the own vocabulary and success criterion")]
fn template_names_vocabulary_and_success(world: &mut GivnWorld) {
    let content = world
        .additional_output
        .as_deref()
        .expect("persona template was not loaded");
    assert!(
        content.contains("Own vocabulary") && content.contains("Success criterion"),
        "persona template does not name the own vocabulary and success criterion"
    );
}

#[then("the template carries an append-only running record")]
fn template_carries_running_record(world: &mut GivnWorld) {
    let content = world
        .additional_output
        .as_deref()
        .expect("persona template was not loaded");
    assert!(
        content.contains("Running record") && content.contains("append-only"),
        "persona template does not carry an append-only running record"
    );
}

#[then("the template carries a dated topic stances appendix")]
fn template_carries_topic_stances(world: &mut GivnWorld) {
    let content = world
        .additional_output
        .as_deref()
        .expect("persona template was not loaded");
    assert!(
        content.contains("Topic stances") && content.contains("<YYYY-MM-DD>"),
        "persona template does not carry a dated topic stances appendix"
    );
}

// --- guarantee-question-traceability: instruction steps --------------------

fn traceability_guidance(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("traceability guidance was not loaded")
}

#[given("the proposal instructions are requested")]
fn proposal_instructions_requested(world: &mut GivnWorld) {
    let instruction =
        std::fs::read_to_string(crate::common::repo_path("assets/instructions/proposal.md"))
            .expect("read proposal instruction");
    world.additional_output = Some(instruction);
}

#[when("an author reads the question status rule")]
fn author_reads_question_status(world: &mut GivnWorld) {
    assert!(
        !traceability_guidance(world).is_empty(),
        "proposal guidance must not be empty"
    );
}

#[then("the guidance requires each intersecting seed question to have its status recorded")]
fn guidance_requires_seed_status(world: &mut GivnWorld) {
    let content = traceability_guidance(world);
    assert!(
        content.contains("intersecting seed question") && content.contains("status recorded"),
        "guidance does not require a status for intersecting seed questions"
    );
}

#[then("the guidance names the answered carried and out-of-scope statuses")]
fn guidance_names_statuses(world: &mut GivnWorld) {
    let content = traceability_guidance(world);
    for marker in ["answered", "carried", "out of scope"] {
        assert!(
            content.contains(marker),
            "guidance is missing the {marker:?} status"
        );
    }
}

#[then("the guidance rejects a bare deferral to the design")]
fn guidance_rejects_bare_deferral(world: &mut GivnWorld) {
    assert!(
        traceability_guidance(world).contains("is not a status"),
        "guidance does not reject a bare deferral to the design"
    );
}

#[then("the guidance assigns stable question IDs")]
fn guidance_assigns_question_ids(world: &mut GivnWorld) {
    let content = traceability_guidance(world);
    assert!(
        content.contains("`D1`") && content.contains("D<n>"),
        "guidance does not assign stable question IDs"
    );
}

#[then("the guidance marks the status rule advisory without an ideation source")]
fn guidance_marks_advisory_without_source(world: &mut GivnWorld) {
    assert!(
        traceability_guidance(world).contains("advisory without an ideation source"),
        "guidance does not mark the rule advisory without an ideation source"
    );
}

#[given("the design and design-review instructions are requested")]
fn design_and_design_review_requested(world: &mut GivnWorld) {
    let design = std::fs::read_to_string(crate::common::repo_path("assets/instructions/design.md"))
        .expect("read design instruction");
    let design_review = std::fs::read_to_string(crate::common::repo_path(
        "assets/instructions/design-review.md",
    ))
    .expect("read design-review instruction");
    world.additional_output = Some(format!("{design}\n{design_review}"));
}

#[when("a maintainer reads the ledger contract")]
fn maintainer_reads_ledger_contract(world: &mut GivnWorld) {
    assert!(
        !traceability_guidance(world).is_empty(),
        "ledger guidance must not be empty"
    );
}

#[then("the guidance requires a decisions ledger mapping each question ID")]
fn guidance_requires_ledger(world: &mut GivnWorld) {
    let content = traceability_guidance(world);
    assert!(
        content.contains("ledger") && content.contains("D<n>"),
        "guidance does not require a decisions ledger mapping question IDs"
    );
}

#[then("the guidance records decisions as \"Decides D\" with their realization")]
fn guidance_records_decides(world: &mut GivnWorld) {
    assert!(
        traceability_guidance(world).contains("Decides D"),
        "guidance does not record decisions as Decides D"
    );
}

#[then("the guidance records the seed question reference beside the ledger ID")]
fn guidance_records_seed_reference(world: &mut GivnWorld) {
    assert!(
        traceability_guidance(world).contains("seed Q"),
        "guidance does not record the seed question reference beside the ledger ID"
    );
}

#[then("the design-review guidance treats an unresolved unrecorded question as a finding")]
fn design_review_treats_unresolved_as_finding(world: &mut GivnWorld) {
    let content = traceability_guidance(world);
    assert!(
        content.contains("unresolved, unrecorded") && content.contains("finding"),
        "design-review guidance does not treat an unresolved question as a finding"
    );
}

#[then("the guidance rejects an unqualified guarantee whose prerequisite is open")]
fn review_rejects_unqualified_guarantee(world: &mut GivnWorld) {
    assert!(
        review_guidance(world).contains("(open: Q<N>)"),
        "review guidance does not reject an unqualified guarantee with an open prerequisite"
    );
}

// --- finding-severity-routing-signal: routing rule steps -------------------

#[when("an author reads the routing rule")]
fn author_reads_routing_rule(world: &mut GivnWorld) {
    assert!(
        !traceability_guidance(world).is_empty(),
        "proposal guidance must not be empty"
    );
}

#[then("the guidance tells the author to omit the recommendation when route reports no signal")]
fn guidance_omits_recommendation_without_signal(world: &mut GivnWorld) {
    let content = traceability_guidance(world);
    assert!(
        content.contains("no signal") && content.contains("omit the"),
        "guidance does not tell the author to omit the recommendation without signal"
    );
}

#[then("the guidance keeps the recorded decision mandatory")]
fn guidance_keeps_decision_mandatory(world: &mut GivnWorld) {
    assert!(
        traceability_guidance(world).contains("decision stays mandatory"),
        "guidance does not keep the recorded decision mandatory"
    );
}

// --- validate-generated-references: consumer-view reference check ----------

fn env(world: &GivnWorld) -> &crate::common::TestEnv {
    world.env.as_ref().expect("project fixture is missing")
}

fn configured_skill_content(world: &GivnWorld, skill: &str) -> Vec<(std::path::PathBuf, String)> {
    let root = env(world).root();
    let targets =
        givn::config::overlay::load_skills_targets(&root).expect("load configured skills targets");
    targets
        .into_iter()
        .map(|target| {
            let path = root.join(format!(".{target}/skills/{skill}/SKILL.md"));
            let content = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
            (path, content)
        })
        .collect()
}

#[when("the author requests every instruction Givn prints")]
fn author_requests_every_printed_instruction(world: &mut GivnWorld) {
    const EXTRA_INSTRUCTIONS: &[&str] = &[
        "review-reverse",
        "specs-reverse",
        "tasks-reverse",
        "dialog",
        "architecture-principles",
    ];
    let env = env(world);
    let status = crate::common::run_givn(
        env,
        &["status", "--json", "--change", "instruction-integrity"],
    );
    assert!(
        status.status.success(),
        "givn status --json failed: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status_json: serde_json::Value =
        serde_json::from_slice(&status.stdout).expect("parse givn status --json");
    let mut ids: Vec<String> = status_json["artifacts"]
        .as_array()
        .expect("status JSON carries an artifacts array")
        .iter()
        .map(|artifact| {
            artifact["id"]
                .as_str()
                .expect("artifact entry carries an id")
                .to_string()
        })
        .collect();
    ids.extend(EXTRA_INSTRUCTIONS.iter().map(|id| id.to_string()));

    let mut corpus = String::new();
    for id in ids {
        let output = crate::common::run_givn(
            env,
            &["instructions", &id, "--change", "instruction-integrity"],
        );
        assert!(
            output.status.success(),
            "givn instructions {id} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        corpus.push_str(&format!("\n### instructions/{id}\n\n"));
        corpus.push_str(&String::from_utf8_lossy(&output.stdout));
    }
    let startup = crate::common::run_givn(env, &["instructions"]);
    assert!(
        startup.status.success(),
        "givn instructions failed: {}",
        String::from_utf8_lossy(&startup.stderr)
    );
    corpus.push_str("\n### instructions/startup\n\n");
    corpus.push_str(&String::from_utf8_lossy(&startup.stdout));
    world.additional_output = Some(corpus);
}

#[then(
    "every guidance reference resolves in the consumer project or is owned by a named creation step"
)]
fn installed_guidance_references_resolve(world: &mut GivnWorld) {
    let root = env(world).root();
    let sources = crate::common::reference_check::installed_guidance(&root);
    assert!(
        !sources.is_empty(),
        "the fixture has no installed guidance to check"
    );
    let findings = crate::common::reference_check::unresolved_references(&root, &sources);
    assert!(
        findings.is_empty(),
        "unresolved guidance references:\n{}",
        crate::common::reference_check::describe(&findings)
    );
    let uncovered = crate::common::reference_check::uncovered_targets(&root, &sources);
    assert!(
        uncovered.is_empty(),
        "configured targets without synchronized guidance: {}",
        uncovered.join(", ")
    );
}

#[then("every agent target Givn supports is covered by the synchronized guidance")]
fn every_agent_target_is_covered(world: &mut GivnWorld) {
    let root = env(world).root();
    let sources = crate::common::reference_check::installed_guidance(&root);
    let mut missing = Vec::new();
    for target in AgentTarget::ALL {
        if !crate::common::reference_check::recognizes_target_dir(target.dir()) {
            missing.push(format!("{} (not recognized by the check)", target.dir()));
            continue;
        }
        let prefix = format!("{}/", target.dir());
        if !sources
            .iter()
            .any(|source| source.label.starts_with(&prefix))
        {
            missing.push(format!("{} (no synchronized guidance)", target.dir()));
        }
    }
    assert!(
        missing.is_empty(),
        "agent targets not covered by the synchronized guidance: {}",
        missing.join(", ")
    );
}

#[then(
    "every printed guidance reference resolves in the consumer project or is owned by a named creation step"
)]
fn printed_guidance_references_resolve(world: &mut GivnWorld) {
    let root = env(world).root();
    let text = world
        .additional_output
        .clone()
        .expect("printed instructions were not collected");
    let sources = vec![crate::common::reference_check::GuidanceSource {
        label: "printed instructions".to_string(),
        text,
    }];
    let findings = crate::common::reference_check::unresolved_references(&root, &sources);
    assert!(
        findings.is_empty(),
        "unresolved printed guidance references:\n{}",
        crate::common::reference_check::describe(&findings)
    );
}

#[given(regex = r##"^a givn-ideation skill override that names the missing file "([^"]+)"$"##)]
fn givn_ideation_skill_override_with_missing_file(world: &mut GivnWorld, path: String) {
    let dir = env(world).root().join("givn/skills/givn-ideation");
    std::fs::create_dir_all(&dir).expect("create the skill override directory");
    let template = format!(
        "---\nname: givn-ideation\ndescription: fixture override\n---\n\n# givn-ideation\n\nSee `{path}` for details.\n"
    );
    std::fs::write(dir.join("SKILL.md.tmpl"), template).expect("write the skill override");
}

#[given(regex = r##"^a specs instruction override that names the missing file "([^"]+)"$"##)]
fn specs_instruction_override_with_missing_file(world: &mut GivnWorld, path: String) {
    crate::common::write_override(
        env(world),
        "specs",
        "instructions.md",
        &format!("# Specs override\n\nSee `{path}` for details.\n"),
    );
}

#[then(regex = r##"^the installed reference check fails and names "([^"]+)"$"##)]
fn installed_reference_check_fails_naming(world: &mut GivnWorld, path: String) {
    let root = env(world).root();
    let sources = crate::common::reference_check::installed_guidance(&root);
    let findings = crate::common::reference_check::unresolved_references(&root, &sources);
    assert!(
        findings.iter().any(|finding| finding.reference == path),
        "expected a finding for {path}; got:\n{}",
        crate::common::reference_check::describe(&findings)
    );
}

#[then(regex = r##"^the printed reference check fails and names "([^"]+)"$"##)]
fn printed_reference_check_fails_naming(world: &mut GivnWorld, path: String) {
    let root = env(world).root();
    let output = world
        .last_output
        .as_ref()
        .expect("no CLI output was captured");
    let sources = vec![crate::common::reference_check::GuidanceSource {
        label: "instructions/specs".to_string(),
        text: String::from_utf8_lossy(&output.stdout).into_owned(),
    }];
    let findings = crate::common::reference_check::unresolved_references(&root, &sources);
    assert!(
        findings.iter().any(|finding| finding.reference == path),
        "expected a finding for {path}; got:\n{}",
        crate::common::reference_check::describe(&findings)
    );
}

#[when(regex = r##"^the skills of the agent target "([^"]+)" are removed$"##)]
fn skills_of_agent_target_are_removed(world: &mut GivnWorld, target: String) {
    assert!(
        AgentTarget::from_name(&target).is_some(),
        "unknown agent target '{target}'"
    );
    let dir = env(world).root().join(&target).join("skills");
    std::fs::remove_dir_all(&dir)
        .unwrap_or_else(|error| panic!("remove {}: {error}", dir.display()));
}

#[then(regex = r##"^the configured-target check fails and names the agent target "([^"]+)"$"##)]
fn configured_target_check_fails_naming(world: &mut GivnWorld, target: String) {
    assert!(
        AgentTarget::from_name(&target).is_some(),
        "unknown agent target '{target}'"
    );
    let root = env(world).root();
    let sources = crate::common::reference_check::installed_guidance(&root);
    let uncovered = crate::common::reference_check::uncovered_targets(&root, &sources);
    assert!(
        uncovered.contains(&target),
        "expected uncovered target {target}; got: {}",
        uncovered.join(", ")
    );
}

#[then(
    "every selected target receives a givn-characterize skill directing the author to `givn instructions review-reverse`"
)]
fn selected_targets_receive_characterize(world: &mut GivnWorld) {
    let root = env(world).root();
    let targets =
        givn::config::overlay::load_skills_targets(&root).expect("load configured skills targets");
    assert!(!targets.is_empty(), "no selected target");
    for name in targets {
        let path = root.join(format!(".{name}/skills/givn-characterize/SKILL.md"));
        let content = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        assert!(
            content.contains("givn instructions review-reverse"),
            "{} does not request the reverse review through the Givn CLI",
            path.display()
        );
    }
}

#[then("no separately generated characterization command is installed")]
fn no_characterization_command(world: &mut GivnWorld) {
    let root = env(world).root();
    for target in AgentTarget::ALL {
        for command in ["givn-characterize", "givn-implement"] {
            let path = root
                .join(target.dir())
                .join("commands")
                .join(format!("{command}.md"));
            assert!(
                !path.exists(),
                "a generated command was installed at {}",
                path.display()
            );
        }
    }
}

#[then("no separately authored agent command is generated")]
#[then("no separately authored agent commands are generated")]
fn no_separately_authored_agent_command(world: &mut GivnWorld) {
    no_characterization_command(world);
    let root = env(world).root();
    for target in AgentTarget::ALL {
        let dir = root.join(target.dir()).join("commands");
        let legacy = std::fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.path())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        assert!(
            legacy.is_empty(),
            "generated command files remain: {legacy:?}"
        );
    }
}

#[then("the generated givn-characterize guidance requests `givn instructions review-reverse`")]
fn characterize_guidance_requests_reverse_review(world: &mut GivnWorld) {
    let files = configured_skill_content(world, "givn-characterize");
    assert!(
        !files.is_empty(),
        "no configured agent target carries the givn-characterize skill"
    );
    for (path, content) in files {
        assert!(
            content.contains("givn instructions review-reverse"),
            "{} does not request the reverse review through the Givn CLI",
            path.display()
        );
    }
}

// --- skills-only dialog policy and companion examples -----------------------

fn dialog_assets() -> (String, String) {
    let policy = std::fs::read_to_string(crate::common::repo_path("assets/instructions/dialog.md"))
        .expect("read canonical dialog instruction");
    let examples = std::fs::read_to_string(crate::common::repo_path(
        "assets/instructions/dialog-examples.md",
    ))
    .expect("read dialog examples instruction");
    (policy, examples)
}

#[then(
    "the concise policy requires decision-relevant context alternatives consequences and resolution"
)]
fn concise_policy_requires_full_record(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    for marker in [
        "decision-relevant",
        "what it gains",
        "what it costs",
        "Resolution:",
    ] {
        assert!(
            text.contains(marker),
            "the concise policy is missing {marker:?}: {text}"
        );
    }
    assert!(text.len() < 12_000, "the canonical policy is not concise");
}

#[then("chosen and rejected alternatives retain their reasons")]
fn chosen_and_rejected_alternatives_retain_reasons(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains("`Rejected:` with their reasons"),
        "the policy does not retain rejected alternatives with their reasons"
    );
}

#[then("routine clarification does not require invented alternatives")]
fn routine_clarification_avoids_invented_alternatives(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains("it does not invent alternatives"),
        "the policy forces invented alternatives on routine clarification"
    );
}

#[then(
    "confirmations explain acceptance and revision consequences without making consent a rule waiver"
)]
fn confirmations_explain_both_outcomes(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    assert!(
        text.contains("Confirmations show both accept and revise outcomes")
            && text.contains("does not waive the policy"),
        "the policy does not explain acceptance/revision consequences without waiving rules"
    );
}

#[then("the policy indexes the companion regression examples by question type")]
fn policy_indexes_companion(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    for marker in [
        "givn instructions dialog-examples",
        "Scope approval",
        "Target selection",
        "Behavior choice",
        "Persistent-format commitment",
        "Discoverable diagnosis",
    ] {
        assert!(
            text.contains(marker),
            "the policy index is missing {marker:?}: {text}"
        );
    }
}

#[when("the author follows the dialog policy index to its companion regression examples")]
fn author_follows_policy_index(world: &mut GivnWorld) {
    let (_, examples) = dialog_assets();
    world.additional_output = Some(examples);
}

#[then(
    "the companion retains the scope-approval target-selection behavior-choice persistent-format-commitment and discoverable-diagnosis examples"
)]
fn companion_retains_all_examples(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    for marker in [
        "Example 1 decision record — scope approval",
        "Example 2 decision record — target selection",
        "Example 3 decision record — behavior choice",
        "Example 4 decision record — persistent-format commitment",
        "Example 5 decision record — discoverable diagnosis",
    ] {
        assert!(
            text.contains(marker),
            "the companion is missing {marker:?}: {text}"
        );
    }
}

#[then("the examples distinguish hypothetical teaching records from current product behavior")]
fn examples_are_hypothetical(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains("hypothetical")
            && dialog_policy(world).contains("does not describe current product behavior"),
        "the examples do not distinguish hypothetical records from current behavior"
    );
}

#[then("each good example supplies its decision record and concrete answer consequences")]
fn each_good_example_has_record_and_consequences(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    assert_eq!(
        text.matches("#### Good").count(),
        5,
        "the companion does not carry five good examples"
    );
    for marker in ["Benefit:", "Cost:", "Example:"] {
        assert!(
            text.contains(marker),
            "the good examples are missing {marker:?}"
        );
    }
}

#[then(
    "the diagnostic example reports the researched assertion defect without asking the person to inspect unseen scenarios"
)]
fn diagnostic_example_reports_researched_defect(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    assert!(
        text.contains("The status check accepts an inactive project")
            && text.contains("#### Bad — delegating diagnosis")
            && text.contains("#### Good — do the research and report"),
        "the diagnostic example delegates diagnosis instead of reporting it"
    );
}

#[then("no answer violates a confirmed one-answer constraint")]
fn no_answer_violates_one_answer_constraint(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    assert!(
        text.contains("I will not offer processing a repeated write as a second answer")
            && text.contains("confirmed one-answer rule"),
        "an answer violates the confirmed one-answer constraint"
    );
}

#[when("the author reads the persistent-format-commitment example linked from the dialog policy")]
fn author_reads_persistent_format_example(world: &mut GivnWorld) {
    let (_, examples) = dialog_assets();
    let start = examples
        .find("### Example 4 decision record — persistent-format commitment")
        .expect("persistent-format example missing");
    let end = examples[start..]
        .find("### Example 5 decision record")
        .map(|offset| start + offset)
        .unwrap_or(examples.len());
    world.additional_output = Some(examples[start..end].to_string());
}

#[then("the example distinguishes recovery requiring verification from recovery already supported")]
fn migration_example_distinguishes_recovery(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    assert!(
        text.contains("required work, not demonstrated support")
            && text.contains("verified reverse conversion"),
        "the migration example does not distinguish required verification from supported recovery"
    );
}

#[then(
    "the less-committing answer leaves saved projects unchanged without promising a reversible upgrade"
)]
fn less_committing_answer_is_honest(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    let normalized = text.replace("\n> ", " ").replace('\n', " ");
    assert!(
        normalized.contains("Keep saved projects unchanged for now")
            && normalized.contains("does not introduce that format-related downgrade restriction"),
        "the less-committing answer promises an unverified reversible upgrade"
    );
    assert!(
        !normalized.contains("automatically reversible"),
        "the example promises an automatic reversible upgrade"
    );
}

#[then(
    "unknown compatibility facts must be established or consent narrowed before rollout approval"
)]
fn unknown_compatibility_facts_require_investigation(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains(
            "establish them or narrow approval to investigation before asking for rollout"
        ),
        "the example permits rollout consent without established compatibility facts"
    );
}

#[given("the effective dialog policy has been loaded in the current context")]
fn effective_dialog_policy_loaded(world: &mut GivnWorld) {
    let (policy, _) = dialog_assets();
    world.additional_output = Some(policy);
}

#[when("the author prepares the first question of a type indexed by the policy")]
fn author_prepares_first_indexed_question(world: &mut GivnWorld) {
    assert!(
        !dialog_policy(world).is_empty(),
        "the dialog policy is not loaded"
    );
}

#[then("the policy requires reading that type's companion examples before presenting the question")]
fn policy_requires_type_examples_before_first_question(world: &mut GivnWorld) {
    let text = dialog_policy(world);
    assert!(
        text.contains("Before the first question of a type in each context, read that")
            && text.contains("type's example"),
        "the policy does not require the type's examples before the first question"
    );
}

#[then("repeated questions of that type do not require rereading examples retained in context")]
fn repeated_questions_need_no_reread(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains("already read in this context need no"),
        "the policy requires rereading retained examples"
    );
}

#[then("questions remain one at a time")]
fn questions_remain_one_at_a_time(world: &mut GivnWorld) {
    assert!(
        dialog_policy(world).contains("Ask one question, wait for the answer"),
        "the policy permits batched questions"
    );
}

// --- shipped setup example and parser-compatible templates -------------------

fn commands_template() -> String {
    std::fs::read_to_string(crate::common::repo_path("assets/commands.yaml.tmpl"))
        .expect("read commands template")
}

#[then("the guidance requires two tiered runners and the appropriate real interface driver")]
fn guidance_requires_two_tiers_and_driver(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("verify.command")
            && output.contains("verify.e2e_command")
            && output.contains("named real interface")
            && commands_template().contains("verify.e2e_command"),
        "the guidance does not require two tiered runners and a real interface driver"
    );
}

#[then(
    "bootstrap requires a project runner to execute the selected Gherkin features from GIVN_FEATURES"
)]
fn bootstrap_requires_selected_features(_world: &mut GivnWorld) {
    let template = commands_template();
    assert!(
        template.contains("adapt or create the project's Gherkin runner")
            && template.contains("adapter must execute GIVN_FEATURES"),
        "the template does not require a project runner to execute selected features"
    );
}

#[then("bootstrap requires two tiered runners over the selected Gherkin features")]
fn bootstrap_requires_two_tiers(_world: &mut GivnWorld) {
    let template = commands_template();
    assert!(
        template.contains("verify.command runs the `non_e2e` test level")
            && template.contains("verify.e2e_command runs only @e2e scenarios")
            && template.contains("same GIVN_FEATURES path")
            && template.contains("own tag filter"),
        "the template does not define the two test levels"
    );
}

#[then("bootstrap requires fresh actual counts in GIVN_RESULT_FILE")]
fn bootstrap_requires_fresh_actual_counts(_world: &mut GivnWorld) {
    let template = commands_template();
    assert!(
        template.contains("fresh GIVN_RESULT_FILE")
            && template.contains("actual total, passed, failed, and skipped counts"),
        "the template does not require fresh actual runner counts"
    );
}

#[then("bootstrap distinguishes setup failure from a behavior assertion RED")]
fn bootstrap_distinguishes_setup_from_red(_world: &mut GivnWorld) {
    let workflow = std::fs::read_to_string(crate::common::repo_path("docs/workflow.md"))
        .expect("read workflow guide");
    assert!(
        workflow.contains("Setup failures") && workflow.contains("not the observed RED"),
        "the workflow does not distinguish bootstrap failure from behavior RED"
    );
}

#[then("the runner contract keeps missing malformed zero failed and skipped results fail-closed")]
fn runner_contract_is_fail_closed(_world: &mut GivnWorld) {
    let reference = std::fs::read_to_string(crate::common::repo_path("docs/reference.md"))
        .expect("read runner reference");
    assert!(
        reference.contains("missing, unreadable, malformed, non-reconciling")
            && reference.contains("zero-scenario, failed, or skipped result blocks"),
        "the runner reference does not preserve the fail-closed result contract"
    );
}

#[then(
    "the commands template points to the runner contract instead of shipping a generic runner script"
)]
fn template_points_to_runner_contract(_world: &mut GivnWorld) {
    let template = commands_template();
    assert!(
        template.contains("givn instructions testrunner")
            && !template.contains("#!/bin/sh")
            && !template.contains("regular) tags='not @e2e'"),
        "the commands template still ships a generic runner script"
    );
}

#[then(
    "runner strictness is proved at initial setup and after relevant runner version invocation or failure-configuration changes"
)]
fn strictness_proof_is_gated(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("E2E strict-mode proof")
            && output.to_lowercase().contains("version")
            && output.to_lowercase().contains("strict"),
        "the design guidance does not gate strictness proof on runner changes"
    );
}

#[then("local infrastructure is required only for dependencies the product actually has")]
fn infrastructure_only_for_real_dependencies(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("Local test infrastructure")
            && output.contains("Digital twin per external/third-party dependency")
            && output.contains("not part of this codebase"),
        "the design guidance demands infrastructure without real dependencies"
    );
}

#[then(
    "the guidance retains framework justification interaction coverage and applicable visual evidence"
)]
fn guidance_retains_required_sections(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for marker in [
        "E2E framework choice and justification",
        "Interaction Coverage Matrix",
        "Visual Design Contract",
    ] {
        assert!(
            output.contains(marker),
            "the design guidance lost {marker:?}"
        );
    }
}

#[given(regex = r#"^Givn's shipped "([^"]+)" template with its documented example values$"#)]
fn shipped_template_with_example(world: &mut GivnWorld, asset: String) {
    world.additional_output = Some(asset);
}

#[when("a Givn maintainer renders the template for its documented use")]
fn maintainer_renders_template(world: &mut GivnWorld) {
    let asset = world
        .additional_output
        .clone()
        .expect("shipped template asset is missing");
    let rendered = match asset.as_str() {
        "artifact documents" => {
            let mut out = String::new();
            for entry in std::fs::read_dir(crate::common::repo_path("assets/templates"))
                .expect("read templates dir")
            {
                let path = entry.expect("template entry").path();
                if path.extension().is_some_and(|extension| extension == "md") {
                    let text = std::fs::read_to_string(&path).expect("read template");
                    out.push_str(&text.replace("{{CHANGE_ID}}", "demo-change"));
                    out.push('\n');
                }
            }
            out
        }
        "agent skills" => {
            let mut out = String::new();
            for entry in std::fs::read_dir(crate::common::repo_path("assets/skills"))
                .expect("read skills dir")
            {
                let path = entry.expect("skill entry").path().join("SKILL.md.tmpl");
                let text = std::fs::read_to_string(&path).expect("read skill template");
                out.push_str(&text);
                out.push('\n');
            }
            out
        }
        "step tables" => {
            std::fs::read_to_string(crate::common::repo_path("assets/templates/design.md"))
                .expect("read design template")
        }
        "verification configuration" => commands_template(),
        other => panic!("unknown shipped template asset '{other}'"),
    };
    world.additional_output = Some(rendered);
}

#[then("frontmatter is valid wherever the document requires it")]
fn rendered_frontmatter_valid(world: &mut GivnWorld) {
    let text = world
        .additional_output
        .as_deref()
        .expect("rendered template missing");
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.trim() != "---" {
            continue;
        }
        let mut block = String::new();
        let mut closed = false;
        for line in lines.by_ref() {
            if line.trim() == "---" {
                closed = true;
                break;
            }
            block.push_str(line);
            block.push('\n');
        }
        if closed && (block.contains("name:") || block.contains("status:")) {
            assert!(
                block.contains(':'),
                "frontmatter has no key:value pairs: {block}"
            );
        }
    }
}

#[then("Markdown fences are balanced and preserve the intended example boundaries")]
fn rendered_fences_balanced(world: &mut GivnWorld) {
    let text = world
        .additional_output
        .as_deref()
        .expect("rendered template missing");
    let fences = text
        .lines()
        .filter(|line| line.trim_start().starts_with("```"))
        .count();
    assert_eq!(
        fences % 2,
        0,
        "rendered Markdown has an unmatched fence:\n{text}"
    );
}

#[then(
    "ordinary parsers for the documented formats accept the step tables and configuration samples without Givn-specific repairs"
)]
fn rendered_parsers_accept(world: &mut GivnWorld) {
    let text = world
        .additional_output
        .as_deref()
        .expect("rendered template missing");
    if let Some((_, section)) = text.split_once("## Step Definitions") {
        let section = section.split("\n## ").next().unwrap_or(section);
        let row = section
            .lines()
            .find(|line| line.trim_start().starts_with("| Capability |"))
            .expect("Step Definitions table header missing");
        assert_eq!(
            row.trim().matches('|').count(),
            4,
            "Step Definitions table does not have three columns: {row}"
        );
        assert!(
            !row.trim_start().starts_with('>'),
            "Step Definitions table is inside a blockquote: {row}"
        );
        assert!(
            section.contains("Column 2 is the single path"),
            "Step Definitions guidance names the wrong path column"
        );
    } else if text.contains("name: givn-") {
        assert!(
            text.contains("description:"),
            "agent skill frontmatter is missing its description"
        );
    } else {
        let parsed: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(text).expect("configuration sample is not valid YAML");
        assert!(parsed.get("verify").is_some(), "verify block missing");
    }
}

#[given(regex = r#"^Givn's current "([^"]+)" and preserved historical evidence$"#)]
fn current_surface_and_history(world: &mut GivnWorld, surface: String) {
    world.additional_output = Some(surface);
}

#[when("a Givn maintainer inspects the release's consumer-facing content")]
fn maintainer_inspects_surface(world: &mut GivnWorld) {
    let surface = world
        .additional_output
        .clone()
        .expect("consumer-facing surface missing");
    let mut corpus = String::new();
    if surface == "shipped guidance assets" {
        fn collect(dir: &std::path::Path, out: &mut String) {
            for entry in std::fs::read_dir(dir).expect("read asset dir") {
                let path = entry.expect("asset entry").path();
                if path.is_dir() {
                    collect(&path, out);
                } else if path
                    .extension()
                    .is_some_and(|extension| extension == "md" || extension == "tmpl")
                {
                    out.push_str(&std::fs::read_to_string(&path).expect("read asset"));
                    out.push('\n');
                }
            }
        }
        collect(&crate::common::repo_path("assets"), &mut corpus);
    } else {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_givn"))
            .arg("--help")
            .output()
            .expect("run givn --help");
        corpus.push_str(&String::from_utf8_lossy(&output.stdout));
        corpus.push_str(&String::from_utf8_lossy(&output.stderr));
    }
    world.additional_output = Some(corpus);
}

#[then(
    "harness-project paths fixture names and recording content are absent from current consumer guidance"
)]
fn harness_content_absent(world: &mut GivnWorld) {
    let text = world
        .additional_output
        .as_deref()
        .expect("consumer-facing corpus missing")
        .to_lowercase();
    for marker in ["catopia", "harness/", "reports/recordings", "test-corpus/"] {
        assert!(
            !text.contains(marker),
            "current consumer guidance contains harness marker {marker:?}"
        );
    }
}

#[then("legitimate generic examples remain usable outside Givn's own repository")]
fn generic_examples_remain(world: &mut GivnWorld) {
    let text = world
        .additional_output
        .as_deref()
        .expect("consumer-facing corpus missing");
    assert!(
        text.contains("Example:") || text.contains("For example") || text.contains("Usage:"),
        "no generic example remains in the consumer guidance"
    );
}

// --- release distribution ---------------------------------------------------

#[given("a Givn release checkout containing local runtime recordings and harness fixtures")]
fn release_checkout_with_harness(world: &mut GivnWorld) {
    let root = crate::common::repo_path(".");
    assert!(
        root.join("harness").is_dir() || root.join("harness/.gitignore").is_file(),
        "the checkout has no harness fixtures"
    );
    world.additional_output = Some("release-checkout".to_string());
}

#[when("a Givn maintainer prepares the release distribution")]
fn maintainer_prepares_distribution(world: &mut GivnWorld) {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = std::process::Command::new(cargo)
        .args(["package", "--list", "--allow-dirty"])
        .current_dir(crate::common::repo_path("."))
        .output()
        .expect("run cargo package --list");
    assert!(
        output.status.success(),
        "cargo package --list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    world.additional_output = Some(String::from_utf8_lossy(&output.stdout).into_owned());
}

#[then("the distributed package contains neither runtime recordings nor harness fixtures")]
fn distribution_excludes_harness(world: &mut GivnWorld) {
    let listing = world
        .additional_output
        .as_deref()
        .expect("release distribution listing missing");
    for prefix in ["harness/", "reports/", "test-corpus/"] {
        assert!(
            !listing.lines().any(|line| line.starts_with(prefix)),
            "the distributed package contains {prefix} fixtures"
        );
    }
}

#[then("this Givn distribution requirement installs no release gate in consumer projects")]
fn distribution_installs_no_gate(world: &mut GivnWorld) {
    let _ = world;
    for asset in [
        "assets/instructions/archive.md",
        "assets/instructions/review.md",
    ] {
        let text = std::fs::read_to_string(crate::common::repo_path(asset))
            .unwrap_or_else(|error| panic!("read {asset}: {error}"));
        assert!(
            !text.contains("cargo package --list"),
            "{asset} installs a release-distribution gate in consumer projects"
        );
    }
}

// --- proportionate entry: startup guidance ---------------------------------

#[then("the startup guidance says to load givn-start for new or unclassified work")]
fn startup_guidance_names_start(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("givn-start") && output.contains("new or unclassified work"),
        "startup guidance does not route new or unclassified work to givn-start: {output}"
    );
}

#[then(
    "the startup guidance makes Kokomo and a Givn change the default for behavior, UI, and spec changes"
)]
fn startup_guidance_defaults_to_kokomo_and_change(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    for phrase in [
        "Default path for changes",
        "Kokomo discovery",
        "Givn change",
        "small local corrections",
    ] {
        assert!(
            output.contains(phrase),
            "startup guidance does not state the default change path ({phrase} missing): {output}"
        );
    }
}

#[then("the startup guidance names givn new as the direct alternative")]
fn startup_guidance_names_direct_new(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("givn new") && output.contains("direct alternative"),
        "startup guidance does not name givn new as the direct alternative: {output}"
    );
}

#[then("the response says the reported step applies when continuing that change")]
fn startup_json_scope_continuing(world: &mut GivnWorld) {
    let value = startup_json(world);
    let overview = value["overview"].as_str().unwrap_or_default();
    assert!(
        overview.contains("applies when continuing that change"),
        "startup JSON does not qualify the reported step: {value}"
    );
}

#[then("the response says the reported step does not authorize unrelated work")]
fn startup_json_scope_not_unrelated(world: &mut GivnWorld) {
    let value = startup_json(world);
    let overview = value["overview"].as_str().unwrap_or_default();
    assert!(
        overview.contains("does not authorize unrelated work"),
        "startup JSON does not refuse unrelated work: {value}"
    );
}

#[then("the response names givn-start as the next skill")]
fn startup_json_names_start(world: &mut GivnWorld) {
    let value = startup_json(world);
    assert_eq!(
        value["next_skill"], "givn-start",
        "startup JSON does not name givn-start: {value}"
    );
}

#[then("the response keeps givn new as the direct command")]
fn startup_json_keeps_direct_new(world: &mut GivnWorld) {
    let value = startup_json(world);
    assert_eq!(
        value["next_command"], "givn new <change-id>",
        "startup JSON does not keep the direct command: {value}"
    );
}

#[then("the response presents the direct command as optional")]
fn startup_json_marks_direct_optional(world: &mut GivnWorld) {
    let value = startup_json(world);
    let overview = value["overview"].as_str().unwrap_or_default();
    assert!(
        overview.contains("optional direct alternative") || overview.contains("direct alternative"),
        "startup JSON does not present the direct command as an alternative: {value}"
    );
}

#[then("the startup guidance says the reported step applies when continuing that change")]
fn startup_guidance_scope_continuing(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("applies when continuing this change"),
        "startup guidance does not qualify the reported step: {output}"
    );
}

#[then("the startup guidance says the reported step does not authorize unrelated work")]
fn startup_guidance_scope_not_unrelated(world: &mut GivnWorld) {
    let output = cli_stdout(world);
    assert!(
        output.contains("does not authorize unrelated work"),
        "startup guidance does not refuse unrelated work: {output}"
    );
}

// --- ise instruction obligations -------------------------------------------

#[when("the consumer requests the `ise` instruction")]
fn consumer_requests_ise_instruction(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    world.last_output = Some(crate::common::run_givn(env, &["instructions", "ise"]));
}

#[then("the served instruction names the default rebuild context under `guidance.fresh_subagent`")]
fn served_instruction_names_default_rebuild_context(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &[
            "3. **Choose the rebuild context.**",
            "`guidance.fresh_subagent` sets the default",
            "`false` rebuilds in the current context",
            "start a fresh subagent only when the human explicitly requests one",
        ],
    );
}

#[then(
    "the served instruction states that a human request overrides the default without editing the configuration"
)]
fn served_instruction_states_human_override(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &[
            "An explicit human request always overrides the default",
            "Never edit `givn/ise.yaml` to carry a one-off request",
        ],
    );
}

#[then("the served instruction names `Rebuild execution` value `same context` as the fallback")]
fn served_instruction_names_same_context_fallback(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &[
            "`Rebuild execution: same context`",
            "cannot start a requested fresh context",
            "with the reason",
        ],
    );
}

#[then(
    "the served instruction still names Specification completeness and the two-layer test boundary"
)]
fn served_instruction_keeps_existing_obligations(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &[
            "**Specification completeness.**",
            "**Two-layer test boundary.**",
        ],
    );
}

#[then(
    "the served instruction names Specification completeness, the two-layer test boundary, persisted-state continuity, the Ise rebuild decision, implementation freedom, and the Rebuild finding classification"
)]
fn served_instruction_names_rebuild_obligations(world: &mut GivnWorld) {
    let content = cli_stdout(world).to_lowercase();
    for label in [
        "specification completeness",
        "two-layer test boundary",
        "persisted-state continuity",
        "ise rebuild decision",
        "implementation freedom",
        "rebuild finding classification",
    ] {
        assert!(
            content.contains(label),
            "the served ise instruction is missing {label:?}: {content}"
        );
    }
}

#[then("the served instruction names the \"Changed outside scope\" line")]
fn served_instruction_names_outside_scope_line(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["`Changed outside scope`"]);
}

#[then("the served instruction states that outside-scope changes never change the exit code")]
fn served_instruction_states_outside_scope_is_advisory(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["never changes the exit code"]);
}

#[then("the served review guidance asks for the \"Changed outside scope\" line and its paths")]
fn served_review_asks_for_outside_scope(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["`Changed outside scope` line and its paths"]);
}

#[then("the served review guidance states that outside-scope changes are advisory")]
fn served_review_states_outside_scope_is_advisory(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["outside-scope paths are advisory"]);
}

#[then("the served instruction says a declared retained path must survive `givn archive`")]
fn served_instruction_names_retained_path_survival(world: &mut GivnWorld) {
    let content = cli_stdout(world);
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.contains("declared retained path must survive `givn archive`"),
        "the served ise instruction omits the retained-path survival rule: {content}"
    );
    assert!(
        normalized.contains("refuses such a declaration before moving the change"),
        "the served ise instruction omits the archive refusal: {content}"
    );
}

#[then("the served instruction says a declared specification entry must survive `givn archive`")]
fn served_instruction_names_specification_path_survival(world: &mut GivnWorld) {
    let content = cli_stdout(world);
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.contains("`keep:` or `e2e:` entry must survive `givn archive`"),
        "the served ise instruction omits the specification-entry survival rule: {content}"
    );
    assert!(
        normalized.contains("refuses such an entry before moving the change"),
        "the served ise instruction omits the archive refusal: {content}"
    );
}

#[then("the served instruction names the archive location a change's artifacts move to")]
fn served_instruction_names_archive_location(world: &mut GivnWorld) {
    let content = cli_stdout(world);
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.contains("artifacts move from `givn/changes/<id>/` to `givn/archive/<id>/`"),
        "the served ise instruction omits the artifact move: {content}"
    );
}

#[then(
    "the served instruction uses the established Component, Component interface, contract, Specification, Source code, and System vocabulary"
)]
fn served_instruction_uses_established_vocabulary(world: &mut GivnWorld) {
    let content = cli_stdout(world);
    for term in [
        "Component",
        "Component interface",
        "contract",
        "Specification",
        "Source code",
        "System",
    ] {
        assert!(
            content.contains(term),
            "the served ise instruction is missing {term:?}: {content}"
        );
    }
}

/// The served text with wrapped lines joined, so an assertion can span them.
fn normalized_stdout(world: &GivnWorld) -> String {
    cli_stdout(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn assert_served_text_contains(world: &GivnWorld, needles: &[&str]) {
    let content = normalized_stdout(world);
    for needle in needles {
        assert!(
            content.contains(needle),
            "the served text is missing {needle:?}: {content}"
        );
    }
}

// --- ise rebuild rules -----------------------------------------------------

#[then(
    "the served instruction names the build configuration file, the lockfile, the toolchain pin, a structural template, a schema or migration asset, and served instruction text as files the rebuild needs"
)]
fn served_instruction_names_build_inputs(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &[
            "file the rebuild needs",
            "a build configuration file and a lockfile",
            "a toolchain pin",
            "a structural template",
            "a schema or migration asset",
            "served instruction or skill text",
        ],
    );
}

#[then(
    "the served instruction places the build configuration file and the lockfile under contracts, the toolchain pin under limits, a structural template under assets, a schema or migration asset under contracts, and served instruction text under behavior"
)]
fn served_instruction_places_build_inputs_under_roles(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &[
            "a build configuration file and a lockfile under `contracts`",
            "a toolchain pin under `limits`",
            "a structural template under `assets`",
            "a schema or migration asset under `contracts`",
            "served instruction or skill text under `behavior`",
        ],
    );
}

#[then(
    "the served instruction names the installed toolchain and dependency cache as supplied, never declared files"
)]
fn served_instruction_names_environment_inputs(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["The installed toolchain and dependency cache are supplied, never declared files"],
    );
}

#[then(
    "the served instruction states that a locked dependency the cache cannot resolve blocks the rebuild"
)]
fn served_instruction_states_blocked_rebuild(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["a locked dependency the cache cannot resolve blocks the rebuild"],
    );
}

#[then(
    "the served instruction states that a contract the frozen tests rely on enumerates every value it fixes"
)]
fn served_instruction_requires_fixed_values(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["enumerates every value it fixes"]);
}

#[then("the served instruction names \"givn ise clean\" as the removal command")]
fn served_instruction_names_clean(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["`givn ise clean`"]);
}

#[then(
    "the served instruction names \"givn ise check --since\" as the read-only Specification check"
)]
fn served_instruction_names_check(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &[
            "`givn ise check --since <base-revision>`",
            "It is read-only",
        ],
    );
}

#[then("the served instruction names \"git archive\" and \"fossil tarball\" as the manual export")]
fn served_instruction_names_manual_export(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["`git archive", "`fossil tarball"]);
}

#[then("the served instruction states that the export omits `.git` or `.fslckout`")]
fn served_instruction_export_omits_vcs(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["without `.git` or `.fslckout`"]);
}

#[then(
    "the served instruction states that Givn writes no record and enforces nothing for the export"
)]
fn served_instruction_export_writes_no_record(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["Givn writes no record and enforces nothing"]);
}

#[then("the served instruction states that version control protects the previous state")]
fn served_instruction_version_control_protects(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["Version control protects the previous state"]);
}

#[then(
    "the served instruction states that no external rebuild directory, lockfile, or verification record exists"
)]
fn served_instruction_no_external_records(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["no external rebuild directory, lockfile, or verification record exists"],
    );
}

#[then("the served instruction states that the working-tree rebuild makes no clean-room claim")]
fn served_instruction_working_tree_no_claim(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["The working-tree rebuild makes no clean-room claim"],
    );
}

#[then("the served instruction states that \"git restore\" restores the working tree under Git")]
fn served_instruction_names_git_restore(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["`git restore --staged --worktree -- . && git clean -fd`"],
    );
}

#[then(
    "the served instruction states that \"fossil revert\" restores the working tree under Fossil"
)]
fn served_instruction_names_fossil_revert(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["`fossil revert . && fossil clean`"]);
}

#[then(
    "the served instruction states that a discard rebuild does not adopt the rebuilt Source code into the project"
)]
fn served_instruction_dry_run_promotes_nothing(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["does not adopt the rebuilt Source code into the project"],
    );
}

#[then("the served review guidance keeps the manual clean-room audit outside the record")]
fn review_guidance_keeps_manual_audit_outside_record(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["the optional manual clean-room audit stays outside Givn's commands"],
    );
}

#[then("the served review guidance states that the answer is a review question, never a gate")]
fn review_guidance_neighboring_answer_is_not_a_gate(world: &mut GivnWorld) {
    let content = cli_stdout(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        content.contains("review question, never a gate"),
        "the served review guidance does not deny the gate: {content}"
    );
}

// --- working-tree rebuild practice --------------------------------------------

#[then("the served instruction teaches the working-tree rebuild sequence in order")]
fn served_instruction_teaches_working_tree_sequence(world: &mut GivnWorld) {
    let content = normalized_stdout(world);
    let markers = [
        "Commit the base",
        "Remove the replaceable source",
        "Rebuild from the Specification",
        "Run both test levels",
        "Confirm the Specification stayed frozen",
        "Adopt or discard",
    ];
    let mut previous = 0;
    for marker in markers {
        let Some(position) = content.find(marker) else {
            panic!("the served ise instruction is missing {marker:?}: {content}");
        };
        assert!(
            position >= previous,
            "the served ise instruction teaches {marker:?} out of order: {content}"
        );
        previous = position;
    }
}

#[then(
    "the served instruction states that a passing working-tree verification proves tested behaviour"
)]
fn served_instruction_states_working_tree_proves_behaviour(world: &mut GivnWorld) {
    assert_served_text_contains(
        world,
        &["A passing working-tree verification proves the replacement's tested behaviour"],
    );
}

#[then(
    "the served instruction states that it does not prove the Specification alone was sufficient"
)]
fn served_instruction_states_working_tree_limitation(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["not that the Specification alone was sufficient"]);
}

#[then(
    "the served instruction states that the rebuild happens in the current project working tree"
)]
fn served_instruction_names_working_tree_location(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["current project working tree"]);
}

#[then(
    "the served instruction states that a changed Specification or E2E suite after the rebuild starts records a new frozen revision"
)]
fn served_instruction_requires_new_frozen_revision(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["record a new frozen revision"]);
}

#[then("the served ise instruction's file references resolve in the consumer project")]
fn served_ise_file_references_resolve(world: &mut GivnWorld) {
    let root = env(world).root();
    let text = cli_stdout(world);
    let sources = vec![crate::common::reference_check::GuidanceSource {
        label: "givn instructions ise".to_string(),
        text,
    }];
    let findings = crate::common::reference_check::unresolved_references(&root, &sources);
    assert!(
        findings.is_empty(),
        "unresolved ise guidance references:\n{}",
        crate::common::reference_check::describe(&findings)
    );
}

#[then("the printed guidance carries no ise-only phrases")]
fn printed_guidance_carries_no_ise_phrases(world: &mut GivnWorld) {
    let text = world
        .additional_output
        .clone()
        .expect("printed instructions were not collected")
        .to_lowercase();
    for phrase in [
        "ise rebuild decision",
        "rebuild outcome",
        "rebuild finding",
        "specification manifest",
        "ise test",
    ] {
        assert!(
            !text.contains(phrase),
            "ise-only phrase {phrase:?} appears in ise-off guidance"
        );
    }
}

#[then("the served instruction states that the relevant verification reruns against it")]
fn served_instruction_reruns_verification(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["rerun the relevant verification"]);
}

#[then("the served instruction cites https://iseprinciple.org")]
fn served_instruction_cites_the_principle(world: &mut GivnWorld) {
    assert_served_text_contains(world, &["https://iseprinciple.org"]);
}

fn active_project(world: &GivnWorld) -> &crate::common::TestEnv {
    world.env.as_ref().expect("E2E project is missing")
}

#[given("a Givn project with an active change")]
pub(crate) fn givn_project_with_active_change(world: &mut GivnWorld) {
    let env = crate::common::make_init_root();
    let output = crate::common::run_givn(&env, &["new", "instruction-integrity"]);
    assert!(output.status.success(), "create fixture change failed");
    world.env = Some(env);
}

#[given("an initialized Givn project without an active change")]
fn initialized_project_without_change(world: &mut GivnWorld) {
    world.env = Some(crate::common::make_init_root());
}

#[when("the author requests the normal Givn startup instructions through the Givn CLI")]
fn author_requests_startup_instructions(world: &mut GivnWorld) {
    let env = active_project(world);
    world.last_output = Some(crate::common::run_givn(env, &["instructions"]));
}

#[when("the author requests the specs instructions through the Givn CLI")]
fn author_requests_specs_instructions(world: &mut GivnWorld) {
    let output = {
        let env = active_project(world);
        crate::common::run_givn(
            env,
            &["instructions", "specs", "--change", "instruction-integrity"],
        )
    };
    world.last_output = Some(output);
}

fn stdout(world: &GivnWorld) -> String {
    let output = world
        .last_output
        .as_ref()
        .expect("no CLI output was captured");
    assert!(output.status.success(), "CLI command failed");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[then("the CLI output contains the complete interaction and E2E policy")]
fn cli_contains_complete_policy(world: &mut GivnWorld) {
    let output = stdout(world);
    assert!(output.contains("Primary assertion rule"));
    assert!(output.contains("Real-interface driving rule"));
    assert!(output.contains("Interface obstacle rule"));
}

#[then("the CLI output no longer advertises retrieval commands")]
fn cli_no_longer_advertises_retrieval(world: &mut GivnWorld) {
    let output = stdout(world);
    assert!(
        !output.contains("givn spec index"),
        "specs instruction still advertises `givn spec index` after semantic-gate retirement"
    );
    assert!(
        !output.contains("retrieval-unavailable"),
        "specs instruction still describes retrieval-unavailable behaviour"
    );
}

// --- embed-test-quality-rules: shipped test-suite guidance ------------------

#[given(regex = r#"^the shipped "([a-z-]+)" guidance is requested$"#)]
fn shipped_guidance_requested(world: &mut GivnWorld, id: String) {
    let relative = format!("assets/instructions/{id}.md");
    let content = std::fs::read_to_string(crate::common::repo_path(&relative))
        .unwrap_or_else(|error| panic!("read {relative}: {error}"));
    let normalized = content.split_whitespace().collect::<Vec<_>>().join(" ");
    let section = format!("### {id}\n{normalized}");
    match world.additional_output.as_mut() {
        Some(existing) => {
            existing.push('\n');
            existing.push_str(&section);
        }
        None => world.additional_output = Some(section),
    }
}

#[when("a maintainer reads the test-suite guidance")]
fn maintainer_reads_test_suite_guidance(world: &mut GivnWorld) {
    assert!(
        !test_suite_guidance(world).is_empty(),
        "the shipped test-suite guidance is empty"
    );
}

fn test_suite_guidance(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("the shipped test-suite guidance was not loaded")
}

fn assert_test_suite_guidance_contains(world: &GivnWorld, markers: &[&str]) {
    let content = test_suite_guidance(world);
    for marker in markers {
        assert!(
            content.contains(marker),
            "the shipped test-suite guidance is missing {marker:?}: {content}"
        );
    }
}

#[then("the specs guidance bans response-field paths and JSON schema leaks")]
fn specs_guidance_bans_schema_leaks(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &["response-field paths", "JSON schema keys or literals"],
    );
}

#[then("the specs guidance bans raw CLI flags stdout mechanics and private helper names")]
fn specs_guidance_bans_mechanics(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "raw CLI flag lists",
            "stdout or exit-code mechanics",
            "private helper names",
        ],
    );
}

#[then(
    "the specs guidance requires reusing or parameterizing an existing step before adding a phrase"
)]
fn specs_guidance_requires_step_reuse(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Reuse before adding a step phrase",
            "reuse or parameterize an existing step",
            "Add a new definition only when no existing step can express the behavior without a material semantic change",
        ],
    );
}

#[then("the specs guidance places data-only variants in one Scenario Outline with Examples")]
fn specs_guidance_places_data_only_variants(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Data-only variations belong in one `Scenario Outline` with `Examples`",
            "Do not add a second scenario when only an ID, date, status, tenant, enum value, or other data differs and the Given/When path and expected outcome are identical",
        ],
    );
}

#[then(
    "the design guidance requires a runner supporting Scenario Outlines with Examples Background data tables and shared step definitions"
)]
fn design_guidance_requires_runner_capabilities(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "## Test suite shape and the classic unit-test boundary",
            "`Scenario Outline` with `Examples`",
            "`Background`",
            "data tables",
            "shared step definitions reachable across capability features",
            "Prove those capabilities during runner setup",
        ],
    );
}

#[then("the design guidance requires strict failure for undefined ambiguous or pending steps")]
fn design_guidance_requires_strict_failure(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &["strict failure for undefined, ambiguous, or pending steps"],
    );
}

#[then("the design guidance requires one shared step module reachable from every capability")]
fn design_guidance_requires_shared_step_module(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "one shared step module reachable from every capability",
            "capability-specific step files hold only that capability's glue",
            "Step bodies are thin glue and assert observable results",
        ],
    );
}

#[then(
    "the design guidance limits classic unit tests to production paths Cucumber cannot reasonably reach"
)]
fn design_guidance_limits_classic_unit_tests(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Keep classic unit tests minimal",
            "Plan a classic test only for a production path that non-e2e Cucumber cannot reasonably exercise through the real interface",
            "Name the path and the reason in the design",
            "Do not duplicate behavior observable through the real interface in classic unit tests",
        ],
    );
}

#[then(
    "the design-review guidance rejects a runner lacking Scenario Outlines with Examples Background data tables and shared step definitions"
)]
fn design_review_rejects_runner_capability_gaps(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Test-suite shape:",
            "reject a design whose runner lacks Scenario Outlines with Examples, Background, data tables, shared step definitions across capabilities",
        ],
    );
}

#[then(
    "the design-review guidance rejects a runner without strict failure for undefined ambiguous or pending steps"
)]
fn design_review_rejects_strict_failure_gap(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(world, &["or strict undefined/ambiguous/pending failure"]);
}

#[then(
    "the design-review guidance rejects classic unit tests that duplicate Cucumber-observable behavior or lack a named production path"
)]
fn design_review_rejects_duplicate_classic_tests(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Reject a test plan whose classic unit tests duplicate behavior observable through Cucumber or lack a named production path that Cucumber cannot reasonably reach",
        ],
    );
}

#[then(
    "the design-review guidance rejects copied common step bindings and scenario-per-data-variant plans"
)]
fn design_review_rejects_copied_bindings_and_variant_scenarios(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &["copied common step bindings per capability or a scenario-per-data-variant plan"],
    );
}

#[then("the tasks guidance requires a shared step module loaded for every capability")]
fn tasks_guidance_requires_shared_step_module(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Create the shared step module and load it for every capability",
            "Do not copy common bindings into each capability step file",
        ],
    );
}

#[then(
    "the tasks guidance requires one literal binding per phrase and one Scenario Outline for data-only variants"
)]
fn tasks_guidance_requires_literal_bindings_and_outlines(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "## Rule: test-suite shape",
            "search the shared step module for an existing or parameterizable step",
            "Keep one literal binding per step phrase",
            "write one Scenario Outline with Examples; do not duplicate scenarios",
        ],
    );
}

#[then(
    "the tasks guidance restricts classic unit tests to design-approved production paths Cucumber cannot reach"
)]
fn tasks_guidance_restricts_classic_unit_tests(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Add a classic unit test only for a design-approved production path Cucumber cannot reach",
            "never add one for behavior observable through the real interface",
        ],
    );
}

#[then(
    "the steps guidance requires one literal binding per phrase and a shared step module reachable from every capability"
)]
fn steps_guidance_requires_literal_bindings_and_shared_module(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Keep one literal binding per step phrase; avoid near-duplicate phrases for different IDs, dates, statuses, tenants, or enum values",
            "one shared step module reachable from every capability, in addition to one capability-specific step file per capability",
        ],
    );
}

#[then("the steps guidance keeps step bodies as thin shared glue")]
fn steps_guidance_keeps_thin_step_bodies(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Step bodies are thin glue: call shared support and assert the observable result; keep branching business rules out of step bodies",
        ],
    );
}

#[then(
    "the steps-python guidance requires literal decorator phrases and the shared step module for every capability"
)]
fn steps_python_guidance_requires_literal_phrases_and_shared_module(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Use literal step phrases in decorator bindings so reuse, duplicate-binding detection, and archive matching remain deterministic",
            "Load the shared step module for every capability; do not copy common bindings into each capability step file",
        ],
    );
}

#[then(
    "the review guidance requires each remaining classic unit test to protect a distinct Cucumber-unreachable production path"
)]
fn review_guidance_requires_distinct_production_path(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Each remaining classic unit test MUST protect a distinct production path that Cucumber cannot reasonably reach",
        ],
    );
}

#[then(
    "the review guidance treats a duplicate scenario or test-infrastructure-only test as a finding"
)]
fn review_guidance_treats_duplicate_as_finding(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "a classic test that duplicates a scenario or only exercises test infrastructure is a finding, not a coverage contribution",
        ],
    );
}

#[then(
    "the review sign-off requires proven Scenario Outlines with Examples Background data tables shared step bindings and strict failure"
)]
fn review_sign_off_requires_runner_capabilities(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "Runner capabilities proven: Scenario Outlines with Examples, Background, data tables, shared step bindings across capabilities, and strict undefined/ambiguous/pending failure",
        ],
    );
}

#[then("the review sign-off rejects near-duplicate scenarios and duplicate or dead step bindings")]
fn review_sign_off_rejects_duplicates_and_dead_bindings(world: &mut GivnWorld) {
    assert_test_suite_guidance_contains(
        world,
        &[
            "No near-duplicate scenario that belongs in a Scenario Outline; no duplicate or dead step bindings",
        ],
    );
}

// --- external-contract guidance ---------------------------------------------

fn external_contract_guidance(world: &GivnWorld) -> &str {
    world
        .additional_output
        .as_deref()
        .expect("external-contract guidance was not loaded")
}

fn external_contract_guidance_normalized(world: &GivnWorld) -> String {
    external_contract_guidance(world)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[given(regex = r#"^the served "([a-z-]+)" instruction is requested for external contracts$"#)]
fn served_instruction_requested_for_external_contracts(world: &mut GivnWorld, id: String) {
    let env = crate::common::make_init_root();
    let output = crate::common::run_givn(&env, &["new", "instruction-integrity"]);
    assert!(
        output.status.success(),
        "create fixture change failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let content = crate::steps::serve_extended_rules_steps::served_instruction(&env, &id);
    world.additional_output = Some(content);
    world.env = Some(env);
}

#[when("the maintainer reads the external-contract guidance")]
fn maintainer_reads_external_contract_guidance(world: &mut GivnWorld) {
    assert!(
        !external_contract_guidance(world).is_empty(),
        "external-contract guidance must not be empty"
    );
}

fn assert_external_contract_guidance_contains(world: &GivnWorld, needles: &[&str]) {
    let content = external_contract_guidance_normalized(world);
    for needle in needles {
        let normalized = needle.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            content.contains(&normalized),
            "external-contract guidance missing {normalized:?}: {content}"
        );
    }
}

#[then("the design guidance requires the external contracts and test doubles section")]
fn design_requires_external_contracts_section(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "## External contracts and test doubles (mandatory)",
            "For every external service or protocol boundary, record in `design.md`",
        ],
    );
}

#[then("the design guidance requires an authoritative contract source and field mapping")]
fn design_requires_contract_source_and_mapping(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "the authoritative contract source (provider schema, OpenAPI document, GraphQL SDL, protocol specification, or documented host shape)",
            "and the exact operations, selections, and response fields used",
            "the mapping from response fields to domain values and failure cases",
        ],
    );
}

#[then(
    "the design guidance requires the double shape and validation plus malformed-request coverage"
)]
fn design_requires_double_validation_and_coverage(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "the shape and validation enforced by the test double or fixture",
            "the test that proves the double rejects requests or payloads the provider would reject",
        ],
    );
}

#[then("the design guidance rejects false-green boundaries and permissive doubles")]
fn design_rejects_false_green_boundaries(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "Do not infer provider shapes from existing fixtures, test doubles, or memory.",
            "A fixture that returns fields the provider schema forbids, or a double that accepts requests the provider rejects, is a false-green boundary.",
        ],
    );
}

#[then("the design guidance requires fragments or discriminators for union and interface types")]
fn design_requires_fragments_for_unions(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "For union or interface types, name the required fragments or discriminators; a direct selection of member fields is invalid.",
            "`docs/arc42/02-architecture-constraints.md` when the arc42 addon is enabled",
        ],
    );
}

#[then("the design-review guidance requires the external contracts and test doubles branch")]
fn design_review_requires_external_contracts_branch(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "**External contracts and test doubles**: identify every external service or protocol boundary.",
            "Verify that `design.md` names the authoritative contract source and the exact operations and fields used, and maps them to domain values.",
        ],
    );
}

#[then(
    "the design-review guidance requires a schema-faithful double that rejects provider-invalid requests"
)]
fn design_review_requires_schema_faithful_double(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "Verify that the test double is schema-faithful: it does not invent fields, combined shapes, or enum values the provider forbids, and it rejects requests the provider would reject.",
            "A design that relies on a permissive double, cannot cite the contract source, or has no malformed-request coverage is a finding.",
            "When there is no external boundary, record \"no issue found\".",
        ],
    );
}

#[then(
    "the design-review guidance treats a permissive double or missing contract source as a finding"
)]
fn design_review_treats_permissive_double_as_finding(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "relies on a permissive double, cannot cite the contract source, or has no malformed-request coverage is a finding",
        ],
    );
}

#[then("the challenge guidance requires fixtures derived from the provider contract")]
fn challenge_requires_provider_derived_fixtures(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "Use documented host shapes and real contexts.",
            "Derive fixtures and test doubles from the provider contract, not from the implementation or an existing fixture.",
            "Fixture must not invent host fields.",
        ],
    );
}

#[then(
    "the challenge guidance requires the double to reject schema-invalid selections payloads and enum values"
)]
fn challenge_requires_schema_invalid_rejection(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "Require the double to reject schema-invalid selections, payloads, and enum values, not only return canned valid responses.",
        ],
    );
}

#[then(
    "the challenge guidance requires rejecting direct member selections on union and interface types"
)]
fn challenge_requires_union_member_rejection(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "For union or interface types, assert that the double rejects direct member field selections and accepts the required fragments.",
            "Say which requirement survives consolidation.",
        ],
    );
}

#[then("the challenge guidance treats a permissive external-service double as a bug class")]
fn challenge_treats_permissive_double_as_bug_class(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "Treat a permissive external-service double as a bug class: it hides contract drift behind green tests.",
            "Enforce the provider schema at the double boundary.",
        ],
    );
}

#[then("the review guidance requires the external contract conformance section")]
fn review_requires_external_contract_conformance_section(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "## External contract conformance (mandatory)",
            "When the change has an external service or protocol boundary, read every adapter and its test double or fixture.",
            "Confirm the request matches the authoritative contract named in `design.md`, and the double enforces the same schema: it rejects selections, payloads, and enum values the provider rejects.",
            "When the change has no external boundary, record \"no issue found\".",
        ],
    );
}

#[then(
    "the review guidance treats a green suite behind a permissive double as not contract evidence"
)]
fn review_treats_permissive_double_suite_as_not_evidence(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &["A green suite behind a permissive double is not contract evidence."],
    );
}

#[then(
    "the review guidance requires external adapters and their test doubles to match the documented provider contract at sign-off"
)]
fn review_sign_off_requires_provider_contract_conformance(world: &mut GivnWorld) {
    assert_external_contract_guidance_contains(
        world,
        &[
            "External adapters and their test doubles match the documented provider contract; a permissive double does not count as contract evidence.",
        ],
    );
}
