use super::{
    evidence::{Evidence, Hashes, Links, Sources},
    input::Input,
    rejection::Rejection,
};
use anyhow::{Context as _, Result, ensure};
use hash::Sha256;
use serde::Serialize;

/// Document metadata evaluated against the current files.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as = DocumentSummary)]
pub struct Summary {
    id: String,
    template: String,
    title: String,
    /// Whitespace-separated words in the Markdown source, including headings and code.
    words: usize,
    #[serde(flatten)]
    links: Links,
    /// Whether any associated file changed or disappeared.
    pub stale: bool,
    changed: Vec<String>,
    revision: String,
}

#[derive(Serialize)]
pub(super) struct ReviewedDoc {
    pub(super) id: String,
    pub(super) template: String,
    pub(super) body: String,
    pub(super) evidence: Evidence,
    pub(super) generation: i64,
}

impl ReviewedDoc {
    fn revision(&self, live: &Hashes) -> Result<String> {
        Ok(Sha256::of(&serde_json::to_vec(&(self, live))?).to_string())
    }

    pub(super) fn summary(&self, live: &Hashes) -> Result<Summary> {
        let changed = self.evidence.changed(live);
        let first = self.body.trim().lines().next().unwrap_or_default();
        Ok(Summary {
            id: self.id.clone(),
            template: self.template.clone(),
            title: first.strip_prefix("# ").unwrap_or(first).trim().to_owned(),
            words: self.body.split_whitespace().count(),
            links: self.evidence.links.clone(),
            stale: !changed.is_empty(),
            changed,
            revision: self.revision(live)?,
        })
    }

    pub(super) fn from_row(row: &rusqlite::Row<'_>) -> Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            template: row.get(1)?,
            body: row.get(2)?,
            evidence: Evidence::decode(row.get_ref(3)?.as_str()?)?,
            generation: row.get(4)?,
        })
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
        Ok(Self { id: input.id, template: input.template, body: input.body, evidence, generation })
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
                !self.body.split_whitespace().eq(input.body.split_whitespace()),
                Rejection::UncorrectedDocument.document(&self.id)
            );
        }
        self.generation.checked_add(1).context("revision overflow")
    }

    fn check_revision(&self, input: &Input, live: &Hashes) -> Result<()> {
        let revision = input
            .revision
            .as_deref()
            .with_context(|| Rejection::MissingRevision.document(&self.id))?;
        ensure!(revision == self.revision(live)?, Rejection::StaleRevision.document(&self.id));
        Ok(())
    }
}
