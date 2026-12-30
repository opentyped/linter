//! Document identity comes from the path. Only authored metadata and the
//! evidence captured at review time belong in the Markdown front matter.
use super::{
    evidence::{Evidence, Hashes, Links},
    input,
    reviewed::{DocHeader, ReviewedDoc},
};
use crate::{
    folders,
    resources::{self, Resource},
};
use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Metadata {
    template: String,
    directory: String,
    #[serde(default, skip_serializing_if = "Dependencies::empty")]
    dependencies: Dependencies,
    #[serde(default, skip_serializing_if = "Hashes::is_empty")]
    reviewed: Hashes,
    #[serde(skip_serializing_if = "Option::is_none")]
    workflow_id: Option<i64>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Dependencies {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    files: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    directories: Vec<String>,
}

// Template changes and document edits must observe one another before publishing.
/// Exclusive lock for document writes and template changes.
pub const LOCK: &str = "documents.lock";
pub(super) fn lock(root: &Path) -> Result<std::fs::File> {
    resources::lock(root, LOCK)
}

pub(super) fn ids(root: &Path) -> Result<Vec<String>> {
    resources::names(root, input::FOLDER, ".md", true)
}

pub(super) fn open<'a>(root: &'a Path, id: &str) -> Result<(Resource<'a>, Option<ReviewedDoc>)> {
    ensure!(input::slug(id)? == id, "invalid document path");
    let file = Resource::open(root, input::path(id))?;
    let doc = file
        .current()
        .map(|text| {
            let (yaml, body) = split(text)?;
            serde_saphyr::from_str::<Metadata>(yaml)?.document(id, body)
        })
        .transpose()
        .with_context(|| format!("invalid document {id}"))?;
    Ok((file, doc))
}

pub(super) fn split(text: &str) -> Result<(&str, &str)> {
    let (marker, rest) = text.split_once('\n').context("missing front matter")?;
    ensure!(marker.trim_end() == "---", "missing front matter");
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Ok((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    anyhow::bail!("unterminated front matter")
}

impl Dependencies {
    fn empty(&self) -> bool {
        self.files.is_empty() && self.directories.is_empty()
    }

    fn links(self, location: String) -> Result<Links> {
        let Self { mut files, directories: mut folders } = self;
        for path in &files {
            crate::tracked::validate(path)?;
        }
        for path in &folders {
            folders::validate(path)?;
        }
        files.sort();
        files.dedup();
        folders.sort();
        folders.dedup();
        Ok(Links { files, location, folders })
    }
}

impl Metadata {
    fn document(self, id: &str, body: &str) -> Result<ReviewedDoc> {
        folders::validate(&self.directory)?;
        input::valid_run(self.workflow_id)?;
        let links = self.dependencies.links(self.directory)?;
        Ok(ReviewedDoc {
            header: DocHeader { id: id.into(), template: self.template },
            body: body.into(),
            evidence: Evidence { links, hashes: self.reviewed },
            workflow_id: self.workflow_id,
            template_violation: None,
        })
    }
}

pub(super) fn put(file: Resource<'_>, doc: ReviewedDoc) -> Result<String> {
    let links = doc.evidence.links;
    let metadata = Metadata {
        template: doc.header.template,
        directory: links.location,
        dependencies: Dependencies { files: links.files, directories: links.folders },
        reviewed: doc.evidence.hashes,
        workflow_id: doc.workflow_id,
    };
    let yaml = serde_saphyr::to_string(&metadata)?;
    file.save(&format!("---\n{}\n---\n{}", yaml.trim_end_matches('\n'), doc.body))?;
    Ok(doc.body)
}
