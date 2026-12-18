use std::fmt::{self, Display, Formatter};

use serde::Serialize;

/// Something that was noted, and whether what it is of is still there.
#[derive(Debug, Serialize)]
pub struct Note {
    /// What it is of: a path, and what in that file: `two.py:One.run`.
    pub of: String,
    /// Who said it.
    pub author: String,
    /// What.
    pub text: String,
    /// Whether what it is of is there no more, by that name.
    pub gone: bool,
}

impl Display for Note {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { of, author, text, gone } = self;
        let gone = if *gone { " (it is there no more)" } else { "" };
        write!(f, "{of}{gone}\n  {author}: {text}")
    }
}
