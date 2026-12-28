use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Arc, Mutex, PoisonError},
};

use anyhow::Result;
use download::Cache;
use graph::{Graph, Mention};
use source::{Builtins, Entry, Root};
use store::{Declaration, Directory, Document, Snapshot, Store};

use crate::{
    answer::Status,
    embedding::{Definition, Model},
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
    /// Readers can finish with their own handle after cache eviction.
    model: Mutex<Option<Arc<Model>>>,
}

impl Index {
    /// Makes one that is kept in the repository `directory` is in, or finds the one there is. The model it is searched
    /// with is downloaded to `cache`, once.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or it cannot be written.
    pub fn init(directory: &Path, cache: &Cache) -> Result<Self> {
        let root = Root::repository(directory, Storage::has_arch)?;
        let model = Model::fetch(&Definition::potion()?, cache)?;
        let storage = Storage::arch(&root.directory);
        Self::of(root, storage, cache, Some(model)).map(|(index, _)| index)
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
        Self::of(root, storage, cache, None).map(|(index, _)| index)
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
        Self::of(root, storage, cache, None).map(|(index, changed)| (Arc::new(index), changed))
    }

    /// The one of the repository at `root`, kept in `storage`, as its code is now; `model` is the model it is
    /// searched with, where it was read already.
    fn of(
        root: Root,
        storage: Storage,
        cache: &Cache,
        model: Option<Model>,
    ) -> Result<(Self, bool)> {
        storage.prepare()?;
        let previous = matches!(storage, Storage::Arch(_))
            .then(|| store::local::cached(&root.directory, cache.directory()));
        let before = Identity::read(&storage)?;
        let store = Store::open_in(storage.directory(), previous.as_deref())?;
        let identity = Identity::read(&storage)?;
        anyhow::ensure!(identity.is_some() && (before.is_none() || before == identity), replaced());
        let cache = cache.clone();
        let model = Mutex::new(model.map(Arc::new));
        let index =
            Self { root, store, storage, cache, model, identity, builtins: Mutex::default() };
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
                self.store.keep(&snapshot, self.model(inputs.model)?.as_deref())?;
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
        self.store.about(question, self.model(self.has_model()?)?.as_deref(), max)
    }

    /// Whether the model is in the cache: then it is searched by what a question means, beside its words.
    ///
    /// # Errors
    ///
    /// When the model offered is not written right.
    pub(crate) fn has_model(&self) -> Result<bool> {
        Ok(Definition::potion()?.is_kept(&self.cache))
    }

    /// Use the same availability decision for the fingerprint and its vectors.
    fn model(&self, available: bool) -> Result<Option<Arc<Model>>> {
        let mut loaded = self.model.lock().unwrap_or_else(PoisonError::into_inner);
        if !available {
            *loaded = None;
        } else if loaded.is_none() {
            *loaded = Some(Arc::new(Model::cached(&Definition::potion()?, &self.cache)?));
        }
        Ok(loaded.clone())
    }

    /// What is indexed.
    pub(crate) fn status(&self) -> Result<Status> {
        let files = self.store.files().find_under(&Directory::default())?;
        let mut languages = BTreeMap::new();
        for language in files.iter().filter_map(|file| file.language.clone()) {
            *languages.entry(language).or_default() += 1;
        }
        Ok(Status {
            languages,
            root: self.root.directory.display().to_string(),
            files: files.len(),
            tests: files.iter().filter(|file| file.test).count(),
            declared: self.store.declarations().count()?,
            model: self.has_model()?,
        })
    }
}

fn replaced() -> error::Error {
    error::Error::aborted("The index database changed. Reopen the project and retry.")
}

#[cfg(test)]
mod tests {
    use super::{Cache, Index, Path, Root, Storage, Store};
    use crate::{Navigation, Question};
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
            model: std::sync::Mutex::default(),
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
        let find = Question::Find { name: "save".into(), max: 10 };
        let affected = Question::Affected { files: vec!["tow.py".into()] };
        for (question, guidance) in
            [(find, "nothing is called `save`: `*` is any text"), (affected, "tow.py")]
        {
            let failure = rejected(question.answer(&index))?;
            assert_eq!(failure.kind, Kind::NotFound);
            assert!(failure.message.contains(guidance));
        }
        Ok(())
    }
}
