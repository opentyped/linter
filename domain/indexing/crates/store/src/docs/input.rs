use super::template::Template;
use crate::{folders, tracked};
use anyhow::{Result, ensure};
use error::{Error, Kind};
use serde::Deserialize;
use std::collections::BTreeSet;

/// Project-relative directory of versioned Markdown documents.
pub const FOLDER: &str = ".stopslop/documents";

/// Repository location of a previously validated document ID.
#[must_use]
pub fn path(id: &str) -> String {
    format!("{FOLDER}/{id}.md")
}

/// A complete replacement, based on the last review.
#[derive(Deserialize, clap::Args, schemars::JsonSchema, utoipa::ToSchema)]
#[schema(as = DocumentInput)]
#[serde(deny_unknown_fields)]
pub struct Input {
    /// Repository-local document slug.
    pub id: String,
    /// Template id from `docs_templates_read`.
    #[arg(long, help = "Template ID from `stopslop docs templates`")]
    pub template: String,
    /// Markdown source.
    #[arg(skip)]
    pub body: String,
    /// Repository-relative paths reviewed together.
    #[arg(long = "file")]
    #[serde(default)]
    pub files: Vec<String>,
    /// Required when replacing a document.
    #[arg(long)]
    pub revision: Option<String>,
    /// Owning directory. Defaults to the repository root on creation, preserved on update.
    #[arg(long)]
    pub location: Option<String>,
    /// Optional directories to track recursively. Use . for the repository root.
    #[arg(long = "folder")]
    #[serde(default)]
    pub folders: Vec<String>,
    /// Project-local workflow run. Omit to keep an existing link.
    #[arg(long)]
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    pub workflow_id: Option<i64>,
}

pub(super) fn valid_run(run: Option<i64>) -> Result<()> {
    ensure!(
        run.is_none_or(|id| id > 0),
        Error::invalid_argument("expected a positive workflow run id").at(crate::WORKFLOW_ID)
    );
    Ok(())
}

pub(super) fn file_field(index: usize) -> String {
    format!("files[{index}]")
}

pub(super) fn slug(id: &str) -> Result<&str> {
    let id = id.strip_suffix(".md").unwrap_or(id);
    ensure!(
        id.len() <= 256
            && id.split('/').all(|part| !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))),
        Kind::InvalidArgument.message("invalid document id")
    );
    Ok(id)
}

impl Input {
    pub(super) fn validate(&mut self, template: &Template) -> Result<()> {
        if let Some(location) = &self.location {
            folders::validate(location).map_err(|error| Error::from(error).at("location"))?;
        }
        self.normalize_folders(template)?;
        template.validate(&self.id, self.distinct_files().len(), &self.body)
    }

    pub(super) fn normalize(&mut self) -> Result<()> {
        self.id.truncate(slug(&self.id)?.len());
        ensure!(
            self.files.len() <= 100,
            Kind::InvalidArgument.message("too many files").field("files", "maximum 100")
        );
        ensure!(
            self.revision.as_ref().is_none_or(|r| r.len() == 64),
            Kind::InvalidArgument.message("invalid revision")
        );
        let resource = path(&self.id);
        for (index, path) in self.files.iter().enumerate() {
            tracked::validate(path).map_err(|error| Error::from(error).at(file_field(index)))?;
            tracked::reject_self_link(&resource, path, false)
                .map_err(|error| error.at(file_field(index)))?;
        }
        valid_run(self.workflow_id)
    }

    // Keep submitted positions for diagnostics until the evidence is saved.
    pub(super) fn distinct_files(&self) -> BTreeSet<&String> {
        self.files.iter().collect()
    }

    fn normalize_folders(&mut self, template: &Template) -> Result<()> {
        ensure!(self.folders.len() <= 100, Kind::InvalidArgument.message("too many folders"));
        self.folders.sort();
        self.folders.dedup();
        let resource = path(&self.id);
        for folder in &self.folders {
            folders::validate(folder).map_err(|error| Error::from(error).at("folders"))?;
            tracked::reject_self_link(&resource, folder, true)
                .map_err(|error| error.at("folders"))?;
            ensure!(
                template.limits.folder_allowed,
                Kind::InvalidArgument
                    .message("a note cannot track a folder")
                    .field("folders", "link a file instead")
            );
        }
        Ok(())
    }
}
