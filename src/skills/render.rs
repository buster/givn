//! Template rendering for generated skills and commands.
//!
//! Two layers:
//! 1. Conditional blocks — `{{#if addons.<name>}}` … `{{else}}` … `{{/if}}`
//!    resolved against the project's enabled addon set. Served instructions
//!    additionally resolve the instruction-only
//!    `{{#if ise.default_rebuild}}` condition against the effective rebuild
//!    opt-in and the instruction/template-only
//!    `{{#if user_interfaces.declared}}` condition against the effective user
//!    interface declaration. Artifact templates resolve
//!    `user_interfaces.declared` but not `ise.default_rebuild`. Fail-closed: an
//!    unknown condition name, an unavailable condition, or an unbalanced
//!    conditional is an error that aborts the request.
//! 2. Variable substitution — the four `{{CHANGE_ID}}`, `{{VERIFY_COMMAND}}`,
//!    `{{FEATURES_PATH}}`, `{{GIVN_VERSION}}` slots.
//!
//! Directives are recognized on their own line; the directive lines themselves
//! are removed from the output, so surrounding Markdown/fenced content stays
//! intact.

use anyhow::{Result, bail};

/// Known addon ids accepted in `{{#if addons.<name>}}` conditions.
pub const KNOWN_ADDON_KEYS: &[&str] = &[
    "arc42",
    "domain_modeling",
    "communication_policy",
    "readme",
    "outline",
    "coverage",
    "ise",
];

/// Whether a named addon is enabled on the effective manifest.
pub fn manifest_addon_enabled(manifest: &crate::config::manifest::Manifest, name: &str) -> bool {
    match name {
        "arc42" => manifest.addons.arc42,
        "domain_modeling" => manifest.addons.domain_modeling,
        "communication_policy" => manifest.addons.communication_policy,
        "readme" => manifest.addons.readme,
        "outline" => manifest.addons.outline,
        "coverage" => manifest.addons.coverage,
        "ise" => manifest.addons.ise,
        _ => false,
    }
}

const OPEN_CONDITION: &str = "{{#if ";
const CLOSE_CONDITION: &str = "{{/if}}";
const ELSE_CONDITION: &str = "{{else}}";
const CLOSE_BRACES: &str = "}}";

/// The instruction-only condition for the effective rebuild opt-in.
const ISE_DEFAULT_REBUILD_CONDITION: &str = "ise.default_rebuild";

/// The instruction/template-only condition for a declared user interface.
const USER_INTERFACES_DECLARED_CONDITION: &str = "user_interfaces.declared";

/// Instruction-only conditions resolved for one served request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InstructionConditions {
    /// The effective rebuild-decision opt-in is active for the selected change.
    pub ise_default_rebuild: bool,
    /// The effective user interface declaration exists for the selected project/change.
    pub user_interfaces_declared: bool,
}

#[derive(Debug, Clone, Copy, Default)]
struct ConditionContext {
    ise_default_rebuild: Option<bool>,
    user_interfaces_declared: Option<bool>,
}

/// Context variables injected into skill templates.
pub struct SkillContext<'a> {
    pub change_id: &'a str,
    pub verify_command: &'a str,
    pub features_path: &'a str,
    pub givn_version: &'a str,
}

/// Render a SKILL.md.tmpl / command template by resolving conditional blocks
/// against `addons` and then substituting the context variables.
pub fn render_template(
    template: &str,
    ctx: &SkillContext<'_>,
    addons: &[(&str, bool)],
) -> Result<String> {
    let resolved = render_conditionals(template, addons)?;
    Ok(substitute_vars(&resolved, ctx))
}

/// Resolve `{{#if addons.<name>}}` … `{{else}}` … `{{/if}}` blocks against
/// `addons` and return the selected branches. Fail-closed: an unknown addon
/// name or an unbalanced conditional is an error. This is the skill-template
/// and addon-only entry point; `render_instruction_conditionals` adds the
/// served-instruction condition.
pub fn render_conditionals(template: &str, addons: &[(&str, bool)]) -> Result<String> {
    render_conditionals_with(template, addons, ConditionContext::default())
}

/// Resolve an instruction template, including the instruction-only
/// `{{#if ise.default_rebuild}}` and `{{#if user_interfaces.declared}}`
/// conditions. Skill templates reject both because they carry no project or
/// change context.
pub fn render_instruction_conditionals(
    template: &str,
    addons: &[(&str, bool)],
    conditions: InstructionConditions,
) -> Result<String> {
    render_conditionals_with(
        template,
        addons,
        ConditionContext {
            ise_default_rebuild: Some(conditions.ise_default_rebuild),
            user_interfaces_declared: Some(conditions.user_interfaces_declared),
        },
    )
}

/// Resolve an artifact template, including `{{#if user_interfaces.declared}}`.
/// Artifact templates carry no change context, so `ise.default_rebuild` stays
/// unavailable.
pub fn render_template_conditionals(
    template: &str,
    addons: &[(&str, bool)],
    user_interfaces_declared: bool,
) -> Result<String> {
    render_conditionals_with(
        template,
        addons,
        ConditionContext {
            ise_default_rebuild: None,
            user_interfaces_declared: Some(user_interfaces_declared),
        },
    )
}

fn render_conditionals_with(
    template: &str,
    addons: &[(&str, bool)],
    conditions: ConditionContext,
) -> Result<String> {
    let lines: Vec<&str> = template.lines().collect();
    render_lines(&lines, addons, conditions)
}

/// Replace the four template variables. Plain string substitution, same as the
/// original renderer.
fn substitute_vars(template: &str, ctx: &SkillContext<'_>) -> String {
    template
        .replace("{{CHANGE_ID}}", ctx.change_id)
        .replace("{{VERIFY_COMMAND}}", ctx.verify_command)
        .replace("{{FEATURES_PATH}}", ctx.features_path)
        .replace("{{GIVN_VERSION}}", ctx.givn_version)
}

/// Get the embedded skill template for a skill name.
/// Falls back to project override at `givn/skills/<name>/SKILL.md.tmpl`.
pub fn resolve_skill_template(skill_name: &str) -> Result<String> {
    crate::config::cascade::resolve_asset(
        &format!("skills/{skill_name}/SKILL.md.tmpl"),
        &format!("givn/skills/{skill_name}/SKILL.md.tmpl"),
    )
}

/// List all default skill names (from the embedded assets).
pub fn default_skill_names() -> Vec<&'static str> {
    vec![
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
        "givn-challenge",
    ]
}

/// Recursively render a slice of template lines, resolving conditional blocks.
fn render_lines(
    lines: &[&str],
    addons: &[(&str, bool)],
    conditions: ConditionContext,
) -> Result<String> {
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if is_open_condition(trimmed) {
            let key = parse_open_condition(trimmed)
                .ok_or_else(|| anyhow::anyhow!("malformed conditional directive '{trimmed}'"))?;
            let enabled = condition_enabled(key, addons, conditions)?;
            let (close_idx, else_idx) = find_block_end(lines, i)?;
            let (branch_start, branch_end) = if enabled {
                (i + 1, else_idx.unwrap_or(close_idx))
            } else {
                let start = else_idx.map_or(close_idx, |e| e + 1);
                (start, close_idx)
            };
            let inner = render_lines(&lines[branch_start..branch_end], addons, conditions)?;
            out.push_str(&inner);
            i = close_idx + 1;
        } else if is_else_condition(trimmed) || is_close_condition(trimmed) {
            bail!("stray '{}' outside a conditional block", trimmed);
        } else {
            out.push_str(line);
            out.push('\n');
            i += 1;
        }
    }
    Ok(out)
}

fn condition_enabled(
    key: &str,
    addons: &[(&str, bool)],
    conditions: ConditionContext,
) -> Result<bool> {
    if let Some(name) = key.strip_prefix("addons.") {
        if !KNOWN_ADDON_KEYS.contains(&name) {
            bail!("unknown addon '{name}' in conditional directive {{#if addons.{name}}}");
        }
        return Ok(addon_enabled(addons, name));
    }
    if key == ISE_DEFAULT_REBUILD_CONDITION {
        return conditions.ise_default_rebuild.ok_or_else(|| {
            anyhow::anyhow!(
                "conditional directive {{#if {ISE_DEFAULT_REBUILD_CONDITION}}} is only available to served instructions"
            )
        });
    }
    if key == USER_INTERFACES_DECLARED_CONDITION {
        return conditions.user_interfaces_declared.ok_or_else(|| {
            anyhow::anyhow!(
                "conditional directive {{#if {USER_INTERFACES_DECLARED_CONDITION}}} is only available to served instructions and artifact templates"
            )
        });
    }
    bail!("unknown condition '{key}' in conditional directive {{#if {key}}}");
}

fn addon_enabled(addons: &[(&str, bool)], key: &str) -> bool {
    addons
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, enabled)| *enabled)
        .unwrap_or(false)
}

fn is_open_condition(trimmed: &str) -> bool {
    trimmed.starts_with(OPEN_CONDITION)
}

fn is_close_condition(trimmed: &str) -> bool {
    trimmed == CLOSE_CONDITION
}

fn is_else_condition(trimmed: &str) -> bool {
    trimmed == ELSE_CONDITION
}

/// Parse `{{#if <condition>}}` (trimmed) into the condition key.
fn parse_open_condition(trimmed: &str) -> Option<&str> {
    let inner = trimmed.strip_prefix(OPEN_CONDITION)?;
    let inner = inner.strip_suffix(CLOSE_BRACES)?;
    let key = inner.trim();
    (!key.is_empty()).then_some(key)
}

/// Find the matching `{{/if}}` for the `{{#if …}}` at `open_idx`, tracking
/// nesting depth, and locate the `{{else}}` at depth 1 if present.
/// Returns `(close_idx, else_idx)`.
fn find_block_end(lines: &[&str], open_idx: usize) -> Result<(usize, Option<usize>)> {
    let mut depth = 1usize;
    let mut else_idx: Option<usize> = None;
    for (offset, raw) in lines.iter().enumerate().skip(open_idx + 1) {
        let trimmed = raw.trim();
        if is_open_condition(trimmed) {
            depth += 1;
        } else if is_close_condition(trimmed) {
            depth -= 1;
            if depth == 0 {
                return Ok((offset, else_idx));
            }
        } else if depth == 1 && is_else_condition(trimmed) && else_idx.is_none() {
            else_idx = Some(offset);
        }
    }
    bail!("unterminated conditional block (no matching {{/if}}) in template");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SkillContext<'static> {
        SkillContext {
            change_id: "demo",
            verify_command: "cargo test",
            features_path: "givn/specs",
            givn_version: "0.0.0",
        }
    }

    fn render(template: &str, addons: &[(&str, bool)]) -> Result<String> {
        render_template(template, &ctx(), addons)
    }

    fn conditions(
        ise_default_rebuild: bool,
        user_interfaces_declared: bool,
    ) -> InstructionConditions {
        InstructionConditions {
            ise_default_rebuild,
            user_interfaces_declared,
        }
    }

    #[test]
    fn keeps_block_when_addon_enabled() {
        let out = render(
            "a\n{{#if addons.arc42}}\non\n{{/if}}\nz\n",
            &[("arc42", true)],
        )
        .unwrap();
        assert_eq!(out, "a\non\nz\n");
    }

    #[test]
    fn drops_block_when_addon_disabled() {
        let out = render(
            "a\n{{#if addons.arc42}}\noff\n{{/if}}\nz\n",
            &[("arc42", false)],
        )
        .unwrap();
        assert_eq!(out, "a\nz\n");
    }

    #[test]
    fn else_branch_switches_on_disabled() {
        let out = render(
            "{{#if addons.domain_modeling}}\nyes\n{{else}}\nno\n{{/if}}\n",
            &[("domain_modeling", false)],
        )
        .unwrap();
        assert_eq!(out, "no\n");
    }

    #[test]
    fn else_branch_kept_when_enabled() {
        let out = render(
            "{{#if addons.domain_modeling}}\nyes\n{{else}}\nno\n{{/if}}\n",
            &[("domain_modeling", true)],
        )
        .unwrap();
        assert_eq!(out, "yes\n");
    }

    #[test]
    fn nested_blocks_require_both() {
        let template =
            "{{#if addons.arc42}}\n{{#if addons.domain_modeling}}\nboth\n{{/if}}\n{{/if}}\n";
        assert_eq!(
            render(template, &[("arc42", true), ("domain_modeling", true)]).unwrap(),
            "both\n"
        );
        // arc42 on, domain_modeling off → whole block dropped
        let out = render(template, &[("arc42", true), ("domain_modeling", false)]).unwrap();
        assert!(!out.contains("both"), "block should be dropped: {out:?}");
        // arc42 off → whole block dropped
        let out = render(template, &[("arc42", false), ("domain_modeling", true)]).unwrap();
        assert!(!out.contains("both"), "block should be dropped: {out:?}");
    }

    #[test]
    fn instruction_condition_selects_the_default_rebuild_branch() {
        let template = "{{#if ise.default_rebuild}}
direct
{{else}}
loader
{{/if}}
";
        assert_eq!(
            render_instruction_conditionals(template, &[], conditions(true, false)).unwrap(),
            "direct\n"
        );
        assert_eq!(
            render_instruction_conditionals(template, &[], conditions(false, false)).unwrap(),
            "loader\n"
        );
    }

    #[test]
    fn nested_ise_blocks_require_both_conditions() {
        let template = "{{#if addons.ise}}\n{{#if ise.default_rebuild}}\ndirect\n{{else}}\nloader\n{{/if}}\n{{/if}}\n";
        assert_eq!(
            render_instruction_conditionals(template, &[("ise", true)], conditions(true, false))
                .unwrap(),
            "direct\n"
        );
        assert_eq!(
            render_instruction_conditionals(template, &[("ise", true)], conditions(false, false))
                .unwrap(),
            "loader\n"
        );
        assert_eq!(
            render_instruction_conditionals(template, &[("ise", false)], conditions(true, false))
                .unwrap(),
            ""
        );
        assert_eq!(
            render_instruction_conditionals(template, &[("ise", false)], conditions(false, false))
                .unwrap(),
            ""
        );
    }

    #[test]
    fn declared_user_interfaces_condition_selects_the_branch() {
        let template = "{{#if user_interfaces.declared}}
declared
{{else}}
legacy
{{/if}}
";
        assert_eq!(
            render_instruction_conditionals(template, &[], conditions(false, true)).unwrap(),
            "declared\n"
        );
        assert_eq!(
            render_instruction_conditionals(template, &[], conditions(false, false)).unwrap(),
            "legacy\n"
        );
        assert_eq!(
            render_template_conditionals(template, &[], true).unwrap(),
            "declared\n"
        );
        assert_eq!(
            render_template_conditionals(template, &[], false).unwrap(),
            "legacy\n"
        );
    }

    #[test]
    fn nested_declared_and_ise_blocks_require_both_conditions() {
        let template =
            "{{#if user_interfaces.declared}}\n{{#if addons.ise}}\ndirect\n{{/if}}\n{{/if}}\n";
        assert_eq!(
            render_instruction_conditionals(template, &[("ise", true)], conditions(false, true))
                .unwrap(),
            "direct\n"
        );
        assert_eq!(
            render_instruction_conditionals(template, &[("ise", false)], conditions(false, true))
                .unwrap(),
            ""
        );
        assert_eq!(
            render_instruction_conditionals(template, &[("ise", true)], conditions(false, false))
                .unwrap(),
            ""
        );
    }

    #[test]
    fn instruction_condition_is_unavailable_to_skill_templates() {
        let err = render("{{#if ise.default_rebuild}}\nx\n{{/if}}\n", &[]);
        let message = err.unwrap_err().to_string();
        assert!(
            message.contains("only available to served instructions"),
            "{message}"
        );
    }

    #[test]
    fn declared_condition_is_unavailable_to_skill_templates() {
        let err = render("{{#if user_interfaces.declared}}\nx\n{{/if}}\n", &[]);
        let message = err.unwrap_err().to_string();
        assert!(
            message.contains("only available to served instructions and artifact templates"),
            "{message}"
        );
    }

    #[test]
    fn default_rebuild_condition_is_unavailable_to_artifact_templates() {
        let err =
            render_template_conditionals("{{#if ise.default_rebuild}}\nx\n{{/if}}\n", &[], true);
        let message = err.unwrap_err().to_string();
        assert!(
            message.contains("only available to served instructions"),
            "{message}"
        );
    }

    #[test]
    fn unknown_non_addon_condition_is_error() {
        let err = render("{{#if ise.default_rebuilds}}\nx\n{{/if}}\n", &[]);
        let message = err.unwrap_err().to_string();
        assert!(message.contains("unknown condition"), "{message}");
    }

    #[test]
    fn instruction_path_still_rejects_an_unknown_addon() {
        let err = render_instruction_conditionals(
            "{{#if addons.nope}}\nx\n{{/if}}\n",
            &[],
            conditions(false, false),
        );
        let message = err.unwrap_err().to_string();
        assert!(message.contains("unknown addon"), "{message}");
    }

    #[test]
    fn unknown_addon_is_error() {
        let err = render("{{#if addons.nope}}x{{/if}}\n", &[]);
        assert!(err.is_err());
        let msg = format!("{err:?}");
        assert!(msg.contains("unknown addon"), "{msg}");
    }

    #[test]
    fn unterminated_if_is_error() {
        let err = render("{{#if addons.arc42}}\nx\n", &[("arc42", true)]);
        assert!(err.is_err());
        assert!(err.unwrap_err().to_string().contains("unterminated"));
    }

    #[test]
    fn stray_closing_is_error() {
        let err = render("x\n{{/if}}\n", &[]);
        assert!(err.is_err());
        assert!(err.unwrap_err().to_string().contains("stray"));
    }

    #[test]
    fn variables_still_substituted() {
        let out = render(
            "{{CHANGE_ID}} {{VERIFY_COMMAND}} {{FEATURES_PATH}} {{GIVN_VERSION}}\n",
            &[],
        )
        .unwrap();
        assert_eq!(out, "demo cargo test givn/specs 0.0.0\n");
    }

    #[test]
    fn directives_vanish_inside_fence() {
        let template = "```\n{{#if addons.arc42}}\nkept\n{{/if}}\n```\n";
        let out = render(template, &[("arc42", true)]).unwrap();
        assert_eq!(out, "```\nkept\n```\n");
    }
}

#[cfg(test)]
mod shipped_template_tests {
    #[test]
    fn commands_template_is_valid_yaml() {
        let text = crate::config::embedded::Assets::get_str("commands.yaml.tmpl")
            .expect("embedded commands template");
        serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&text)
            .expect("commands template must be valid YAML");
    }
}
