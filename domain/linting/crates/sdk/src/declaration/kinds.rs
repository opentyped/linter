use std::{fmt, str::FromStr};

use crate::{Refusal, contract::opentyped::linter::code::Kind};

/// Kinds of declaration as a spec writes them, joined by `|`: `struct|enum`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kinds {
    written: String,
    kinds: Vec<Kind>,
}

impl Kinds {
    /// Every kind there is, as `*` says.
    #[must_use]
    pub fn any() -> Self {
        Self { written: "*".to_owned(), kinds: Kind::ALL.to_vec() }
    }

    /// Whether `kind` is one of them.
    #[must_use]
    pub fn has(&self, kind: Kind) -> bool {
        self.kinds.contains(&kind)
    }

    /// Each of them, in the order written.
    pub(crate) fn each(&self) -> impl Iterator<Item = Kind> {
        self.kinds.iter().copied()
    }
}

/// As written.
impl fmt::Display for Kinds {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.written)
    }
}

/// The first word that is no kind is refused, with all there are.
impl FromStr for Kinds {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        let kinds = text.split('|').map(str::parse).collect::<Result<_, String>>()?;
        Ok(Self { written: text.to_owned(), kinds })
    }
}
