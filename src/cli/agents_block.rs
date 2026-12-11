use anyhow::Result;
/// Generic manager for fenced `<!-- givn:begin:<name> -->` /
/// `<!-- givn:end:<name> -->` blocks inside a project file.
///
/// givn owns exactly the content between its own markers and never touches
/// anything else in the file. Multiple named blocks can coexist in the same
/// file; each is independent.
use std::path::Path;

/// Ensure a named block is present in the given file with the given body.
/// Creates the file if it does not exist. Idempotent: re-running with the
/// same body is a no-op; re-running with a changed body updates only that block.
pub fn apply(path: &Path, name: &str, body: &str) -> Result<()> {
    let existing = if path.exists() {
        std::fs::read_to_string(path)?
    } else {
        String::new()
    };

    let updated = upsert_block(&existing, name, body.trim_end());
    if updated != existing {
        std::fs::write(path, updated)?;
    }
    Ok(())
}

/// Ensure a named block appears directly below the first level-one Markdown
/// heading. Existing blocks are moved there before their body is replaced.
/// If no heading exists, the block is placed at the beginning of the file.
pub fn apply_after_title(path: &Path, name: &str, body: &str) -> Result<()> {
    let existing = if path.exists() {
        std::fs::read_to_string(path)?
    } else {
        String::new()
    };

    let updated = upsert_after_title(&existing, name, body.trim_end());
    if updated != existing {
        std::fs::write(path, updated)?;
    }
    Ok(())
}

/// Ensure a named block is present without moving an existing one. A missing
/// block is placed directly below the first level-one heading, or at the top
/// of the file when no heading exists. An existing block is replaced in
/// place, so its position and every surrounding byte survive.
pub fn apply_after_title_if_absent(path: &Path, name: &str, body: &str) -> Result<()> {
    let existing = if path.exists() {
        std::fs::read_to_string(path)?
    } else {
        String::new()
    };

    let updated = upsert_after_title_if_absent(&existing, name, body.trim_end());
    if updated != existing {
        std::fs::write(path, updated)?;
    }
    Ok(())
}

/// Remove a named block from the given file. Leaves all other content
/// untouched, including any other named block. If the file becomes empty as a
/// result AND it contained nothing but givn-managed blocks (i.e. no user
/// content was ever added), delete the file. Otherwise leave it, even if
/// empty — an empty file the user created is still theirs.
pub fn remove(path: &Path, name: &str) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }

    let existing = std::fs::read_to_string(path)?;
    let updated = remove_block(&existing, name);

    if updated.trim().is_empty() && only_ever_contained_block(&existing, name) {
        std::fs::remove_file(path)?;
    } else if updated != existing {
        std::fs::write(path, updated)?;
    }
    Ok(())
}

fn begin_marker(name: &str) -> String {
    format!("<!-- givn:begin:{name} -->")
}

fn end_marker(name: &str) -> String {
    format!("<!-- givn:end:{name} -->")
}

/// Insert or replace the named block in `content`. If the block markers
/// already exist, the content between them is replaced in place (surrounding
/// text untouched). If the markers do not exist, the block is appended at
/// the end (preceded by a blank line if `content` is non-empty).
fn upsert_block(content: &str, name: &str, body: &str) -> String {
    let begin = begin_marker(name);
    let end = end_marker(name);
    let block = format!("{begin}\n{body}\n{end}");

    if let Some((before, after)) = split_on_block(content, &begin, &end) {
        format!("{before}{block}{after}")
    } else if content.trim().is_empty() {
        format!("{block}\n")
    } else {
        let sep = if content.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        format!("{content}{sep}{block}\n")
    }
}

fn upsert_after_title(content: &str, name: &str, body: &str) -> String {
    let content = remove_block(content, name);
    let begin = begin_marker(name);
    let end = end_marker(name);
    let block = format!("{begin}\n{body}\n{end}");

    let Some(title_end) = first_title_end(&content) else {
        // Without a leading H1 the block goes at the very top; trim the
        // leading newlines so repeated refreshes cannot accumulate blank
        // lines between the block and the rest of the file.
        let rest = content.trim_start_matches('\n');
        if rest.trim().is_empty() {
            return format!("{block}\n");
        }
        return format!("{block}\n\n{rest}");
    };

    let before = content[..title_end].trim_end_matches('\n');
    let after = content[title_end..].trim_start_matches('\n');
    if after.is_empty() {
        format!("{before}\n\n{block}\n")
    } else {
        format!("{before}\n\n{block}\n\n{after}")
    }
}

fn upsert_after_title_if_absent(content: &str, name: &str, body: &str) -> String {
    let begin = begin_marker(name);
    let end = end_marker(name);
    if split_on_block(content, &begin, &end).is_some() {
        upsert_block(content, name, body)
    } else {
        upsert_after_title(content, name, body)
    }
}

fn first_title_end(content: &str) -> Option<usize> {
    let mut offset = 0;
    let mut in_fence = false;
    for line in content.split_inclusive('\n') {
        let title = line.trim_end_matches(['\r', '\n']);
        let trimmed = title.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
        } else if !in_fence && trimmed.starts_with("# ") {
            return Some(offset + line.len());
        }
        offset += line.len();
    }
    if !content.is_empty() {
        let title = content[offset..].trim_end_matches(['\r', '\n']);
        if !in_fence && title.trim_start().starts_with("# ") {
            return Some(content.len());
        }
    }
    None
}

/// Remove the named block (and one adjacent blank line, if any) from `content`.
/// Surrounding content is preserved exactly.
pub fn remove_block(content: &str, name: &str) -> String {
    let begin = begin_marker(name);
    let end = end_marker(name);

    let Some((before, after)) = split_on_block(content, &begin, &end) else {
        return content.to_string();
    };

    // Trim exactly one trailing blank line from `before` and one leading
    // blank line from `after`, so removing the block doesn't leave a gap.
    let before = match before.strip_suffix("\n\n") {
        Some(s) => format!("{s}\n"),
        None => before.to_string(),
    };
    let after = after.strip_prefix('\n').unwrap_or(after);

    format!("{before}{after}")
}

/// Find the byte ranges before/after a named block's markers, if present.
/// Returns `(before, after)` where `before` includes everything up to and
/// including the character preceding `begin`, and `after` includes
/// everything from the character following `end` onward.
fn split_on_block<'a>(content: &'a str, begin: &str, end: &str) -> Option<(&'a str, &'a str)> {
    let start = content.find(begin)?;
    let rest = &content[start..];
    let end_rel = rest.find(end)?;
    let end_abs = start + end_rel + end.len();
    Some((&content[..start], &content[end_abs..]))
}

/// True if `content`, once the named block is stripped, is empty — meaning
/// the file (as it existed before this removal) contained nothing but that
/// block and possibly surrounding whitespace. Used to decide whether givn
/// may delete the file on `remove`.
fn only_ever_contained_block(content: &str, name: &str) -> bool {
    remove_block(content, name).trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_creates_block_in_empty_content() {
        let result = upsert_block("", "example", "BODY TEXT");
        assert_eq!(
            result,
            "<!-- givn:begin:example -->\nBODY TEXT\n<!-- givn:end:example -->\n"
        );
    }

    #[test]
    fn upsert_appends_block_after_existing_content() {
        let existing = "# AGENTS.md\n\nSome user content.\n";
        let result = upsert_block(existing, "example", "BODY TEXT");
        assert!(result.starts_with(existing));
        assert!(
            result.contains("<!-- givn:begin:example -->\nBODY TEXT\n<!-- givn:end:example -->")
        );
    }

    #[test]
    fn apply_after_title_places_block_under_first_heading() {
        let result = upsert_after_title("# Title\n\nContent.\n", "coverage-badge", "BADGES");
        assert_eq!(
            result,
            "# Title\n\n<!-- givn:begin:coverage-badge -->\nBADGES\n<!-- givn:end:coverage-badge -->\n\nContent.\n"
        );
    }

    #[test]
    fn apply_after_title_replaces_and_moves_existing_block() {
        let existing = "# Title\n\nContent.\n\n<!-- givn:begin:coverage-badge -->\nOLD\n<!-- givn:end:coverage-badge -->\n";
        let result = upsert_after_title(existing, "coverage-badge", "NEW");
        assert_eq!(
            result,
            "# Title\n\n<!-- givn:begin:coverage-badge -->\nNEW\n<!-- givn:end:coverage-badge -->\n\nContent.\n"
        );
    }

    #[test]
    fn apply_after_title_inserts_at_top_without_heading() {
        let result = upsert_after_title("Intro\n", "coverage-badge", "BADGES");
        assert_eq!(
            result,
            "<!-- givn:begin:coverage-badge -->\nBADGES\n<!-- givn:end:coverage-badge -->\n\nIntro\n"
        );
    }

    #[test]
    fn apply_after_title_is_stable_without_a_heading() {
        let first = upsert_after_title("Intro\n", "coverage-badge", "BADGES");
        let second = upsert_after_title(&first, "coverage-badge", "BADGES");
        assert_eq!(first, second, "refresh must not accumulate blank lines");
        assert!(second.contains("<!-- givn:end:coverage-badge -->\n\nIntro\n"));
    }

    #[test]
    fn apply_after_title_ignores_headings_inside_fenced_code() {
        let content = "```\n# Not a title\n```\n\nContent\n";
        let result = upsert_after_title(content, "coverage-badge", "BADGES");
        assert!(result.starts_with("<!-- givn:begin:coverage-badge -->"));
    }

    #[test]
    fn apply_after_title_if_absent_places_new_block_under_first_heading() {
        let content = "# Title\n\nContent.\n";
        let result = upsert_after_title_if_absent(content, "givn-project", "BODY");
        assert_eq!(
            result,
            "# Title\n\n<!-- givn:begin:givn-project -->\nBODY\n<!-- givn:end:givn-project -->\n\nContent.\n"
        );
    }

    #[test]
    fn apply_after_title_if_absent_keeps_existing_block_in_place() {
        let existing = "# Title\n\nArchitecture note.\n\n<!-- givn:begin:givn-project -->\nOLD\n<!-- givn:end:givn-project -->\n\nReview note.\n";
        let result = upsert_after_title_if_absent(existing, "givn-project", "NEW");
        assert_eq!(
            result,
            "# Title\n\nArchitecture note.\n\n<!-- givn:begin:givn-project -->\nNEW\n<!-- givn:end:givn-project -->\n\nReview note.\n"
        );
    }

    #[test]
    fn apply_after_title_if_absent_places_a_new_block_at_the_top_without_heading() {
        let result = upsert_after_title_if_absent("Intro\n", "givn-project", "BODY");
        assert_eq!(
            result,
            "<!-- givn:begin:givn-project -->\nBODY\n<!-- givn:end:givn-project -->\n\nIntro\n"
        );
    }

    #[test]
    fn apply_after_title_if_absent_is_idempotent() {
        let once = upsert_after_title_if_absent("Intro\n", "givn-project", "BODY");
        let twice = upsert_after_title_if_absent(&once, "givn-project", "BODY");
        assert_eq!(once, twice, "refresh must not move an existing block");
    }

    #[test]
    fn apply_after_title_if_absent_ignores_headings_inside_fenced_code() {
        let content = "```\n# Not a title\n```\n\nContent\n";
        let result = upsert_after_title_if_absent(content, "givn-project", "BODY");
        assert!(result.starts_with("<!-- givn:begin:givn-project -->"));
    }

    #[test]
    fn upsert_replaces_existing_block_in_place() {
        let existing = "# AGENTS.md\n\n<!-- givn:begin:example -->\nOLD TEXT\n<!-- givn:end:example -->\n\nAfter block.\n";
        let result = upsert_block(existing, "example", "NEW TEXT");
        assert!(result.contains("NEW TEXT"));
        assert!(!result.contains("OLD TEXT"));
        assert!(result.starts_with("# AGENTS.md\n\n"));
        assert!(result.ends_with("After block.\n"));
    }

    #[test]
    fn upsert_is_idempotent() {
        let once = upsert_block("# AGENTS.md\n", "example", "BODY TEXT");
        let twice = upsert_block(&once, "example", "BODY TEXT");
        assert_eq!(once, twice);
    }

    #[test]
    fn upsert_never_touches_unrelated_blocks() {
        let existing = "<!-- givn:begin:other -->\nOTHER\n<!-- givn:end:other -->\n";
        let result = upsert_block(existing, "example", "BODY TEXT");
        assert!(result.contains("<!-- givn:begin:other -->\nOTHER\n<!-- givn:end:other -->"));
        assert!(result.contains("example"));
    }

    #[test]
    fn two_named_blocks_coexist_independently() {
        let content = upsert_block("", "givn-project", "PROJECT HINT");
        let content = upsert_block(&content, "communication-policy", "POLICY TEXT");
        assert!(content.contains("PROJECT HINT"));
        assert!(content.contains("POLICY TEXT"));

        let removed_one = remove_block(&content, "communication-policy");
        assert!(removed_one.contains("PROJECT HINT"));
        assert!(!removed_one.contains("POLICY TEXT"));
    }

    #[test]
    fn remove_strips_block_and_preserves_surrounding_content() {
        let existing = "# AGENTS.md\n\nUser content before.\n\n<!-- givn:begin:example -->\nBODY TEXT\n<!-- givn:end:example -->\n\nUser content after.\n";
        let result = remove_block(existing, "example");
        assert!(result.contains("User content before."));
        assert!(result.contains("User content after."));
        assert!(!result.contains("BODY TEXT"));
        assert!(!result.contains("givn:begin:example"));
    }

    #[test]
    fn remove_on_content_without_block_is_noop() {
        let existing = "# AGENTS.md\n\nNo block here.\n";
        let result = remove_block(existing, "example");
        assert_eq!(result, existing);
    }

    #[test]
    fn only_ever_contained_block_true_for_block_only_file() {
        let content = "<!-- givn:begin:example -->\nBODY TEXT\n<!-- givn:end:example -->\n";
        assert!(only_ever_contained_block(content, "example"));
    }

    #[test]
    fn only_ever_contained_block_false_when_user_content_present() {
        let content =
            "# My AGENTS.md\n\n<!-- givn:begin:example -->\nBODY TEXT\n<!-- givn:end:example -->\n";
        assert!(!only_ever_contained_block(content, "example"));
    }
}
