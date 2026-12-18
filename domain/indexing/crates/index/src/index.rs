use std::{collections::BTreeMap, path::Path, sync::OnceLock};

use anyhow::{Context as _, Result};
use graph::{Document, Graph, Mention};
use source::{Cache, Code, Repository, Root, runtime};
use store::{Declaration, Directory, Reading, Stamp, Store};

use crate::{
    answer::Status,
    embedding::{Definition, Model},
    fingerprint::Fingerprint,
    location::Location,
    lock::Lock,
};

/// The index of a repository.
pub struct Index {
    /// Where the repository is, and where in it who asks is.
    pub(crate) root: Root,
    /// What is known of it, as of when it was last brought up to date.
    pub(crate) store: Store,
    /// Where it is kept.
    pub(crate) location: Location,
    cache: Cache,
    /// The model it is searched with beside words, where that is in the cache.
    definition: Definition,
    /// That model, once it was read.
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
        let definition = Definition::own()?;
        let model = Model::fetch(&definition, cache)?;
        let location = Location::arch(&root.directory);
        Self::of(root, location, cache, definition, Some(model))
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
        let location = Location::of(&root.directory, cache);
        Self::of(root, location, cache, Definition::own()?, None)
    }

    /// The one of the repository at `root`, kept at `location`, as its code is now, searched with the model
    /// `definition` says; `model` is that model, where it was read already.
    fn of(
        root: Root,
        location: Location,
        cache: &Cache,
        definition: Definition,
        model: Option<Model>,
    ) -> Result<Self> {
        location.prepare()?;
        // Who makes one makes it alone.
        let lock = Lock::take(&location)?;
        let (own, before) = (location.file(), Location::cache(&root.directory, cache).file());
        // What was noted while it was elsewhere comes with it.
        if !own.exists() && before.exists() {
            Store::open(&before)?.copy(&own)?;
        }
        let store = Store::open(&own)?;
        drop(lock);
        let (cache, model) = (cache.clone(), model.map_or_else(OnceLock::new, OnceLock::from));
        let index = Self { root, store, location, cache, definition, model };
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
        let mut files = Repository::open(root)?.files(root)?.all;
        files.retain(|path| !self.location.holds(path));
        let fingerprint = Fingerprint::of(root, &files, self.has_model())?;
        let stamp = Stamp::from(fingerprint.as_ref());
        if self.store.is_of(stamp)? {
            return Ok(false);
        }
        // Of several programs that ask at once, one reads the code, and the others wait for what it finds.
        let _lock = Lock::take(&self.location)?;
        if self.store.is_of(stamp)? {
            return Ok(false);
        }
        let graph = Graph::from(Code::builtin(
            &self.root,
            files,
            &source::Store::from(&self.cache),
            &runtime::start()?,
        )?);
        let texts = Document::all(&graph, root)?;
        let mentions = Mention::all(&graph, root)?;
        let reading = Reading { stamp, graph: &graph, documents: &texts, mentions: &mentions };
        self.store.keep(&reading, self.model()?)?;
        Ok(true)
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
        self.location != Location::of(&self.root.directory, &self.cache)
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
    pub(crate) fn has_model(&self) -> bool {
        self.definition.is_kept(&self.cache)
    }

    /// What it is searched with beside words: nothing until that was downloaded.
    fn model(&self) -> Result<Option<&Model>> {
        if self.model.get().is_none() && self.has_model() {
            let model = Model::fetch(&self.definition, &self.cache)?;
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
            model: self.has_model(),
        })
    }
}

/// The repository `directory` is in: from the nearest above that has a place for an index, or all of it.
fn repository(directory: &Path) -> Result<Root> {
    let repository = Repository::open(directory)?;
    let has_place = |above: &Path| Location::has_arch(above) || above == repository.top();
    Root::find(directory, has_place)?.context("it is in no directory")
}
