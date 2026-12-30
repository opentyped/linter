use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use graph::{Graph, Kind};
use rusqlite::Connection;
use serde_json::{Value, json};

use super::{digest::Digest, record::Record};
use crate::{Document, document};

/// Revision of the source file or selection, distinct from a resource's own revision.
pub(crate) const SOURCE_REVISION: &str = "source_revision";
pub(crate) const CODE: [&str; 3] = ["declaration", "file", "package"];

/// One input per distinct text. Locations belong to the snapshot, never to the digest.
#[derive(Default)]
pub(crate) struct DigestMap(BTreeMap<Digest, EmbeddingText>);

pub(super) struct EmbeddingText {
    pub(super) content: String,
    pub(super) sources: Vec<Value>,
}

impl DigestMap {
    pub(crate) fn records<T>(kind: &str, records: &[Record<T>]) -> Self {
        let mut inputs = Self::default();
        for record in records {
            inputs.passages(record, json!({"kind": kind, "id": record.id}));
        }
        inputs
    }

    pub(crate) fn passages<T>(&mut self, record: &Record<T>, mut source: Value) {
        for (section, text) in record.passages().into_iter().enumerate() {
            if !text.is_empty() {
                source["section"] = json!(section);
                self.add(text, source.clone());
            }
        }
    }

    fn add(&mut self, content: String, source: Value) -> Digest {
        let digest = Digest::of(&content);
        let input =
            self.0.entry(digest).or_insert_with(|| EmbeddingText { content, sources: vec![] });
        input.sources.push(source);
        digest
    }

    // A cached digest needs only its current origins. Drop the duplicate text.
    pub(super) fn take_sources(&mut self, digest: Digest) -> Option<Vec<Value>> {
        self.0.remove(&digest).map(|item| item.sources)
    }

    pub(super) fn missing(self) -> impl Iterator<Item = (Digest, EmbeddingText)> {
        self.0.into_iter()
    }

    /// The relational join and the shared cache must refer to exactly the same bytes.
    pub(crate) fn code(on: &Connection, graph: &Graph, documents: &[Document]) -> Result<Self> {
        let mut texts = Self::default();
        let mut attach =
            on.prepare("UPDATE code_declaration SET digest = ?1 WHERE id = ?2 AND digest IS NULL")?;
        for doc in documents {
            let node = &graph.declarations[doc.declaration.index()];
            let syntax = &node.syntax;
            let source = json!({
                "kind": if syntax.kind == Kind::File { "file" } else { "declaration" },
                "path": graph.path(node), "name": syntax.name,
                (SOURCE_REVISION): graph.files[node.file.index()].revision,
                "start": u32::from(syntax.lines.first), "end": u32::from(syntax.lines.last),
                "declaration": u32::from(node.id),
            });
            let digest = texts.add(doc.text.clone(), source);
            let id = u32::from(node.id);
            ensure!(
                attach.execute((digest.bytes(), id))? == 1,
                error::Error::invalid_argument(format!(
                    "multiple search documents for declaration {id}"
                ))
            );
        }
        for (package, outline) in document::packages(graph) {
            let source = json!({
                "kind": "package", "path": package.path, "name": package.called(),
                (SOURCE_REVISION): graph.file(&package.path).and_then(|file| file.revision),
                "start": 1, "end": 1,
            });
            texts.add(outline, source);
        }
        Ok(texts)
    }
}
