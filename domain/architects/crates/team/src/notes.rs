use anyhow::Result;
use store::Store;

use crate::{Subject, architect::Name};

/// What the architects noted on the code, as its index keeps it.
pub(crate) struct Notes<'a>(&'a Store);

impl<'a> From<&'a Store> for Notes<'a> {
    fn from(store: &'a Store) -> Self {
        Self(store)
    }
}

impl Notes<'_> {
    /// Forgets what `name` noted on the code of `subject`, tests aside; of all of the code, all it noted.
    ///
    /// # Errors
    ///
    /// When they cannot be read or written.
    pub(crate) fn forget(&self, name: &Name, subject: &Subject) -> Result<()> {
        let notes = self.0.notes();
        let paths = match subject {
            Subject::Directory(_) => subject.code(self.0)?,
            Subject::Whole => {
                notes.find_by_author(name.as_ref())?.into_iter().map(|it| it.path).collect()
            }
        };
        notes.forget(name.as_ref(), &paths)
    }
}
