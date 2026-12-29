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
pub(super) struct DocumentMatch {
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
        let title = doc.preview().title;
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
        let stale = self.violation || sources.observe(&self.evidence) != self.evidence.hashes;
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
    /// Linked workflow run, including for authored documents attached to a run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_id: Option<i64>,
    #[serde(flatten)]
    preview: DocPreview,
    #[serde(flatten)]
    links: Links,
    /// True for changed sources or a violation of the current template.
    pub stale: bool,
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
    pub(super) generation: i64,
    // Omitting an absent link preserves revisions issued before workflow links existed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) workflow_id: Option<i64>,
    // The revision covers authored text and its sources. A diagnostic can change without either.
    #[serde(skip)]
    pub(super) template_violation: Option<String>,
}

impl ReviewedDoc {
    fn revision(&self, live: &Hashes) -> Result<String> {
        // The runner advances generation atomically with the body and its preview.
        let bytes = if self.evidence.workflow.is_some() {
            serde_json::to_vec(&(&self.header.id, self.workflow_id, self.generation))?
        } else {
            serde_json::to_vec(&(self, live))?
        };
        Ok(Sha256::of(&bytes).to_string())
    }

    pub(super) fn summary(&self, live: &Hashes) -> Result<Summary> {
        let changed = self.evidence.changed(live);
        Ok(Summary {
            header: self.header.clone(),
            workflow_id: self.workflow_id,
            preview: self.preview(),
            links: self.evidence.links.clone(),
            stale: !changed.is_empty() || self.template_violation.is_some(),
            template_violation: self.template_violation.clone(),
            changed,
            revision: self.revision(live)?,
        })
    }

    pub(super) fn preview(&self) -> DocPreview {
        self.evidence.workflow.clone().unwrap_or_else(|| DocPreview::from_body(&self.body))
    }

    pub(super) fn from_row(row: &rusqlite::Row<'_>) -> Result<Self> {
        Ok(Self {
            header: DocHeader { id: row.get(0)?, template: row.get(1)? },
            body: row.get(2)?,
            evidence: Evidence::decode(row.get_ref(3)?.as_str()?)?,
            generation: row.get(4)?,
            workflow_id: row.get(5)?,
            template_violation: None,
        })
    }

    pub(super) fn check_template(&mut self, template: Option<&Template>) {
        if self.evidence.workflow.is_some() {
            return;
        }
        let links = &self.evidence.links;
        self.template_violation = match template {
            None => Some("Document template is missing.".into()),
            Some(t) if !t.folder_allowed && !links.folders.is_empty() => {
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
        template.text(body)?;
        if !self.body.ends_with('\n') && !body.starts_with('\n') {
            self.body.push('\n');
        }
        self.body.push_str(body);
        template.validate(&self.header.id, self.evidence.links.files.len(), &self.body)?;
        self.generation = self.next_revision()?;
        Ok(())
    }

    fn require_current(&self, sources: &mut Sources<'_>) -> Result<()> {
        ensure!(
            self.template_violation.is_none()
                && sources.observe(&self.evidence) == self.evidence.hashes,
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
        let generation = Self::next_generation(previous, &input, sources)?;
        let location = input.location.unwrap_or_else(|| {
            previous.map_or_else(|| ".".to_owned(), |doc| doc.evidence.links.location.clone())
        });
        let evidence = sources.capture(input.files, location, input.folders)?;
        Ok(Self {
            header: DocHeader { id: input.id, template: input.template },
            body: input.body,
            evidence,
            generation,
            workflow_id: input.workflow_id.or_else(|| previous.and_then(|doc| doc.workflow_id)),
            template_violation: None,
        })
    }

    fn next_generation(
        previous: Option<&Self>,
        input: &Input,
        sources: &mut Sources<'_>,
    ) -> Result<i64> {
        if let Some(doc) = previous {
            return doc.review(input, &sources.observe(&doc.evidence));
        }
        ensure!(input.revision.is_none(), Rejection::UnexpectedRevision.document(&input.id));
        Ok(1)
    }

    fn review(&self, input: &Input, live: &Hashes) -> Result<i64> {
        self.check_revision(input, live)?;
        let changed = !self.evidence.links.files.iter().eq(input.distinct_files())
            || self.evidence.links.folders != input.folders;
        if changed || *live != self.evidence.hashes {
            ensure!(
                !text::same_ignoring_whitespace(&self.body, &input.body),
                Rejection::UncorrectedDocument.document(&self.header.id)
            );
        }
        self.next_revision()
    }

    fn next_revision(&self) -> Result<i64> {
        self.generation.checked_add(1).context("revision overflow")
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
