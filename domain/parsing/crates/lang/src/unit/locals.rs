//! Local names and receivers of declarations.

use std::collections::HashMap;

use super::Renumber;
use position::Span;

use crate::DeclarationId;

/// The names that hide outer declarations in each scope, method receivers and trait impl targets.
#[derive(Clone, Debug, Default)]
pub struct LocalMap {
    names: HashMap<(DeclarationId, Space, String), Vec<Span>>,
    receivers: HashMap<DeclarationId, Receiver>,
    impl_owners: HashMap<DeclarationId, String>,
}

impl LocalMap {
    /// Gives `name` of `space` to `declaration`, in `span`.
    pub(crate) fn add(
        &mut self,
        declaration: DeclarationId,
        space: Space,
        name: String,
        span: Span,
    ) {
        self.names.entry((declaration, space, name)).or_default().push(span);
    }

    pub(crate) fn set_receiver(&mut self, declaration: DeclarationId, receiver: Receiver) {
        self.receivers.insert(declaration, receiver);
    }

    /// How the method takes its receiver, if present and recognized.
    #[must_use]
    pub fn receiver(&self, declaration: DeclarationId) -> Option<Receiver> {
        self.receivers.get(&declaration).copied()
    }

    pub(crate) fn set_impl_owner(&mut self, declaration: DeclarationId, owner: String) {
        self.impl_owners.insert(declaration, owner);
    }

    /// The type written on a trait impl, including its generic arguments.
    #[must_use]
    pub fn impl_owner(&self, declaration: DeclarationId) -> Option<&str> {
        self.impl_owners.get(&declaration).map(String::as_str)
    }

    /// Each name given: the declaration that gives it, its space, and the name.
    pub fn names(&self) -> impl Iterator<Item = (DeclarationId, Space, &str)> {
        self.names.keys().map(|(declaration, space, name)| (*declaration, *space, name.as_str()))
    }

    /// Whether `name` of `space` is the declaration's own at `byte`.
    #[must_use]
    pub fn holds(&self, declaration: DeclarationId, space: Space, name: &str, byte: usize) -> bool {
        let spans = self.names.get(&(declaration, space, name.to_owned()));
        spans.is_some_and(|spans| spans.iter().any(|span| span.holds(byte)))
    }
}

impl Renumber for LocalMap {
    fn after(self, first: u32) -> Self {
        Self {
            names: self
                .names
                .into_iter()
                .map(|((declaration, space, name), spans)| {
                    ((declaration.after(first), space, name), spans)
                })
                .collect(),
            receivers: moved(self.receivers, first),
            impl_owners: moved(self.impl_owners, first),
        }
    }
}

fn moved<T>(entries: HashMap<DeclarationId, T>, first: u32) -> HashMap<DeclarationId, T> {
    entries.into_iter().map(|(id, value)| (id.after(first), value)).collect()
}

/// How a method takes its receiver.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Receiver {
    /// By value, including a mutable binding.
    Value,
    /// By shared reference.
    Shared,
    /// By mutable reference.
    Mutable,
}

/// What a name a declaration gives of its own is the name of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Space {
    /// A value: a parameter, a variable.
    Value,
    /// A type: a type parameter.
    Type,
}
