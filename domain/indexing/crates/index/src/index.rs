use std::{
    fmt::Write as _,
    fs::{self, File},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::UNIX_EPOCH,
};

use anyhow::{Context as _, Result};
use graph::{Document, Graph, Mention};
use source::{Cache, Code, Files, Folder, Languages, digest};
use store::{Declaration, Encoder, Store, about};

use crate::{
    definition::{Definition, Part},
    model::Model,
};

/// A model, as the store has it.
struct Meant<'a>(&'a Model);

impl Encoder for Meant<'_> {
    fn name(&self) -> &str {
        &self.0.name
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        self.0.vectors(texts)
    }
}

/// Where a repository keeps it, beside what else is kept of one.
const HOME: &str = "arch";

/// The index of a repository.
pub struct Index {
    /// Where that is.
    pub folder: Folder,
    /// What is known of it.
    pub store: Store,
    /// The directory it is kept in.
    pub(crate) home: PathBuf,
    cache: Cache,
    /// What it is searched with beside words, once that was asked for.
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
        let folder = folder(directory)?;
        Model::new(&Definition::own()?, |part| cache.get(&part.url, &part.sha256))?;
        let home = folder.root.join(HOME);
        Self::of(folder, home, cache)
    }

    /// The one of the repository `directory` is in, as its code is now. It is kept there where that has a place for
    /// it, beside what else is kept of the repository; and else in `cache`: nothing is written where nobody asked
    /// for it.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or the code cannot be read.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let folder = folder(directory)?;
        let home = home(&folder.root, cache);
        Self::of(folder, home, cache)
    }

    fn of(folder: Folder, home: PathBuf, cache: &Cache) -> Result<Self> {
        fs::create_dir_all(&home)?;
        // Git is not to see it: it is made of what is there, and made again.
        let unseen = home.join(".gitignore");
        if !unseen.exists() {
            fs::write(&unseen, "*.db*\n").with_context(|| unseen.display().to_string())?;
        }
        // Who makes one makes it alone.
        let alone = alone(&home)?;
        let (own, before) = (home.join(Store::FILE), apart(&folder.root, cache).join(Store::FILE));
        // What was noted while it was elsewhere comes with it.
        if !own.exists() && before.exists() {
            Store::open(&before)?.copy(&own)?;
        }
        let store = Store::open(&own)?;
        drop(alone);
        let index = Self { folder, store, home, cache: cache.clone(), model: OnceLock::new() };
        index.sync()?;
        Ok(index)
    }

    /// Has it know the code as it is now; whether something changed since it last did.
    ///
    /// # Errors
    ///
    /// When the code cannot be read, or the store cannot be written.
    pub fn sync(&self) -> Result<bool> {
        let root = &self.folder.root;
        let mut files = Files::of(root)?.all;
        // It is no part of what it is of, also where Git was not told so.
        let own = format!("{HOME}/{}", Store::FILE);
        files.retain(|path| !path.starts_with(&own));
        let stamp = stamp(root, &files, self.has_meaning()?)?;
        if self.store.is_of(&stamp)? {
            return Ok(false);
        }
        // Of several programs that ask at once, one reads the code, and the others wait for what it finds.
        let _alone = alone(&self.home)?;
        if self.store.is_of(&stamp)? {
            return Ok(false);
        }
        let graph = Graph::from(Code::of(root, files, &self.cache)?);
        let texts = Document::all(&graph, root)?;
        let mentions = Mention::all(&graph, root)?;
        let code = store::Code { graph: &graph, texts: &texts, mentions: &mentions };
        self.store.keep(&stamp, &code, self.model()?.map(Meant).as_ref())?;
        Ok(true)
    }

    /// Whether it is where it is kept now: that is another place as soon as the repository has one for it.
    #[must_use]
    pub fn is_at_home(&self) -> bool {
        self.home == home(&self.folder.root, &self.cache)
    }

    /// What is about `question`, the most first.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn about(&self, question: &str, max: usize) -> Result<Vec<Declaration>> {
        let model = self.model()?;
        let vector = model.and_then(|model| model.vectors(&[question.to_owned()]).pop());
        about(&self.store, question, vector.as_deref(), max)
    }

    /// Whether it is searched by what a question means, beside its words.
    ///
    /// # Errors
    ///
    /// Never, when this was built as it was tested.
    pub fn has_meaning(&self) -> Result<bool> {
        let definition = Definition::own()?;
        let parts = [&definition.weights, &definition.words, &definition.config];
        Ok(parts.iter().all(|part| self.cache.has(&part.sha256)))
    }

    /// What it is searched with beside words: nothing until that was downloaded.
    fn model(&self) -> Result<Option<&Model>> {
        if self.model.get().is_none() && self.has_meaning()? {
            let kept = |part: &Part| self.cache.get(&part.url, &part.sha256);
            let model = Model::new(&Definition::own()?, kept)?;
            return Ok(Some(self.model.get_or_init(|| model)));
        }
        Ok(self.model.get())
    }
}

/// Whether `root` keeps what it is held to, or an index: others may call a directory so too.
fn is_place(root: &Path) -> bool {
    ["arch.spec", Store::FILE].iter().any(|file| root.join(HOME).join(file).is_file())
}

/// The repository `directory` is in: from the nearest above that has a place for an index, or all of it.
fn folder(directory: &Path) -> Result<Folder> {
    let top = Files::root(directory)?;
    let has_place = |above: &Path| is_place(above) || above == top;
    Folder::find(directory, has_place)?.context("it is in no directory")
}

/// Where the index of the repository at `root` is kept.
fn home(root: &Path, cache: &Cache) -> PathBuf {
    if is_place(root) { root.join(HOME) } else { apart(root, cache) }
}

/// Where the index of the repository at `root` is kept, when that has no place for it.
fn apart(root: &Path, cache: &Cache) -> PathBuf {
    cache.0.join("indexes").join(digest(root.as_os_str().as_encoded_bytes()))
}

/// Waits until no other program changes the index in `home`: until what is given is dropped, none does. The
/// directory itself is locked, as `SQLite` has locks of its own on the file.
fn alone(home: &Path) -> Result<File> {
    let home = File::open(home)?;
    home.lock()?;
    Ok(home)
}

/// What says that the store is what there is now: which files there are, how large each is and when it was
/// written, what it is searched with, and this program with the languages it knows.
fn stamp(root: &Path, files: &[String], meaning: bool) -> Result<String> {
    // linter:allow once -- what builds this has it from there
    let mut all = format!("{}\0{}\0{meaning}", env!("CARGO_PKG_VERSION"), Languages::mark());
    for path in files {
        let file = root.join(path).symlink_metadata().with_context(|| path.clone())?;
        let written = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
        write!(all, "\0{path}\0{}\0{}", file.len(), written.as_nanos())?;
    }
    Ok(digest(all.as_bytes()))
}
