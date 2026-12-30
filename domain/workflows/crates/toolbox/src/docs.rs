//! Document operations shared by the CLI, MCP and web editor.
use anyhow::{Result, ensure};
use error::Error;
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
    #[command(
        about = "List documents or read one by ID. Use --stale to list documents needing review. \
        Use `stopslop --json docs read ID` for the revision and links."
    )]
    Read(Documents),
    /// Append Markdown to an existing document. Submit task outputs separately with `workflow_submit`.
    #[serde(rename = "docs_append")]
    #[command(
        about = "Append Markdown to a document. Submit task outputs separately with `stopslop workflow submit`."
    )]
    Append {
        /// Existing document id.
        id: String,
        /// Markdown to append.
        #[arg(long)]
        body: String,
    },
    /// Save complete Markdown and links. Omitted files or folders clear those links. Read `docs_templates_read` first. For updates, review changed paths and send the revision from `docs_read`. Changed sources require a substantive correction. New documents in an assignment link to its run automatically.
    #[serde(rename = "docs_save")]
    #[command(
        about = "Read UTF-8 Markdown from stdin. See `stopslop docs templates ID` for writing rules. \
            On update, repeat every --file and --folder you want to keep. Omitted links are removed."
    )]
    Save(Input),
    /// List templates or read one by id for its writing rules, starter, example, required structure and limits. Follow the rules and check claims against the source.
    #[serde(rename = "docs_templates_read")]
    #[command(name = "templates")]
    TemplatesRead {
        /// Template id. Omit to list all templates.
        id: Option<String>,
        /// With an ID, include the original built-in and the revision needed to edit or delete.
        #[arg(long)]
        #[serde(default)]
        compare: bool,
    },
    /// Create a Markdown template with author guidelines, required sections and a character limit.
    #[serde(rename = "docs_templates_create")]
    #[command(name = "templates-create")]
    TemplatesCreate(docs::CreateTemplate),
    /// Override a template with its complete definition. Read it with compare before editing.
    #[serde(rename = "docs_templates_edit")]
    #[command(name = "templates-edit")]
    TemplatesEdit {
        /// Revision returned by comparison.
        #[arg(long)]
        revision: String,
        /// Complete JSON definition including the original ID.
        #[arg(value_parser = |text: &str| serde_json::from_str::<Box<docs::Template>>(text))]
        template: Box<docs::Template>,
    },
    /// Reset an override to the built-in version or remove an unused project template.
    #[serde(rename = "docs_templates_delete")]
    #[command(name = "templates-delete")]
    TemplatesDelete {
        /// Template ID.
        id: String,
        /// Revision returned by comparison.
        #[arg(long)]
        revision: String,
    },
}

/// Select a single document or filter a list of summaries.
#[derive(Deserialize, JsonSchema, clap::Args)]
#[serde(deny_unknown_fields)]
pub struct Documents {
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
    /// List documents linked to one workflow run. Use alone.
    #[arg(long)]
    #[schemars(range(min = 1))]
    workflow_id: Option<i64>,
}

impl Documents {
    fn read(self, root: &Path) -> Result<Value> {
        let Self { id, path, folder, stale, workflow_id } = self;
        if let Some(run) = workflow_id {
            ensure!(
                id.is_none() && path.is_none() && stale.is_none() && folder.is_none(),
                Error::invalid_argument("use workflow_id alone to list a run's documents")
                    .at(store::WORKFLOW_ID)
            );
            return docs::for_workflow(root, run);
        }
        docs::read(root, id.as_deref(), path.as_deref(), stale, folder.as_deref())
    }
}

impl Docs {
    /// Link a new document to its assignment. Preserve unchanged links when local history is gone.
    ///
    /// # Errors
    /// Invalid content, a conflicting revision or an unknown workflow run.
    pub fn write(root: &Path, run: Option<i64>, mut input: Input) -> Result<docs::Markdown> {
        let run = crate::scope::write_run(root, run)?;
        if input.revision.is_none() {
            input.workflow_id = input.workflow_id.or(run);
        }
        docs::save_checked(root, input, |_, _, link| {
            if let Some(id) = link {
                crate::scope::check_link(root, run, id)?;
            }
            Ok(())
        })
    }

    /// Run one operation against a resolved project root.
    ///
    /// # Errors
    /// Reject invalid templates, unsafe file paths, conflicting edits and storage errors.
    pub fn answer(self, root: &Path) -> Result<Value> {
        self.in_run(root, None)
    }

    pub(super) fn in_run(self, root: &Path, run: Option<i64>) -> Result<Value> {
        if !matches!(self, Self::Read(_) | Self::TemplatesRead { .. } | Self::Save(_)) {
            crate::scope::write_run(root, run)?;
        }
        match self {
            Self::Read(selection) => selection.read(root),
            Self::Append { id, body } => Ok(serde_json::to_value(docs::append(root, &id, &body)?)?),
            Self::Save(input) => Ok(serde_json::to_value(Self::write(root, run, input)?)?),
            Self::TemplatesRead { id, compare: false } => docs::templates(root, id.as_deref()),
            Self::TemplatesRead { id, compare: true } => {
                let key =
                    id.ok_or_else(|| Error::invalid_argument("provide a template id to compare"))?;
                Ok(serde_json::to_value(docs::TemplateComparison::read(root, &key)?)?)
            }
            Self::TemplatesEdit { revision, template } => {
                let key = template.id.clone();
                let input = docs::EditTemplate { revision, template: *template };
                Ok(serde_json::to_value(docs::edit_template(root, &key, input)?)?)
            }
            Self::TemplatesDelete { id, revision } => {
                workflow::Project::open(root)?.library().delete_template(&id, &revision)?;
                Ok(serde_json::json!({"id":id}))
            }
            Self::TemplatesCreate(input) => {
                Ok(serde_json::to_value(docs::create_template(root, input)?)?)
            }
        }
    }
}
