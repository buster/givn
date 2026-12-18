//! Strict reader for the project-level `user-interfaces` declaration.
//!
//! The declaration selects the active visual contract gates. It lives at the
//! top level of `givn/config.yaml` as a scalar or list of `web`, `tui`, `cli`,
//! and `none`. The bare `interfaces` key is a misnamed declaration, not an
//! alias, and is refused by name. Reading never writes the configuration file,
//! so a refused declaration leaves its bytes unchanged.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_yaml_ng::Value;

/// One accepted user interface value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserInterface {
    Web,
    Tui,
    Cli,
    None,
}

impl UserInterface {
    /// The canonical lower-case value written in configuration and reports.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Tui => "tui",
            Self::Cli => "cli",
            Self::None => "none",
        }
    }

    fn parse(raw: &str) -> Result<Self> {
        match raw {
            "web" => Ok(Self::Web),
            "tui" => Ok(Self::Tui),
            "cli" => Ok(Self::Cli),
            "none" => Ok(Self::None),
            other => {
                bail!("unknown user interface '{other}'; accepted values are web, tui, cli, none")
            }
        }
    }
}

/// The shared refusal for an undeclared project on the rejected legacy path.
pub const LEGACY_VISUAL_PATH_REFUSAL: &str = "no user interface declaration (no declared user interface value): the legacy visual path is rejected in Givn 1.1.0; add user-interfaces: [web], [tui], [cli], or [none] in givn/config.yaml (run `givn upgrade` to prepare the visual migration change)";

/// The effective user interface declaration for a project or change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserInterfaces {
    /// No `user-interfaces` key: the rejected legacy visual path.
    Legacy,
    /// The canonical, lexicographically ordered declaration.
    Declared(Vec<UserInterface>),
}

impl UserInterfaces {
    /// Whether the project has no declaration and is on the rejected legacy path.
    pub fn is_legacy(&self) -> bool {
        matches!(self, Self::Legacy)
    }

    /// Refuse the undeclared legacy path with the shared Givn 1.1.0 refusal.
    pub fn require_declared(&self) -> Result<()> {
        if self.is_legacy() {
            bail!(LEGACY_VISUAL_PATH_REFUSAL);
        }
        Ok(())
    }

    /// The canonical values of a declaration, or `None` for the legacy path.
    pub fn canonical_names(&self) -> Option<Vec<String>> {
        match self {
            Self::Legacy => None,
            Self::Declared(values) => Some(
                values
                    .iter()
                    .map(|value| value.as_str().to_string())
                    .collect(),
            ),
        }
    }

    /// The human-readable report value: `legacy` or the comma-separated list.
    pub fn display(&self) -> String {
        match self {
            Self::Legacy => "legacy".to_string(),
            Self::Declared(values) => values
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        }
    }

    /// Whether `web` or `tui` activates the declared visual contract gates.
    pub fn has_visual_interface(&self) -> bool {
        match self {
            Self::Legacy => false,
            Self::Declared(values) => values
                .iter()
                .any(|value| matches!(value, UserInterface::Web | UserInterface::Tui)),
        }
    }

    /// Whether `interface` is one of the declared values.
    pub fn contains(&self, interface: UserInterface) -> bool {
        matches!(self, Self::Declared(values) if values.contains(&interface))
    }
}

/// The `UserInterfaceDeclaration` Component interface.
pub struct UserInterfaceDeclaration;

impl UserInterfaceDeclaration {
    /// Read and validate the project declaration from `givn/config.yaml`.
    ///
    /// A missing configuration file or missing key resolves `Legacy`.
    pub fn load(project_root: &Path) -> Result<UserInterfaces> {
        let path = project_root.join("givn/config.yaml");
        if !path.exists() {
            return Ok(UserInterfaces::Legacy);
        }
        let yaml =
            std::fs::read_to_string(&path).with_context(|| format!("read '{}'", path.display()))?;
        Self::parse_config_yaml(&yaml)
    }

    /// Parse and validate a raw `givn/config.yaml` document.
    pub fn parse_config_yaml(yaml: &str) -> Result<UserInterfaces> {
        match serde_yaml_ng::from_str::<Value>(yaml) {
            Ok(document) => Self::parse_document(&document),
            Err(strict_error) => {
                // The strict Value parse rejects duplicate keys anywhere in the
                // document. Unrelated blocks such as `extensions:` may repeat a
                // key, so fall back to a declaration-only read that ignores
                // other blocks while keeping the declaration strict.
                let config: DeclarationConfig = serde_yaml_ng::from_str(yaml)
                    .map_err(|_| anyhow::anyhow!("parse givn/config.yaml: {strict_error}"))?;
                if config.interfaces.0.is_some() {
                    bail!(
                        "misnamed declaration key 'interfaces' in givn/config.yaml: the declaration key is 'user-interfaces'"
                    );
                }
                match config.user_interfaces.0 {
                    Some(value) => parse_raw_value(&value),
                    None => Ok(UserInterfaces::Legacy),
                }
            }
        }
    }

    /// Validate the declaration carried by an already parsed configuration.
    pub(crate) fn validate_config_document(document: &Value) -> Result<()> {
        Self::parse_document(document).map(|_| ())
    }

    /// Validate a list of values supplied by a flag, an answer, or a lock.
    pub fn parse_values(values: &[String]) -> Result<UserInterfaces> {
        parse_names(values)
    }

    /// Resolve the declaration effective for one change.
    ///
    /// A lock that records `user-interfaces` is authoritative; a lock without
    /// the key or a change without a lock resolves the current project
    /// declaration.
    pub fn effective_for_change(project_root: &Path, change_dir: &Path) -> Result<UserInterfaces> {
        if let Some(lock) = crate::config::lock::read(change_dir)?
            && let Some(values) = lock.user_interfaces
        {
            return parse_names(&values);
        }
        Self::load(project_root)
    }

    fn parse_document(document: &Value) -> Result<UserInterfaces> {
        let Some(root) = document.as_mapping() else {
            return Ok(UserInterfaces::Legacy);
        };
        if root.contains_key("interfaces") {
            bail!(
                "misnamed declaration key 'interfaces' in givn/config.yaml: the declaration key is 'user-interfaces'"
            );
        }
        let Some(value) = root.get("user-interfaces") else {
            return Ok(UserInterfaces::Legacy);
        };
        parse_raw_value(value)
    }
}

#[derive(Default)]
struct PresentValue(Option<Value>);

impl<'de> serde::Deserialize<'de> for PresentValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Value::deserialize(deserializer).map(|value| Self(Some(value)))
    }
}

#[derive(serde::Deserialize)]
struct DeclarationConfig {
    #[serde(rename = "user-interfaces", default)]
    user_interfaces: PresentValue,
    #[serde(rename = "interfaces", default)]
    interfaces: PresentValue,
}

fn parse_raw_value(value: &Value) -> Result<UserInterfaces> {
    let names: Vec<String> = match value {
        Value::Null => bail!("user-interfaces is empty; accepted values are web, tui, cli, none"),
        Value::String(text) => vec![text.clone()],
        Value::Sequence(items) => {
            if items.is_empty() {
                bail!("user-interfaces list is empty; accepted values are web, tui, cli, none");
            }
            let mut names = Vec::new();
            for item in items {
                match item {
                    Value::String(text) => names.push(text.clone()),
                    _ => {
                        bail!("user-interfaces entries must be scalar values: web, tui, cli, none")
                    }
                }
            }
            names
        }
        _ => bail!("user-interfaces must be a scalar or a list of web, tui, cli, none"),
    };
    parse_names(&names)
}

fn parse_names(names: &[String]) -> Result<UserInterfaces> {
    if names.is_empty() {
        bail!("user-interfaces list is empty; accepted values are web, tui, cli, none");
    }
    let mut parsed = Vec::new();
    let mut seen = BTreeSet::new();
    for name in names {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            bail!(
                "user-interfaces contains an empty value; accepted values are web, tui, cli, none"
            );
        }
        let interface = UserInterface::parse(trimmed)?;
        if !seen.insert(interface.as_str()) {
            bail!("duplicate user interface '{trimmed}' in user-interfaces");
        }
        parsed.push(interface);
    }
    if parsed.len() > 1 && parsed.contains(&UserInterface::None) {
        bail!("user interface 'none' cannot be combined with other values in user-interfaces");
    }
    parsed.sort_by_key(|interface| interface.as_str());
    Ok(UserInterfaces::Declared(parsed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_and_list_values_resolve_canonically() {
        assert_eq!(
            UserInterfaceDeclaration::parse_config_yaml("user-interfaces: tui\n").unwrap(),
            UserInterfaces::Declared(vec![UserInterface::Tui])
        );
        assert_eq!(
            UserInterfaceDeclaration::parse_config_yaml("user-interfaces: [web, cli]\n").unwrap(),
            UserInterfaces::Declared(vec![UserInterface::Cli, UserInterface::Web])
        );
    }

    #[test]
    fn absent_key_is_the_legacy_path() {
        assert_eq!(
            UserInterfaceDeclaration::parse_config_yaml("givn_config_version: \"1.0.0\"\n")
                .unwrap(),
            UserInterfaces::Legacy
        );
    }

    #[test]
    fn invalid_declarations_are_refused_by_name() {
        for (yaml, expected) in [
            ("user-interfaces: []\n", "user-interfaces"),
            ("user-interfaces:\n", "user-interfaces"),
            ("user-interfaces: web app\n", "web app"),
            ("user-interfaces: [web, none]\n", "none"),
            ("user-interfaces: [web, web]\n", "web"),
            ("interfaces: [web]\n", "interfaces"),
        ] {
            let error = UserInterfaceDeclaration::parse_config_yaml(yaml)
                .expect_err("invalid declaration must be refused");
            assert!(
                error.to_string().contains(expected),
                "refusal for {yaml:?} did not name {expected:?}: {error}"
            );
        }
    }
}
