use anyhow::Result;
use source::Cache;
use store::Directory;

use crate::{Subject, architect::Name, repository::Path};

/// What the index of a repository knows of its files, and the notes kept on them.
pub(crate) struct Index(index::Index);

impl Index {
    /// The one of the repository `directory` is in, as its code is now. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When the code cannot be read.
    pub(crate) fn open(directory: &std::path::Path, cache: &Cache) -> Result<Self> {
        Ok(Self(index::Index::open(directory, cache)?))
    }

    /// The paths of the files of code at `path` or under it, tests aside.
    fn code(&self, path: &Path) -> Result<Vec<String>> {
        let files = self.0.store().files().find_under(&Directory::from(path.to_string()))?;
        let code = files.iter().filter(|file| !file.test && file.language.is_some());
        Ok(code.map(|file| file.path.clone()).collect())
    }

    /// Whether there is code at `path` or under it, tests aside.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(crate) fn has_code(&self, path: &Path) -> Result<bool> {
        Ok(!self.code(path)?.is_empty())
    }

    /// Forgets what `name` noted on the code of `subject`, tests aside; of all of the code, all it noted.
    ///
    /// # Errors
    ///
    /// When the index cannot be read or written.
    pub(crate) fn forget(&self, name: &Name, subject: &Subject) -> Result<()> {
        let files = match subject {
            Subject::Directory(path) => self.code(path)?,
            Subject::Whole => {
                let notes = self.0.store().notes().find_by_author(name.as_ref())?;
                notes.iter().map(|it| it.path.clone()).collect()
            }
        };
        self.0.store().notes().forget(name.as_ref(), &files)
    }
}
