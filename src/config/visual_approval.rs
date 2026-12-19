//! Strict reader for the project-level `visual-approval` policy.
//!
//! The policy lives at the top level of `givn/config.yaml` as the scalar
//! `required` or `optional`; an absent key or missing config resolves
//! `optional`. An invalid shape or value is refused by name without rewriting
//! the file. The strict `givn/ise.yaml` loader never accepts the key.
//! `config-lock.yaml` freezes the resolved policy for each change.

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_yaml_ng::Value;

/// The visual approval policy frozen for a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualApprovalPolicy {
    Required,
    Optional,
}

impl VisualApprovalPolicy {
    /// The scalar label written in configuration and the change lock.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Optional => "optional",
        }
    }

    /// Whether the policy requires a visual approval receipt.
    pub fn is_required(self) -> bool {
        matches!(self, Self::Required)
    }

    /// Read and validate the project policy from `givn/config.yaml`.
    ///
    /// A missing configuration file or missing key resolves `Optional`.
    pub fn load(project_root: &Path) -> Result<Self> {
        let path = project_root.join("givn/config.yaml");
        if !path.exists() {
            return Ok(Self::Optional);
        }
        let yaml =
            std::fs::read_to_string(&path).with_context(|| format!("read '{}'", path.display()))?;
        Self::parse_config_yaml(&yaml)
    }

    /// Parse and validate a raw `givn/config.yaml` document.
    pub fn parse_config_yaml(yaml: &str) -> Result<Self> {
        match serde_yaml_ng::from_str::<Value>(yaml) {
            Ok(document) => Self::parse_document(&document),
            Err(strict_error) => {
                // The strict Value parse rejects duplicate keys anywhere in
                // the document. Unrelated blocks may repeat a key, so fall
                // back to a policy-only read while keeping the policy strict.
                let config: PolicyConfig = serde_yaml_ng::from_str(yaml)
                    .map_err(|_| anyhow::anyhow!("parse givn/config.yaml: {strict_error}"))?;
                match config.visual_approval.0 {
                    Some(value) => parse_raw_value(&value),
                    None => Ok(Self::Optional),
                }
            }
        }
    }

    /// Validate the policy carried by an already parsed configuration.
    pub(crate) fn validate_config_document(document: &Value) -> Result<()> {
        Self::parse_document(document).map(|_| ())
    }

    /// Resolve the policy effective for one change from its lock.
    ///
    /// A lock that records `visual-approval` is authoritative; a lock without
    /// the field or a change without a lock resolves `Optional`.
    pub fn effective_for_change(change_dir: &Path) -> Result<Self> {
        match crate::config::lock::read(change_dir)? {
            Some(lock) => Ok(lock.visual_approval.unwrap_or(Self::Optional)),
            None => Ok(Self::Optional),
        }
    }

    fn parse_document(document: &Value) -> Result<Self> {
        let Some(root) = document.as_mapping() else {
            return Ok(Self::Optional);
        };
        let Some(value) = root.get("visual-approval") else {
            return Ok(Self::Optional);
        };
        parse_raw_value(value)
    }
}

impl Serialize for VisualApprovalPolicy {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for VisualApprovalPolicy {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        parse_raw_value(&value).map_err(serde::de::Error::custom)
    }
}

fn parse_raw_value(value: &Value) -> Result<VisualApprovalPolicy> {
    match value {
        Value::String(raw) => parse_scalar(raw),
        Value::Null => {
            bail!("`visual-approval` is empty; accepted values are required, optional")
        }
        Value::Sequence(_) => {
            bail!("`visual-approval` must be a scalar value (required or optional), not a list")
        }
        Value::Mapping(_) => {
            bail!("`visual-approval` must be a scalar value (required or optional), not a mapping")
        }
        Value::Bool(value) => {
            bail!("unknown visual-approval value '{value}'; accepted values are required, optional")
        }
        Value::Number(value) => {
            bail!("unknown visual-approval value '{value}'; accepted values are required, optional")
        }
        Value::Tagged(tagged) => bail!(
            "unknown visual-approval value '{}'; accepted values are required, optional",
            tagged.tag
        ),
    }
}

fn parse_scalar(raw: &str) -> Result<VisualApprovalPolicy> {
    match raw.trim() {
        "" => bail!("`visual-approval` is empty; accepted values are required, optional"),
        "required" => Ok(VisualApprovalPolicy::Required),
        "optional" => Ok(VisualApprovalPolicy::Optional),
        other => {
            bail!("unknown visual-approval value '{other}'; accepted values are required, optional")
        }
    }
}

#[derive(Default)]
struct PresentValue(Option<Value>);

impl<'de> Deserialize<'de> for PresentValue {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Value::deserialize(deserializer).map(|value| Self(Some(value)))
    }
}

#[derive(Deserialize)]
struct PolicyConfig {
    #[serde(rename = "visual-approval", default)]
    visual_approval: PresentValue,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_values_resolve_and_absent_is_optional() {
        assert_eq!(
            VisualApprovalPolicy::parse_config_yaml("visual-approval: required\n").unwrap(),
            VisualApprovalPolicy::Required
        );
        assert_eq!(
            VisualApprovalPolicy::parse_config_yaml("visual-approval: optional\n").unwrap(),
            VisualApprovalPolicy::Optional
        );
        assert_eq!(
            VisualApprovalPolicy::parse_config_yaml("givn_config_version: \"1.0.0\"\n").unwrap(),
            VisualApprovalPolicy::Optional
        );
    }

    #[test]
    fn a_missing_configuration_file_resolves_optional() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            VisualApprovalPolicy::load(directory.path()).unwrap(),
            VisualApprovalPolicy::Optional
        );
    }

    #[test]
    fn duplicate_unrelated_keys_fall_back_to_the_policy_only_read() {
        let yaml = "addons:\n  ise: true\naddons:\n  arc42: true\nvisual-approval: required\n";
        assert_eq!(
            VisualApprovalPolicy::parse_config_yaml(yaml).unwrap(),
            VisualApprovalPolicy::Required
        );
    }

    #[test]
    fn a_non_mapping_document_resolves_optional() {
        assert_eq!(
            VisualApprovalPolicy::parse_config_yaml("- visual-approval: required\n").unwrap(),
            VisualApprovalPolicy::Optional
        );
    }

    #[test]
    fn invalid_policies_are_refused_by_name() {
        for (yaml, expected) in [
            ("visual-approval: always\n", "always"),
            ("visual-approval:\n", "visual-approval"),
            ("visual-approval: \"\"\n", "visual-approval"),
            ("visual-approval: [required]\n", "list"),
            ("visual-approval:\n  value: required\n", "mapping"),
            ("visual-approval: true\n", "true"),
            ("visual-approval: 7\n", "7"),
            ("visual-approval: {required: true}\n", "mapping"),
            ("visual-approval: !custom required\n", "!custom"),
        ] {
            let error = VisualApprovalPolicy::parse_config_yaml(yaml)
                .expect_err("invalid visual-approval must be refused");
            let message = error.to_string();
            assert!(
                message.contains("visual-approval"),
                "refusal for {yaml:?} did not name the policy key: {message}"
            );
            assert!(
                message.contains(expected),
                "refusal for {yaml:?} did not name {expected:?}: {message}"
            );
        }
    }

    #[test]
    fn the_lock_field_is_authoritative_and_absent_resolves_optional() {
        let directory = tempfile::tempdir().unwrap();
        let change = directory.path().join("givn/changes/locked");
        std::fs::create_dir_all(&change).unwrap();
        assert_eq!(
            VisualApprovalPolicy::effective_for_change(&change).unwrap(),
            VisualApprovalPolicy::Optional
        );

        std::fs::write(
            change.join("config-lock.yaml"),
            "version: 1\naddons: {}\noverrides: []\nvisual-approval: required\n",
        )
        .unwrap();
        assert_eq!(
            VisualApprovalPolicy::effective_for_change(&change).unwrap(),
            VisualApprovalPolicy::Required
        );

        std::fs::write(
            change.join("config-lock.yaml"),
            "version: 1\naddons: {}\noverrides: []\n",
        )
        .unwrap();
        assert_eq!(
            VisualApprovalPolicy::effective_for_change(&change).unwrap(),
            VisualApprovalPolicy::Optional
        );
    }
}
