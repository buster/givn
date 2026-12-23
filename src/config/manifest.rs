use serde::{Deserialize, Serialize};

/// Top-level manifest document (embedded default or project overlay).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Artifact definitions.
    #[serde(default)]
    pub artifacts: Vec<Artifact>,

    /// Archive gate and tracking configuration.
    #[serde(default)]
    pub apply: Apply,

    /// Test-runner configuration.
    #[serde(default)]
    pub verify: Verify,

    /// Product start configuration.
    #[serde(default)]
    pub run: Run,

    /// Coverage merge script configuration.
    #[serde(default)]
    pub coverage: Coverage,

    /// Enabled addons (e.g. `arc42: true`).
    #[serde(default)]
    pub addons: Addons,

    /// Config version marker (written to givn/config.yaml by init/upgrade).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub givn_config_version: Option<String>,
}

/// An artifact node in the lifecycle graph.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Artifact {
    /// Unique artifact identifier (e.g. `proposal`, `specs`, `tasks`).
    pub id: String,

    /// Glob(s) the artifact produces (relative to the change dir or project root).
    #[serde(default)]
    pub generates: Vec<String>,

    /// Artifact ids that must exist before this one (defines the DAG order).
    #[serde(default)]
    pub requires: Vec<String>,

    /// Template facet name (resolved via cascade).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,

    /// Instruction facet name (resolved via cascade).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction: Option<String>,

    /// If true, the artifact may be skipped without blocking the lifecycle.
    #[serde(default)]
    pub optional: bool,

    /// Overlay directive: if true, remove this artifact from the effective graph.
    #[serde(default, rename = "remove")]
    pub remove: bool,

    /// Post-completion hooks (e.g. `verify`, `lint`, or a shell command).
    #[serde(default)]
    pub post: Vec<HookEntry>,
}

/// A single post-hook entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum HookEntry {
    /// Shorthand: just the hook name (e.g. `"verify"` or a shell command).
    Short(String),
    /// Object form: allows `allow_failure` and `name`.
    Full(HookFull),
}

/// Full hook object form.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HookFull {
    /// Hook name or shell command.
    pub run: String,
    /// If true, a non-zero exit only warns and does not block the gate.
    #[serde(default)]
    pub allow_failure: bool,
    /// Display name for the hook (shown in output).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Archive gate configuration.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Apply {
    /// Artifact ids that must be complete before a change can be archived.
    #[serde(default)]
    pub requires: Vec<String>,
    /// Path (relative to change dir) of the artifact whose checkboxes are tracked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracks: Option<String>,
}

/// Test-runner configuration.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Verify {
    /// Command to run the test suite. Default is the sentinel.
    pub command: String,
    /// Command to run end-to-end smoke tests (@e2e-tagged scenarios).
    /// The sentinel `"givn missing-e2e-runner"` means unconfigured.
    #[serde(default = "Verify::default_e2e_command")]
    pub e2e_command: String,
    /// Features path passed to the runner via GIVN_FEATURES.
    #[serde(default = "Verify::default_features_path")]
    pub features_path: String,
}

impl Default for Verify {
    fn default() -> Self {
        Self {
            command: "givn missing-testrunner".to_string(),
            e2e_command: "givn missing-e2e-runner".to_string(),
            features_path: Self::default_features_path(),
        }
    }
}

impl Verify {
    fn default_e2e_command() -> String {
        "givn missing-e2e-runner".to_string()
    }

    fn default_features_path() -> String {
        "givn/specs".to_string()
    }
}

/// Product start configuration (`givn/commands.yaml`, key `run`).
///
/// givn never executes `command` as a side effect of validation — it
/// validates the block, renders it into the README, and blocks the archive
/// gate while it is unconfigured. Starting the product is the job of
/// `givn run` and of automation around givn.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Run {
    /// Command that starts the product. Default is the sentinel.
    #[serde(default = "Run::default_command")]
    pub command: String,

    /// `server`, `cli`, or `library`. `None` means unconfigured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_type: Option<ProductType>,

    /// Fixed listen port. `product_type: server` only.
    /// Mutually exclusive with `port_env`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,

    /// Name of the environment variable through which the caller passes
    /// the port. `product_type: server` only. Mutually exclusive with `port`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port_env: Option<String>,

    /// HTTP path that answers 2xx once the server is ready to serve.
    /// `product_type: server` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready_path: Option<String>,

    /// Seconds the caller waits for readiness before giving up.
    #[serde(default = "Run::default_ready_timeout_s")]
    pub ready_timeout_s: u64,
}

/// The kind of product the run declaration starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ProductType {
    /// Long-running process that listens on a port.
    Server,
    /// One-shot command-line tool.
    Cli,
    /// Consumed as a dependency; nothing to start.
    Library,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            command: Self::default_command(),
            product_type: None,
            port: None,
            port_env: None,
            ready_path: None,
            ready_timeout_s: Self::default_ready_timeout_s(),
        }
    }
}

impl Run {
    /// Sentinel: the block exists but was never filled in.
    pub const SENTINEL: &'static str = "givn missing-run-command";

    fn default_command() -> String {
        Self::SENTINEL.to_string()
    }

    fn default_ready_timeout_s() -> u64 {
        60
    }
}

/// Coverage instrumentation configuration.
///
/// When the coverage addon is enabled (`addons.coverage: true`), givn runs a
/// project-owned measurement command and then a project-owned merge command
/// during archive. The merge command produces the report used for README
/// output.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    /// Command that produces both source Cobertura reports.
    #[serde(default = "sentinel")]
    pub measure_command: String,
    /// Command that merges the source reports into `output_path`.
    #[serde(default = "sentinel")]
    pub merge_command: String,
    /// Path (relative to project root) to the non-e2e source report.
    #[serde(default = "default_non_e2e_path")]
    pub non_e2e_path: String,
    /// Path (relative to project root) to the e2e source report.
    #[serde(default = "default_e2e_path")]
    pub e2e_path: String,
    /// Path (relative to project root) where merge_command writes the merged
    /// Cobertura XML.
    #[serde(default = "default_cobertura_output")]
    pub output_path: String,
}

fn sentinel() -> String {
    "givn missing-coverage".to_string()
}

fn default_non_e2e_path() -> String {
    "coverage/non-e2e-cobertura.xml".to_string()
}

fn default_e2e_path() -> String {
    "coverage/e2e-cobertura.xml".to_string()
}

fn default_cobertura_output() -> String {
    "coverage/cobertura-coverage.xml".to_string()
}

impl Default for Coverage {
    fn default() -> Self {
        Self {
            measure_command: sentinel(),
            merge_command: sentinel(),
            non_e2e_path: default_non_e2e_path(),
            e2e_path: default_e2e_path(),
            output_path: default_cobertura_output(),
        }
    }
}

/// Addon switches. Every addon except an Opt-in addon is enabled by default;
/// an omitted key resolves the addon's declared default and an explicit
/// `false` opts a default-on add-on out.
///
/// `architecture_principles`, `dev_principles`, and `challenge` are no longer
/// addons. Their rules are built-in core behavior. Existing configurations
/// that still carry the keys parse, the keys are ignored, and `givn addons
/// list` reports them as built-in so the stale setting can be removed.
#[derive(Debug, Clone, Serialize)]
pub struct Addons {
    /// Enable the arc42 documentation artifact.
    pub arc42: bool,
    /// Enable the managed communication policy block in AGENTS.md.
    pub communication_policy: bool,
    /// Enable the readme scaffolding addon. When true, `givn init` and
    /// `givn addons enable readme` write an initial README.md to the
    /// project root from the embedded template.
    pub readme: bool,
    /// Enable the archive-level coverage gate. When true, givn measures
    /// full-project coverage during archive (runs coverage.*_command, merges
    /// Cobertura XML, updates README). A coverage failure leaves the archive
    /// candidate unproven.
    pub coverage: bool,
    /// Skill — model a change's domain (ubiquitous language, aggregates,
    /// invariants) before design.
    pub domain_modeling: bool,
    /// Outline report. Enabled by default; a project may disable it.
    pub outline: bool,
    /// Ise rebuildability — opt-in; declared default `false`. Serves the
    /// `ise` instruction, adds the three change records to the guidance, and
    /// scaffolds the Ise configuration.
    pub ise: bool,
    /// Shared Kokomo/Givn knowledge base — opt-in spike; declared default
    /// `false`. Scaffolds the `knowledge/` vaultdb vault, serves the
    /// `knowledge` instruction, and installs the Kokomo discovery skills.
    pub knowledge: bool,
    /// Clean-trunk branch discipline — default enabled. Requires a clean
    /// default branch with no unarchived change for `givn new`, creates
    /// `givn/<slug>`, and requires `givn archive` on that change branch.
    #[serde(rename = "clean-trunk")]
    pub clean_trunk: bool,
}

impl Addons {
    /// Every current addon id in registry order.
    pub const NAMES: [&'static str; 9] = [
        "arc42",
        "communication_policy",
        "readme",
        "coverage",
        "domain_modeling",
        "outline",
        "ise",
        "knowledge",
        "clean-trunk",
    ];

    /// Keys retired from the addon surface whose behavior is now core.
    pub const BUILT_IN: [&'static str; 3] =
        ["architecture_principles", "dev_principles", "challenge"];

    /// Retired addon ids and their manual replacements. No alias is accepted.
    pub const RETIRED: [(&'static str, &'static str); 3] = [
        ("absolute_mode", "communication_policy"),
        ("grill_me", "challenge"),
        ("grill_with_docs", "challenge"),
    ];

    /// The effective state of every current addon.
    pub fn entries(&self) -> [(&'static str, bool); 9] {
        [
            ("arc42", self.arc42),
            ("communication_policy", self.communication_policy),
            ("readme", self.readme),
            ("coverage", self.coverage),
            ("domain_modeling", self.domain_modeling),
            ("outline", self.outline),
            ("ise", self.ise),
            ("knowledge", self.knowledge),
            ("clean-trunk", self.clean_trunk),
        ]
    }

    /// The effective state of one known addon.
    pub fn get(&self, name: &str) -> Option<bool> {
        self.entries()
            .into_iter()
            .find_map(|(id, enabled)| (id == name).then_some(enabled))
    }

    /// The manual replacement for a retired addon id.
    pub fn replacement_for_retired(name: &str) -> Option<&'static str> {
        Self::RETIRED
            .into_iter()
            .find_map(|(retired, replacement)| (retired == name).then_some(replacement))
    }
}

/// The built-in-core addon keys declared in a raw `givn/config.yaml` text.
///
/// The key is reported whatever boolean value it carries: the behavior is
/// built-in core, so the setting is stale either way. Keys are returned in
/// `Addons::BUILT_IN` order. An absent or non-mapping `addons:` block declares
/// no keys.
pub fn declared_builtin_keys(yaml: &str) -> anyhow::Result<Vec<String>> {
    let document: serde_yaml_ng::Value = serde_yaml_ng::from_str(yaml)
        .map_err(|error| anyhow::anyhow!("parse givn/config.yaml: {error}"))?;
    let Some(root) = document.as_mapping() else {
        return Ok(Vec::new());
    };
    let Some(addons) = root.get("addons").and_then(|value| value.as_mapping()) else {
        return Ok(Vec::new());
    };
    Ok(Addons::BUILT_IN
        .iter()
        .filter(|key| {
            addons
                .keys()
                .any(|declared| declared.as_str() == Some(**key))
        })
        .map(|key| (*key).to_string())
        .collect())
}

impl Default for Addons {
    fn default() -> Self {
        Self {
            arc42: true,
            communication_policy: true,
            readme: true,
            coverage: true,
            domain_modeling: true,
            outline: true,
            ise: false,
            knowledge: false,
            clean_trunk: true,
        }
    }
}

impl<'de> Deserialize<'de> for Addons {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, MapAccess, Visitor};
        use std::fmt;

        struct AddonsVisitor;

        impl<'de> Visitor<'de> for AddonsVisitor {
            type Value = Addons;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a map of addon names to booleans")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Addons, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut addons = Addons::default();
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "arc42" => addons.arc42 = map.next_value()?,
                        "communication_policy" => addons.communication_policy = map.next_value()?,
                        "readme" => addons.readme = map.next_value()?,
                        "coverage" => addons.coverage = map.next_value()?,
                        "domain_modeling" => addons.domain_modeling = map.next_value()?,
                        "outline" => addons.outline = map.next_value()?,
                        "ise" => addons.ise = map.next_value()?,
                        "knowledge" => addons.knowledge = map.next_value()?,
                        "clean-trunk" => addons.clean_trunk = map.next_value()?,
                        // Retired addon keys whose behavior is now built-in
                        // core. The value is read so a malformed entry still
                        // fails, then discarded.
                        "architecture_principles" | "dev_principles" | "challenge" => {
                            let _: bool = map.next_value()?;
                        }
                        other => {
                            return Err(de::Error::unknown_field(other, &Addons::NAMES));
                        }
                    }
                }
                Ok(addons)
            }
        }

        deserializer.deserialize_map(AddonsVisitor)
    }
}

impl Manifest {
    /// Load and parse the embedded default manifest.
    pub fn load_embedded() -> anyhow::Result<Self> {
        let yaml = crate::config::embedded::Assets::get_str("default-manifest.yaml")
            .ok_or_else(|| anyhow::anyhow!("embedded default-manifest.yaml not found"))?;
        let manifest: Self = serde_yaml_ng::from_str(&yaml)?;
        Ok(manifest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_builtin_keys_reports_presence_in_registry_order() {
        let yaml = "addons:\n  challenge: false\n  arc42: true\n  architecture_principles: true\n";
        assert_eq!(
            declared_builtin_keys(yaml).expect("valid configuration"),
            vec![
                "architecture_principles".to_string(),
                "challenge".to_string()
            ]
        );
    }

    #[test]
    fn declared_builtin_keys_ignores_absent_and_null_addons() {
        assert!(
            declared_builtin_keys("record:\n  mode: off\n")
                .unwrap()
                .is_empty()
        );
        assert!(declared_builtin_keys("addons:\n").unwrap().is_empty());
        assert!(
            declared_builtin_keys("addons: [arc42, readme]\n")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn declared_builtin_keys_rejects_malformed_yaml() {
        assert!(declared_builtin_keys("addons: [unclosed\n").is_err());
    }

    /// The run scaffold is a single source of truth: `assets/run.yaml.tmpl`
    /// is `include_str!`ed by the upgrade backfill, while
    /// `assets/commands.yaml.tmpl` embeds a copy (assets are static). This
    /// test pins the copy so the two cannot drift.
    #[test]
    fn run_scaffold_is_embedded_verbatim() {
        let scaffold = include_str!("../../assets/run.yaml.tmpl");
        let commands = include_str!("../../assets/commands.yaml.tmpl");
        assert!(
            commands.contains(scaffold),
            "commands.yaml.tmpl must embed run.yaml.tmpl byte for byte"
        );
    }

    /// Verify that every key documented in config.yaml.tmpl maps to a real
    /// manifest schema key, and vice versa (no drift allowed).
    ///
    /// This is a structural smoke test: we check that the config template
    /// references the same top-level keys the manifest schema defines.
    #[test]
    fn config_template_keys_match_manifest_schema() {
        let tmpl = crate::config::embedded::Assets::get_str("config.yaml.tmpl")
            .expect("config.yaml.tmpl must be embedded");

        // The documented top-level keys in the template.
        let documented_keys = ["verify", "apply", "artifacts", "addons", "coverage"];
        for key in &documented_keys {
            assert!(
                tmpl.contains(key),
                "config.yaml.tmpl must document the '{key}' key"
            );
        }

        // The manifest schema top-level fields.
        // If you add a new field to Manifest, add it here too.
        let schema_fields = [
            "artifacts",
            "apply",
            "verify",
            "coverage",
            "addons",
            "givn_config_version",
        ];
        for field in &schema_fields {
            assert!(
                tmpl.contains(field),
                "config.yaml.tmpl must reference the schema field '{field}'"
            );
        }
    }

    #[test]
    fn embedded_manifest_uses_the_renamed_addon_contract() {
        let manifest = Manifest::load_embedded().unwrap();
        let yaml = serde_yaml_ng::to_string(&manifest).unwrap();
        assert!(yaml.contains("communication_policy: true"), "{yaml}");
        assert!(yaml.contains("outline: true"), "{yaml}");
        assert!(!yaml.contains("challenge:"), "{yaml}");
        assert!(!yaml.contains("dev_principles"), "{yaml}");
        assert!(!yaml.contains("architecture_principles"), "{yaml}");
        assert!(!yaml.contains("absolute_mode"), "{yaml}");
        assert!(!yaml.contains("grill_me"), "{yaml}");
        assert!(!yaml.contains("grill_with_docs"), "{yaml}");
    }

    #[test]
    fn config_template_documents_only_the_renamed_addon_contract() {
        let template = include_str!("../../assets/config.yaml.tmpl");
        assert!(
            template.contains("communication_policy: true"),
            "config template must document communication_policy"
        );
        assert!(
            template.contains("outline: true"),
            "config template must document outline"
        );
        assert!(
            !template.contains("challenge:"),
            "config template must not document the built-in challenge behavior as an addon"
        );
        assert!(
            !template.contains("dev_principles:"),
            "config template must not document dev_principles as an addon"
        );
        assert!(
            !template.contains("architecture_principles:"),
            "config template must not document architecture_principles as an addon"
        );
        assert!(
            !template.contains("absolute_mode"),
            "config template must not mention the retired absolute_mode addon"
        );
        assert!(
            !template.contains("grill_me") && !template.contains("grill_with_docs"),
            "config template must not mention retired grill addons"
        );
        let lines: Vec<&str> = template.lines().collect();
        assert!(
            !lines.windows(4).any(|window| {
                window[0].contains("- id: review")
                    && window.iter().any(|line| line.contains("remove: true"))
            }),
            "config template must not advertise removing the protected review artifact"
        );
        assert!(
            !template.contains("generates: refactor.md"),
            "config template must not show a scalar generates field"
        );
    }

    #[test]
    fn commands_template_ships_fail_closed_runner_sentinels() {
        let template = include_str!("../../assets/commands.yaml.tmpl");
        assert!(
            template.contains("command: \"givn missing-testrunner\""),
            "verify.command must ship the explicit unconfigured sentinel"
        );
        assert!(
            template.contains("e2e_command: \"givn missing-e2e-runner\""),
            "verify.e2e_command must ship an explicit unconfigured sentinel"
        );
        let active: Vec<&str> = template
            .lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .collect();
        assert!(
            !active.iter().any(|line| line.contains("./run-tests.sh")),
            "the active commands template must not assume a project runner script exists"
        );
    }

    #[test]
    fn embedded_manifest_deserialises() {
        let manifest = Manifest::load_embedded().expect("should load embedded manifest");
        assert!(
            !manifest.artifacts.is_empty(),
            "manifest must define at least one artifact"
        );

        // Check required built-in artifacts are present.
        let ids: Vec<&str> = manifest.artifacts.iter().map(|a| a.id.as_str()).collect();
        for required in &["proposal", "specs", "design", "tasks", "review"] {
            assert!(
                ids.contains(required),
                "embedded manifest must contain artifact '{required}'"
            );
        }

        // apply.requires must reference [tasks, review] by default.
        assert!(
            manifest.apply.requires.contains(&"tasks".to_string()),
            "apply.requires must include 'tasks'"
        );
        assert!(
            manifest.apply.requires.contains(&"review".to_string()),
            "apply.requires must include 'review'"
        );

        // Default verify.command is the sentinel.
        assert_eq!(
            manifest.verify.command, "givn missing-testrunner",
            "default verify.command must be the sentinel"
        );

        // Built-in hooks have been moved out of `post` and into the binary
        // as mandatory checks on `givn check tasks` and `givn check review`.
        // `post` lists are now purely additive for user-custom hooks.
        let review = manifest
            .artifacts
            .iter()
            .find(|a| a.id == "review")
            .expect("embedded manifest must contain artifact 'review'");
        assert!(
            review.post.is_empty(),
            "review.post must be empty in the default manifest - verification and \
             the static review gates are mandatory binary checks, not configurable hooks"
        );
    }
}
