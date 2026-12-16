//! The store of a repository, kept as its code is.

use std::{fmt::Write as _, fs, path::Path, time::UNIX_EPOCH};

use anyhow::{Context as _, Result};
use graph::Search;
use model::Model;
use spec::Lock;
use store::{Encoder, Store};

use crate::{Repo, cache::digest, files::Files, repo::HOME};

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

/// What says that the store is what there is now: which files there are, how large each is and when it was
/// written, what reads them, and this program.
fn stamp(root: &Path, files: &[String], read_by: &str) -> Result<String> {
    // linter:allow once -- what builds this has it from there
    let mut all = format!("{}\0{read_by}", env!("CARGO_PKG_VERSION"));
    for path in files {
        let file = root.join(path).symlink_metadata().with_context(|| path.clone())?;
        let written = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
        write!(all, "\0{path}\0{}\0{}", file.len(), written.as_nanos())?;
    }
    Ok(digest(all.as_bytes()))
}

impl Repo {
    /// What is known of its code now: as it was kept, when nothing changed since.
    ///
    /// # Errors
    ///
    /// When the code cannot be read, or the store cannot be written.
    pub fn index(&self, lock: &Lock) -> Result<Store> {
        let root = &self.folder.root;
        // Git is not to see it: it is made of what is there, and made again.
        let unseen = root.join(HOME).join(".gitignore");
        if !unseen.exists() {
            fs::write(&unseen, "*.db*\n").with_context(|| unseen.display().to_string())?;
        }
        let store = Store::open(&root.join(Store::FILE))?;
        let files = Files::of(root)?.all;
        let stamp = stamp(root, &files, &format!("{}{}", self.kept.text, lock.text()?))?;
        if !store.is_of(&stamp)? {
            let graph = self.graph(lock)?;
            let texts = Search(&graph).texts(root)?;
            let model = self.model(lock)?;
            let meant = model.as_ref().map(Meant);
            store.keep(&stamp, &graph, &texts, meant.as_ref())?;
        }
        Ok(store)
    }
}
