//! Add project-specific outlines to the document catalog.

use anyhow::{Result, ensure};
use error::Error;
use std::collections::BTreeSet;

pub(super) const MAX_CHARS: usize = 100_000;

/// A project document template.
#[derive(clap::Args, serde::Deserialize, schemars::JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTemplate {
    /// Unique template slug.
    #[arg(long)]
    pub id: String,
    /// Short explanation of when to use this template.
    #[arg(long)]
    pub description: String,
    /// Initial Markdown, including the title and any required section headings.
    #[arg(long)]
    pub starter: String,
    /// Required level-two headings in order, without the Markdown prefix.
    #[arg(long = "section")]
    #[serde(default)]
    pub sections: Vec<String>,
    /// Writing rules for authors and reviewers, one per line. Sections and limits are checked on save.
    #[arg(long = "rule")]
    #[serde(default)]
    pub rules: Vec<String>,
    /// Maximum document length in characters (1 to 100000, default 100000).
    #[arg(long)]
    pub max_chars: Option<usize>,
}

impl CreateTemplate {
    pub(super) fn outline(
        id: &str,
        description: &str,
        starter: &str,
        sections: &[&str],
        rules: &[&str],
    ) -> Self {
        Self {
            id: id.into(),
            description: description.into(),
            starter: starter.into(),
            sections: sections.iter().map(|s| (*s).into()).collect(),
            rules: rules.iter().map(|s| (*s).into()).collect(),
            max_chars: None,
        }
    }

    pub(super) fn goal() -> Self {
        let sections =
            ["Business case", "Essential now", "Exclusions", "Economics", "Growth", "Vision"];
        Self::outline(
            "goal",
            "The business case, scope and long-term direction confirmed by the owner.",
            &format!("# Goal\n\n## {}\n", sections.join("\n\n## ")),
            &sections,
            &[
                "Ask the owner who needs this, what they do today and why that workaround fails.",
                "List only the outcomes the owner requires now.",
                "Separate nice-to-haves the owner deferred from work they ruled out.",
                "State the funding or revenue model, or write “unknown”.",
                "Name the trigger for the next stage and how to build it.",
                "Describe the long-term change the owner wants for users.",
            ],
        )
    }

    pub(super) fn use_case() -> Self {
        let mut template = Self::outline(
            "use-case",
            "One business or domain requirement and the Goal it serves.",
            "# Title\n\n## What\n\n## How\n\n## Why\n",
            &["What", "How", "Why"],
            &[
                "What — Name who needs one observable outcome. Use one sentence.",
                "How — Follow the trigger to the result. Include the exception that changes it.",
                "Why — Name the promise in the Goal and the cost of breaking it.",
                "Lead with the outcome. Link detailed rules or concepts instead of copying them.",
            ],
        );
        template.max_chars = Some(900);
        template
    }

    pub(super) fn objective() -> Self {
        Self::outline(
            "objective",
            "A verifiable outcome.",
            "# Title\n\n## Outcome\n\n## Acceptance\n",
            &["Outcome", "Acceptance"],
            &[
                "Describe one observable outcome.",
                "Give a check and the result that counts as success.",
            ],
        )
    }

    pub(super) fn requirements() -> Self {
        Self::outline(
            "requirements",
            "Inputs, outputs, constraints and exclusions.",
            "# Requirements\n\n## What it is given\n\n## What it gives back\n\n## Rules\n\n## No requirements\n",
            &["What it is given", "What it gives back", "Rules", "No requirements"],
            &[
                "Describe what callers supply, receive and can rely on, including failures.",
                "Give a boundary case when two interpretations would produce different results.",
                "State which responsibilities belong to callers or other packages.",
            ],
        )
    }

    pub(super) fn process() -> Self {
        Self::outline(
            "process",
            "A repeatable procedure.",
            "# Title\n\n## Steps\n\n## Checks\n",
            &["Steps", "Checks"],
            &[
                "State when to start and which inputs are needed.",
                "Put actions in execution order. Include observable checks and recovery for likely failures.",
            ],
        )
    }
}

pub(super) fn validate_id(id: &str) -> Result<()> {
    ensure!(
        id.len() <= 64
            && id.starts_with(|c: char| c.is_ascii_alphanumeric())
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
        Error::invalid_argument("invalid template id").at("id")
    );
    Ok(())
}

pub(super) fn validate_rules(rules: &[String]) -> Result<()> {
    ensure!(
        distinct_lines(rules, 1000),
        Error::invalid_argument(
            "use up to 100 distinct single-line rules of 1 to 1000 characters each"
        )
        .at("rules")
    );
    Ok(())
}

pub(super) fn distinct_lines(lines: &[String], limit: usize) -> bool {
    let mut seen = BTreeSet::new();
    lines.len() <= 100
        && lines.iter().all(|line| {
            !line.is_empty()
                && line.trim() == line
                && line.chars().count() <= limit
                && !line.contains(['\n', '\r', '\0'])
                && seen.insert(line)
        })
}
