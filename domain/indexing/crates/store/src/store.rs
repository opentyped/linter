use std::path::Path;

use anyhow::Result;

use crate::{
    Notes, Snapshot,
    code::{Declaration, Declarations, Dependents, Files, Fingerprint, Mentions, References},
    database::{Database, path},
    embedding::{DigestMap, Encoder, Vectors},
    search::{Fusion, Postings},
};

/// What is known of a codebase, in one file, open: the code as last read, and what was said of it.
pub struct Store {
    database: Database,
}

impl Store {
    /// What it is called, in the directory it is kept in.
    pub const FILE: &str = path::FILE;

    /// Open a prepared directory, importing cached notes only on first creation.
    ///
    /// # Errors
    /// Returns an error if the directory cannot be locked or the database cannot be copied or opened.
    pub fn open_in(directory: &Path, previous: Option<&Path>) -> Result<Self> {
        let lock = std::fs::File::open(directory)?;
        lock.lock()?;
        let path = directory.join(Self::FILE);
        if path::inspect(directory)?.is_none()
            && let Some(cache) = previous
        {
            let source = cache.join(Self::FILE);
            if path::inspect(cache)?.is_some() {
                Self::open(&source)?.copy(&path)?;
            }
        }
        Self::open(&path)
    }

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

    /// Whether it has what was read of the code as `fingerprint` says it is.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn is_of(&self, fingerprint: &Fingerprint) -> Result<bool> {
        self.database.read(|on| fingerprint.is_kept(on))
    }

    /// Keeps the code as `snapshot` has it: what was read before goes, but for what `encoder` made of a text that
    /// is still there.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn keep(&self, snapshot: &Snapshot, encoder: Option<&impl Encoder>) -> Result<()> {
        snapshot.validate()?;
        let Snapshot { fingerprint, graph, documents, mentions } = *snapshot;
        let digests = DigestMap::try_from(documents)?;
        self.database.write(|on| {
            Files::replace(on, &graph.files)?;
            Declarations::replace(on, graph)?;
            digests.keep(on)?;
            References::replace(on, &graph.references)?;
            Mentions::replace(on, mentions)?;
            Postings::from(on).replace(documents)?;
            Vectors::from(on).update(encoder, &digests)?;
            fingerprint.keep(on)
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
        let meaning = encoder.and_then(|encoder| {
            let vector = encoder.vectors(&[question.to_owned()]).pop()?;
            Some((encoder.name(), vector))
        });
        let fusion = self.database.read(|on| {
            let mut fusion = Fusion::default();
            fusion.add(Postings::from(on).rank(question, Fusion::PLACES)?);
            if let Some((model, vector)) = &meaning {
                fusion.add(Vectors::from(on).rank(model, vector, Fusion::PLACES)?);
            }
            Ok(fusion)
        })?;
        let found =
            fusion.ranked().into_iter().filter(|it| !Declarations::CONTAINERS.contains(&it.kind));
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
    pub fn references(&self) -> References<'_> {
        References::from(&self.database)
    }

    /// Where names are written in the code, as last read, and it is not known of what.
    #[must_use]
    pub fn mentions(&self) -> Mentions<'_> {
        Mentions::from(&self.database)
    }

    /// What depends on what, in the code as last read.
    #[must_use]
    pub fn dependents(&self) -> Dependents<'_> {
        Dependents::from(&self.database)
    }

    /// What was said of the code.
    #[must_use]
    pub fn notes(&self) -> Notes<'_> {
        Notes::from(&self.database)
    }
}
