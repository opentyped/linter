use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use anyhow::{Context as _, Result};
use graph::{Graph, Search};
use model::{Definition, Model};
use source::{Cache, Code, Files, Folder, digest};
use store::{Encoder, Store, Symbols, about};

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

/// The index of a repository.
pub struct Index {
    /// Where that is.
    pub folder: Folder,
    /// What is known of it.
    pub store: Store,
    cache: Cache,
}

impl Index {
    /// Makes one for the repository `directory` is in, or finds the one there is. The model it is searched with is
    /// downloaded to `cache`, once.
    ///
    /// # Errors
    ///
    /// When that is no Git repository, or it cannot be written.
    pub fn init(directory: &Path, cache: &Cache) -> Result<Self> {
        let directory = absolute(directory)?;
        let home = Path::new(Store::FILE).parent().context("the store is in a directory")?;
        let top = Files::root(&directory)?;
        let root = nearest(&directory, &top, |above| above.join(home).is_dir()).unwrap_or(top);
        fs::create_dir_all(root.join(home))?;
        // Git is not to see it: it is made of what is there, and made again.
        let unseen = root.join(home).join(".gitignore");
        if !unseen.exists() {
            fs::write(&unseen, "*.db*\n").with_context(|| unseen.display().to_string())?;
        }
        Model::new(&Definition::own()?, |part| cache.get(&part.url, &part.sha256))?;
        Self::of(root, directory, cache)
    }

    /// The one of the repository `directory` is in, as its code is now.
    ///
    /// # Errors
    ///
    /// When there is none, or the code cannot be read.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let directory = absolute(directory)?;
        let is = |above: &Path| above.join(Store::FILE).is_file();
        let root = nearest(&directory, &Files::root(&directory)?, is);
        let none = || format!("there is no index of {}: `init` makes one", directory.display());
        Self::of(root.with_context(none)?, directory.clone(), cache)
    }

    fn of(root: PathBuf, directory: PathBuf, cache: &Cache) -> Result<Self> {
        let store = Store::open(&root.join(Store::FILE))?;
        let index = Self { folder: Folder { root, directory }, store, cache: cache.clone() };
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
        let model = self.model()?;
        let model = model.as_ref();
        let stamp = stamp(root, &files, model.map_or("", |model| &model.name))?;
        if self.store.is_of(&stamp)? {
            return Ok(false);
        }
        let graph = Graph::from(Code::of(root, files, &self.cache)?);
        let texts = Search(&graph).texts(root)?;
        self.store.keep(&stamp, &graph, &texts, model.map(Meant).as_ref())?;
        Ok(true)
    }

    /// What is about `question`, the most first.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn about(&self, question: &str, max: usize) -> Result<Symbols> {
        let vector = self.model()?.and_then(|model| model.vectors(&[question.to_owned()]).pop());
        about(&self.store, question, vector.as_deref(), max)
    }

    /// What it is searched with beside words: nothing until that was downloaded.
    fn model(&self) -> Result<Option<Model>> {
        let definition = Definition::own()?;
        let parts = [&definition.weights, &definition.words, &definition.config];
        if parts.iter().any(|part| self.cache.kept(&part.sha256).is_none()) {
            return Ok(None);
        }
        let kept = |part: &model::Part| self.cache.get(&part.url, &part.sha256);
        Model::new(&definition, kept).map(Some)
    }
}

/// The nearest directory above `directory` that `is`, or that itself, in the repository at `top`: what is
/// outside of that is another's.
fn nearest(directory: &Path, top: &Path, is: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let inside = directory.ancestors().take_while(|above| above.starts_with(top));
    inside.into_iter().find(|above| is(above)).map(Path::to_owned)
}

fn absolute(directory: &Path) -> Result<PathBuf> {
    directory.canonicalize().with_context(|| directory.display().to_string())
}

/// What says that the store is what there is now: which files there are, how large each is and when it was
/// written, what it is searched with, and this program.
fn stamp(root: &Path, files: &[String], model: &str) -> Result<String> {
    // linter:allow once -- what builds this has it from there
    let mut all = format!("{}\0{model}", env!("CARGO_PKG_VERSION"));
    for path in files {
        let file = root.join(path).symlink_metadata().with_context(|| path.clone())?;
        let written = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
        write!(all, "\0{path}\0{}\0{}", file.len(), written.as_nanos())?;
    }
    Ok(digest(all.as_bytes()))
}
