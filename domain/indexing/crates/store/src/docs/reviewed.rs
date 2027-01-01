use super::{
    evidence::{DocPreview, Evidence, Hashes, Links, Sources},
    input::Input,
    rejection::Rejection,
    template::Template,
};
use crate::ranking::{Record, Reviewed};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use serde::Serialize;

/// Reason reported when a document needs review before an operation can proceed.
pub const STALE_DOCUMENT: &str = "stale_document";

#[derive(Clone, Debug, Serialize, utoipa::ToSchema)]
#[schema(as = DocumentHeader)]
pub(super) struct DocHeader {
    pub(super) id: String,
    pub(super) template: String,
}

#[derive(Serialize)]
pub(crate) struct DocumentMatch {
    #[serde(flatten)]
    header: DocHeader,
    title: String,
    location: String,
}

pub(super) struct Candidate {
    header: DocHeader,
    title: String,
    evidence: Evidence,
    violation: bool,
    workflow_id: Option<i64>,
}

impl Candidate {
    pub(super) fn record(doc: ReviewedDoc) -> Record<Self> {
        let title = super::evidence::title(&doc.body).to_owned();
        let metadata = Self {
            title: title.clone(),
            header: doc.header,
            evidence: doc.evidence,
            violation: doc.template_violation.is_some(),
            workflow_id: doc.workflow_id,
        };
        Record { id: metadata.header.id.clone(), title, body: doc.body, metadata }
    }

    pub(super) fn observe(
        root: &std::path::Path,
        rows: Vec<Self>,
    ) -> Result<Vec<Reviewed<DocumentMatch>>> {
        let folders = rows.iter().any(|row| !row.evidence.links.folders.is_empty());
        let mut sources = Sources::new(root, folders)?;
        Ok(rows.into_iter().map(|row| row.review(&mut sources)).collect())
    }

    fn review(self, sources: &mut Sources<'_>) -> Reviewed<DocumentMatch> {
        let stale = self.violation || sources.observe(&self.evidence.links) != self.evidence.hashes;
        self.reviewed(stale)
    }

    pub(super) fn reviewed(self, stale: bool) -> Reviewed<DocumentMatch> {
        let target = DocumentMatch {
            header: self.header,
            title: self.title,
            location: self.evidence.links.location,
        };
        Reviewed { target, stale, workflow_id: self.workflow_id }
    }
}

/// Document metadata evaluated against the current files.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as = DocumentSummary)]
pub struct Summary {
    #[serde(flatten)]
    header: DocHeader,
    /// Workflow run linked to this document, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_id: Option<i64>,
    #[serde(flatten)]
    preview: DocPreview,
    #[serde(flatten)]
    links: Links,
    /// True for changed sources or a violation of the current template.
    pub stale: bool,
    /// Linked files or directories whose review markers no longer match.
    changed: Vec<String>,
    /// First unsatisfied template constraint, independent of changed paths.
    #[serde(skip_serializing_if = "Option::is_none")]
    template_violation: Option<String>,
    revision: String,
}

#[derive(Serialize)]
pub(super) struct ReviewedDoc {
    #[serde(flatten)]
    pub(super) header: DocHeader,
    pub(super) body: String,
    pub(super) evidence: Evidence,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) workflow_id: Option<i64>,
    // The revision covers authored text and its sources. A diagnostic can change without either.
    #[serde(skip)]
    pub(super) template_violation: Option<String>,
}

impl ReviewedDoc {
    pub(super) fn revision(&self, live: &Hashes) -> Result<String> {
        let bytes = serde_json::to_vec(&(self, live))?;
        Ok(Sha256::of(&bytes).to_string())
    }

    pub(super) fn summary(&self, live: &Hashes) -> Result<Summary> {
        let changed = self.evidence.changed(live);
        Ok(Summary {
            header: self.header.clone(),
            workflow_id: self.workflow_id,
            preview: DocPreview::from_body(&self.body),
            links: self.evidence.links.clone(),
            stale: !changed.is_empty() || self.template_violation.is_some(),
            template_violation: self.template_violation.clone(),
            changed,
            revision: self.revision(live)?,
        })
    }

    // A missing definition makes the document stale but leaves it readable.
    pub(super) fn check_catalog(&mut self, templates: &[Template]) {
        let template = templates.iter().find(|t| t.id == self.header.template);
        self.check_template(template);
    }

    fn check_template(&mut self, template: Option<&Template>) {
        let links = &self.evidence.links;
        self.template_violation = match template {
            None => Some("Document template is missing.".into()),
            Some(t) if !t.limits.folder_allowed && !links.folders.is_empty() => {
                Some("This template cannot track a folder.".into())
            }
            Some(t) => t
                .validate(&self.header.id, links.files.len(), &self.body)
                .err()
                .map(|error| error.to_string()),
        };
    }

    pub(super) fn append(
        &mut self,
        template: &Template,
        body: &str,
        sources: &mut Sources<'_>,
    ) -> Result<()> {
        self.check_template(Some(template));
        self.require_current(sources)?;
        template.limits.text(body)?;
        if !self.body.ends_with('\n') && !body.starts_with('\n') {
            self.body.push('\n');
        }
        self.body.push_str(body);
        template.validate(&self.header.id, self.evidence.links.files.len(), &self.body)
    }

    fn require_current(&self, sources: &mut Sources<'_>) -> Result<()> {
        ensure!(
            self.template_violation.is_none()
                && sources.observe(&self.evidence.links) == self.evidence.hashes,
            Error::failed_precondition(format!(
                "document {} is stale, review it before appending",
                self.header.id
            ))
            .with_reason(STALE_DOCUMENT)
            .with("id", &self.header.id)
        );
        Ok(())
    }

    pub(super) fn replace(
        previous: Option<&Self>,
        input: Input,
        sources: &mut Sources<'_>,
    ) -> Result<Self> {
        if let Some(doc) = previous {
            doc.review(&input, &sources.observe(&doc.evidence.links))?;
        } else {
            ensure!(input.revision.is_none(), Rejection::UnexpectedRevision.document(&input.id));
        }
        let location = input.location.unwrap_or_else(|| {
            previous.map_or_else(|| ".".to_owned(), |doc| doc.evidence.links.location.clone())
        });
        let evidence = sources.capture(input.files, location, input.folders)?;
        Ok(Self {
            header: DocHeader { id: input.id, template: input.template },
            body: input.body,
            evidence,
            workflow_id: input.workflow_id.or_else(|| previous.and_then(|doc| doc.workflow_id)),
            template_violation: None,
        })
    }

    fn review(&self, input: &Input, live: &Hashes) -> Result<()> {
        self.check_revision(input, live)?;
        let changed = !self.evidence.links.files.iter().eq(input.distinct_files())
            || self.evidence.links.folders != input.folders;
        if changed || *live != self.evidence.hashes {
            ensure!(
                !text::same_ignoring_whitespace(&self.body, &input.body),
                Rejection::UncorrectedDocument.document(&self.header.id)
            );
        }
        Ok(())
    }

    fn check_revision(&self, input: &Input, live: &Hashes) -> Result<()> {
        let revision = input
            .revision
            .as_deref()
            .with_context(|| Rejection::MissingRevision.document(&self.header.id))?;
        ensure!(
            revision == self.revision(live)?,
            Rejection::StaleRevision.document(&self.header.id)
        );
        Ok(())
    }
}
