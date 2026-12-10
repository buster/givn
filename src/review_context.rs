//! Completed-review check for a change's review record.
//!
//! The gate reads `review.md`, `proposal.md`, and `design-review.md` from one
//! change directory and refuses inconsistent or incomplete review records. It
//! compares the recorded review kinds; recorded reviewer-context values are
//! never compared with each other or with the author.

use std::path::Path;

use anyhow::{Result, bail};

/// The review kind a record names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewKind {
    SelfReview,
    Independent,
}

impl ReviewKind {
    fn label(self) -> &'static str {
        match self {
            ReviewKind::SelfReview => "self-review",
            ReviewKind::Independent => "independent",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value.trim() {
            "self-review" => Ok(ReviewKind::SelfReview),
            "independent" => Ok(ReviewKind::Independent),
            other => bail!(
                "review record names an unknown 'Review kind: {other}' — use 'self-review' or 'independent'"
            ),
        }
    }
}

/// The review record a document carries. Every field is optional so a legacy
/// record without a kind keeps its previous result.
#[derive(Debug, Default)]
struct ReviewRecord {
    kind: Option<ReviewKind>,
    author: Option<String>,
    reviewer: Option<String>,
}

/// Check one change directory's completed-review record.
pub fn check(change_dir: &Path) -> Result<()> {
    let Some(review) = read(&change_dir.join("review.md"))? else {
        return Ok(());
    };
    let proposal = read(&change_dir.join("proposal.md"))?.unwrap_or_default();
    let design = read(&change_dir.join("design-review.md"))?;

    if proposal.kind.is_none() && review.kind.is_none() {
        return Ok(());
    }
    if proposal.kind == Some(ReviewKind::Independent) {
        require_independent_review(&review)?;
    }
    if review.kind.is_some() {
        required("review.md", review.author.as_deref(), "Author")?;
        required("review.md", review.reviewer.as_deref(), "Reviewer context")?;
    }
    if let Some(design) = &design {
        check_design_review(&proposal, &review, design)?;
    }
    Ok(())
}

/// An independent request accepts only a review that records the same kind.
fn require_independent_review(review: &ReviewRecord) -> Result<()> {
    match review.kind {
        Some(ReviewKind::Independent) => Ok(()),
        Some(kind) => bail!(
            "independent review is required: review.md records 'Review kind: {}', not 'Review kind: independent'",
            kind.label()
        ),
        None => {
            bail!("independent review is required: review.md records no 'Review kind: independent'")
        }
    }
}

/// The one design-review block: the recorded kinds must agree, and a design
/// review that names a kind must record its reviewer context.
fn check_design_review(
    proposal: &ReviewRecord,
    review: &ReviewRecord,
    design: &ReviewRecord,
) -> Result<()> {
    if proposal.kind == Some(ReviewKind::Independent) {
        match design.kind {
            Some(ReviewKind::Independent) => {}
            Some(kind) => bail!(
                "design-review.md and review.md must record one review context for an independent review: design-review.md records Review kind: {}, review.md records Review kind: independent",
                kind.label()
            ),
            None => bail!(
                "design-review.md must record 'Review kind: independent' and 'Reviewer context:' — design review and final review share one review context"
            ),
        }
    } else if design.kind == Some(ReviewKind::Independent)
        && review.kind == Some(ReviewKind::SelfReview)
    {
        bail!(
            "design-review.md records Review kind: independent, but review.md records Review kind: self-review — one review context must cover both"
        );
    }
    if design.kind.is_some() {
        required(
            "design-review.md",
            design.reviewer.as_deref(),
            "Reviewer context",
        )?;
    }
    Ok(())
}

/// A marker the record must carry. The value is never returned: nothing in
/// this module compares a recorded context.
fn required(path: &str, value: Option<&str>, field: &str) -> Result<()> {
    if value.is_none() {
        bail!("{path} is missing '{field}' — record the review context");
    }
    Ok(())
}

/// Read and parse one document; an absent file yields `None`.
fn read(path: &Path) -> Result<Option<ReviewRecord>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(parse(&text)?)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            Err(error).map_err(|error| anyhow::anyhow!("read '{}': {error}", path.display()))
        }
    }
}

/// Parse the review markers out of the document's actual text. Fenced blocks
/// and HTML comments are examples, not records.
fn parse(text: &str) -> Result<ReviewRecord> {
    let kind = marker_value(text, "Review kind:")
        .map(|value| ReviewKind::parse(&value))
        .transpose()?;
    Ok(ReviewRecord {
        kind,
        author: marker_value(text, "Author:"),
        reviewer: marker_value(text, "Reviewer context:"),
    })
}

/// The last actual line carrying `marker`, with the marker removed. A record
/// appended to a template overrides the template's example line.
fn marker_value(text: &str, marker: &str) -> Option<String> {
    let actual = crate::state::actual_markdown(text);
    actual.lines().rev().find_map(|line| {
        line.trim()
            .trim_matches(['*', '_', '`', '-', ' '])
            .strip_prefix(marker)
            .map(|value| value.trim().trim_matches(['*', '_', '`', ' ']).to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_change(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("givn-review-context-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create change dir");
        dir
    }

    fn record(
        dir: &Path,
        file: &str,
        kind: Option<&str>,
        author: Option<&str>,
        reviewer: Option<&str>,
    ) {
        let mut text = String::new();
        if let Some(kind) = kind {
            text.push_str(&format!("Review kind: {kind}\n"));
        }
        if let Some(author) = author {
            text.push_str(&format!("Author: {author}\n"));
        }
        if let Some(reviewer) = reviewer {
            text.push_str(&format!("Reviewer context: {reviewer}\n"));
        }
        std::fs::write(dir.join(file), text).expect("write record");
    }

    #[test]
    fn missing_review_file_is_ignored() {
        let dir = temp_change("missing-review");
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn legacy_record_without_kinds_is_ignored() {
        let dir = temp_change("legacy");
        record(&dir, "proposal.md", None, None, None);
        record(&dir, "review.md", None, None, None);
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn fenced_examples_are_ignored() {
        let dir = temp_change("fenced");
        std::fs::write(
            dir.join("review.md"),
            "```text\nReview kind: independent\nAuthor: agent\nReviewer context: agent\n```\n",
        )
        .expect("write review");
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn invalid_kind_is_named() {
        let dir = temp_change("invalid-kind");
        record(
            &dir,
            "review.md",
            Some("peer"),
            Some("agent"),
            Some("agent"),
        );
        let error = check(&dir).expect_err("an unknown kind is refused");
        assert!(error.to_string().contains("peer"), "{error}");
    }

    #[test]
    fn independent_proposal_rejects_a_review_without_a_kind() {
        let dir = temp_change("independent-without-kind");
        record(&dir, "proposal.md", Some("independent"), None, None);
        record(&dir, "review.md", None, Some("agent"), Some("agent"));
        let error = check(&dir).expect_err("an independent request needs the kind");
        assert!(
            error.to_string().contains("independent review is required"),
            "{error}"
        );
    }

    #[test]
    fn named_kind_requires_author_and_reviewer_context() {
        for kind in ["self-review", "independent"] {
            for (author, reviewer, field) in [
                (None, Some("agent"), "Author"),
                (Some("agent"), None, "Reviewer context"),
            ] {
                let dir = temp_change(&format!("missing-{kind}-{field}"));
                record(&dir, "proposal.md", Some(kind), None, None);
                record(&dir, "review.md", Some(kind), author, reviewer);
                let error = check(&dir).expect_err("the missing field is refused");
                assert!(
                    error.to_string().contains(field),
                    "expected '{field}' in: {error}"
                );
            }
        }
    }

    #[test]
    fn design_review_with_a_kind_requires_a_reviewer_context() {
        for kind in ["self-review", "independent"] {
            let dir = temp_change(&format!("design-missing-{kind}"));
            record(&dir, "proposal.md", Some(kind), None, None);
            record(&dir, "design-review.md", Some(kind), Some("agent"), None);
            record(&dir, "review.md", Some(kind), Some("agent"), Some("agent"));
            let error = check(&dir).expect_err("the missing context is refused");
            assert!(error.to_string().contains("Reviewer context"), "{error}");
        }
    }

    #[test]
    fn independent_proposal_rejects_a_design_review_without_a_kind() {
        let dir = temp_change("independent-design-without-kind");
        record(&dir, "proposal.md", Some("independent"), None, None);
        record(&dir, "design-review.md", None, Some("agent"), None);
        record(
            &dir,
            "review.md",
            Some("independent"),
            Some("agent"),
            Some("agent"),
        );
        let error = check(&dir).expect_err("an independent request needs the kind");
        assert!(
            error
                .to_string()
                .contains("design review and final review share one review context"),
            "{error}"
        );
    }

    #[test]
    fn design_review_without_a_kind_needs_no_reviewer_context() {
        let dir = temp_change("design-no-kind");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(&dir, "design-review.md", None, Some("agent"), None);
        record(
            &dir,
            "review.md",
            Some("self-review"),
            Some("agent"),
            Some("agent"),
        );
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn matching_context_values_are_accepted() {
        let dir = temp_change("matching-values");
        record(&dir, "proposal.md", Some("independent"), None, None);
        record(
            &dir,
            "design-review.md",
            Some("independent"),
            Some("agent"),
            Some("agent"),
        );
        record(
            &dir,
            "review.md",
            Some("independent"),
            Some("agent"),
            Some("agent"),
        );
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn differing_context_values_are_accepted() {
        let dir = temp_change("differing-values");
        record(&dir, "proposal.md", Some("independent"), None, None);
        record(
            &dir,
            "design-review.md",
            Some("independent"),
            Some("agent"),
            Some("reviewer-one"),
        );
        record(
            &dir,
            "review.md",
            Some("independent"),
            Some("agent"),
            Some("reviewer-two"),
        );
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn inconsistent_design_kind_is_refused() {
        let dir = temp_change("inconsistent-kind");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(
            &dir,
            "design-review.md",
            Some("independent"),
            Some("agent"),
            Some("agent"),
        );
        record(
            &dir,
            "review.md",
            Some("self-review"),
            Some("agent"),
            Some("agent"),
        );
        let error = check(&dir).expect_err("the kinds disagree");
        assert!(error.to_string().contains("Review kind"), "{error}");
    }
}
