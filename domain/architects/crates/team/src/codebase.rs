use anyhow::{Result, ensure};
use download::Cache;
use store::Directory;

use relative_path::RelativePath;

use crate::{Refusal, Subject, architect::Name};

/// The code of a repository, as its index knows it, with the notes kept on it.
pub(crate) struct Codebase(index::Index);

impl Codebase {
    /// That of the repository `directory` is in, as it is now. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub(crate) fn open(directory: &std::path::Path, cache: &Cache) -> Result<Self> {
        Ok(Self(index::Index::open(directory, cache)?))
    }

    /// The paths of its files at `path` or under it, tests aside.
    fn files(&self, path: &RelativePath) -> Result<Vec<String>> {
        let files = self.0.store().files().find_under(&Directory::from(path.to_string()))?;
        let code = files.iter().filter(|file| !file.test && file.language.is_some());
        Ok(code.map(|file| file.path.clone()).collect())
    }

    /// The subject at `path`, from the root: all of it without one, and for the root.
    ///
    /// # Errors
    ///
    /// When it is a directory with none of it, or the index cannot be read.
    pub(crate) fn subject(&self, path: Option<&str>) -> Result<Subject> {
        let subject = Subject::of(path);
        if let Subject::Directory(path) = &subject {
            ensure!(!self.files(path)?.is_empty(), Refusal::NoCode(path.clone()));
        }
        Ok(subject)
    }

    /// Forgets what `name` noted on it in `subject`, tests aside; of all of it, all it noted.
    ///
    /// # Errors
    ///
    /// When the index cannot be read or written.
    pub(crate) fn forget(&self, name: &Name, subject: &Subject) -> Result<()> {
        let files = match subject {
            Subject::Directory(path) => self.files(path)?,
            Subject::Whole => {
                let notes = self.0.store().notes().find_by_author(name.as_ref())?;
                notes.iter().map(|it| it.path.clone()).collect()
            }
        };
        self.0.store().notes().forget(name.as_ref(), &files)
    }
}
