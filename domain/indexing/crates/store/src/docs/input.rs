use super::{files, template::Template};
use anyhow::{Result, ensure};
use serde::Deserialize;

/// A complete replacement, based on the last review.
#[derive(Deserialize, clap::Args, schemars::JsonSchema)]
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
        "invalid document id"
    );
    Ok(id)
}

impl Input {
    pub(super) fn validate(&mut self, db: &rusqlite::Connection) -> Result<()> {
        self.id.truncate(slug(&self.id)?.len());
        ensure!(
            self.files.len() <= 100 && self.files.iter().all(|p| p.len() <= 4096),
            "too many files or path too long"
        );
        ensure!(self.revision.as_ref().is_none_or(|r| r.len() == 64), "invalid revision");
        self.files.sort();
        self.files.dedup();
        let template = Template::named(super::seed::list(Some(db))?, &self.template)?;
        if let Some(manifest) = &self.package {
            files::validate(manifest)?;
            ensure!(template.package_allowed, "a note cannot track a package");
        }
        template.validate(&self.id, self.files.len(), &self.body)
    }
}
