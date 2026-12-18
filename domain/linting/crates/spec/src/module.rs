use std::fmt::{self, Display, Formatter};

use crate::{quoted::Quoted, word::Word};

/// A file of code a spec names by where it is, of one of two kinds.
#[derive(Clone, Copy, Debug)]
pub enum Module<'a> {
    /// A language files are read in: where its file is.
    Language(&'a str),
    /// A rule: the name checks call it by, and where its module is.
    Rule(&'a str, &'a str),
}

impl<'a> Module<'a> {
    /// The word of its line.
    pub(crate) fn word(self) -> Word {
        match self {
            Self::Language(_) => Word::Language,
            Self::Rule(..) => Word::Rule,
        }
    }

    /// The texts of its line, in order.
    pub(crate) fn texts(self) -> Vec<&'a str> {
        match self {
            Self::Language(location) => vec![location],
            Self::Rule(name, location) => vec![name, location],
        }
    }

    /// Where its file is.
    #[must_use]
    pub fn location(self) -> &'a str {
        match self {
            Self::Language(location) | Self::Rule(_, location) => location,
        }
    }

    /// The words after whose last line its line goes, the first there is.
    pub(crate) fn anchors(self) -> &'static [Word] {
        match self {
            Self::Language(_) => &[Word::Language],
            Self::Rule(..) => &[Word::Rule, Word::Language],
        }
    }
}

/// Its line: `rule "uses" "<url>"`.
impl Display for Module<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.word().as_str())?;
        self.texts().into_iter().try_for_each(|text| write!(f, " {}", Quoted(text)))
    }
}
