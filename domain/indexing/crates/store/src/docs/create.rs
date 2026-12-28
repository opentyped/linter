//! Add project-specific outlines to the seeded document catalog.

use anyhow::{Result, ensure};
use error::Kind;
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
    /// Maximum document length in characters (1 to 100000, default 100000).
    #[arg(long)]
    pub max_chars: Option<usize>,
}

impl CreateTemplate {
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(
            self.id.len() <= 64
                && self.id.starts_with(|c: char| c.is_ascii_alphanumeric())
                && self.id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
            Kind::InvalidArgument.message("invalid template id")
        );
        ensure!(
            !self.description.trim().is_empty()
                && self.description.chars().count() <= 1000
                && !self.description.contains('\0'),
            Kind::InvalidArgument
                .message("expected a template description of 1 to 1000 characters")
        );
        ensure!(
            self.max_chars.is_none_or(|n| (1..=MAX_CHARS).contains(&n)),
            Kind::InvalidArgument.message("max_chars must be between 1 and 100000")
        );
        let mut seen = BTreeSet::new();
        ensure!(
            self.sections.len() <= 100
                && self.sections.iter().all(|name| !name.is_empty()
                    && name.trim() == name
                    && name.chars().count() <= 256
                    && !name.contains(['\r', '\n', '\0'])
                    && seen.insert(name)),
            Kind::InvalidArgument
                .message("expected at most 100 distinct section names of 1 to 256 characters")
        );
        Ok(())
    }
}
