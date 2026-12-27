use super::{files, template::Template};
use anyhow::{Result, ensure};
use error::Kind;
use serde::Deserialize;
use std::collections::BTreeSet;

/// A complete replacement, based on the last review.
#[derive(Deserialize, clap::Args, schemars::JsonSchema, utoipa::ToSchema)]
#[schema(as = DocumentInput)]
#[serde(deny_unknown_fields)]
pub struct Input {
    /// Repository-local document slug.
    pub id: String,
    /// Template id from `docs_templates_read`.
    #[arg(long)]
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
    /// Manifest path of a package to track, including its current and future members.
    #[arg(long)]
    pub package: Option<String>,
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
    pub(super) fn validate(&mut self, db: &rusqlite::Connection) -> Result<()> {
        self.normalize()?;
        let template = Template::named(super::seed::list(Some(db))?, &self.template)?;
        self.validate_package(&template)?;
        template.validate(&self.id, self.distinct_files().len(), &self.body)
    }

    fn normalize(&mut self) -> Result<()> {
        self.id.truncate(slug(&self.id)?.len());
        ensure!(
            self.files.len() <= 100,
            Kind::InvalidArgument.message("too many files").field("files", "maximum 100")
        );
        ensure!(
            self.revision.as_ref().is_none_or(|r| r.len() == 64),
            Kind::InvalidArgument.message("invalid revision")
        );
        for (index, path) in self.files.iter().enumerate() {
            files::validate(path).map_err(|error| files::at(error, files::field(index)))?;
        }
        Ok(())
    }

    // Keep submitted positions for diagnostics until the evidence is saved.
    pub(super) fn distinct_files(&self) -> BTreeSet<&String> {
        self.files.iter().collect()
    }

    fn validate_package(&self, template: &Template) -> Result<()> {
        if let Some(manifest) = &self.package {
            files::validate(manifest).map_err(|error| files::at(error, "package"))?;
            ensure!(
                template.package_allowed,
                Kind::InvalidArgument
                    .message("a note cannot track a package")
                    .field("package", "link a file instead")
            );
        }
        Ok(())
    }
}
