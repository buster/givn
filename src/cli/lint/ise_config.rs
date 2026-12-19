use crate::config::ise::{ISE_CONFIG_PATH, IseConfig};
use crate::overlap::analysis::Finding;
use crate::spec_paths::{Glob, e2e_source_overlaps, walk_project};
use anyhow::Result;

/// The outcome of the default-scope Ise-configuration pass. A refused
/// configuration is the only finding; otherwise the three advisory finding
/// kinds are computed from the complete configuration.
pub(super) enum IseConfigHealth {
    Blocking(Finding),
    Advisories(Vec<Finding>),
}

/// Read the Ise configuration once and report its health. Runs only in the
/// default project scope, and only while `ise` is effective: nothing is read
/// while the addon is off, whatever sits on disk.
pub(super) fn ise_config_health(project_root: &std::path::Path) -> Result<IseConfigHealth> {
    let manifest = crate::config::overlay::load_effective_at(project_root)?;
    if !IseConfig::is_effective(&manifest) {
        return Ok(IseConfigHealth::Advisories(Vec::new()));
    }
    let config = match IseConfig::load(project_root) {
        Ok(Some(config)) => config,
        Ok(None) => {
            return Ok(IseConfigHealth::Blocking(config_finding(
                "the Ise configuration is absent; the configuration checks were not performed",
            )));
        }
        Err(error) => return Ok(IseConfigHealth::Blocking(config_finding(&error.detail()))),
    };
    Ok(IseConfigHealth::Advisories(ise_config_findings(
        project_root,
        &config,
    )))
}

/// The blocking configuration finding. Its location is the configuration file
/// the developer must write or repair.
fn config_finding(message: &str) -> Finding {
    Finding {
        kind: "ise_config".to_string(),
        level: "error".to_string(),
        files: vec![ISE_CONFIG_PATH.to_string()],
        titles: vec![message.to_string()],
        contradiction: false,
    }
}

/// One project-relative configuration finding, located at the configuration
/// and the path or package it is about.
fn config_advisory(kind: &str, subject: &str, message: String) -> Finding {
    Finding {
        kind: kind.to_string(),
        level: "warning".to_string(),
        files: vec![ISE_CONFIG_PATH.to_string(), subject.to_string()],
        titles: vec![message],
        contradiction: false,
    }
}

/// The advisory findings. Findings iterate declared non-empty lists only, so
/// the empty scaffold is silent; the durable visual contract reports an
/// uncovered `docs/design/` file even when the keep list is empty. A missing
/// declared path is reported for both `keep:` and `e2e:` entries; `e2e` and
/// `source:` overlaps are reported by their path relationship alone.
fn ise_config_findings(project_root: &std::path::Path, config: &IseConfig) -> Vec<Finding> {
    let mut findings = Vec::new();
    if let Some(uncovered) =
        crate::visual::retention::VisualRetention::advisory(project_root, config)
    {
        findings.push(config_advisory(
            "ise_config_docs_design_unretained",
            "docs/design/",
            format!(
                "durable visual contract files under docs/design/ are not covered by any 'keep' entry; add docs/design/** to givn/ise.yaml (uncovered: {})",
                uncovered.join(", ")
            ),
        ));
    }
    if config.keep_entries().is_empty() && config.e2e_entries().is_empty() {
        return findings;
    }
    let tree = walk_project(project_root);

    for (key, declared) in [
        ("keep", config.keep_entries()),
        ("e2e", config.e2e_entries()),
    ] {
        for pattern in declared {
            let glob = Glob::compile(pattern);
            if !glob.matches("") && !tree.iter().any(|entry| glob.matches(&entry.path)) {
                findings.push(config_advisory(
                    "ise_config_path_missing",
                    pattern,
                    format!(
                        "the '{key}' entry declares '{pattern}', which matches no path in the project"
                    ),
                ));
            }
        }
    }

    // A keep: tree with no `.feature` file is a declared but empty entry, not
    // an error: only a configuration with keep entries can leave a feature
    // unretained.
    let keep_globs: Vec<Glob> = config
        .keep_entries()
        .iter()
        .map(|pattern| Glob::compile(pattern))
        .collect();
    if !keep_globs.is_empty() {
        for entry in &tree {
            if entry.is_dir || !is_feature_file(&entry.path) {
                continue;
            }
            if keep_globs
                .iter()
                .any(|glob| crate::spec_paths::glob_covers(glob, &entry.path))
            {
                continue;
            }
            findings.push(Finding {
                kind: "ise_config_feature_unretained".to_string(),
                level: "warning".to_string(),
                files: vec![entry.path.clone()],
                titles: vec![
                    "the .feature file matches no 'keep' entry; it is not retained by the \
                     Ise configuration"
                        .to_string(),
                ],
                contradiction: false,
            });
        }
    }

    for overlap in e2e_source_overlaps(config, &tree) {
        findings.push(config_advisory(
            "ise_config_e2e_boundary",
            &overlap.subject,
            overlap.message,
        ));
    }
    findings
}

/// Whether a project-relative path names a `.feature` file.
fn is_feature_file(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "feature")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &std::path::Path, relative: &str, content: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("a parent directory")).unwrap();
        std::fs::write(path, content).unwrap();
    }

    /// The three-key configuration with the entries this module's findings read.
    fn config(keep: &[&str], e2e: &[&str], source: &[&str]) -> String {
        let list = |paths: &[&str]| {
            paths
                .iter()
                .map(|path| format!("\"{path}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "keep: [{}]\ne2e: [{}]\nsource: [{}]\n",
            list(keep),
            list(e2e),
            list(source)
        )
    }

    fn findings(root: &std::path::Path) -> Vec<Finding> {
        let config = IseConfig::load(root)
            .expect("a readable configuration")
            .expect("a configuration");
        ise_config_findings(root, &config)
    }

    fn reports(found: &[Finding], title: &str) -> bool {
        found
            .iter()
            .any(|finding| finding.titles.iter().any(|candidate| candidate == title))
    }

    #[test]
    fn an_e2e_path_under_a_source_root_is_reported() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), "src/e2e/harness.py", "print('acceptance')\n");
        write(
            root.path(),
            "givn/ise.yaml",
            &config(&[], &["src/e2e"], &["src/**"]),
        );

        let found = findings(root.path());
        assert!(
            reports(
                &found,
                "the e2e path 'src/e2e' sits under the source root 'src/**'"
            ),
            "{found:#?}"
        );
    }

    #[test]
    fn a_feature_covered_by_a_keep_entry_is_not_reported_as_unretained() {
        let root = tempfile::tempdir().unwrap();
        write(
            root.path(),
            "assets/templates/spec.feature",
            "Feature: template\n",
        );
        write(
            root.path(),
            "givn/ise.yaml",
            &config(&["givn/specs/**", "assets/templates/**"], &[], &[]),
        );

        let found = findings(root.path());
        assert!(
            !reports(
                &found,
                "the .feature file matches no 'keep' entry; it is not retained by the Ise configuration"
            ),
            "{found:#?}"
        );
    }

    #[test]
    fn a_source_path_under_an_e2e_path_is_reported() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), "src/lib.rs", "pub fn helper() {}\n");
        write(
            root.path(),
            "givn/ise.yaml",
            &config(&[], &["."], &["src/**"]),
        );

        let found = findings(root.path());
        assert!(
            reports(&found, "the source root 'src' sits under the e2e path '.'"),
            "{found:#?}"
        );
    }

    #[test]
    fn a_feature_outside_every_keep_entry_is_reported_once() {
        let root = tempfile::tempdir().unwrap();
        write(
            root.path(),
            "givn/specs/billing.feature",
            "Feature: billing\n",
        );
        write(
            root.path(),
            "givn/ise.yaml",
            &config(&["givn/specs/orders/**"], &[], &[]),
        );

        let found = findings(root.path());
        assert!(
            reports(
                &found,
                "the .feature file matches no 'keep' entry; it is not retained by the Ise configuration"
            ),
            "{found:#?}"
        );
    }
}
