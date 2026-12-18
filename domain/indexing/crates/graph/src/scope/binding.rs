//! What a scope answers for a name.

use lang::Binding as Import;

use crate::symbol::Id;

/// What a scope answers for a name: each case says where to go on.
pub(crate) enum Binding<'a> {
    /// One declaration.
    Declared(Id),
    /// What an import gives: follow it, then the rest of the name.
    Imported(&'a Import),
    /// What these imports of everything give, where they agree.
    Opened(Vec<&'a Import>),
    /// What the types around inherit: ask them.
    Inherited,
    /// Not here: look further.
    Unbound,
    /// Not known, and not to be looked for further.
    Unknown,
}

impl<'a> Binding<'a> {
    /// The declaration `node`, when there is one; else not here.
    pub(crate) fn declared(node: Option<u32>) -> Self {
        node.map_or(Self::Unbound, |node| Self::Declared(node.into()))
    }

    /// What `globs` give, when there are any; else not here.
    pub(crate) fn opened(globs: Vec<&'a Import>) -> Self {
        if globs.is_empty() { Self::Unbound } else { Self::Opened(globs) }
    }

    /// The import it follows, when it is one.
    pub(crate) const fn import(&self) -> Option<&'a Import> {
        if let Self::Imported(import) = self { Some(import) } else { None }
    }
}
