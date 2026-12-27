//! Document operations shared by the CLI, MCP and web editor.
use anyhow::Result;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;
use store::docs::{self, Input};

/// Read project Markdown or save a complete revision against its source files.
#[derive(Deserialize, JsonSchema, clap::Subcommand)]
#[serde(deny_unknown_fields)]
pub enum Docs {
    /// List project documents and package manifests. Read one by id before editing. Check stale=true after changing code.
    #[serde(rename = "docs_read")]
    Read {
        /// Exact document id. Use goal for the project goal. Omit to list summaries.
        id: Option<String>,
        /// Filter summaries by a linked repository-relative file.
        #[arg(long)]
        path: Option<String>,
        /// Filter by a package manifest path from the listing.
        #[arg(long)]
        package: Option<String>,
        /// Filter summaries by whether dependencies have changed or disappeared.
        #[arg(long, num_args=0..=1, default_missing_value="true")]
        stale: Option<bool>,
    },
    /// Create or update Markdown in arch/arch.db. Read the template with `docs_templates_read` first. Review changed files before revising a stale document.
    #[serde(rename = "docs_save")]
    Save(Input),
    /// List Markdown templates or read one by id for its starter, sections and link requirements.
    #[serde(rename = "docs_templates_read")]
    #[command(name = "templates")]
    TemplatesRead {
        /// Template id. Omit to list all templates.
        id: Option<String>,
    },
}

impl Docs {
    /// Resolve the repository and run one operation.
    ///
    /// # Errors
    /// Reject invalid templates, unsafe file paths, conflicting edits and storage errors.
    pub fn answer(self, directory: &Path) -> Result<Value> {
        match self {
            Self::Read { id, path, stale, package } => docs::read(
                &workflow::root(directory)?,
                id.as_deref(),
                path.as_deref(),
                stale,
                package.as_deref(),
            ),
            Self::Save(input) => {
                Ok(serde_json::to_value(docs::save(&workflow::root(directory)?, input)?)?)
            }
            Self::TemplatesRead { id } => {
                docs::templates(&workflow::root(directory)?, id.as_deref())
            }
        }
    }
}
