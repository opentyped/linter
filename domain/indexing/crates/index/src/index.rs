use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Mutex, OnceLock, PoisonError},
};

use anyhow::{Context as _, Result};
use download::Cache;
use graph::{Graph, Mention};
use source::{Builtins, Entry, Repository, Root};
use store::{Declaration, Directory, Document, Snapshot, Store};

use crate::{
    answer::Status,
    embedding::{Definition, Model},
    fingerprint::Inputs,
    lock::Lock,
    storage::Storage,
};

/// The index of a repository.
pub struct Index {
    /// Where the repository is, and where in it who asks is.
    pub(crate) root: Root,
    /// What is known of it, as of when it was last brought up to date.
    pub(crate) store: Store,
    /// Where it is kept.
    pub(crate) storage: Storage,
    cache: Cache,
    builtins: Mutex<Builtins>,
    /// The model it is searched with beside words, once it was read.
    model: OnceLock<Model>,
}

impl Index {
    /// Makes one that is kept in the repository `directory` is in, or finds the one there is. The model it is searched
    /// with is downloaded to `cache`, once.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or it cannot be written.
    pub fn init(directory: &Path, cache: &Cache) -> Result<Self> {
        let root = repository(directory)?;
        let model = Model::fetch(&Definition::potion()?, cache)?;
        let storage = Storage::arch(&root.directory);
        Self::of(root, storage, cache, Some(model))
    }

    /// The one of the repository `directory` is in, as its code is now. It is kept there where that has a place for
    /// it, beside what else is kept of the repository; and else in `cache`: nothing is written where nobody asked
    /// for it.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or the code cannot be read.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let root = repository(directory)?;
        let storage = Storage::of(&root.directory, cache);
        Self::of(root, storage, cache, None)
    }

    /// The one of the repository at `root`, kept in `storage`, as its code is now; `model` is the model it is
    /// searched with, where it was read already.
    fn of(root: Root, storage: Storage, cache: &Cache, model: Option<Model>) -> Result<Self> {
        storage.prepare()?;
        let previous = matches!(storage, Storage::Arch(_))
            .then(|| store::local::cached(&root.directory, cache.directory()));
        let store = Store::open_in(storage.directory(), previous.as_deref())?;
        let (cache, model) = (cache.clone(), model.map_or_else(OnceLock::new, OnceLock::from));
        let index = Self { root, store, storage, cache, model, builtins: Mutex::default() };
        index.refresh()?;
        Ok(index)
    }

    /// Brings it up to date: reads the code again where that changed since it was last read, and says whether it
    /// did.
    ///
    /// # Errors
    ///
    /// When the code cannot be read, or the store cannot be written.
    pub fn refresh(&self) -> Result<bool> {
        let root = &self.root.directory;
        let capture = || Inputs::capture(root, &self.storage, self.has_model()?);
        if self.store.is_of(&capture()?.fingerprint)? {
            return Ok(false);
        }
        let _lock = Lock::take(&self.storage)?;
        // Another writer or an editor may have changed the project while we waited.
        let mut inputs = capture()?;
        for _ in 0..2 {
            if self.store.is_of(&inputs.fingerprint)? {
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
                self.store.keep(&snapshot, self.model()?)?;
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

    /// Whether it would be opened elsewhere now: in `arch/`, as soon as the repository has a place for it there.
    #[must_use]
    pub fn has_moved(&self) -> bool {
        self.storage != Storage::of(&self.root.directory, &self.cache)
    }

    /// What is about `question`, the most first.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub(crate) fn about(&self, question: &str, max: usize) -> Result<Vec<Declaration>> {
        self.store.about(question, self.model()?, max)
    }

    /// Whether the model is in the cache: then it is searched by what a question means, beside its words.
    ///
    /// # Errors
    ///
    /// When the model offered is not written right.
    pub(crate) fn has_model(&self) -> Result<bool> {
        Ok(Definition::potion()?.is_kept(&self.cache))
    }

    /// What it is searched with beside words: nothing until that was downloaded.
    fn model(&self) -> Result<Option<&Model>> {
        if self.model.get().is_none() && self.has_model()? {
            let model = Model::fetch(&Definition::potion()?, &self.cache)?;
            return Ok(Some(self.model.get_or_init(|| model)));
        }
        Ok(self.model.get())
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

/// The repository `directory` is in: from the nearest above that has a place for an index, or all of it.
fn repository(directory: &Path) -> Result<Root> {
    let repository = Repository::open(directory)?;
    let has_place = |above: &Path| Storage::has_arch(above) || above == repository.top();
    Root::nearest(directory, has_place)?.context("it is in no directory")
}

#[cfg(test)]
mod tests {
    use super::{Cache, Index, OnceLock, Path, Root, Storage, Store};
    use crate::{Navigation, Question};
    use anyhow::{Context as _, Result};
    use error::{Error as Failure, Kind};

    fn empty() -> Result<Index> {
        let directory = std::env::current_dir()?;
        Ok(Index {
            storage: Storage::Cache(directory.clone()),
            root: Root { here: directory.clone(), directory },
            store: Store::open(Path::new(":memory:"))?,
            cache: Cache::locate()?,
            model: OnceLock::new(),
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
            let request =
                Navigation::CodeExpand { targets: vec![target.into()], depth: None, offset: None };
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
