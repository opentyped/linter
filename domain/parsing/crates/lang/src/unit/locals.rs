//! The names declarations give of their own.

use std::collections::HashMap;

use super::Renumber;
use position::Span;

use crate::DeclarationId;

/// The names each declaration gives of its own, and the bytes where each holds: there it hides
/// what is declared outside.
#[derive(Clone, Debug, Default)]
pub struct LocalMap(HashMap<(DeclarationId, Space, String), Vec<Span>>);

impl LocalMap {
    /// Gives `name` of `space` to `declaration`, in `span`.
    pub(crate) fn add(
        &mut self,
        declaration: DeclarationId,
        space: Space,
        name: String,
        span: Span,
    ) {
        self.0.entry((declaration, space, name)).or_default().push(span);
    }

    /// Each name given: the declaration that gives it, its space, and the name.
    pub fn names(&self) -> impl Iterator<Item = (DeclarationId, Space, &str)> {
        self.0.keys().map(|(declaration, space, name)| (*declaration, *space, name.as_str()))
    }

    /// Whether `name` of `space` is the declaration's own at `byte`.
    #[must_use]
    pub fn holds(&self, declaration: DeclarationId, space: Space, name: &str, byte: usize) -> bool {
        let spans = self.0.get(&(declaration, space, name.to_owned()));
        spans.is_some_and(|spans| spans.iter().any(|span| span.holds(byte)))
    }
}

impl Renumber for LocalMap {
    fn after(self, first: u32) -> Self {
        let moved = self.0.into_iter();
        Self(
            moved
                .map(|((declaration, space, name), spans)| {
                    ((declaration.after(first), space, name), spans)
                })
                .collect(),
        )
    }
}

/// What a name a declaration gives of its own is the name of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Space {
    /// A value: a parameter, a variable.
    Value,
    /// A type: a type parameter.
    Type,
}
