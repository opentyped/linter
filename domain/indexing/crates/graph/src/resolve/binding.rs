//! What a scope answers for a name.

use lang::DeclarationId;

use super::Resolution;
use crate::symbol::Import;

/// What a scope answers for a name: each case says where to go on.
pub(crate) enum Binding<'a> {
    /// A declaration or the target of a re-export.
    Resolved(Resolution),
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
        node.map_or(Self::Unbound, |id| Self::Resolved(Resolution::Declaration(id)))
    }

    /// Repeated imports of one path agree. Different paths need overload or runtime information.
    pub(crate) fn named(imports: &[Import<'a>]) -> Self {
        let Some((first, others)) = imports.split_first() else { return Self::Unbound };
        if others.iter().all(|other| other.bound() == first.bound()) {
            Self::Imported(*first)
        } else {
            Self::Unknown
        }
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
