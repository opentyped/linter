//! What an architect is asked to judge, when it is not all of the code.

use anyhow::{Context as _, Result};
use index::Index;
use store::file;

/// A directory of the code, and the files of code in it.
pub(crate) struct Subject {
    /// Where it is, from the root.
    pub(crate) directory: String,
    /// The paths of its files of code, tests aside.
    pub(crate) files: Vec<String>,
}

impl Subject {
    /// The code in `directory`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub(crate) fn of(index: &Index, directory: &str) -> Result<Self> {
        let directory = directory.trim_end_matches('/');
        let files = file::db::under(&index.store, directory)?;
        let code = files.iter().filter(|file| !file.test && file.language.is_some());
        let files: Vec<String> = code.map(|file| file.path.clone()).collect();
        (!files.is_empty())
            .then(|| Self { directory: directory.to_owned(), files })
            .with_context(|| format!("there is no code in `{directory}`"))
    }
}
