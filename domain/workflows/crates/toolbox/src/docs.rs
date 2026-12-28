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
    /// List documents with word counts and source links. Supply id for the body and revision. Use stale=true to review changed paths and template violations.
    #[serde(rename = "docs_read")]
    Read {
        /// Exact document id. Use goal for the project goal. Omit to list summaries.
        id: Option<String>,
        /// Filter summaries by a linked repository-relative file.
        #[arg(long)]
        path: Option<String>,
        /// Filter by the linked repository-relative folder (. for the root).
        /// Folders include Git-visible files recursively across nested manifests.
        #[arg(long)]
        folder: Option<String>,
        /// Filter summaries by whether sources or template constraints require review.
        #[arg(long, num_args=0..=1, default_missing_value="true")]
        stale: Option<bool>,
    },
    /// Save complete Markdown and links. Omitted files or folders clear those links. Read `docs_templates_read` first. For updates, review changed paths and send the revision from `docs_read`. Changed sources require a substantive correction.
    #[serde(rename = "docs_save")]
    #[command(
        about = "Read UTF-8 Markdown from stdin. See stopslop docs templates <id> for writing rules, structure and limits."
    )]
    Save(Input),
    /// List templates or read one by id for its writing rules, starter, example, required structure and limits. Follow the rules and check claims against the source.
    #[serde(rename = "docs_templates_read")]
    #[command(name = "templates")]
    TemplatesRead {
        /// Template id. Omit to list all templates.
        id: Option<String>,
    },
    /// Create a Markdown template with author guidelines, required sections and a character limit.
    #[serde(rename = "docs_templates_create")]
    #[command(name = "templates-create")]
    TemplatesCreate(docs::CreateTemplate),
}

impl Docs {
    /// Run one operation against a resolved project root.
    ///
    /// # Errors
    /// Reject invalid templates, unsafe file paths, conflicting edits and storage errors.
    pub fn answer(self, root: &Path) -> Result<Value> {
        match self {
            Self::Read { id, path, stale, folder } => {
                docs::read(root, id.as_deref(), path.as_deref(), stale, folder.as_deref())
            }
            Self::Save(input) => Ok(serde_json::to_value(docs::save(root, input)?)?),
            Self::TemplatesRead { id } => docs::templates(root, id.as_deref()),
            Self::TemplatesCreate(input) => {
                Ok(serde_json::to_value(docs::create_template(root, input)?)?)
            }
        }
    }
}
