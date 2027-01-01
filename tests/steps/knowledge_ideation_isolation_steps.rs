//! Step definitions for knowledge-mode vs ideation-mode isolation.
//!
//! Each scenario builds a real initialized project with every agent target
//! selected, toggles the kokomo addon through the CLI, and inspects the
//! installed skill trees, the project hint, the proposal scaffold, and every
//! served instruction for terms that belong to the other mode.

use std::process::Output;

use cucumber::{given, then};

use crate::common::{self, TestEnv};
use crate::steps::GivnWorld;

const TARGETS: [&str; 5] = ["opencode", "agents", "claude", "omp", "maki"];
const KOKOMO_SKILLS: [&str; 5] = [
    "process-modelling",
    "ubiquitous-language",
    "context-mapping",
    "feature-map",
    "feature-story",
];
const CHANGE_ID: &str = "mode-isolation";

fn env(world: &GivnWorld) -> &TestEnv {
    world
        .env
        .as_ref()
        .expect("a project root is required first")
}

fn select_all_targets(env: &TestEnv) {
    let path = env.path("givn/config.yaml");
    let content = std::fs::read_to_string(&path).expect("read givn/config.yaml");
    let updated = common::replace_top_level_key(
        &content,
        "skills",
        "skills:\n  targets: [opencode, agents, claude, omp, maki]",
    );
    std::fs::write(&path, updated).expect("write givn/config.yaml");
}

fn run_checked(env: &TestEnv, args: &[&str]) -> Output {
    let output = common::run_givn(env, args);
    assert!(
        output.status.success(),
        "givn {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn ensure_change(env: &TestEnv) -> String {
    if !env.path(&format!("givn/changes/{CHANGE_ID}")).exists() {
        run_checked(env, &["new", CHANGE_ID]);
    }
    CHANGE_ID.to_string()
}

fn is_manifest_artifact(id: &str) -> bool {
    matches!(
        id,
        "proposal" | "specs" | "design" | "design-review" | "tasks" | "review" | "arc42-docs"
    )
}

fn serve(env: &TestEnv, id: &str) -> String {
    let mut args: Vec<String> = vec!["instructions".to_string(), id.to_string()];
    if is_manifest_artifact(id) {
        let change = ensure_change(env);
        args.push("--change".to_string());
        args.push(change);
    }
    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();
    let output = run_checked(env, &arguments);
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn assert_skill_present(env: &TestEnv, skill: &str) {
    for target in TARGETS {
        let rel = format!(".{target}/skills/{skill}/SKILL.md");
        assert!(env.path(&rel).is_file(), "missing installed skill {rel}");
    }
}

fn assert_skill_absent(env: &TestEnv, skill: &str) {
    for target in TARGETS {
        let rel = format!(".{target}/skills/{skill}");
        assert!(
            !env.path(&rel).exists(),
            "foreign skill remains installed at {rel}"
        );
    }
}

#[given("a Givn project with the kokomo addon enabled and every agent target selected")]
fn knowledge_project_with_all_targets(world: &mut GivnWorld) {
    let env = common::make_init_root();
    select_all_targets(&env);
    run_checked(&env, &["addons", "enable", "kokomo"]);
    world.env = Some(env);
}

#[given("a Givn project with the kokomo addon disabled and every agent target selected")]
fn ideation_project_with_all_targets(world: &mut GivnWorld) {
    let env = common::make_init_root();
    select_all_targets(&env);
    run_checked(&env, &["skills", "sync"]);
    world.env = Some(env);
}

#[then("every selected target holds the kokomo skill and every Kokomo discovery skill")]
fn knowledge_skills_present(world: &mut GivnWorld) {
    let env = env(world);
    assert_skill_present(env, "givn-kokomo");
    for skill in KOKOMO_SKILLS {
        assert_skill_present(env, skill);
    }
}

#[then("no selected target holds the ideation skill")]
fn ideation_skill_absent(world: &mut GivnWorld) {
    assert_skill_absent(env(world), "givn-ideation");
}

#[then("every selected target holds the ideation skill")]
fn ideation_skill_present(world: &mut GivnWorld) {
    assert_skill_present(env(world), "givn-ideation");
}

#[then("no selected target holds the kokomo skill or any Kokomo discovery skill")]
fn knowledge_skills_absent(world: &mut GivnWorld) {
    let env = env(world);
    assert_skill_absent(env, "givn-kokomo");
    for skill in KOKOMO_SKILLS {
        assert_skill_absent(env, skill);
    }
}

#[then("the knowledge-mode served instructions contain no ideation guidance")]
fn knowledge_served_instructions_omit_ideation(world: &mut GivnWorld) {
    let env = env(world);
    for id in [
        "start",
        "proposal",
        "specs",
        "design",
        "design-review",
        "tasks",
        "review",
        "domain-modeling",
        "arc42-docs",
        "kokomo",
    ] {
        let content = serve(env, id);
        let lower = content.to_ascii_lowercase();
        for forbidden in [
            "ideation",
            "givn-ideation",
            "seed stamping",
            "ideation seed",
            "ideation topic",
            "ideation source",
        ] {
            assert!(
                !lower.contains(forbidden),
                "knowledge-mode {id} instruction leaks {forbidden:?}: {content}"
            );
        }
    }
}

#[then("the knowledge-mode served instructions carry the Kokomo discovery requirements")]
fn knowledge_served_instructions_carry_knowledge_mode(world: &mut GivnWorld) {
    let env = env(world);
    for (id, needles) in [
        ("start", vec!["Kokomo discovery"]),
        (
            "proposal",
            vec![
                "Shared knowledge base mode",
                "givn/specs/<usecase-id>/usecase.md",
            ],
        ),
        ("specs", vec!["knowledge/acceptance-criteria/"]),
        ("design", vec!["givn/specs/<usecase-id>/usecase.md"]),
        (
            "domain-modeling",
            vec!["knowledge/terms/TERM-*.md", "knowledge/personas/PER-*.md"],
        ),
        ("arc42-docs", vec!["knowledge/bounded-contexts/"]),
        ("kokomo", vec!["givn kokomo check"]),
    ] {
        let content = serve(env, id);
        for needle in needles {
            assert!(
                content.contains(needle),
                "knowledge-mode {id} instruction is missing {needle:?}: {content}"
            );
        }
    }
    for id in ["proposal", "specs", "design", "tasks", "kokomo"] {
        let content = serve(env, id);
        for forbidden in ["knowledge/usecases/UC-*.md", "Run `givn knowledge sync`"] {
            assert!(
                !content.contains(forbidden),
                "knowledge-mode {id} instruction leaks removed contract {forbidden:?}: {content}"
            );
        }
    }
}

#[then("the knowledge-mode startup guidance names Kokomo discovery and no ideation")]
fn knowledge_startup_guidance(world: &mut GivnWorld) {
    let env = env(world);
    let output = run_checked(env, &["instructions"]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("Kokomo discovery"),
        "knowledge-mode startup guidance does not name Kokomo discovery: {text}"
    );
    assert!(
        !text.to_ascii_lowercase().contains("ideation"),
        "knowledge-mode startup guidance leaks ideation: {text}"
    );
}

#[then(
    "requesting the ideation instructions through the Givn CLI is refused with the Kokomo discovery route"
)]
fn ideation_instruction_refused(world: &mut GivnWorld) {
    let env = env(world);
    let output = common::run_givn(env, &["instructions", "ideation"]);
    assert!(
        !output.status.success(),
        "knowledge mode served the ideation instruction"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("disabled in Kokomo knowledge mode") && stderr.contains("Kokomo discovery"),
        "ideation refusal does not route to Kokomo discovery: {stderr}"
    );
}

#[then("the knowledge-mode project hint and proposal scaffold name the knowledge mode")]
fn knowledge_mode_hint_and_proposal(world: &mut GivnWorld) {
    let env = env(world);
    ensure_change(env);
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("read AGENTS.md");
    assert!(
        agents.contains("through Kokomo discovery"),
        "knowledge-mode AGENTS.md hint does not route through Kokomo discovery: {agents}"
    );
    assert!(
        !agents.contains("through ideation"),
        "knowledge-mode AGENTS.md hint leaks ideation: {agents}"
    );
    let proposal =
        std::fs::read_to_string(env.path(&format!("givn/changes/{CHANGE_ID}/proposal.md")))
            .expect("read proposal.md");
    assert!(
        proposal.contains("Kokomo story and acceptance criterion IDs"),
        "knowledge-mode proposal scaffold lacks the Kokomo traceability field: {proposal}"
    );
    assert!(
        !proposal.contains("Ideation topic")
            && !proposal.contains("Seed path")
            && !proposal.contains("givn/ideation"),
        "knowledge-mode proposal scaffold leaks ideation fields: {proposal}"
    );
}

#[then("the ideation-mode served instructions contain no Kokomo knowledge guidance")]
fn ideation_served_instructions_omit_kokomo(world: &mut GivnWorld) {
    let env = env(world);
    for id in [
        "start",
        "proposal",
        "specs",
        "design",
        "design-review",
        "tasks",
        "review",
        "domain-modeling",
        "arc42-docs",
        "ideation",
    ] {
        let content = serve(env, id);
        let lower = content.to_ascii_lowercase();
        for forbidden in [
            "kokomo",
            "knowledge-base mode",
            "knowledge/usecases",
            "knowledge/terms",
            "knowledge/bounded-contexts",
            "knowledge/conventions",
            "givn-knowledge",
        ] {
            assert!(
                !lower.contains(forbidden),
                "ideation-mode {id} instruction leaks {forbidden:?}: {content}"
            );
        }
    }
}

#[then("the ideation-mode served instructions carry the ideation discovery requirements")]
fn ideation_served_instructions_carry_ideation_mode(world: &mut GivnWorld) {
    let env = env(world);
    for (id, needles) in [
        ("start", vec!["givn-ideation", "Absent model: ideation"]),
        (
            "proposal",
            vec!["Seed stamping", "advisory without an ideation source"],
        ),
        ("design", vec!["Decides D2 (seed Q5)"]),
        ("tasks", vec!["any ideation seed"]),
        ("review", vec!["any ideation seed"]),
        ("domain-modeling", vec!["docs/glossary.md", "givn-ideation"]),
    ] {
        let content = serve(env, id);
        for needle in needles {
            assert!(
                content.contains(needle),
                "ideation-mode {id} instruction is missing {needle:?}: {content}"
            );
        }
    }
}

#[then("the ideation-mode startup guidance names ideation and no Kokomo discovery")]
fn ideation_startup_guidance(world: &mut GivnWorld) {
    let env = env(world);
    let output = run_checked(env, &["instructions"]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("ideation"),
        "ideation-mode startup guidance does not name ideation: {text}"
    );
    assert!(
        !text.to_ascii_lowercase().contains("kokomo"),
        "ideation-mode startup guidance leaks Kokomo discovery: {text}"
    );
}

#[then(
    "requesting the kokomo instructions through the Givn CLI fails without a knowledge-mode route"
)]
fn kokomo_instruction_unknown(world: &mut GivnWorld) {
    let env = env(world);
    let output = common::run_givn(env, &["instructions", "kokomo"]);
    assert!(
        !output.status.success(),
        "ideation mode served the kokomo instruction"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unknown artifact 'kokomo'"),
        "kokomo request did not fail as an unknown artifact: {stderr}"
    );
}

#[then(
    "requesting the knowledge instructions through the Givn CLI fails without a knowledge-mode route"
)]
fn knowledge_instruction_unknown(world: &mut GivnWorld) {
    let env = env(world);
    let output = common::run_givn(env, &["instructions", "knowledge"]);
    assert!(
        !output.status.success(),
        "ideation mode served the knowledge instruction"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unknown artifact 'knowledge'"),
        "knowledge request did not fail as an unknown artifact: {stderr}"
    );
    assert!(
        !stderr.to_ascii_lowercase().contains("kokomo"),
        "knowledge refusal leaks a Kokomo route: {stderr}"
    );
}

#[then("the ideation-mode project hint and proposal scaffold name the ideation mode")]
fn ideation_mode_hint_and_proposal(world: &mut GivnWorld) {
    let env = env(world);
    ensure_change(env);
    let agents = std::fs::read_to_string(env.path("AGENTS.md")).expect("read AGENTS.md");
    assert!(
        agents.contains("through ideation"),
        "ideation-mode AGENTS.md hint does not route through ideation: {agents}"
    );
    assert!(
        !agents.contains("Kokomo"),
        "ideation-mode AGENTS.md hint leaks Kokomo discovery: {agents}"
    );
    let proposal =
        std::fs::read_to_string(env.path(&format!("givn/changes/{CHANGE_ID}/proposal.md")))
            .expect("read proposal.md");
    assert!(
        proposal.contains("Ideation topic") && proposal.contains("Seed path"),
        "ideation-mode proposal scaffold lacks the ideation fields: {proposal}"
    );
    assert!(
        !proposal.contains("Kokomo story"),
        "ideation-mode proposal scaffold leaks Kokomo fields: {proposal}"
    );
}
