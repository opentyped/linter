use std::{
    fmt::Write as _,
    fs::{self, File},
    path::Path,
    sync::OnceLock,
    time::UNIX_EPOCH,
};

use anyhow::{Context as _, Result};
use graph::{Graph, Mention, Text};
use source::{Cache, Code, Files, Folder, Languages, digest};
use store::{Encoder, Store, Symbols, about};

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
    cache: Cache,
    /// What it is searched with beside words, once that was asked for.
    model: OnceLock<Model>,
}

impl Index {
    /// Makes one for the repository `directory` is in, or finds the one there is. The model it is searched with is
    /// downloaded to `cache`, once.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or it cannot be written.
    pub fn init(directory: &Path, cache: &Cache) -> Result<Self> {
        let top = Files::root(directory)?;
        let has_place = |above: &Path| above.join(HOME).is_dir() || above == top;
        let folder = Folder::find(directory, has_place)?.context("it is in no directory")?;
        Model::new(&Definition::own()?, |part| cache.get(&part.url, &part.sha256))?;
        Self::of(folder, cache)
    }

    /// The one of the repository `directory` is in, as its code is now. Where that keeps what it is held to,
    /// there is a place for one, and it is made.
    ///
    /// # Errors
    ///
    /// When there is none, and no place for one; or the code cannot be read.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let folder = Folder::find(directory, |above| above.join(HOME).is_dir())?;
        let none =
            || format!("there is no index of {}: `search init` makes one", directory.display());
        Self::of(folder.with_context(none)?, cache)
    }

    fn of(folder: Folder, cache: &Cache) -> Result<Self> {
        let home = folder.root.join(HOME);
        fs::create_dir_all(&home)?;
        // Git is not to see it: it is made of what is there, and made again.
        let unseen = home.join(".gitignore");
        if !unseen.exists() {
            fs::write(&unseen, "*.db*\n").with_context(|| unseen.display().to_string())?;
        }
        // Who makes one makes it alone.
        let alone = alone(&folder.root)?;
        let store = Store::open(&folder.root.join(Store::FILE))?;
        drop(alone);
        let index = Self { folder, store, cache: cache.clone(), model: OnceLock::new() };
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
        let files = Files::of(root)?.all;
        let stamp = stamp(root, &files, self.has_meaning()?)?;
        if self.store.is_of(&stamp)? {
            return Ok(false);
        }
        // Of several programs that ask at once, one reads the code, and the others wait for what it finds.
        let _alone = alone(root)?;
        if self.store.is_of(&stamp)? {
            return Ok(false);
        }
        let graph = Graph::from(Code::of(root, files, &self.cache)?);
        let texts = Text::all(&graph, root)?;
        let mentions = Mention::all(&graph, root)?;
        let code = store::Code { graph: &graph, texts: &texts, mentions: &mentions };
        self.store.keep(&stamp, &code, self.model()?.map(Meant).as_ref())?;
        Ok(true)
    }

    /// What is about `question`, the most first.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn about(&self, question: &str, max: usize) -> Result<Symbols> {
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

/// Waits until no other program changes the index of the repository at `root`: until what is given is dropped,
/// none does. The directory itself is locked, as `SQLite` has locks of its own on the file.
fn alone(root: &Path) -> Result<File> {
    let home = File::open(root.join(HOME))?;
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
