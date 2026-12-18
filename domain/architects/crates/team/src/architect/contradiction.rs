use std::fmt;

/// How what one architect says does not fit together.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Contradiction {
    /// It comes after all the others, and after some by name.
    AllAndNamed,
    /// It comes after all the others, and says what only an author says: files it writes or reads, or when it is
    /// done.
    AllAndAuthor,
    /// It writes no file, and says what else only an author says: files it reads, or when it is done.
    AuthorWithoutWrites,
}

impl fmt::Display for Contradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AllAndNamed => "comes after all the others, and after some by name",
            Self::AllAndAuthor => {
                "sums up what the others said, and changes, reads or says when it is done"
            }
            Self::AuthorWithoutWrites => {
                "changes nothing, and reads only some files or says when it is done"
            }
        })
    }
}
