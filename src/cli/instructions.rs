use crate::cli::knowledge_flow::{DiscoveryState, StepStatus};
use crate::config::ise::{IseConfig, IseGuidance};
use crate::config::overlay::load_effective;
use crate::config::user_interfaces::{
    LEGACY_VISUAL_PATH_REFUSAL, UserInterfaceDeclaration, UserInterfaces,
};
use crate::state::{ChangeState, list_archived, list_changes};
use anyhow::{Result, bail};
use std::path::Path;

/// Instruction ids served outside the artifact manifest. They resolve through
/// the same cascade and are named in the unknown-id diagnostic.
const POLICY_INSTRUCTION_IDS: &[&str] = &[
    "start",
    "dialog",
    "dialog-examples",
    "challenge",
    "domain-modeling",
    "architecture-principles",
    "review-reverse",
    "specs-reverse",
    "tasks-reverse",
    "ise",
    "knowledge",
    "steps-rust",
    "steps-python",
    "steps-node",
    "steps-java",
    "steps-go",
    "steps-ruby",
    "testrunner",
];

/// Policy instruction ids served only while a named addon is effective. The
/// pair is (instruction id, addon id); an effective-off addon refuses the
/// request by name before the cascade runs.
const ADDON_BOUND_INSTRUCTION_IDS: &[(&str, &str)] = &[("ise", "ise"), ("knowledge", "knowledge")];

/// Instruction ids retired from the callable surface. They are refused before
/// the cascade so a project-owned override cannot restore an old entry point.
const RETIRED_INSTRUCTION_IDS: &[(&str, &str)] = &[
    ("explore", "givn instructions start"),
    ("dev-principles", "givn instructions steps"),
];

/// Show instructions.
///
/// `givn instructions <artifact>` — unchanged: resolves the instruction for
/// that artifact via the cascade (project override wins over embedded
/// default). Requires a valid `givn/` project.
///
/// `givn instructions` (no artifact) — NEW: context-aware. Inspects the
/// current project/change state and returns generic, actionable guidance:
/// what givn is, and specifically which command or skill to run next given
/// the state right now. This is the entry point an agent runs at the start
/// of a session, or whenever unsure how to continue.
pub fn run(artifact: Option<&str>, change: Option<&str>, json: bool) -> Result<()> {
    let project_root = std::env::current_dir()?;
    match artifact {
        Some(artifact) => run_artifact(artifact, change, &project_root, json),
        None => run_generic(change, json),
    }
}

/// `givn instructions <artifact>` — prints artifact writing instructions.
/// When `change` is not provided and exactly one active change exists,
/// auto-selects it.
fn run_artifact(
    artifact: &str,
    change: Option<&str>,
    project_root: &std::path::Path,
    json: bool,
) -> Result<()> {
    if let Some((_, replacement)) = RETIRED_INSTRUCTION_IDS
        .iter()
        .find(|(retired, _)| *retired == artifact)
    {
        bail!(
            "the '{}' entry point is retired; use `{replacement}` instead",
            artifact
        );
    }
    let manifest = load_effective()?;
    if artifact == "ideation" && manifest.addons.knowledge {
        bail!(
            "givn-ideation is disabled in Kokomo knowledge mode; use the Kokomo discovery skills under kokomo/skills/ (process-modelling, ubiquitous-language, context-mapping, feature-map, feature-story) and continue with givn-propose"
        );
    }
    if let Some((_, addon)) = ADDON_BOUND_INSTRUCTION_IDS
        .iter()
        .find(|(id, _)| *id == artifact)
        && !crate::skills::render::manifest_addon_enabled(&manifest, addon)
    {
        return Err(unknown_artifact_error(artifact, &manifest));
    }

    if artifact == "implement" {
        if let Some(content) = implement_instruction(project_root, change, &manifest)? {
            let tasks_definition = manifest
                .artifacts
                .iter()
                .find(|a| a.id == "tasks")
                .ok_or_else(|| anyhow::anyhow!("the 'tasks' artifact definition is missing"))?;
            let skill_to_load = domain_skill_to_load(manifest.addons.domain_modeling);
            if json {
                let mut out = serde_json::json!({
                    "id": "implement",
                    "generates": tasks_definition.generates,
                    "requires": tasks_definition.requires,
                    "instruction": content,
                });
                if let Some(skill) = skill_to_load {
                    out["skill_to_load"] = serde_json::json!(skill);
                }
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else {
                println!("{content}");
                if let Some(skill) = skill_to_load {
                    println!("Skill to load now: `{skill}`");
                }
            }
            return Ok(());
        }
        return Err(unknown_artifact_error(artifact, &manifest));
    }

    let artifact_definition = manifest.artifacts.iter().find(|a| a.id == artifact);
    let Some(artifact_definition) = artifact_definition else {
        // A non-artifact id may be a policy instruction (e.g. `dialog`). It is
        // resolved through the same instruction cascade before any change
        // context is required, so a canonical policy is reachable in any
        // initialized project. An unresolvable id keeps the artifact error.
        let content = crate::config::cascade::resolve_instruction(artifact)
            .map_err(|_| unknown_artifact_error(artifact, &manifest))?;
        let change_dir = if change.is_some()
            || (manifest.addons.ise && GUIDANCE_INSTRUCTION_IDS.contains(&artifact))
        {
            selected_change_dir(change, project_root, &manifest)?
        } else {
            None
        };
        let ise = instruction_ise(project_root, &manifest, change_dir.as_deref())?;
        let user_interfaces = instruction_interfaces(project_root, change_dir.as_deref())?;
        let content = render_resolved_instruction(
            content,
            artifact,
            artifact,
            project_root,
            &manifest,
            ise,
            &user_interfaces,
        )?;
        let skill_to_load = domain_skill_to_load(manifest.addons.domain_modeling);
        if json {
            let mut out = serde_json::json!({
                "id": artifact,
                "generates": Vec::<String>::new(),
                "requires": Vec::<String>::new(),
                "instruction": content,
            });
            if let Some(skill) = skill_to_load {
                out["skill_to_load"] = serde_json::json!(skill);
            }
            println!("{}", serde_json::to_string_pretty(&out)?);
        } else {
            println!("{content}");
            if let Some(skill) = skill_to_load {
                println!("Skill to load now: `{skill}`");
            }
        }
        return Ok(());
    };

    // Resolve change: use explicit --change, or auto-select single active.
    let change_id = resolve_change_id(change, project_root, &manifest)?;
    let change_dir = crate::state::resolve_change_dir(project_root, &change_id)?;
    // --change is validated/resolved; artifact instructions are not change-specific.
    let content = render_served_instruction(
        artifact,
        artifact,
        project_root,
        &manifest,
        Some(&change_dir),
    )?;
    let skill_to_load = domain_skill_to_load(manifest.addons.domain_modeling);

    if json {
        let mut out = serde_json::json!({
            "id": artifact_definition.id,
            "generates": artifact_definition.generates,
            "requires": artifact_definition.requires,
            "instruction": content,
        });
        if let Some(skill) = skill_to_load {
            out["skill_to_load"] = serde_json::json!(skill);
        }
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("{content}");
        if let Some(skill) = skill_to_load {
            println!("Skill to load now: `{skill}`");
        }
    }

    Ok(())
}

fn unknown_artifact_error(
    artifact: &str,
    manifest: &crate::config::manifest::Manifest,
) -> anyhow::Error {
    anyhow::anyhow!(
        "unknown artifact '{}'. Known artifacts: {}",
        artifact,
        known_artifact_ids(manifest).join(", ")
    )
}

/// The artifact and policy ids a project can request.
///
/// An addon-bound id is listed only while its addon is effective. The `ise`
/// id is therefore absent from an off project's known list, and its request
/// reaches the same unknown-artifact error as any other unserved id.
fn known_artifact_ids(manifest: &crate::config::manifest::Manifest) -> Vec<&str> {
    let mut known: Vec<&str> = manifest
        .artifacts
        .iter()
        .map(|artifact| artifact.id.as_str())
        .collect();
    known.extend(POLICY_INSTRUCTION_IDS.iter().copied().filter(|id| {
        if let Some((_, addon)) = ADDON_BOUND_INSTRUCTION_IDS
            .iter()
            .find(|(bound, _)| bound == id)
        {
            crate::skills::render::manifest_addon_enabled(manifest, addon)
        } else {
            true
        }
    }));
    known
}

fn resolve_change_id(
    change: Option<&str>,
    project_root: &std::path::Path,
    manifest: &crate::config::manifest::Manifest,
) -> Result<String> {
    match change {
        Some(id) => {
            crate::state::resolve_change_dir(project_root, id)?;
            Ok(id.to_string())
        }
        None => {
            let changes = list_changes(project_root, manifest);
            match changes.len() {
                0 => bail!("No active changes. Create one with `givn new <id>` first."),
                1 => Ok(changes[0].id.clone()),
                _ => bail!("Multiple active changes. Use `--change <id>` to specify one."),
            }
        }
    }
}

fn try_single_change_dir(
    project_root: &std::path::Path,
    manifest: &crate::config::manifest::Manifest,
) -> Option<std::path::PathBuf> {
    let changes = list_changes(project_root, manifest);
    if changes.len() != 1 {
        return None;
    }
    crate::state::resolve_change_dir(project_root, &changes[0].id).ok()
}

fn implement_instruction(
    project_root: &std::path::Path,
    change: Option<&str>,
    manifest: &crate::config::manifest::Manifest,
) -> Result<Option<String>> {
    if !manifest.addons.ise {
        return Ok(None);
    }
    let Ok(change_id) = resolve_change_id(change, project_root, manifest) else {
        return Ok(None);
    };
    let change_dir = crate::state::resolve_change_dir(project_root, &change_id)?;
    let ise = instruction_ise(project_root, manifest, Some(&change_dir))?;
    if !ise.default_rebuild {
        return Ok(None);
    }
    let user_interfaces = instruction_interfaces(project_root, Some(&change_dir))?;
    let content = crate::config::cascade::resolve_instruction("tasks")?;
    let content = render_resolved_instruction(
        content,
        "tasks",
        "implement",
        project_root,
        manifest,
        ise,
        &user_interfaces,
    )?;
    Ok(Some(content))
}

/// The project's extension rules for `artifact`, if recorded in
/// `givn/config.yaml`.
fn extension_rules(project_root: &std::path::Path, artifact: &str) -> Vec<String> {
    crate::config::extensions::load(project_root)
        .into_iter()
        .find(|(id, _)| id == artifact)
        .map(|(_, rules)| rules)
        .unwrap_or_default()
}

/// Instruction ids whose served content carries the project's configured Ise
/// rebuild guidance.
const GUIDANCE_INSTRUCTION_IDS: &[&str] = &[
    "design",
    "design-review",
    "tasks",
    "implement",
    "review",
    "ise",
    "steps",
];

/// The Ise state that governs one served instruction. Computed once per
/// request and shared by the conditional renderer and the guidance appender.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InstructionIse {
    /// `ise` is effective for the selected change: the project enables the
    /// addon and the change lock does not record `ise: false`.
    effective: bool,
    /// The enforced rebuild-decision opt-in is active for the selected change.
    default_rebuild: bool,
}

/// The effective `user-interfaces` declaration for the selected change or
/// project. A change context supplies the frozen declaration from its lock; a
/// policy instruction without one uses the project declaration.
fn instruction_interfaces(
    project_root: &Path,
    change_dir: Option<&Path>,
) -> Result<UserInterfaces> {
    match change_dir {
        Some(change_dir) => {
            UserInterfaceDeclaration::effective_for_change(project_root, change_dir)
        }
        None => UserInterfaceDeclaration::load(project_root),
    }
}

/// Resolve the effective Ise state for one served instruction. A change
/// context supplies the lock; a policy instruction without one uses the
/// project-level opt-in.
fn instruction_ise(
    project_root: &Path,
    manifest: &crate::config::manifest::Manifest,
    change_dir: Option<&Path>,
) -> Result<InstructionIse> {
    let effective = match change_dir {
        Some(change_dir) => {
            manifest.addons.ise
                && crate::config::lock::ise_effective_for_change(change_dir, manifest)?
        }
        None => manifest.addons.ise,
    };
    if !effective {
        return Ok(InstructionIse {
            effective: false,
            default_rebuild: false,
        });
    }
    let default_rebuild = match change_dir {
        Some(change_dir) => crate::ise::enforcement::opt_in(project_root, change_dir, manifest)?,
        None => crate::ise::enforcement::project_opt_in(project_root, manifest),
    };
    Ok(InstructionIse {
        effective,
        default_rebuild,
    })
}

/// Select the change context for a policy instruction. An explicit `--change`
/// wins even when several active changes exist; otherwise the single active
/// change is used.
fn selected_change_dir(
    change: Option<&str>,
    project_root: &Path,
    manifest: &crate::config::manifest::Manifest,
) -> Result<Option<std::path::PathBuf>> {
    match change {
        Some(id) => Ok(Some(crate::state::resolve_change_dir(project_root, id)?)),
        None => Ok(try_single_change_dir(project_root, manifest)),
    }
}

/// The addon-name/enabled map a served instruction resolves conditional blocks
/// against. The `ise` entry is the effective value for the selected change, so
/// a lock that records `ise: false` drops every ISE section while the project
/// enables the addon.
fn instruction_addon_flags(
    manifest: &crate::config::manifest::Manifest,
    ise_effective: bool,
) -> Vec<(&'static str, bool)> {
    crate::skills::render::KNOWN_ADDON_KEYS
        .iter()
        .map(|key| {
            let enabled = if *key == "ise" {
                ise_effective
            } else {
                crate::skills::render::manifest_addon_enabled(manifest, key)
            };
            (*key, enabled)
        })
        .collect()
}

/// Render one resolved instruction and append its extension rules and
/// configured guidance.
fn render_resolved_instruction(
    content: String,
    instruction_id: &str,
    guidance_artifact: &str,
    project_root: &Path,
    manifest: &crate::config::manifest::Manifest,
    ise: InstructionIse,
    user_interfaces: &UserInterfaces,
) -> Result<String> {
    let addons = instruction_addon_flags(manifest, ise.effective);
    let conditions = crate::skills::render::InstructionConditions {
        ise_default_rebuild: ise.default_rebuild,
    };
    let content =
        crate::skills::render::render_instruction_conditionals(&content, &addons, conditions)?;
    let content = if user_interfaces.is_legacy() {
        format!("{LEGACY_VISUAL_PATH_REFUSAL}\n\n{content}")
    } else {
        content
    };
    let content =
        crate::config::extensions::append(&content, &extension_rules(project_root, instruction_id));
    Ok(with_configured_guidance(
        content,
        guidance_artifact,
        ise,
        project_root,
    ))
}

/// Resolve and render a served instruction whose change context is already
/// selected.
fn render_served_instruction(
    instruction_id: &str,
    guidance_artifact: &str,
    project_root: &Path,
    manifest: &crate::config::manifest::Manifest,
    change_dir: Option<&Path>,
) -> Result<String> {
    let content = crate::config::cascade::resolve_instruction(instruction_id)?;
    let ise = instruction_ise(project_root, manifest, change_dir)?;
    let user_interfaces = instruction_interfaces(project_root, change_dir)?;
    render_resolved_instruction(
        content,
        instruction_id,
        guidance_artifact,
        project_root,
        manifest,
        ise,
        &user_interfaces,
    )
}

/// The heading of the appended configured-guidance section.
const CONFIGURED_GUIDANCE_HEADING: &str = "## Configured Ise guidance";

/// The sentence that marks the configured axes as advisory input. Served only
/// in the inactive path; the active path replaces it so the enforced record is
/// not described as unenforced.
const CONFIGURED_GUIDANCE_ADVISORY: &str = "This is the project's advisory guidance for the \
     `Ise rebuild decision` of a new change. It is not a runtime guarantee: `givn check` and \
     `givn archive` do not enforce it.";

/// The active-path advisory sentence. It separates the advisory axes from the
/// enforced record without changing the inactive bytes.
const ACTIVE_GUIDANCE_ADVISORY: &str = "The three rebuild axes are guidance. The default rebuild \
     setting is enforced when true: while the project has `ise` enabled and the change lock is \
     not false, `givn check` and `givn archive` enforce the distinct `Rebuild decision` record \
     below.";

/// The enforced section. Served only while the additional opt-in is active.
const ENFORCEMENT_GUIDANCE: &str = "## Enforced Rebuild decision\n\n\
     The enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`.\n\n\
     - A new change records a `Rebuild decision` value of `rebuild` or `skip`.\n\
     - A rebuild requires a non-empty `Rebuild targets` list and a `Rebuild execution` value.\n\
     - Every target is a project-relative path under a configured `source:` entry. A target \
     matched by `keep:` or `e2e:` is refused.\n\
     - `Rebuild execution: fresh context` when `fresh_subagent` is true; \
     `Rebuild execution: same context` when `fresh_subagent` is false. An explicit human request \
     may record the other context with a reason.\n\
     - A skip requires a non-empty `Rebuild skip reason`. The skip is confirmed in design-review \
     and review by matching `Rebuild skip confirmed` records. A missing or mismatched \
     `Rebuild skip confirmed` is a finding.\n\
     - A rebuild requires `givn ise clean` and a downstream `givn ise check --since \
     <base-revision>`, with a matching removed path for every declared target.\n\
     - `givn check design`, `givn check tasks`, `givn check review`, and `givn archive` read the \
     record and the evidence.\n\
     - When `fresh_subagent` is true, review.md records `Rebuild execution: fresh context`. A \
     `Rebuild session` or `Rebuild subagent` reference must match the change event log. A \
     fresh-context claim without that reference is a finding.\n\
     - The evidence proves a non-empty clean at the base revision, a matching removed path for \
     every declared target, and a later frozen-set match. It does not prove implementation \
     provenance, a rebuild run, a restored old implementation, or passing tests.\n\
     - A session or subagent record is not proof that the rebuild ran there or that the context \
     was uncontaminated.\n\
     - The enforcement applies only while `ise` is effective and `default_rebuild` is true. When \
     `default_rebuild` is false or absent, the guidance stays advisory.";

/// The fresh-subagent default sentence served when `fresh_subagent` is false.
const FRESH_SUBAGENT_FALSE_GUIDANCE: &str = "Rebuild in the current context by default. Start a \
     fresh subagent only when the human explicitly requests one; an explicit request overrides \
     the default and never changes `givn/ise.yaml`.";

/// The fresh-subagent default sentence served when `fresh_subagent` is true.
const FRESH_SUBAGENT_TRUE_GUIDANCE: &str = "Run every rebuild in a fresh subagent that holds no \
     prior implementation detail by default. A human request for a same-context rebuild overrides \
     the default; an explicit request never changes `givn/ise.yaml`.";

/// The handover rule served with either default.
const FRESH_CONTEXT_HANDOVER: &str = "When a fresh subagent runs, pass only the change id, the \
     Specification paths, the test commands, and the reference to `givn instructions ise`; pass \
     neither the deleted code, nor design notes about the previous implementation, nor the \
     producing conversation. A harness that cannot start a requested fresh context records \
     `Rebuild execution: same context` with the reason and continues.";

/// The default-rebuild sentence served while a new change records its own
/// rebuild decision.
const DEFAULT_REBUILD_FALSE_GUIDANCE: &str =
    "A new change rebuilds only when it explicitly records a rebuild decision.";

/// The default-rebuild sentence served while a new change is expected to
/// rebuild.
const DEFAULT_REBUILD_TRUE_GUIDANCE: &str = "A new change is expected to rebuild by default.";

/// Append the project's configured Ise rebuild guidance to a served
/// instruction. The three axes are served for `design` and `ise` while the
/// addon is effective for the selected change. The enforced section is served
/// only while the additional opt-in is active; `steps` keeps its baseline
/// branch.
fn with_configured_guidance(
    content: String,
    artifact: &str,
    ise: InstructionIse,
    project_root: &Path,
) -> String {
    if !ise.effective || !GUIDANCE_INSTRUCTION_IDS.contains(&artifact) {
        return content;
    }
    let serve_axes = matches!(artifact, "design" | "ise" | "steps") || ise.default_rebuild;
    if !serve_axes {
        return content;
    }
    let guidance = effective_guidance(project_root);
    let Some(section) = configured_guidance_section(artifact, guidance, ise.default_rebuild) else {
        return content;
    };
    format!("{}\n\n{}", content.trim_end(), section)
}

/// The project's advisory guidance. An absent file resolves to the defaults
/// silently; a malformed file warns and falls back to the same defaults, so a
/// request never fails on configuration the serving path does not enforce.
fn effective_guidance(project_root: &Path) -> IseGuidance {
    match IseConfig::load(project_root) {
        Ok(Some(config)) => config.guidance(),
        Ok(None) => IseGuidance::default(),
        Err(error) => {
            eprintln!("warning: {error}; serving the built-in Ise guidance with defaults");
            IseGuidance::default()
        }
    }
}

/// The configured-guidance section for `artifact`, or `None` when that id
/// carries no configured guidance. `design` and `ise` state the three rebuild
/// axes, the fresh-subagent default, the default rebuild stance, and the
/// handover rule; `steps` carries the fresh-subagent default and handover
/// alone.
fn configured_guidance_section(
    artifact: &str,
    guidance: IseGuidance,
    active: bool,
) -> Option<String> {
    let fresh_subagent = guidance.fresh_subagent();
    let fresh_guidance = if fresh_subagent {
        FRESH_SUBAGENT_TRUE_GUIDANCE
    } else {
        FRESH_SUBAGENT_FALSE_GUIDANCE
    };
    let default_rebuild = guidance.default_rebuild();
    let axes = |active: bool| {
        let mut section = format!(
            "{CONFIGURED_GUIDANCE_HEADING}\n\n- Rebuild scope: `{}`\n- Rebuild access: \
             `{}`\n- Rebuild outcome: `{}`\n- Fresh subagent default: `{fresh_subagent}`\n\
             - Default rebuild: `{default_rebuild}`",
            guidance.scope().as_str(),
            guidance.access().as_str(),
            guidance.outcome().as_str(),
        );
        section.push_str("\n\n");
        section.push_str(if active {
            ACTIVE_GUIDANCE_ADVISORY
        } else {
            CONFIGURED_GUIDANCE_ADVISORY
        });
        section.push_str("\n\n");
        section.push_str(if default_rebuild {
            DEFAULT_REBUILD_TRUE_GUIDANCE
        } else {
            DEFAULT_REBUILD_FALSE_GUIDANCE
        });
        section
    };
    match artifact {
        "steps" => Some(format!(
            "{CONFIGURED_GUIDANCE_HEADING}\n\n- Fresh subagent default: `{fresh_subagent}`\n\n\
             {fresh_guidance}\n\n{FRESH_CONTEXT_HANDOVER}"
        )),
        "design" | "ise" => {
            let mut section = axes(active);
            section.push_str("\n\n");
            section.push_str(fresh_guidance);
            section.push_str("\n\n");
            section.push_str(FRESH_CONTEXT_HANDOVER);
            if active {
                section.push_str("\n\n");
                section.push_str(ENFORCEMENT_GUIDANCE);
            }
            Some(section)
        }
        "design-review" | "tasks" | "implement" | "review" => {
            if !active {
                return None;
            }
            let mut section = axes(true);
            section.push_str("\n\n");
            section.push_str(fresh_guidance);
            section.push_str("\n\n");
            section.push_str(ENFORCEMENT_GUIDANCE);
            Some(section)
        }
        _ => None,
    }
}

/// `givn instructions` with no artifact — the generic, context-aware entry point.
fn run_generic(change: Option<&str>, json: bool) -> Result<()> {
    let project_root = std::env::current_dir()?;

    if !project_root.join("givn").exists() {
        return report_not_initialised(json);
    }

    let manifest = load_effective()?;

    // If a specific change was named, report on that one.
    if let Some(id) = change {
        let change_dir = crate::state::resolve_change_dir(&project_root, id)?;
        if !change_dir.exists() {
            let archived_dir = project_root.join("givn/archive").join(id);
            if archived_dir.exists() {
                return report_archived_change(id, json);
            }
            bail!("change '{}' not found", id);
        }
        let state = ChangeState::from_manifest(&change_dir, &manifest);
        let readme_hint = readme_nudge(&project_root, &manifest);
        let transition_hint = transition_nudge(&project_root);
        return report_change(
            &state,
            manifest.addons.domain_modeling,
            json,
            readme_hint,
            transition_hint,
        );
    }

    // No change named: derive from current project state.
    let changes = list_changes(&project_root, &manifest);
    let archived = list_archived(&project_root);
    let unproven = crate::state::list_unproven_archives(&project_root);
    let readme_hint = readme_nudge(&project_root, &manifest);
    let transition_hint = transition_nudge(&project_root);

    match changes.len() {
        0 => {
            let discovery = knowledge_discovery(&project_root, manifest.addons.knowledge);
            report_no_active_changes(
                &archived,
                &unproven,
                capability_state(&project_root),
                json,
                readme_hint,
                transition_hint,
                discovery.as_ref(),
            )
        }
        1 => report_change(
            &changes[0],
            manifest.addons.domain_modeling,
            json,
            readme_hint,
            transition_hint,
        ),
        _ => report_multiple_changes(&changes, json, transition_hint),
    }
}

/// The README advisory line, when the readme addon is enabled and the README
/// check reports findings. Text-only: the JSON report shape is unchanged.
fn readme_nudge(
    project_root: &std::path::Path,
    manifest: &crate::config::manifest::Manifest,
) -> Option<String> {
    if !manifest.addons.readme {
        return None;
    }
    let findings = crate::cli::readme::check_readme(project_root);
    if findings.is_empty() {
        return None;
    }
    Some(format!(
        "README: {} finding(s) — run `givn readme check` to see them.",
        findings.len()
    ))
}

/// The unfinished 1.0 transition advisory, when `givn/config.yaml` still
/// declares a built-in-core addon key. Text-only: the JSON report shape is
/// unchanged. A read or parse failure yields no advisory; the manifest load
/// already reported a configuration error before this point.
fn transition_nudge(project_root: &std::path::Path) -> Option<String> {
    let yaml = std::fs::read_to_string(project_root.join("givn/config.yaml")).ok()?;
    let keys = crate::config::manifest::declared_builtin_keys(&yaml).ok()?;
    if keys.is_empty() {
        return None;
    }
    let names = keys
        .iter()
        .map(|key| format!("addons.{key}"))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "1.0 transition: built-in-core keys remain in givn/config.yaml: {names}. Remove them \
         and verify the two-level runner contract with `givn instructions testrunner`."
    ))
}

// ─── Report builders ────────────────────────────────────────────────────────

fn report_not_initialised(json: bool) -> Result<()> {
    let next_command = "givn init".to_string();
    let summary = "This project has not run `givn init` yet.".to_string();

    if json {
        print_json(
            "not-initialised",
            &summary,
            &next_command,
            None,
            None,
            &generic_overview(),
            None,
        )
    } else {
        println!("{}", generic_overview());
        println!();
        println!("Status: not initialised.");
        println!();
        println!("Next: run `{next_command}` to scaffold this project for givn.");
        Ok(())
    }
}

/// Count permanent use cases and feature files under `givn/specs`. The routing
/// step needs this to tell a modelled capability area from a greenfield one
/// without inspecting the tree itself.
fn capability_state(project_root: &Path) -> (usize, usize) {
    let specs_root = project_root.join("givn/specs");
    let mut usecases = 0;
    let mut features = 0;
    let Ok(entries) = std::fs::read_dir(&specs_root) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let narrative = if path.file_name().and_then(|name| name.to_str()) == Some("fragments") {
            path.join("fragment.md")
        } else {
            path.join("usecase.md")
        };
        if narrative.exists() {
            usecases += 1;
        }
        features += count_feature_files(&path);
    }
    (usecases, features)
}

fn count_feature_files(dir: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                count_feature_files(&path)
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("feature") {
                1
            } else {
                0
            }
        })
        .sum()
}

/// One sentence naming the capability model's state. The greenfield wording
/// also names the routing consequence, because a bare count does not tell the
/// reader what to do with it.
fn knowledge_mode() -> bool {
    load_effective()
        .map(|manifest| manifest.addons.knowledge)
        .unwrap_or(false)
}

fn capability_summary((usecases, features): (usize, usize), knowledge: bool) -> String {
    if usecases == 0 && features == 0 {
        if knowledge {
            "Capabilities: none — `givn/specs` holds no use case, so no capability area is modelled; Kokomo discovery is the default start for new work.".to_string()
        } else {
            "Capabilities: none — `givn/specs` holds no use case, so no capability area is modelled; ideation is the default start for new work.".to_string()
        }
    } else {
        format!(
            "Capabilities: {usecases} use case(s), {features} feature file(s) under `givn/specs`."
        )
    }
}

/// The discovery state rendered in knowledge mode. Returns `None` when the
/// knowledge addon is off so the ideation output stays unchanged.
fn knowledge_discovery(project_root: &Path, knowledge: bool) -> Option<DiscoveryState> {
    if !knowledge {
        return None;
    }
    Some(DiscoveryState::from_vault(project_root).unwrap_or_else(|_| DiscoveryState::all_pending()))
}

/// Knowledge-mode routing derived from the Kokomo discovery state.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DiscoveryGuidance {
    summary: String,
    next_command: String,
    next_skill: Option<String>,
    next_line: String,
}

/// Route the no-active-change report to the earliest incomplete discovery
/// step, to a ready story, or to `givn-start` when discovery is complete.
fn discovery_guidance(state: &DiscoveryState) -> DiscoveryGuidance {
    if let Some(skill) = state.next_step.as_deref() {
        let step = state
            .steps
            .iter()
            .find(|step| step.status != StepStatus::Done && step.skill == skill);
        let mut reasons = Vec::new();
        if let Some(reason) = step.and_then(|step| step.reason.as_deref()) {
            reasons.push(reason.to_string());
        }
        if skill == "feature-story"
            && let Some(story) = state.next_story.as_deref()
        {
            reasons.push(format!("next story: {story}"));
        }
        let reason = reasons.join("; ");
        let (summary, next_line) = if reason.is_empty() {
            (
                format!("Discovery: next step `{skill}`."),
                format!("Next: continue Kokomo discovery with the `{skill}` skill."),
            )
        } else {
            (
                format!("Discovery: next step `{skill}` ({reason})."),
                format!("Next: continue Kokomo discovery with the `{skill}` skill ({reason})."),
            )
        };
        return DiscoveryGuidance {
            summary,
            next_command: "givn knowledge status".to_string(),
            next_skill: Some(skill.to_string()),
            next_line,
        };
    }
    if !state.ready_stories.is_empty() {
        let stories = state.ready_stories.join(", ");
        return DiscoveryGuidance {
            summary: format!("Discovery: ready stories: {stories}; run `givn new <change-id>`."),
            next_command: "givn new <change-id>".to_string(),
            next_skill: Some("givn-propose".to_string()),
            next_line: format!(
                "Next: for the ready story/stories {stories}, create the change with `givn new <change-id>`."
            ),
        };
    }
    DiscoveryGuidance {
        summary: "Discovery: complete; load `givn-start` for new feature requests or technical changes."
            .to_string(),
        next_command: "givn new <change-id>".to_string(),
        next_skill: Some("givn-start".to_string()),
        next_line: "Next: for new feature requests or technical changes, load the `givn-start` skill (OMP: `/skill:givn-start`). For a change whose goal and scope are already clear, `givn new <change-id>` remains the direct alternative."
            .to_string(),
    }
}

fn report_no_active_changes(
    archived: &[String],
    unproven: &[String],
    capabilities: (usize, usize),
    json: bool,
    readme_hint: Option<String>,
    transition_hint: Option<String>,
    discovery: Option<&DiscoveryState>,
) -> Result<()> {
    let knowledge = discovery.is_some();
    let guidance = discovery.map(discovery_guidance);
    let (default_command, default_skill) = if let Some(id) = unproven.first() {
        (
            format!("givn archive --change {id}"),
            "givn-archive".to_string(),
        )
    } else {
        ("givn new <change-id>".to_string(), "givn-start".to_string())
    };
    let (next_command, next_skill) = match &guidance {
        Some(guidance) if unproven.is_empty() => (
            guidance.next_command.clone(),
            guidance.next_skill.clone().unwrap_or(default_skill),
        ),
        _ => (default_command, default_skill),
    };
    let capability = capability_summary(capabilities, knowledge);
    let mut summary = if !unproven.is_empty() {
        format!(
            "No active changes. {} unproven archive candidate(s): {}. {}",
            unproven.len(),
            unproven.join(", "),
            capability
        )
    } else if archived.is_empty() {
        format!("No changes exist yet. {capability}")
    } else {
        format!(
            "No active changes. {} archived change(s): {}. {}",
            archived.len(),
            archived.join(", "),
            capability
        )
    };
    if let Some(guidance) = &guidance {
        summary.push(' ');
        summary.push_str(&guidance.summary);
    }

    if json {
        print_json(
            "no-active-changes",
            &summary,
            &next_command,
            None,
            Some(next_skill.as_str()),
            &generic_overview(),
            discovery,
        )
    } else {
        println!("{}", generic_overview());
        println!();
        println!("Status: {summary}");
        println!();
        for id in unproven {
            println!(
                "Unproven archive candidate '{id}' — resume with `givn archive --change {id}`."
            );
        }
        if !unproven.is_empty() {
            println!();
        }
        if let Some(hint) = readme_hint {
            println!("{hint}");
            println!();
        }
        if let Some(hint) = transition_hint {
            println!("{hint}");
            println!();
        }
        if let Some(state) = discovery {
            print!("{}", state.render_text());
            println!();
        }
        if unproven.is_empty() {
            if let Some(guidance) = &guidance {
                println!("{}", guidance.next_line);
            } else {
                let outcome = if knowledge {
                    "Kokomo discovery"
                } else {
                    "ideation"
                };
                println!(
                    "Next: for new or unclassified work, load the `givn-start` skill (OMP: `/skill:givn-start`) to classify the work (answer, small direct correction, {outcome}, or Givn change)."
                );
                println!(
                    "For a change whose goal and scope are already clear, `{next_command}` remains the direct alternative."
                );
            }
        } else {
            println!(
                "Next: run `{next_command}` to resume the candidate, or load the `givn-archive` skill."
            );
        }
        Ok(())
    }
}

fn report_multiple_changes(
    changes: &[ChangeState],
    json: bool,
    transition_hint: Option<String>,
) -> Result<()> {
    let summary = format!("{} active changes — pick one to continue.", changes.len());

    if json {
        let list: Vec<serde_json::Value> = changes
            .iter()
            .map(|c| {
                serde_json::json!({
                    "id": c.id,
                    "stage": c.stage_label(),
                    "next_required": c.next_required().map(|a| a.id.as_str()),
                })
            })
            .collect();
        let out = serde_json::json!({
            "status": "multiple-active-changes",
            "summary": summary,
            "changes": list,
            "next_command": "givn instructions --change <id>",
            "overview": generic_overview(),
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("{}", generic_overview());
        println!();
        println!("Status: {summary}");
        println!();
        for c in changes {
            let next = c.next_required().map(|a| a.id.as_str()).unwrap_or("—");
            println!("  {}  [{}]  next: {}", c.id, c.stage_label(), next);
        }
        println!();
        if let Some(hint) = transition_hint {
            println!("{hint}");
            println!();
        }
        println!("Next: run `givn instructions --change <id>` for the one you want to continue.");
    }
    Ok(())
}

fn report_archived_change(id: &str, json: bool) -> Result<()> {
    let pending = std::env::current_dir().ok().is_some_and(|root| {
        matches!(
            crate::proof::read_status(&root, id),
            crate::proof::ArchiveProof::Pending | crate::proof::ArchiveProof::PendingWithActive
        )
    });
    if pending {
        let summary = format!("Change '{id}' has an unproven archive candidate.");
        let next_command = format!("givn archive --change {id}");
        if json {
            return print_json(
                "unproven-archive",
                &summary,
                &next_command,
                None,
                Some("givn-archive"),
                &generic_overview(),
                None,
            );
        }
        println!("{}", generic_overview());
        println!();
        println!("Status: {summary}");
        println!();
        println!("Next: run `{next_command}` to resume and prove it.");
        return Ok(());
    }

    let summary = format!("Change '{id}' is archived. Nothing further to do on it.");
    if json {
        print_json(
            "archived",
            &summary,
            "givn new <change-id>",
            None,
            Some("givn-start"),
            &generic_overview(),
            None,
        )
    } else {
        println!("{}", generic_overview());
        println!();
        println!("Status: {summary}");
        println!();
        println!(
            "Next: run `givn new <id>` to start a new change, or `givn status` to see others."
        );
        Ok(())
    }
}

fn report_change(
    state: &ChangeState,
    domain_modeling: bool,
    json: bool,
    readme_hint: Option<String>,
    transition_hint: Option<String>,
) -> Result<()> {
    let (summary, next_command, next_skill) = describe_next_step(state);
    let skill_to_load = if state.next_required().is_some() {
        domain_skill_to_load(domain_modeling)
    } else {
        None
    };

    if json {
        let mut out = serde_json::json!({
            "status": "active-change",
            "id": state.id,
            "stage": state.stage_label(),
            "summary": summary,
            "next_command": next_command,
            "next_skill": next_skill,
            "overview": generic_overview(),
        });
        if let Some(skill) = skill_to_load {
            out["skill_to_load"] = serde_json::json!(skill);
        }
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("{}", generic_overview());
        println!();
        println!("Change: {}  [{}]", state.id, state.stage_label());
        println!("Status: {summary}");
        println!();
        if let Some(hint) = readme_hint {
            println!("{hint}");
            println!();
        }
        if let Some(hint) = transition_hint {
            println!("{hint}");
            println!();
        }
        if let Some(skill) = skill_to_load {
            println!("Skill to load now: `{skill}`");
        }
        println!("Next: run `{next_command}`");
        if let Some(skill) = next_skill {
            println!("  (load the `{skill}` skill; in OMP: `/skill:{skill}`)");
        }
        println!(
            "This step applies when continuing this change; it does not authorize unrelated work."
        );
    }
    Ok(())
}

/// The domain-modeling skill to route to, if any.
///
/// Routed during every workflow step of a change (any phase), and only when
/// the domain-modeling addon is enabled. The standalone domain documents do not
/// depend on the arc42 addon.
fn domain_skill_to_load(domain_modeling: bool) -> Option<&'static str> {
    if domain_modeling {
        Some("givn-domain-modeling")
    } else {
        None
    }
}

/// Derive (summary, shell command, optional skill name) for the immediate
/// next step of a change, given its current lifecycle state.
fn describe_next_step(state: &ChangeState) -> (String, String, Option<String>) {
    if state.all_required_done() {
        return (
            "All required artifacts are complete. Ready to archive.".to_string(),
            format!("givn archive --change {}", state.id),
            Some("givn-archive".to_string()),
        );
    }

    match state.next_required() {
        Some(next) if next.id == "tasks" => {
            let in_progress = next
                .tasks_progress
                .as_ref()
                .map(|p| p.done > 0 && !p.is_complete())
                .unwrap_or(false);
            if in_progress {
                let p = next.tasks_progress.as_ref().unwrap();
                (
                    format!(
                        "Implementation in progress ({}/{} tasks done). \
                         Check off each task in tasks.md immediately after \
                         completing it — an unchecked box means that \
                         scenario is not done.",
                        p.done, p.total
                    ),
                    format!("givn instructions tasks --change {}", state.id),
                    Some("givn-implement".to_string()),
                )
            } else {
                (
                    "Task list not written yet.".to_string(),
                    format!("givn instructions tasks --change {}", state.id),
                    Some("givn-tasks".to_string()),
                )
            }
        }
        Some(next) => (
            format!("Next required artifact: {}.", next.id),
            format!("givn instructions {} --change {}", next.id, state.id),
            Some(artifact_to_skill(&next.id)),
        ),
        None => (
            "Nothing required is pending.".to_string(),
            format!("givn status --change {}", state.id),
            None,
        ),
    }
}

/// Map a manifest artifact id to its conventional skill name.
fn artifact_to_skill(artifact_id: &str) -> String {
    match artifact_id {
        "proposal" => "givn-propose".to_string(),
        "specs" => "givn-spec".to_string(),
        other => format!("givn-{other}"),
    }
}

/// The generic overview of givn: what it is, the lifecycle, and where to
/// look for more. This text is deliberately short — the point of
/// `givn instructions` is to say what to do NEXT, not to re-explain the
/// whole system every time.
fn generic_overview() -> String {
    if knowledge_mode() {
        return "givn — from Given to done. This project uses the shared Kokomo/Givn \
 knowledge base at `knowledge/` through vaultdb and works from proposal onward: \
 the `.feature` file is the executable specification, and the owning use case \
 contract lives in `givn/specs/<usecase-id>/usecase.md` and references Kokomo \
 and shared records by stable IDs. Use the Kokomo discovery skills under \
 `kokomo/skills/` for discovery and requirements. Workflow: propose → spec → design → design-review → \
 tasks → implement → review → archive. Consult confirmed Personas as review \
 lenses, not as Gherkin actors. Run `givn status` or `givn status --change <id>` \
 for a full checklist view, or `givn instructions <artifact>` for that artifact's \
 writing instructions. Load `givn instructions knowledge` for the vault \
 conventions and vaultdb commands. For every user-facing question, follow the \
 effective dialog policy from `givn instructions dialog`; load it once per \
 context before the first question. Default path for changes: new or changed \
 behavior, UI or visual design contracts, specs, domain knowledge, or \
 multi-step work goes through Kokomo discovery when the domain model or \
 requirements are missing or change, and through a Givn change (`givn new \
 <change-id>`) before editing code, specs, or design artifacts; direct work is \
 reserved for small local corrections with no behavior, UI/design-contract, or \
 spec impact. For new or unclassified work, load the `givn-start` skill to classify the \
 work; for a change whose goal and scope are already clear, `givn new \
 <change-id>` is the direct alternative."
            .to_string();
    }
    "givn — from Given to done. This project uses givn for spec-driven \
 development: the `.feature` file is the executable specification, and its \
 owning use case supplies the domain contract. Consult `usecase.md` and any \
 linked ideation topic before changing a capability; consult confirmed \
 Personas as review lenses, not as Gherkin actors. Workflow: \
 propose → spec → design → design-review → tasks → implement → review → \
 archive. Generated guidance is skills-only; no `/givn-*` command files are \
 installed. Claude Code and OpenCode use their native skill invocation, the \
 neutral `.agents` target uses skill discovery, OMP uses `/skill:givn-<step>`, \
 and Maki uses an explicit request or an agent-selected skill. Run `givn status` \
 or `givn status --change <id>` for a full checklist view with pending tasks, \
 or `givn instructions <artifact>` for that artifact's writing instructions. \
 For every user-facing question, follow the effective dialog policy from \
 `givn instructions dialog`; load it once per context before the first \
 question (once per context rather than rereading before every question), \
 including clarification and confirmation outside a named workflow, and pass \
 the obligation explicitly when work is handed to another context. This \
 obligation applies with optional addons disabled and outside any named \
 skill. Before the first question of a policy-indexed type, read that type's companion examples \
 from `givn instructions dialog-examples`; the policy is not loaded \
 automatically. A reported next step applies when continuing that change; it \
 does not authorize unrelated work. Default path for changes: new or changed \
 behavior, UI or visual design contracts, specs, or domain knowledge goes \
 through ideation when the domain model is missing or changes, and through a \
 Givn change before editing code, specs, or design artifacts; direct work is \
 reserved for small local corrections with no behavior, UI/design-contract, or \
 spec impact. For new or unclassified work, load `givn-start` to classify the \
 work; `givn new <change-id>` remains the optional direct alternative. Direct \
 entry to ideation, proposal, and clearly authorized direct work remains \
 available."
        .to_string()
}

fn print_json(
    status: &str,
    summary: &str,
    next_command: &str,
    change_id: Option<&str>,
    next_skill: Option<&str>,
    overview: &str,
    discovery: Option<&DiscoveryState>,
) -> Result<()> {
    let out = generic_json(
        status,
        summary,
        next_command,
        change_id,
        next_skill,
        overview,
        discovery,
    );
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}

fn generic_json(
    status: &str,
    summary: &str,
    next_command: &str,
    change_id: Option<&str>,
    next_skill: Option<&str>,
    overview: &str,
    discovery: Option<&DiscoveryState>,
) -> serde_json::Value {
    let mut out = serde_json::json!({
        "status": status,
        "summary": summary,
        "next_command": next_command,
        "overview": overview,
    });
    if let Some(id) = change_id {
        out["id"] = serde_json::json!(id);
    }
    if let Some(skill) = next_skill {
        out["next_skill"] = serde_json::json!(skill);
    }
    if let Some(state) = discovery {
        out["discovery"] = serde_json::json!(state);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::manifest::Manifest;

    #[test]
    fn testrunner_instruction_resolves_with_the_offline_contract() {
        assert!(POLICY_INSTRUCTION_IDS.contains(&"testrunner"));
        let content = crate::config::cascade::resolve_instruction("testrunner")
            .expect("testrunner instruction resolves");
        for required in [
            "GIVN_FEATURES",
            "GIVN_RESULT_FILE",
            r#"{"total": 3, "passed": 3, "failed": 0, "skipped": 0}"#,
            "passed + failed + skipped == total",
            "givn test-result",
            "--cucumber-json",
            "verify.command",
            "verify.e2e_command",
            "undefined, pending, ambiguous",
            "scenario is failed",
            "GIVN_COVERAGE_NON_E2E_PATH",
            "GIVN_COVERAGE_E2E_PATH",
            "GIVN_COVERAGE_OUTPUT_PATH",
        ] {
            assert!(
                content.contains(required),
                "testrunner instruction is missing {required:?}"
            );
        }
    }

    #[test]
    fn artifact_to_skill_maps_proposal_and_specs_specially() {
        assert_eq!(artifact_to_skill("proposal"), "givn-propose");
        assert_eq!(artifact_to_skill("specs"), "givn-spec");
    }

    #[test]
    fn artifact_to_skill_defaults_to_prefixed_id() {
        assert_eq!(artifact_to_skill("design"), "givn-design");
        assert_eq!(artifact_to_skill("design-review"), "givn-design-review");
        assert_eq!(artifact_to_skill("tasks"), "givn-tasks");
        assert_eq!(artifact_to_skill("review"), "givn-review");
    }

    #[test]
    fn generic_overview_mentions_the_lifecycle_and_status_command() {
        let overview = generic_overview();
        assert!(overview.contains("propose"));
        assert!(overview.contains("archive"));
        assert!(overview.contains("givn status"));
        assert!(overview.contains("use case"));
        assert!(overview.contains("Personas"));
    }

    #[test]
    fn capability_summary_calls_a_tree_without_specs_greenfield() {
        let dir = std::env::temp_dir().join("givn_instructions_test_greenfield");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(capability_state(&dir), (0, 0));

        let summary = capability_summary(capability_state(&dir), false);
        assert!(summary.contains("ideation is the default start"));
    }

    #[test]
    fn capability_summary_names_kokomo_discovery_in_knowledge_mode() {
        let summary = capability_summary((0, 0), true);
        assert!(summary.contains("Kokomo discovery is the default start"));
        assert!(!summary.contains("ideation"));
    }

    #[test]
    fn capability_summary_counts_use_cases_and_feature_files() {
        let dir = std::env::temp_dir().join("givn_instructions_test_capability_counts");
        let _ = std::fs::remove_dir_all(&dir);
        let usecase = dir.join("givn/specs/author-change");
        std::fs::create_dir_all(usecase.join("nested")).unwrap();
        std::fs::write(usecase.join("usecase.md"), "# Author change").unwrap();
        std::fs::write(usecase.join("behaviour.feature"), "Feature: x").unwrap();
        std::fs::write(usecase.join("nested/deep.feature"), "Feature: y").unwrap();

        assert_eq!(capability_state(&dir), (1, 2));
        let summary = capability_summary((1, 2), false);
        assert!(summary.contains("1 use case(s), 2 feature file(s)"));
        assert!(!summary.contains("ideation is the default start"));
    }

    #[test]
    fn domain_skill_to_load_routes_when_the_domain_addon_enabled() {
        assert_eq!(domain_skill_to_load(true), Some("givn-domain-modeling"));
    }

    #[test]
    fn domain_skill_to_load_is_empty_without_the_domain_addon() {
        assert_eq!(domain_skill_to_load(false), None);
    }

    #[test]
    fn describe_next_step_points_to_specs_after_proposal() {
        let manifest = Manifest::load_embedded().unwrap();
        let dir = std::env::temp_dir().join("givn_instructions_test_specs_next");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("proposal.md"), "# Proposal").unwrap();

        let state = ChangeState::from_manifest(&dir, &manifest);
        let (summary, command, skill) = describe_next_step(&state);
        assert!(summary.contains("specs"));
        assert!(command.contains("givn instructions specs --change"));
        assert_eq!(skill.as_deref(), Some("givn-spec"));
    }

    #[test]
    fn describe_next_step_recommends_writing_tasks_when_not_started() {
        let manifest = Manifest::load_embedded().unwrap();
        let dir = std::env::temp_dir().join("givn_instructions_test_tasks_not_started");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("proposal.md"), "# Proposal").unwrap();
        std::fs::create_dir_all(dir.join("specs/cap")).unwrap();
        std::fs::write(
            dir.join("specs/cap/cap.feature"),
            "@givn.delta @cap\nFeature: cap\n  Scenario: s\n    Given x\n",
        )
        .unwrap();
        std::fs::write(dir.join("design.md"), "# Design").unwrap();
        std::fs::write(dir.join("design-review.md"), "DESIGN-REVIEW: PASS\n").unwrap();

        let state = ChangeState::from_manifest(&dir, &manifest);
        let (summary, command, skill) = describe_next_step(&state);
        assert!(summary.contains("not written"));
        assert!(command.contains("givn instructions tasks --change"));
        assert_eq!(skill.as_deref(), Some("givn-tasks"));
    }

    #[test]
    fn describe_next_step_recommends_implement_when_tasks_in_progress() {
        let manifest = Manifest::load_embedded().unwrap();
        let dir = std::env::temp_dir().join("givn_instructions_test_tasks_in_progress");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("proposal.md"), "# Proposal").unwrap();
        std::fs::create_dir_all(dir.join("specs/cap")).unwrap();
        std::fs::write(
            dir.join("specs/cap/cap.feature"),
            "@givn.delta @cap\nFeature: cap\n  Scenario: s\n    Given x\n",
        )
        .unwrap();
        std::fs::write(dir.join("design.md"), "# Design").unwrap();
        std::fs::write(dir.join("design-review.md"), "DESIGN-REVIEW: PASS\n").unwrap();
        std::fs::write(dir.join("tasks.md"), "- [x] done\n- [ ] pending\n").unwrap();

        let state = ChangeState::from_manifest(&dir, &manifest);
        let (summary, _command, skill) = describe_next_step(&state);
        assert!(summary.contains("in progress"));
        assert!(summary.contains("1/2"));
        assert_eq!(skill.as_deref(), Some("givn-implement"));
    }

    const ISE_DEFAULT_FALSE_CONFIG: &str = r#"
keep: ["givn/specs/**"]
e2e: ["e2e"]
source: ["src/**", "tests/**"]
guidance:
  scope: component
  access: working-tree
  outcome: adopt
  fresh_subagent: false
  default_rebuild: false
"#;

    const ISE_CANONICAL_GUIDANCE_CONFIG: &str = r#"
keep: ["givn/specs/**"]
e2e: ["e2e"]
source: ["src/**", "tests/**"]
guidance:
  scope: component
  access: working-tree
  outcome: adopt
  fresh_subagent: true
  default_rebuild: true
"#;

    fn normalized(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn served_instruction(artifact: &str, ise: bool, config: Option<&str>) -> String {
        served_instruction_with_lock(artifact, ise, config, None)
    }

    fn served_instruction_with_lock(
        artifact: &str,
        ise: bool,
        config: Option<&str>,
        lock: Option<bool>,
    ) -> String {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SERVED_INSTRUCTION_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

        let project_root = std::env::temp_dir().join(format!(
            "givn_instructions_serve_{}_{}",
            std::process::id(),
            SERVED_INSTRUCTION_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&project_root);
        std::fs::create_dir_all(&project_root).expect("create serve fixture");
        if let Some(config) = config {
            std::fs::create_dir_all(project_root.join("givn")).expect("create fixture givn dir");
            std::fs::write(project_root.join("givn/ise.yaml"), config)
                .expect("write fixture ise config");
        }
        let change_dir = project_root.join("givn/changes/served-instruction");
        std::fs::create_dir_all(&change_dir).expect("create fixture change dir");
        if let Some(lock) = lock {
            write_instruction_lock(&project_root, "served-instruction", lock);
        }
        let mut manifest = Manifest::load_embedded().unwrap();
        manifest.addons.ise = ise;
        let content = render_served_instruction(
            artifact,
            artifact,
            &project_root,
            &manifest,
            ise.then_some(change_dir.as_path()),
        )
        .unwrap_or_else(|error| panic!("{artifact} instruction serves: {error}"));
        let _ = std::fs::remove_dir_all(&project_root);
        content
    }

    fn instruction_fixture(name: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static INSTRUCTION_FIXTURE_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

        let root = std::env::temp_dir().join(format!(
            "givn_instructions_ise_{}_{}_{}",
            std::process::id(),
            name,
            INSTRUCTION_FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("givn/changes/one")).unwrap();
        std::fs::create_dir_all(root.join("givn/changes/two")).unwrap();
        root
    }

    fn manifest_with_ise(ise: bool) -> Manifest {
        let mut manifest = Manifest::load_embedded().unwrap();
        manifest.addons.ise = ise;
        manifest
    }

    fn write_instruction_lock(root: &Path, change: &str, ise: bool) {
        let dir = root.join("givn/changes").join(change);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("config-lock.yaml"),
            format!("version: 1\naddons:\n  ise: {ise}\noverrides: []\n"),
        )
        .unwrap();
    }

    #[test]
    fn instruction_ise_respects_the_project_and_the_change_lock() {
        let root = instruction_fixture("selector");
        let change = root.join("givn/changes/one");
        std::fs::write(root.join("givn/ise.yaml"), ISE_CANONICAL_GUIDANCE_CONFIG).unwrap();
        let enabled = manifest_with_ise(true);

        assert_eq!(
            instruction_ise(&root, &enabled, Some(&change)).unwrap(),
            InstructionIse {
                effective: true,
                default_rebuild: true,
            }
        );

        write_instruction_lock(&root, "one", false);
        assert_eq!(
            instruction_ise(&root, &enabled, Some(&change)).unwrap(),
            InstructionIse {
                effective: false,
                default_rebuild: false,
            }
        );

        write_instruction_lock(&root, "one", true);
        let disabled = manifest_with_ise(false);
        assert_eq!(
            instruction_ise(&root, &disabled, Some(&change)).unwrap(),
            InstructionIse {
                effective: false,
                default_rebuild: false,
            }
        );
    }

    #[test]
    fn instruction_ise_keeps_ise_effective_when_default_rebuild_is_false() {
        let root = instruction_fixture("advisory");
        std::fs::write(root.join("givn/ise.yaml"), ISE_DEFAULT_FALSE_CONFIG).unwrap();
        let ise = instruction_ise(
            &root,
            &manifest_with_ise(true),
            Some(&root.join("givn/changes/one")),
        )
        .unwrap();
        assert_eq!(
            ise,
            InstructionIse {
                effective: true,
                default_rebuild: false,
            }
        );
    }

    #[test]
    fn instruction_addon_flags_mask_ise_for_the_selected_change() {
        let manifest = manifest_with_ise(true);
        let flags = instruction_addon_flags(&manifest, false);
        assert_eq!(
            flags
                .iter()
                .find(|(name, _)| *name == "ise")
                .map(|(_, enabled)| *enabled),
            Some(false)
        );
        assert_eq!(
            flags
                .iter()
                .find(|(name, _)| *name == "arc42")
                .map(|(_, enabled)| *enabled),
            Some(crate::skills::render::manifest_addon_enabled(
                &manifest, "arc42"
            ))
        );
    }

    #[test]
    fn explicit_change_context_wins_for_a_policy_instruction() {
        let root = instruction_fixture("selection");
        std::fs::write(root.join("givn/ise.yaml"), ISE_CANONICAL_GUIDANCE_CONFIG).unwrap();
        let manifest = manifest_with_ise(true);
        write_instruction_lock(&root, "one", false);
        write_instruction_lock(&root, "two", true);

        let selected = selected_change_dir(Some("two"), &root, &manifest)
            .unwrap()
            .expect("explicit change selects a directory");
        assert_eq!(selected, root.join("givn/changes/two"));
        assert!(
            selected_change_dir(None, &root, &manifest)
                .unwrap()
                .is_none(),
            "two active changes have no single default"
        );

        let locked = normalized(
            &render_served_instruction(
                "ise",
                "ise",
                &root,
                &manifest,
                Some(&root.join("givn/changes/one")),
            )
            .unwrap(),
        );
        assert!(
            !locked.contains("## The skip source rule")
                && !locked.contains(CONFIGURED_GUIDANCE_ADVISORY)
                && !locked.contains("no planned and no actual path under `source:`"),
            "the explicitly selected locked change carried an ISE section: {locked}"
        );
        let open = normalized(
            &render_served_instruction(
                "ise",
                "ise",
                &root,
                &manifest,
                Some(&root.join("givn/changes/two")),
            )
            .unwrap(),
        );
        assert!(
            open.contains("## The skip source rule"),
            "the explicitly selected open change lost the canonical skip rule: {open}"
        );
    }

    #[test]
    fn effective_off_serves_no_ise_section() {
        let root = instruction_fixture("off");
        let content = with_configured_guidance(
            "base".to_string(),
            "design",
            InstructionIse {
                effective: false,
                default_rebuild: false,
            },
            &root,
        );
        assert_eq!(content, "base");
    }

    #[test]
    fn inactive_default_rebuild_serves_the_advisory_section() {
        let root = instruction_fixture("inactive");
        std::fs::write(root.join("givn/ise.yaml"), ISE_DEFAULT_FALSE_CONFIG).unwrap();
        let content = with_configured_guidance(
            "base".to_string(),
            "design",
            InstructionIse {
                effective: true,
                default_rebuild: false,
            },
            &root,
        );
        assert!(content.contains("## Configured Ise guidance"));
        assert!(content.contains(CONFIGURED_GUIDANCE_ADVISORY));
        assert!(!content.contains("## Enforced Rebuild decision"));
    }

    #[test]
    fn design_review_without_ise_has_no_ise_load_or_skip_rule() {
        let text = normalized(&served_instruction("design-review", false, None));
        for absent in [
            "givn instructions ise --change <CHANGE>",
            "Ise rebuild decision",
            "Skip source policy",
            "Rebuild skip confirmed",
            "Rebuild decision: rebuild",
            "If `guidance.default_rebuild` is true",
            "## Enforced Rebuild decision",
            "## Configured Ise guidance",
            "## The skip source rule",
            "no planned and no actual path under `source:`",
        ] {
            assert!(
                !text.contains(absent),
                "design-review without ise names {absent:?}: {text}"
            );
        }
        let design = normalized(&served_instruction("design", false, None));
        assert!(
            !design.contains("skip source rule")
                && !design.contains("default_rebuild")
                && !design.contains("## Enforced Rebuild decision")
                && !design.contains("no planned and no actual path under `source:`"),
            "design without ise names the skip source rule: {design}"
        );
    }

    #[test]
    fn change_locked_ise_off_serves_no_ise_section() {
        let design_review = normalized(&served_instruction_with_lock(
            "design-review",
            true,
            Some(ISE_CANONICAL_GUIDANCE_CONFIG),
            Some(false),
        ));
        for absent in [
            "givn instructions ise --change <CHANGE>",
            "Ise rebuild decision",
            "Skip source policy",
            "Rebuild skip confirmed",
            "Rebuild decision: rebuild",
            "## Enforced Rebuild decision",
            "## Configured Ise guidance",
            "## The skip source rule",
            "no planned and no actual path under `source:`",
        ] {
            assert!(
                !design_review.contains(absent),
                "the change-locked ise off design-review names {absent:?}: {design_review}"
            );
        }

        let ise = normalized(&served_instruction_with_lock(
            "ise",
            true,
            Some(ISE_CANONICAL_GUIDANCE_CONFIG),
            Some(false),
        ));
        assert!(
            !ise.contains("## The skip source rule")
                && !ise.contains(CONFIGURED_GUIDANCE_ADVISORY)
                && !ise.contains("no planned and no actual path under `source:`"),
            "the change-locked ise off ise instruction carries the canonical rule: {ise}"
        );
    }

    #[test]
    fn design_review_with_default_rebuild_false_keeps_the_load_without_the_active_section() {
        let design_review = normalized(&served_instruction(
            "design-review",
            true,
            Some(ISE_DEFAULT_FALSE_CONFIG),
        ));
        let load = design_review
            .find("givn instructions ise --change <CHANGE>")
            .unwrap_or_else(|| {
                panic!(
                    "default_rebuild false design-review misses the load request: {design_review}"
                )
            });
        let check = design_review
            .find("verify that a rebuilding change records exactly one")
            .unwrap_or_else(|| {
                panic!("default_rebuild false design-review misses the ISE check: {design_review}")
            });
        assert!(
            load < check,
            "default_rebuild false design-review runs the load request after the check: {design_review}"
        );
        for required in [
            "verify that a rebuilding change records exactly one `Ise rebuild decision`",
            "An unresolved or unrecorded decision is a finding",
            "A rebuilding change with a missing axis line is a finding",
            "records a rebuild axis without rebuilding is a finding",
            "a rebuilding change without a `Rebuild execution` value is a finding",
            "edits the configured fresh-context default to record a one-off rebuild request is a finding",
        ] {
            assert!(
                design_review.contains(required),
                "default_rebuild false design-review drops the advisory check {required:?}: {design_review}"
            );
        }
        for absent in [
            "If `guidance.default_rebuild` is true",
            "Skip source policy",
            "no planned and no actual path under `source:`",
            "## The skip source rule",
            "Only a traceable no-hit finding permits",
            "## Enforced Rebuild decision",
            "## Configured Ise guidance",
            "A new change records a `Rebuild decision` value",
            "no gate reads it",
            "no gate reads them",
        ] {
            assert!(
                !design_review.contains(absent),
                "default_rebuild false design-review carries the active text {absent:?}: {design_review}"
            );
        }

        let ise = normalized(&served_instruction(
            "ise",
            true,
            Some(ISE_DEFAULT_FALSE_CONFIG),
        ));
        for absent in [
            "## The skip source rule",
            "no planned and no actual path under `source:`",
            "## Enforced Rebuild decision",
            "Rebuild decision: rebuild",
            "Rebuild skip confirmed",
        ] {
            assert!(
                !ise.contains(absent),
                "default_rebuild false ise guidance carries the active text {absent:?}: {ise}"
            );
        }
        assert!(
            ise.contains("no gate reads them."),
            "default_rebuild false ise guidance loses the advisory-only clause: {ise}"
        );

        let design = normalized(&served_instruction(
            "design",
            true,
            Some(ISE_DEFAULT_FALSE_CONFIG),
        ));
        assert!(
            design.contains("It sits beside the three axis lines inside the same entry; it is not a rebuild axis and no gate reads it."),
            "default_rebuild false design guidance loses the baseline placement claim: {design}"
        );
        for absent in [
            "skip source rule",
            "While `default_rebuild` is true",
            "no planned and no actual path under `source:`",
            "## Enforced Rebuild decision",
            "`Rebuild execution:` is part of the enforced `Rebuild decision` data",
        ] {
            assert!(
                !design.contains(absent),
                "default_rebuild false design guidance carries the active text {absent:?}: {design}"
            );
        }
    }

    #[test]
    fn source_maintenance_guidance_is_visible_without_default_rebuild() {
        let ise = normalized(&served_instruction(
            "ise",
            true,
            Some(ISE_DEFAULT_FALSE_CONFIG),
        ));
        let design = normalized(&served_instruction(
            "design",
            true,
            Some(ISE_DEFAULT_FALSE_CONFIG),
        ));
        let design_review = normalized(&served_instruction(
            "design-review",
            true,
            Some(ISE_DEFAULT_FALSE_CONFIG),
        ));

        assert!(
            ise.contains("## Maintaining the replaceable source"),
            "ise lost the source-maintenance section: {ise}"
        );
        for (name, text) in [
            ("ise", &ise),
            ("design", &design),
            ("design-review", &design_review),
        ] {
            assert!(
                text.contains("empty or stale `source:` is not a `skip` reason"),
                "{name} lost the empty-source correction hint: {text}"
            );
            assert!(
                text.contains("not a per-change `skip` switch"),
                "{name} lost the project-setting correction hint: {text}"
            );
        }
        for required in [
            "When a change adds, moves, or reveals a path inside a replaceable boundary",
            "update `source:` in `givn/ise.yaml` in the same change",
            "Reporting the gap without the entry is not maintenance",
            "Givn never infers a `source:` entry",
            "A destructive root that the project and the change do not clearly evidence needs human confirmation",
            "keep the existing `keep:` and `e2e:` entries",
        ] {
            assert!(
                ise.contains(required),
                "ise lost the source-maintenance correction hint {required:?}: {ise}"
            );
        }
        for required in [
            "Keep `source:` current while designing",
            "Givn never infers a `source:` entry",
            "A destructive root that the project and the change do not clearly evidence needs human confirmation",
        ] {
            assert!(
                design.contains(required),
                "design lost the source-maintenance correction hint {required:?}: {design}"
            );
        }
        for required in [
            "**Source boundary**",
            "a missing entry with a clear boundary is a finding",
            "Givn never infers one",
            "added without human confirmation, is a finding",
            "editing it to avoid a decision is a finding",
        ] {
            assert!(
                design_review.contains(required),
                "design-review lost the source-maintenance correction hint {required:?}: {design_review}"
            );
        }
    }

    #[test]
    fn design_review_with_default_rebuild_true_serves_the_canonical_skip_rule() {
        let text = normalized(&served_instruction(
            "design-review",
            true,
            Some(ISE_CANONICAL_GUIDANCE_CONFIG),
        ));
        for required in [
            "givn instructions ise --change <CHANGE>",
            "Skip source policy",
            "no planned and no actual path under `source:`",
            "planned paths in `proposal.md` and `design.md`",
            "committed, pending, and untracked changes",
            "added, edited, and deleted paths",
            "both the old and the new path of a rename",
            "the existing `source:` matching in `givn/ise.yaml` covers it",
            "the file extension, and the way the path is presented do not decide",
            "An empty diff before implementation is no evidence",
            "a previous rebuild, green tests, or a rationale is not an exception",
            "A concrete hit names the hit and forbids the skip",
            "Unclear or contradictory evidence names the missing evidence and forbids the skip",
            "Only a traceable no-hit finding permits the reviewed skip confirmation",
            "in `design-review.md` as prose on a line separate from the exact `Rebuild skip confirmed: <reason>` marker line",
            "under the enforced `Rebuild decision` record as prose separate from the `Rebuild skip reason:` line",
            "Do not write `DESIGN-REVIEW: PASS` while this rule is open",
            "verify that a rebuilding change records exactly one `Ise rebuild decision`",
            "An unresolved or unrecorded decision is a finding",
            "a rebuilding change without a `Rebuild execution` value is a finding",
            "## Enforced Rebuild decision",
            "Rebuild scope: `component`",
            "Rebuild access: `working-tree`",
            "Rebuild outcome: `adopt`",
            "Fresh subagent default: `true`",
            "Default rebuild: `true`",
        ] {
            assert!(
                text.contains(required),
                "canonical design-review guidance misses {required:?}: {text}"
            );
        }
        for absent in [
            "If `guidance.default_rebuild` is true",
            "no gate reads it",
            "no gate reads them",
            "do not enforce it",
        ] {
            assert!(
                !text.contains(absent),
                "canonical design-review guidance keeps the inactive text {absent:?}: {text}"
            );
        }

        let design = normalized(&served_instruction(
            "design",
            true,
            Some(ISE_CANONICAL_GUIDANCE_CONFIG),
        ));
        for required in [
            "### Enforced rebuild decision",
            "no planned and no actual path under `source:`",
            "planned paths in `proposal.md` and `design.md`",
            "committed, pending, and untracked changes",
            "added, edited, and deleted paths",
            "both the old and the new path of a rename",
            "the existing `source:` matching in `givn/ise.yaml` covers it",
            "the file extension, and the way the path is presented do not decide",
            "An empty diff before implementation is no evidence",
            "a previous rebuild, green tests, or a rationale is not an exception",
            "A concrete hit names the hit and forbids the skip",
            "Unclear or contradictory evidence names the missing evidence and forbids the skip",
            "under the enforced `Rebuild decision` record as prose separate from the `Rebuild skip reason:` line",
            "`Rebuild execution:` is part of the enforced `Rebuild decision` data recorded in `## Decisions`",
        ] {
            assert!(
                design.contains(required),
                "canonical design guidance misses the author true branch {required:?}: {design}"
            );
        }
        for absent in [
            "It sits beside the three axis lines inside the same entry",
            "no gate reads it",
            "While `default_rebuild` is true",
        ] {
            assert!(
                !design.contains(absent),
                "canonical design guidance keeps the inactive text {absent:?}: {design}"
            );
        }
    }

    #[test]
    fn canonical_guidance_serves_the_same_skip_rule_to_design_review_and_ise() {
        let design_review = normalized(&served_instruction(
            "design-review",
            true,
            Some(ISE_CANONICAL_GUIDANCE_CONFIG),
        ));
        let ise = normalized(&served_instruction(
            "ise",
            true,
            Some(ISE_CANONICAL_GUIDANCE_CONFIG),
        ));
        assert!(
            ise.contains("## The skip source rule"),
            "ise guidance misses the canonical skip section: {ise}"
        );
        for required in [
            "no planned and no actual path under `source:`",
            "planned paths in `proposal.md` and `design.md`",
            "committed, pending, and untracked changes",
            "added, edited, and deleted paths",
            "both the old and the new path of a rename",
            "the existing `source:` matching in `givn/ise.yaml` covers it",
            "the file extension, and the way the path is presented do not decide",
            "An empty diff before implementation is no evidence",
            "a previous rebuild, green tests, or a rationale is not an exception",
            "A concrete hit names the hit and forbids the skip",
            "Unclear or contradictory evidence names the missing evidence and forbids the skip",
            "Only a traceable no-hit finding permits the reviewed skip confirmation",
            "under the enforced `Rebuild decision` record as prose separate from the `Rebuild skip reason:` line",
        ] {
            assert!(
                design_review.contains(required),
                "design-review guidance misses {required:?}: {design_review}"
            );
            assert!(
                ise.contains(required),
                "ise guidance misses {required:?}: {ise}"
            );
        }
        assert!(
            design_review.contains(
                "in `design-review.md` as prose on a line separate from the exact `Rebuild skip confirmed: <reason>` marker line"
            ),
            "design-review guidance does not separate its evidence from the marker: {design_review}"
        );
        assert!(
            ise.contains(
                "in `design-review.md` as prose on a line separate from the exact `Rebuild skip confirmed: <reason>` marker line"
            ),
            "ise guidance does not separate its evidence from the marker: {ise}"
        );
        for text in [&design_review, &ise] {
            assert!(
                !text.contains("If `guidance.default_rebuild` is true")
                    && !text.contains("While `default_rebuild` is true"),
                "the canonical skip rule is conditional prose instead of a branch: {text}"
            );
        }
    }

    #[test]
    fn describe_next_step_recommends_archive_when_all_required_done() {
        let manifest = Manifest::load_embedded().unwrap();
        let dir = std::env::temp_dir().join("givn_instructions_test_all_done");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("proposal.md"), "# Proposal").unwrap();
        std::fs::create_dir_all(dir.join("specs/cap")).unwrap();
        std::fs::write(
            dir.join("specs/cap/cap.feature"),
            "@givn.delta @cap\nFeature: cap\n  Scenario: s\n    Given x\n",
        )
        .unwrap();
        std::fs::write(dir.join("design.md"), "# Design").unwrap();
        std::fs::write(dir.join("design-review.md"), "DESIGN-REVIEW: PASS\n").unwrap();
        std::fs::write(dir.join("tasks.md"), "- [x] done\n").unwrap();
        std::fs::write(dir.join("review.md"), "REVIEW: PASS\n").unwrap();

        let state = ChangeState::from_manifest(&dir, &manifest);
        let (summary, command, skill) = describe_next_step(&state);
        assert!(summary.contains("Ready to archive"));
        assert!(command.contains("givn archive --change"));
        assert_eq!(skill.as_deref(), Some("givn-archive"));
    }

    // --- knowledge-mode discovery guidance ---------------------------------

    use crate::cli::knowledge_flow::{DiscoveryStep, DraftRecord};

    fn discovery_step(number: u8, skill: &str, status: StepStatus) -> DiscoveryStep {
        DiscoveryStep {
            number,
            skill: skill.to_string(),
            status,
            draft_records: Vec::new(),
            open_feedback: Vec::new(),
            reason: None,
        }
    }

    fn discovery_steps(statuses: [StepStatus; 6]) -> Vec<DiscoveryStep> {
        [
            (3, "process-modelling"),
            (4, "ubiquitous-language"),
            (5, "context-mapping"),
            (6, "feature-map"),
            (7, "feature-map"),
            (8, "feature-story"),
        ]
        .into_iter()
        .zip(statuses)
        .map(|((number, skill), status)| discovery_step(number, skill, status))
        .collect()
    }

    fn draft_record(id: &str, record_type: &str, skill: &str) -> DraftRecord {
        DraftRecord {
            id: id.to_string(),
            record_type: record_type.to_string(),
            skill: skill.to_string(),
        }
    }

    fn discovery_state(
        steps: Vec<DiscoveryStep>,
        next_step: Option<&str>,
        next_story: Option<&str>,
        ready_stories: &[&str],
        open_feedback: &[&str],
        draft_records: Vec<DraftRecord>,
    ) -> DiscoveryState {
        DiscoveryState {
            steps,
            next_step: next_step.map(str::to_string),
            next_story: next_story.map(str::to_string),
            ready_stories: ready_stories.iter().map(|id| id.to_string()).collect(),
            open_questions: Vec::new(),
            open_feedback: open_feedback.iter().map(|id| id.to_string()).collect(),
            draft_records,
        }
    }

    #[test]
    fn knowledge_discovery_is_absent_when_knowledge_addon_disabled() {
        let directory = tempfile::tempdir().unwrap();
        assert!(knowledge_discovery(directory.path(), false).is_none());

        let discovery = knowledge_discovery(directory.path(), true).expect("knowledge discovery");
        assert_eq!(discovery.next_step.as_deref(), Some("process-modelling"));
        assert!(
            discovery
                .steps
                .iter()
                .all(|step| step.status == StepStatus::Pending)
        );
    }

    #[test]
    fn discovery_guidance_routes_to_earliest_incomplete_step() {
        let mut steps = discovery_steps([
            StepStatus::Done,
            StepStatus::InProgress,
            StepStatus::Done,
            StepStatus::Done,
            StepStatus::Done,
            StepStatus::Done,
        ]);
        steps[1].reason = Some("draft: TERM-002".to_string());
        let state = discovery_state(
            steps,
            Some("ubiquitous-language"),
            Some("ST-001"),
            &[],
            &["FB-001"],
            vec![draft_record("TERM-002", "Term", "ubiquitous-language")],
        );

        let guidance = discovery_guidance(&state);
        assert_eq!(
            guidance.next_skill.as_deref(),
            Some("ubiquitous-language"),
            "the earliest incomplete step skill must be surfaced"
        );
        assert_eq!(guidance.next_command, "givn knowledge status");
        for text in [&guidance.summary, &guidance.next_line] {
            assert!(text.contains("ubiquitous-language"), "{text}");
            assert!(text.contains("TERM-002"), "{text}");
            assert!(!text.contains("ideation"), "{text}");
        }
        assert!(state.render_text().contains("TERM-002 (Term, draft)"));
    }

    #[test]
    fn discovery_guidance_adds_next_story_for_feature_story() {
        let mut steps = discovery_steps([
            StepStatus::Done,
            StepStatus::Done,
            StepStatus::Done,
            StepStatus::Done,
            StepStatus::Done,
            StepStatus::Pending,
        ]);
        steps[5].reason = Some("missing: AcceptanceCriterion".to_string());
        let state = discovery_state(
            steps,
            Some("feature-story"),
            Some("ST-007"),
            &[],
            &[],
            vec![],
        );

        let guidance = discovery_guidance(&state);
        assert_eq!(guidance.next_skill.as_deref(), Some("feature-story"));
        for text in [&guidance.summary, &guidance.next_line] {
            assert!(text.contains("feature-story"), "{text}");
            assert!(text.contains("missing: AcceptanceCriterion"), "{text}");
            assert!(text.contains("ST-007"), "{text}");
        }
    }

    #[test]
    fn discovery_guidance_recommends_new_for_ready_stories() {
        let steps = discovery_steps([StepStatus::Done; 6]);
        let state = discovery_state(
            steps,
            None,
            Some("ST-001"),
            &["ST-001", "ST-002"],
            &[],
            vec![],
        );

        let guidance = discovery_guidance(&state);
        assert_eq!(guidance.next_command, "givn new <change-id>");
        assert_eq!(guidance.next_skill.as_deref(), Some("givn-propose"));
        for text in [&guidance.summary, &guidance.next_line] {
            assert!(text.contains("ST-001"), "{text}");
            assert!(text.contains("ST-002"), "{text}");
            assert!(text.contains("givn new <change-id>"), "{text}");
        }
    }

    #[test]
    fn discovery_guidance_idle_recommends_givn_start() {
        let steps = discovery_steps([StepStatus::Done; 6]);
        let state = discovery_state(steps, None, None, &[], &[], vec![]);

        let guidance = discovery_guidance(&state);
        assert_eq!(guidance.next_skill.as_deref(), Some("givn-start"));
        assert_eq!(guidance.next_command, "givn new <change-id>");
        assert!(guidance.next_line.contains("givn-start"));
        assert!(
            guidance
                .next_line
                .contains("new feature requests or technical changes")
        );
        for text in [&guidance.summary, &guidance.next_line] {
            assert!(!text.contains("ideation"), "{text}");
        }
    }

    #[test]
    fn generic_json_includes_discovery_only_in_knowledge_mode() {
        let steps = discovery_steps([StepStatus::Done; 6]);
        let state = discovery_state(steps, None, None, &["ST-001"], &["FB-001"], vec![]);

        let knowledge = generic_json(
            "no-active-changes",
            "summary",
            "givn new <change-id>",
            None,
            Some("givn-propose"),
            "overview",
            Some(&state),
        );
        assert!(knowledge.get("discovery").is_some());
        assert_eq!(knowledge["discovery"]["next_step"], serde_json::Value::Null);
        assert_eq!(knowledge["discovery"]["ready_stories"][0], "ST-001");

        let ideation = generic_json(
            "no-active-changes",
            "summary",
            "givn new <change-id>",
            None,
            Some("givn-start"),
            "overview",
            None,
        );
        assert!(
            ideation.get("discovery").is_none(),
            "ideation mode must not carry a discovery field: {ideation}"
        );
    }
}
