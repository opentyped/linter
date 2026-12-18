use std::{collections::BTreeMap, path::Path};

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Query};

use crate::{
    Reading,
    code::{CONTAINERS, Declaration, Declarations, Digest, Files, Mentions, Reach, Usages},
    db::{Database, rows, run},
    search::{Embeddings, Encoder, Fusion, Postings},
    tables::StampColumn,
};

/// Has the code be of `stamp`, and of no other.
fn stamp(on: &Connection, stamp: &str) -> Result<()> {
    run(on, Query::delete().from_table(StampColumn::Table))?;
    let mut keep = Query::insert();
    keep.into_table(StampColumn::Table).columns([StampColumn::Text]).values([stamp.into()])?;
    run(on, &keep)
}

/// One, open.
pub struct Store {
    database: Database,
}

impl Store {
    /// What it is called, in the directory it is kept in.
    pub const FILE: &str = "arch.db";

    /// Opens the one at `path`, made when it is not there.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or is something else.
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self { database: Database::open(path)? })
    }

    /// Writes all of it, as it is now, to a new file at `path`: whoever else has it open.
    ///
    /// # Errors
    ///
    /// When there is one already, or it cannot be written.
    pub fn copy(&self, path: &Path) -> Result<()> {
        self.database.copy(path)
    }

    /// Whether it has what was read of the code as `stamp` says it is.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn is_of(&self, stamp: &str) -> Result<bool> {
        let query = Query::select()
            .expr(Expr::val(1))
            .from(StampColumn::Table)
            .and_where(Expr::col(StampColumn::Text).eq(stamp))
            .take();
        self.read(|on| Ok(!rows(on, &query, |_| Ok(()))?.is_empty()))
    }

    /// Keeps the code as `reading` has it: what was read before goes, but for what `encoder` made of a text that
    /// is still there.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn keep(&self, reading: &Reading, encoder: Option<&impl Encoder>) -> Result<()> {
        let Reading { stamp, graph, documents, mentions } = *reading;
        let (mut digests, mut texts) = (BTreeMap::new(), BTreeMap::new());
        for document in documents {
            let digest = Digest::of(&document.text);
            digests.insert(document.node, digest);
            texts.insert(digest, document.text.as_str());
        }
        self.database.write(|on| {
            Files::replace(on, &graph.files)?;
            Declarations::replace(on, graph, &digests)?;
            Usages::replace(on, graph)?;
            Mentions::replace(on, mentions)?;
            Postings::replace(on, documents)?;
            if let Some(encoder) = encoder {
                Embeddings::update(on, encoder, &texts)?;
            }
            self::stamp(on, stamp)
        })
    }

    /// What is about `question`, the `max` most first, by its words, and by what it means as `encoder` has it
    /// when there is one. A file or an impl is shown by what is in it.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn about(
        &self,
        question: &str,
        encoder: Option<&impl Encoder>,
        max: usize,
    ) -> Result<Vec<Declaration>> {
        let mut fusion = Fusion::default();
        fusion.add(Postings::from(&self.database).rank(question, Fusion::DEPTH)?);
        let meant =
            encoder.and_then(|it| Some((it.name(), it.vectors(&[question.to_owned()]).pop()?)));
        if let Some((model, vector)) = meant {
            let embeddings = Embeddings::from(&self.database);
            fusion.add(embeddings.find_nearest(model, &vector, Fusion::DEPTH)?);
        }
        let found = fusion.ranked().into_iter().filter(|it| !CONTAINERS.contains(&it.kind));
        Ok(found.take(max).collect())
    }

    /// The files of the code, as last read.
    #[must_use]
    pub fn files(&self) -> Files<'_> {
        Files::from(&self.database)
    }

    /// What is declared in the code, as last read.
    #[must_use]
    pub fn declarations(&self) -> Declarations<'_> {
        Declarations::from(&self.database)
    }

    /// What uses what in the code, as last read.
    #[must_use]
    pub fn usages(&self) -> Usages<'_> {
        Usages::from(&self.database)
    }

    /// Where names are written in the code, as last read, and it is not known of what.
    #[must_use]
    pub fn mentions(&self) -> Mentions<'_> {
        Mentions::from(&self.database)
    }

    /// How far a change goes, in the code as last read.
    #[must_use]
    pub fn reach(&self) -> Reach<'_> {
        Reach::from(&self.database)
    }

    /// Has `change` made as a whole, or not at all.
    pub(crate) fn write(&self, change: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
        self.database.write(change)
    }

    /// What `ask` finds.
    pub(crate) fn read<T>(&self, ask: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        self.database.read(ask)
    }
}
