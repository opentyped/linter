//! What a scope answers for a name.

use lang::DeclarationId;

use crate::symbol::Import;

/// What a scope answers for a name: each case says where to go on.
pub(crate) enum Binding<'a> {
    /// One declaration.
    Declared(DeclarationId),
    /// What an import gives: follow it, then the rest of the name.
    Imported(Import<'a>),
    /// What these imports of everything give, where they agree.
    Globs(Vec<Import<'a>>),
    /// What the types around inherit: ask them.
    Inherited,
    /// Not here: look further.
    Unbound,
    /// Not known, and not to be looked for further.
    Unknown,
}

impl<'a> Binding<'a> {
    /// The declaration `node`, when there is one; else not here.
    pub(crate) fn declared(node: Option<DeclarationId>) -> Self {
        node.map_or(Self::Unbound, Self::Declared)
    }

    /// What `globs` give, when there are any; else not here.
    pub(crate) fn globs(globs: Vec<Import<'a>>) -> Self {
        if globs.is_empty() { Self::Unbound } else { Self::Globs(globs) }
    }

    /// The import it follows, when it is one.
    pub(crate) const fn import(&self) -> Option<Import<'a>> {
        if let Self::Imported(import) = self { Some(*import) } else { None }
    }
}
