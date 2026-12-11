//! Review-context record for a change.
//!
//! The proposal records the requested review kind; the design review and the
//! review record the performed kind, the author, and the reviewer context.
//! The gate reads those records and never infers independence from other
//! markers. A change with no recorded kind keeps its previous gate result.
//! Recorded reviewer-context values are evidence; the gate does not compare
//! them with the author or with another record.

use anyhow::{Result, bail};
use std::path::Path;

/// How a change's review was performed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewKind {
    SelfReview,
    Independent,
}

impl ReviewKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::SelfReview => "self-review",
            Self::Independent => "independent",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "self-review" | "self review" => Some(Self::SelfReview),
            "independent" => Some(Self::Independent),
            _ => None,
        }
    }
}

/// One artifact's review record. Every field is optional so a legacy record
/// and a partially written record are distinguishable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewRecord {
    pub kind: Option<ReviewKind>,
    pub author: Option<String>,
    pub reviewer: Option<String>,
}

/// Remove fenced examples so a template scaffold never satisfies the gate.
fn strip_fenced_blocks(text: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn marker_value(line: &str, marker: &str) -> Option<String> {
    let trimmed = line.trim();
    let trimmed = trimmed.strip_prefix("- ").unwrap_or(trimmed);
    let trimmed = trimmed.trim_matches('*').trim();
    let value = trimmed.strip_prefix(marker)?;
    Some(
        value
            .trim_matches(|c: char| c == '*' || c == '`' || c.is_whitespace())
            .to_string(),
    )
}

fn parse_kind(value: &str, path: &Path) -> Result<ReviewKind> {
    ReviewKind::parse(value).ok_or_else(|| {
        anyhow::anyhow!(
            "{}: 'Review kind: {value}' is not valid — use 'Review kind: self-review' or 'Review kind: independent'",
            path.display()
        )
    })
}

/// Parse one artifact's review record. A missing file yields the default
/// empty record; a malformed value is an error.
pub fn parse(path: &Path) -> Result<ReviewRecord> {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Ok(ReviewRecord::default());
    };
    let text = strip_fenced_blocks(&raw);
    let mut record = ReviewRecord::default();
    for line in text.lines() {
        if let Some(value) = marker_value(line, "Review kind:") {
            record.kind = Some(parse_kind(&value, path)?);
        } else if let Some(value) = marker_value(line, "Author:") {
            record.author = non_empty(value);
        } else if let Some(value) = marker_value(line, "Reviewer context:") {
            record.reviewer = non_empty(value);
        }
    }
    Ok(record)
}

fn non_empty(value: String) -> Option<String> {
    let value = value.trim().to_string();
    (!value.is_empty()).then_some(value)
}

fn required(value: Option<&str>, field: &str, path: &Path) -> Result<String> {
    value.map(str::to_string).ok_or_else(|| {
        anyhow::anyhow!(
            "{} is missing '{}' — record the review context",
            path.display(),
            field
        )
    })
}

/// Validate the review-context records for one change.
pub fn check(change_dir: &Path) -> Result<()> {
    let proposal_path = change_dir.join("proposal.md");
    let design_review_path = change_dir.join("design-review.md");
    let review_path = change_dir.join("review.md");

    let review = match std::fs::read_to_string(&review_path) {
        Ok(_) => parse(&review_path)?,
        Err(_) => return Ok(()),
    };
    let proposal = parse(&proposal_path)?;
    let design_review = if design_review_path.exists() {
        Some(parse(&design_review_path)?)
    } else {
        None
    };

    // Legacy records: neither the proposal nor the review recorded a kind.
    if proposal.kind.is_none() && review.kind.is_none() {
        return Ok(());
    }

    let Some(review_kind) = review.kind else {
        if proposal.kind == Some(ReviewKind::Independent) {
            bail!(
                "independent review is required: the proposal records Review kind: independent, but review.md does not record a Review kind"
            );
        }
        // A proposal that records the default self-review, or a legacy
        // proposal with no kind, accepts a review record that omits the kind.
        // The gate never infers independence from that absence.
        return Ok(());
    };

    if let Some(requested) = proposal.kind
        && requested != review_kind
    {
        if requested == ReviewKind::Independent {
            bail!(
                "independent review is required: the proposal records Review kind: independent, but review.md records Review kind: {}",
                review_kind.label()
            );
        }
        bail!(
            "review.md records Review kind: {}, but the proposal records Review kind: {} — record the requested kind in the proposal",
            review_kind.label(),
            requested.label()
        );
    }

    required(review.author.as_deref(), "Author:", &review_path)?;
    required(
        review.reviewer.as_deref(),
        "Reviewer context:",
        &review_path,
    )?;

    if review_kind == ReviewKind::Independent {
        if let Some(design) = &design_review {
            match design.kind {
                Some(ReviewKind::Independent) => {}
                Some(other) => bail!(
                    "design-review.md and review.md must record one review context for an independent review: design-review.md records Review kind: {}, review.md records Review kind: independent",
                    other.label()
                ),
                None => bail!(
                    "design-review.md must record 'Review kind: independent' and 'Reviewer context:' — design review and final review share one review context"
                ),
            }
            required(
                design.reviewer.as_deref(),
                "Reviewer context:",
                &design_review_path,
            )?;
        }
    } else {
        if let Some(design) = &design_review {
            match design.kind {
                Some(ReviewKind::Independent) => bail!(
                    "design-review.md records Review kind: independent, but review.md records Review kind: self-review — one review context must cover both"
                ),
                Some(ReviewKind::SelfReview) => {
                    required(
                        design.reviewer.as_deref(),
                        "Reviewer context:",
                        &design_review_path,
                    )?;
                }
                None => {}
            }
        }
    }

    Ok(())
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
            error
                .to_string()
                .contains("but review.md does not record a Review kind"),
            "{error}"
        );
    }

    #[test]
    fn self_review_proposal_accepts_a_review_without_a_kind() {
        let dir = temp_change("self-review-without-kind");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(&dir, "review.md", None, Some("agent"), Some("agent"));
        assert!(check(&dir).is_ok());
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

    #[test]
    fn empty_or_decorated_marker_values_are_refused() {
        for (index, (author, reviewer, field)) in [
            (None, Some("agent"), "Author:"),
            (Some("   "), Some("agent"), "Author:"),
            (Some("**"), Some("agent"), "Author:"),
            (Some("agent"), None, "Reviewer context:"),
            (Some("agent"), Some("   "), "Reviewer context:"),
            (Some("agent"), Some("` `"), "Reviewer context:"),
        ]
        .into_iter()
        .enumerate()
        {
            let dir = temp_change(&format!("empty-marker-{index}"));
            record(&dir, "proposal.md", Some("self-review"), None, None);
            record(&dir, "review.md", Some("self-review"), author, reviewer);
            let error = check(&dir).expect_err("the empty marker is refused");
            assert!(
                error.to_string().contains(field),
                "expected '{field}' in: {error}"
            );
            assert!(
                error
                    .to_string()
                    .contains(&dir.join("review.md").display().to_string()),
                "expected the review path in: {error}"
            );
        }
    }

    #[test]
    fn empty_duplicate_marker_clears_the_previous_value() {
        let dir = temp_change("empty-duplicate");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        std::fs::write(
            dir.join("review.md"),
            "Review kind: self-review\nAuthor: agent\nReviewer context: reviewer-one\nReviewer context:\n",
        )
        .expect("write review");
        let error = check(&dir).expect_err("the last marker is empty");
        assert!(error.to_string().contains("Reviewer context:"), "{error}");
    }

    #[test]
    fn kind_vocabulary_is_case_insensitive_and_accepts_self_review() {
        for (index, kind) in ["self review", "Self Review", "SELF-REVIEW"]
            .into_iter()
            .enumerate()
        {
            let dir = temp_change(&format!("kind-self-{index}"));
            record(&dir, "proposal.md", Some(kind), None, None);
            record(&dir, "review.md", Some(kind), Some("agent"), Some("agent"));
            assert!(check(&dir).is_ok(), "{kind} must be accepted");
        }
        for (index, kind) in ["Independent", "INDEPENDENT"].into_iter().enumerate() {
            let dir = temp_change(&format!("kind-independent-{index}"));
            record(&dir, "proposal.md", Some(kind), None, None);
            record(
                &dir,
                "review.md",
                Some(kind),
                Some("agent"),
                Some("reviewer"),
            );
            assert!(check(&dir).is_ok(), "{kind} must be accepted");
        }
    }

    #[test]
    fn self_review_proposal_rejects_an_independent_final_review() {
        let dir = temp_change("proposal-self-review-independent");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(
            &dir,
            "review.md",
            Some("independent"),
            Some("agent"),
            Some("reviewer-one"),
        );
        let error = check(&dir).expect_err("the proposal requests self-review");
        assert!(
            error
                .to_string()
                .contains("record the requested kind in the proposal"),
            "{error}"
        );
    }

    #[test]
    fn independent_proposal_rejects_a_self_review() {
        let dir = temp_change("proposal-independent-self");
        record(&dir, "proposal.md", Some("independent"), None, None);
        record(
            &dir,
            "review.md",
            Some("self-review"),
            Some("agent"),
            Some("agent"),
        );
        let error = check(&dir).expect_err("the proposal requests independent review");
        assert!(
            error
                .to_string()
                .contains("but review.md records Review kind: self-review"),
            "{error}"
        );
    }

    #[test]
    fn independent_final_review_with_legacy_proposal_requires_an_independent_design_review() {
        for (index, design_kind, expected) in [
            (
                0,
                Some("self-review"),
                "one review context for an independent review",
            ),
            (
                1,
                None,
                "design review and final review share one review context",
            ),
        ] {
            let dir = temp_change(&format!("legacy-independent-final-{index}"));
            record(
                &dir,
                "design-review.md",
                design_kind,
                Some("agent"),
                Some("agent"),
            );
            record(
                &dir,
                "review.md",
                Some("independent"),
                Some("agent"),
                Some("reviewer-one"),
            );
            let error = check(&dir)
                .expect_err("the independent final review needs an independent design review");
            assert!(error.to_string().contains(expected), "{error}");
        }
    }

    #[test]
    fn legacy_final_review_without_kind_keeps_the_previous_result() {
        let dir = temp_change("legacy-final-no-kind");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(
            &dir,
            "design-review.md",
            Some("independent"),
            Some("agent"),
            None,
        );
        record(&dir, "review.md", None, None, None);
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn unreadable_review_record_is_ignored() {
        let dir = temp_change("unreadable-review");
        std::fs::create_dir(dir.join("review.md")).expect("create review directory");
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn unreadable_proposal_record_is_treated_as_legacy() {
        let dir = temp_change("unreadable-proposal");
        std::fs::create_dir(dir.join("proposal.md")).expect("create proposal directory");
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
    fn invalid_kind_refusal_names_the_record_path() {
        let dir = temp_change("invalid-kind-path");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(
            &dir,
            "review.md",
            Some("peer"),
            Some("agent"),
            Some("agent"),
        );
        let error = check(&dir).expect_err("the kind is malformed");
        let text = error.to_string();
        assert!(
            text.contains(&dir.join("review.md").display().to_string()),
            "{error}"
        );
        assert!(text.contains("'Review kind: peer' is not valid"), "{error}");
    }

    #[test]
    fn missing_field_refusal_names_the_full_review_path() {
        let dir = temp_change("missing-field-path");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(&dir, "review.md", Some("self-review"), None, Some("agent"));
        let error = check(&dir).expect_err("the author is missing");
        let text = error.to_string();
        assert!(
            text.contains(&dir.join("review.md").display().to_string()),
            "{error}"
        );
        assert!(text.contains("'Author:'"), "{error}");
    }

    #[test]
    fn self_review_accepts_a_reviewer_context_that_differs_from_the_author() {
        let dir = temp_change("self-different-context");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(
            &dir,
            "design-review.md",
            Some("self-review"),
            Some("agent"),
            Some("agent"),
        );
        record(
            &dir,
            "review.md",
            Some("self-review"),
            Some("agent"),
            Some("reviewer-one"),
        );
        assert!(check(&dir).is_ok());
    }

    #[test]
    fn self_review_design_review_may_record_a_different_context() {
        let dir = temp_change("self-different-design-context");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        record(
            &dir,
            "design-review.md",
            Some("self-review"),
            Some("agent"),
            Some("reviewer-one"),
        );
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
    fn html_comment_markers_follow_the_previous_parser() {
        let dir = temp_change("comment-markers");
        record(&dir, "proposal.md", Some("self-review"), None, None);
        std::fs::write(
            dir.join("review.md"),
            "<!--\nReview kind: peer\nAuthor: agent\nReviewer context: agent\n-->\n",
        )
        .expect("write review");
        let error = check(&dir).expect_err("the comment text is parsed");
        assert!(error.to_string().contains("peer"), "{error}");
    }

    #[test]
    fn parse_strips_marker_decoration() {
        let dir = temp_change("parse-decoration");
        let path = dir.join("review.md");
        std::fs::write(
            &path,
            "**Review kind:** `Independent`\n**Author:** `agent`\n**Reviewer context:** `reviewer`\n",
        )
        .expect("write review");
        let record = parse(&path).expect("parse review");
        assert_eq!(record.kind, Some(ReviewKind::Independent));
        assert_eq!(record.author.as_deref(), Some("agent"));
        assert_eq!(record.reviewer.as_deref(), Some("reviewer"));
    }

    #[test]
    fn missing_file_parses_as_the_default_record() {
        let dir = temp_change("parse-missing");
        let record = parse(&dir.join("missing.md")).expect("parse missing file");
        assert_eq!(record, ReviewRecord::default());
    }
}
