use super::{
    evidence::{Evidence, Sources},
    files::Hashes,
    input::Input,
};
use anyhow::{Context as _, Result, ensure};
use hash::Sha256;
use serde::Serialize;
use serde_json::{Value, json};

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

    pub(super) fn view(&self, live: &Hashes, full: bool) -> Result<Value> {
        let mut value = self.summary(live)?;
        if full {
            value["body"] = json!(self.body);
        }
        Ok(value)
    }

    fn summary(&self, live: &Hashes) -> Result<Value> {
        let changed = self.evidence.changed(live);
        let first = self.body.trim().lines().next().unwrap_or_default();
        let title = first.strip_prefix("# ").unwrap_or(first).trim();
        Ok(json!({
            "id": self.id, "template": self.template, "title": title,
            "files": self.evidence.files, "package": self.evidence.package,
            "stale": !changed.is_empty(), "changed": changed,
            "revision": self.revision(live)?
        }))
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
        let generation = if let Some(doc) = previous {
            doc.review(&input, &sources.observe(&doc.evidence))?
        } else {
            ensure!(input.revision.is_none(), "unexpected revision for new document");
            1
        };
        let evidence = sources.capture(input.files, input.package)?;
        Ok(Self { id: input.id, template: input.template, body: input.body, evidence, generation })
    }

    fn review(&self, input: &Input, live: &Hashes) -> Result<i64> {
        let revision =
            input.revision.as_deref().context("revision required for existing document")?;
        ensure!(revision == self.revision(live)?, "outdated revision, read the document again");
        let changed = self.evidence.files != input.files || self.evidence.package != input.package;
        if changed || *live != self.evidence.hashes {
            ensure!(
                !self.body.split_whitespace().eq(input.body.split_whitespace()),
                "correct the document when tracked files change"
            );
        }
        self.generation.checked_add(1).context("revision overflow")
    }
}
