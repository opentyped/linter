//! Document operations shared by the CLI, MCP and web editor.
use anyhow::{Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;
use store::docs::{self, Input};
use workflow::{Project, Update, goal};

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
        /// List the run document and other documents linked to one workflow run. Use alone.
        #[arg(long)]
        #[schemars(range(min = 1))]
        workflow_id: Option<i64>,
    },
    /// Append Markdown to an existing project document by id. For a run, supply `workflow_id` and position instead. Submit a pending or active task as done exactly once. Resolve a blocker and mark the task active before submitting. Never send the same result with `workflow_mark`.
    #[serde(rename = "docs_append")]
    Append(Append),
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

/// Exactly one ordinary document or one workflow assignment.
#[derive(Deserialize, JsonSchema, clap::Args)]
#[serde(deny_unknown_fields)]
pub struct Append {
    /// An ordinary document id, without a position.
    id: Option<String>,
    /// Run number for a single task submission.
    #[arg(long, requires = "position", conflicts_with = "id")]
    #[schemars(range(min = 1))]
    workflow_id: Option<i64>,
    /// One ready task position in this run.
    #[arg(long, requires = "workflow_id")]
    #[schemars(range(min = 1))]
    position: Option<usize>,
    /// Markdown to append, or the task's complete final evidence.
    #[arg(long)]
    body: String,
}

impl Append {
    fn execute(self, root: &Path) -> Result<Value> {
        match (self.id, self.workflow_id, self.position) {
            (Some(id), None, None) => {
                Ok(serde_json::to_value(goal::append(root, &id, &self.body)?)?)
            }
            (None, Some(run), Some(position)) => {
                let saved =
                    Project::open(root)?.mark((run, position), Update::Submit, self.body)?;
                Ok(
                    json!({(store::WORKFLOW_ID):run, "id": saved.links.document_id,"position":position, "status":"done", "ready": saved.ready}),
                )
            }
            _ => Err(Error::invalid_argument("give either id or both workflow_id and position")
                .at("id")
                .into()),
        }
    }
}

impl Docs {
    /// Run one operation against a resolved project root.
    ///
    /// # Errors
    /// Reject invalid templates, unsafe file paths, conflicting edits and storage errors.
    pub fn answer(self, root: &Path) -> Result<Value> {
        match self {
            Self::Read { id, path, stale, folder, workflow_id: Some(run) } => {
                ensure!(
                    id.is_none() && path.is_none() && stale.is_none() && folder.is_none(),
                    Error::invalid_argument("use workflow_id alone to list a run's documents")
                        .at(store::WORKFLOW_ID)
                );
                docs::for_workflow(root, run)
            }
            Self::Append(input) => input.execute(root),
            Self::Read { id, path, stale, folder, workflow_id: None } => {
                docs::read(root, id.as_deref(), path.as_deref(), stale, folder.as_deref())
            }
            Self::Save(input) => Ok(serde_json::to_value(goal::save(root, input)?)?),
            Self::TemplatesRead { id } => docs::templates(root, id.as_deref()),
            Self::TemplatesCreate(input) => {
                Ok(serde_json::to_value(docs::create_template(root, input)?)?)
            }
        }
    }
}
