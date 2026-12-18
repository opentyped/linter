//! Something a file declares.

use super::Kind;
use super::{DeclarationId, Numbered, Signature, Test};
use crate::Lines;

/// Something a file declares; the file is one too.
#[derive(Clone, Debug, Default)]
pub struct Declaration {
    /// The one it is declared in; none for a file.
    pub parent: Option<DeclarationId>,
    /// What it is.
    pub kind: Kind,
    /// Its name; a file's is without its extension.
    pub name: String,
    /// The lines it is on.
    pub lines: Lines,
    /// The line it starts on with what is written right above it of it: its comments and
    /// attributes. Its first line where there are none.
    pub lead: u32,
    /// Whether it can be named from outside.
    pub public: bool,
    /// How much of it is test code.
    pub test: Test,
    /// How it is declared, beside its name.
    pub signature: Signature,
    /// Its attributes, decorators or annotations.
    pub attributes: Vec<String>,
}

impl Declaration {
    /// A `kind` called `name` on `lines`, of which nothing else is known: a manifest is one.
    #[must_use]
    pub fn bare(kind: Kind, name: &str, lines: Lines) -> Self {
        Self { kind, name: name.to_owned(), lines, lead: lines.first, ..Self::default() }
    }

    /// Whether all of it is test code.
    #[must_use]
    pub const fn is_test(&self) -> bool {
        matches!(self.test, Test::All)
    }

    /// How many lines it has, but those of test code in it.
    #[must_use]
    pub const fn size(&self) -> u32 {
        match self.test {
            Test::All => self.lines.count(),
            Test::Lines(test) => self.lines.count().saturating_sub(test),
        }
    }
}

impl Numbered for Declaration {
    fn after(self, first: u32) -> Self {
        Self { parent: self.parent.after(first), ..self }
    }
}
