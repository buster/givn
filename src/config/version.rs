//! Project configuration version marker and command-entry gate.
//!
//! The project records the Givn release that owns its managed scaffold in
//! `givn_config_version`. Project commands compare that marker with the
//! installed release before dispatch; `givn upgrade` is the only command that
//! advances an older marker.

use std::path::Path;

use anyhow::{Context, Result, bail};

/// How a parsed command participates in the configuration version gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateScope {
    /// Commands that do not read project configuration.
    Global,
    /// The upgrade command, allowed to advance an older configuration.
    Upgrade,
    /// Project workflow commands.
    Project,
}

/// Read the active version marker without interpreting commented scaffold
/// examples as project configuration.
pub fn active_config_version(content: &str) -> Option<String> {
    content.lines().find_map(|line| {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            return None;
        }
        let value = trimmed.strip_prefix("givn_config_version:")?;
        let value = value.split('#').next().unwrap_or(value).trim();
        let value = value.trim_matches(['"', '\'']);
        (!value.is_empty()).then(|| value.to_string())
    })
}

/// Parse the numeric release components, ignoring a `-prerelease` suffix.
pub fn parse_release_version(version: &str) -> Option<(u64, u64, u64)> {
    let core = version
        .split_once('-')
        .map(|(value, _)| value)
        .unwrap_or(version);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Enforce the configuration version boundary for one command.
///
/// A missing configuration is not gated. A global command returns before
/// reading the configuration. An unreadable existing configuration returns the
/// filesystem error with the path as context.
pub fn enforce(project_root: &Path, installed_version: &str, scope: GateScope) -> Result<()> {
    if scope == GateScope::Global {
        return Ok(());
    }
    let config_path = project_root.join("givn/config.yaml");
    if !config_path.exists() {
        return Ok(());
    }
    let content = std::fs::read_to_string(&config_path)
        .with_context(|| format!("read configuration '{}'", config_path.display()))?;
    let installed = parse_release_version(installed_version).ok_or_else(|| {
        anyhow::anyhow!("installed Givn version '{installed_version}' is not a release version")
    })?;
    let recorded = active_config_version(&content);
    let Some(recorded_release) = recorded.as_deref().and_then(parse_release_version) else {
        if scope == GateScope::Upgrade {
            return Ok(());
        }
        let detail = match recorded.as_deref() {
            Some(value) => format!(" (recorded '{value}')"),
            None => String::new(),
        };
        bail!(
            "givn/config.yaml has no readable Givn version marker{detail}, but this binary is \
             {installed_version}. Run `givn upgrade` before other commands. No files were changed."
        );
    };
    if recorded_release == installed {
        return Ok(());
    }
    if recorded_release > installed {
        let recorded = recorded.as_deref().unwrap_or("unknown");
        bail!(
            "givn/config.yaml records Givn {recorded}, but this binary is {installed_version}: the \
             configuration is newer than this binary. Install Givn {recorded} or newer; do not run \
             `givn upgrade` with an older binary. No files were changed."
        );
    }
    if scope == GateScope::Upgrade {
        return Ok(());
    }
    let recorded = recorded.as_deref().unwrap_or("unknown");
    bail!(
        "givn/config.yaml records Givn {recorded}, but this binary is {installed_version}. Run \
         `givn upgrade` before other commands. No files were changed."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project_with_config(content: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("create project root");
        std::fs::create_dir_all(root.path().join("givn")).expect("create givn directory");
        std::fs::write(root.path().join("givn/config.yaml"), content).expect("write config");
        root
    }

    #[test]
    fn active_config_version_ignores_commented_examples() {
        let config = "# givn_config_version: \"0.1.0\"\n\
                       givn_config_version: \"0.2.0\" # managed\n";
        assert_eq!(active_config_version(config).as_deref(), Some("0.2.0"));
    }

    #[test]
    fn active_config_version_accepts_unquoted_values() {
        assert_eq!(
            active_config_version("givn_config_version: 0.2.0\n").as_deref(),
            Some("0.2.0")
        );
    }

    #[test]
    fn matching_version_and_missing_configuration_proceed() {
        let root = project_with_config("givn_config_version: \"1.2.0\"\n");
        assert!(enforce(root.path(), "1.2.0", GateScope::Project).is_ok());
        let empty = tempfile::tempdir().expect("create empty root");
        assert!(enforce(empty.path(), "1.2.0", GateScope::Project).is_ok());
    }

    #[test]
    fn older_configuration_refuses_project_commands_and_allows_upgrade() {
        let root = project_with_config("givn_config_version: \"1.0.0\"\n");
        let error = enforce(root.path(), "1.2.0", GateScope::Project).unwrap_err();
        let text = error.to_string();
        assert!(text.contains("1.0.0"), "{text}");
        assert!(text.contains("1.2.0"), "{text}");
        assert!(text.contains("givn upgrade"), "{text}");
        assert!(enforce(root.path(), "1.2.0", GateScope::Upgrade).is_ok());
    }

    #[test]
    fn newer_configuration_refuses_every_scope() {
        let root = project_with_config("givn_config_version: \"2.0.0\"\n");
        for scope in [GateScope::Project, GateScope::Upgrade] {
            let error = enforce(root.path(), "1.2.0", scope).unwrap_err();
            let text = error.to_string();
            assert!(text.contains("2.0.0"), "{text}");
            assert!(text.contains("1.2.0"), "{text}");
            assert!(text.contains("newer than this binary"), "{text}");
        }
        assert!(enforce(root.path(), "1.2.0", GateScope::Global).is_ok());
    }

    #[test]
    fn unreadable_marker_refuses_project_commands_and_allows_upgrade() {
        for content in [
            "givn_config_version: \"\"\n",
            "givn_config_version: \"incompatible\"\n",
            "skills:\n  targets: [opencode]\n",
        ] {
            let root = project_with_config(content);
            let error = enforce(root.path(), "1.2.0", GateScope::Project).unwrap_err();
            let text = error.to_string();
            assert!(text.contains("no readable Givn version marker"), "{text}");
            assert!(text.contains("givn upgrade"), "{text}");
            assert!(enforce(root.path(), "1.2.0", GateScope::Upgrade).is_ok());
        }
    }

    #[test]
    fn unreadable_configuration_path_fails_with_the_path() {
        let root = tempfile::tempdir().expect("create project root");
        std::fs::create_dir_all(root.path().join("givn/config.yaml"))
            .expect("create directory at config path");
        let error = enforce(root.path(), "1.2.0", GateScope::Project).unwrap_err();
        let text = format!("{error:#}");
        assert!(text.contains("givn/config.yaml"), "{text}");
    }
}
