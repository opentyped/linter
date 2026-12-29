use std::{
    path::Path,
    sync::{Arc, Mutex, PoisonError},
};

use anyhow::Result;
use download::Cache;
use graph::{Graph, Mention};
use source::{Builtins, Entry, Root};
use store::{Declaration, Document, Snapshot, Store};

use crate::{
    Embeddings,
    fingerprint::Inputs,
    lock::Lock,
    storage::{Identity, Storage},
};

/// The index of a repository.
pub struct Index {
    /// Where the repository is, and where in it who asks is.
    pub(crate) root: Root,
    /// What is known of it, as of when it was last brought up to date.
    pub(crate) store: Store,
    /// Where it is kept.
    pub(crate) storage: Storage,
    pub(crate) cache: Cache,
    identity: Option<Identity>,
    builtins: Mutex<Builtins>,
    embeddings: Embeddings,
}

impl Index {
    /// Persist the project index and install the pinned code and prose models in the shared cache.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or it cannot be written.
    pub fn init(directory: &Path, cache: &Cache) -> Result<Self> {
        let root = Root::repository(directory, Storage::has_arch)?;
        let embeddings = Embeddings::fetch(cache)?;
        let storage = Storage::arch(&root.directory);
        Self::of(root, storage, cache, embeddings).map(|(index, _)| index)
    }

    /// The one of the repository `directory` is in, as its code is now. It is kept there where that has a place for
    /// it, beside what else is kept of the repository; and else in `cache`: nothing is written where nobody asked
    /// for it.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or the code cannot be read.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let root = Root::repository(directory, Storage::has_arch)?;
        let storage = Storage::of(&root.directory, cache);
        Self::of(root, storage, cache, Embeddings::new()).map(|(index, _)| index)
    }

    /// Reuse a connection only while its file is still the active database.
    /// The flag indicates that a new snapshot was committed.
    ///
    /// # Errors
    /// When the directory, repository or index cannot be read.
    pub fn open_or_refresh(
        directory: &Path,
        cache: &Cache,
        recent: Option<Arc<Self>>,
    ) -> Result<(Arc<Self>, bool)> {
        let root = Root::repository(directory, Storage::has_arch)?;
        let storage = Storage::of(&root.directory, cache);
        if let Some(index) = recent
            && index.root.here == root.here
            && index.root.directory == root.directory
            && index.cache.directory() == cache.directory()
            && index.storage == storage
            && index.identity == Identity::read(&storage)?
        {
            let changed = index.refresh()?;
            return Ok((index, changed));
        }
        Self::of(root, storage, cache, Embeddings::new())
            .map(|(index, changed)| (Arc::new(index), changed))
    }

    /// Open the index at `root`, reusing the model if initialization already loaded it.
    fn of(
        root: Root,
        storage: Storage,
        cache: &Cache,
        embeddings: Embeddings,
    ) -> Result<(Self, bool)> {
        storage.prepare()?;
        let previous = matches!(storage, Storage::Arch(_))
            .then(|| store::local::cached(&root.directory, cache.directory()));
        let before = Identity::read(&storage)?;
        let store = Store::open_in(storage.directory(), previous.as_deref())?;
        let identity = Identity::read(&storage)?;
        anyhow::ensure!(identity.is_some() && (before.is_none() || before == identity), replaced());
        let cache = cache.clone();
        let index =
            Self { root, store, storage, cache, embeddings, identity, builtins: Mutex::default() };
        let changed = index.refresh()?;
        Ok((index, changed))
    }

    /// Brings it up to date: reads the code again where that changed since it was last read, and says whether it
    /// did.
    ///
    /// # Errors
    ///
    /// When the code cannot be read, or the store cannot be written.
    pub fn refresh(&self) -> Result<bool> {
        let root = &self.root.directory;
        // Initialization can switch to project storage without replacing the cache file.
        let verify_storage = || -> Result<()> {
            anyhow::ensure!(
                self.storage == Storage::of(root, &self.cache)
                    && self.identity == Identity::read(&self.storage)?,
                replaced()
            );
            Ok(())
        };
        verify_storage()?;
        let capture = || Inputs::capture(root, &self.storage, self.has_model()?);
        if self.store.is_of(&capture()?.fingerprint)? {
            verify_storage()?;
            return Ok(false);
        }
        let _lock = Lock::take(&self.storage)?;
        // Another writer or an editor may have changed the project while we waited.
        let mut inputs = capture()?;
        for _ in 0..2 {
            if self.store.is_of(&inputs.fingerprint)? {
                verify_storage()?;
                return Ok(false);
            }
            let graph = self.graph(&inputs.files)?;
            let documents = Document::all(&graph, root)?;
            let mentions = Mention::all(&graph, root)?;
            let current = capture()?;
            if current.fingerprint == inputs.fingerprint {
                let snapshot = Snapshot {
                    fingerprint: &inputs.fingerprint,
                    graph: &graph,
                    documents: &documents,
                    mentions: &mentions,
                };
                verify_storage()?;
                let model = self.embeddings.model(&self.cache, inputs.model)?;
                self.store.keep(&snapshot, model.as_deref())?;
                verify_storage()?;
                return Ok(true);
            }
            inputs = current;
        }
        Err(error::Error::aborted("project changed during indexing, retry the query").into())
    }

    /// The graph of the code of `files`, read in the languages this program was built with:
    /// installed code is no part of it.
    fn graph(&self, files: &[Entry]) -> Result<Graph> {
        let mut builtins = self.builtins.lock().unwrap_or_else(PoisonError::into_inner);
        let code = builtins.read(files, &self.root, &self.cache)?;
        drop(builtins);
        Ok(code.into())
    }

    /// The directory of the repository.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root.directory
    }

    /// What is known of the repository, as of when it was last brought up to date.
    #[must_use]
    pub const fn store(&self) -> &Store {
        &self.store
    }

    /// What is about `question`, the most first.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub(crate) fn about(&self, question: &str, max: usize) -> Result<Vec<Declaration>> {
        let model = self.embeddings.model(&self.cache, self.has_model()?)?;
        self.store.about(question, model.as_deref(), max)
    }

    /// Whether the model is in the cache: then it is searched by what a question means, beside its words.
    ///
    /// # Errors
    ///
    /// When the model offered is not written right.
    pub(crate) fn has_model(&self) -> Result<bool> {
        Embeddings::available(&self.cache)
    }
}

fn replaced() -> error::Error {
    error::Error::aborted("The index database changed. Reopen the project and retry.")
}

#[cfg(test)]
mod tests {
    use super::{Cache, Index, Path, Root, Storage, Store};
    use crate::{Navigation, search::Query};
    use anyhow::{Context as _, Result};
    use error::{Error as Failure, Kind};

    fn empty() -> Result<Index> {
        let directory = std::env::current_dir()?;
        Ok(Index {
            storage: Storage::Cache(directory.clone()),
            identity: None,
            root: Root { here: directory.clone(), directory },
            store: Store::open(Path::new(":memory:"))?,
            cache: Cache::locate()?,
            embeddings: crate::Embeddings::new(),
            builtins: std::sync::Mutex::default(),
        })
    }

    fn rejected<T>(result: Result<T>) -> Result<Failure> {
        Ok(Failure::from(result.err().context("expected a failed request")?))
    }

    fn search(query: &str) -> Navigation {
        Navigation::CodeSearch { query: query.into(), within: None, limit: None, offset: None }
    }

    #[test]
    fn navigation_distinguishes_empty_results_from_invalid_input() -> Result<()> {
        let index = empty()?;
        for query in ["missing_name", "missing.rs"] {
            let page = search(query).answer(&index)?;
            assert!(page.is_empty());
        }
        let failure = rejected(search("  ").answer(&index))?;
        assert_eq!(failure.kind, Kind::InvalidArgument);
        Ok(())
    }

    #[test]
    fn expansion_distinguishes_zero_line_from_unknown_file() -> Result<()> {
        let index = empty()?;
        for (target, expected) in
            [("unknown.rs:0", Kind::InvalidArgument), ("unknown.rs:1", Kind::NotFound)]
        {
            let request = Navigation::CodeExpand {
                targets: vec![target.into()],
                depth: None,
                context: None,
                offset: None,
            };
            assert_eq!(rejected(request.answer(&index))?.kind, expected);
        }
        Ok(())
    }

    #[test]
    fn cli_misses_keep_search_guidance() -> Result<()> {
        let index = empty()?;
        let find = Query::Find { name: "save".into(), max: 10 };
        let affected = Query::Affected { files: vec!["tow.py".into()] };
        for (query, guidance) in
            [(find, "nothing is called `save`: `*` is any text"), (affected, "tow.py")]
        {
            let failure = rejected(query.run(&index))?;
            assert_eq!(failure.kind, Kind::NotFound);
            assert!(failure.message.contains(guidance));
        }
        Ok(())
    }
}
