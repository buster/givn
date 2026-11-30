//! Repository invariant: every active ADR starts with closed YAML frontmatter.

#[allow(dead_code)]
mod common;

use std::fs;

#[test]
fn active_adr_frontmatter_is_closed() {
    let directory = common::repo_path("docs/arc42/adr");
    let mut adrs: Vec<_> = fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("read {}: {error}", directory.display()))
        .map(|entry| entry.expect("read ADR directory entry").path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("ADR-") && name.ends_with(".md"))
        })
        .collect();
    adrs.sort();

    assert!(
        !adrs.is_empty(),
        "no active ADRs found under {}",
        directory.display()
    );

    for path in adrs {
        let content = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let mut lines = content.lines();
        assert_eq!(
            lines.next(),
            Some("---"),
            "{} must open its frontmatter with a --- line",
            path.display()
        );
        assert!(
            lines.any(|line| line == "---"),
            "{} must close its frontmatter with a second --- line",
            path.display()
        );
    }
}
