//! A declaration as it is in the program, and its number.

use std::iter::successors;

use lang::{Binding, Gives, Names, Node, Space};

use crate::{File, file::Files};

/// A declaration, as it is in the code: what is around it, and the names it has of its own.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a> {
    pub(crate) files: Files<'a>,
    pub(crate) node: &'a Node,
}

impl<'a> Declaration<'a> {
    /// The declaration `node` of `files`.
    pub(crate) fn of(files: Files<'a>, node: u32) -> Self {
        Self { files, node: &files.nodes[node as usize] }
    }

    pub(crate) fn file(self) -> &'a File {
        &self.files.all[self.node.file as usize]
    }

    /// What its file names.
    pub(crate) fn names(self) -> &'a Names {
        &self.files.names[self.node.file as usize]
    }

    /// It and those around it, the innermost first.
    pub(crate) fn upward(self) -> impl Iterator<Item = Self> {
        successors(Some(self), |one| one.node.parent.map(|parent| Self::of(one.files, parent)))
    }

    /// Whether `name`, at the byte `at`, is one of its own, or of what is around it: a parameter, a
    /// variable. It hides what is declared outside.
    pub(crate) fn is_local(self, space: Space, name: &str, at: usize) -> bool {
        let locals = &self.names().locals;
        self.upward().any(|Self { node, .. }| {
            let mut params = node.signature.params.iter().filter(|_| space == Space::Value);
            params.any(|param| param.name == name)
                || locals
                    .get(&(node.id, space, name.to_owned()))
                    .is_some_and(|known| known.iter().any(|bytes| bytes.contains(&at)))
        })
    }

    /// The imports that make everything in a module known here, of those that may give `name`: what
    /// a file exports without a name is not among all it has.
    pub(crate) fn opening(self, name: &str) -> impl Iterator<Item = &'a Binding> {
        let language = self.file().language.as_ref();
        let nameless = language.and_then(|one| one.imports().names.nameless.as_ref());
        let is = nameless.is_none_or(|nameless| nameless != name);
        let around: Vec<u32> = self.upward().map(|one| one.node.id).collect();
        let name = name.to_owned();
        self.names().bindings.iter().filter(move |one| {
            let opens = matches!(one.gives, Gives::All) && around.contains(&one.within);
            opens && is && !one.but.contains(&name)
        })
    }

    /// It and what it is in inside its file, by their names, the outermost first; of a file, nothing.
    pub(crate) fn around(self) -> Vec<&'a str> {
        let around = self.upward().filter(|one| one.node.parent.is_some());
        let mut names: Vec<&str> = around.map(|one| one.node.name.as_str()).collect();
        names.reverse();
        names
    }

    /// Its qualified name; of a file, that of its namespace.
    pub(crate) fn name(self) -> Vec<String> {
        let own = self.around().into_iter().map(str::to_owned);
        self.names().namespace.clone().into_iter().chain(own).collect()
    }
}

/// A declaration, by its number across the project: files in path order, then as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Id(u32);

impl From<u32> for Id {
    fn from(at: u32) -> Self {
        Self(at)
    }
}

impl From<Id> for u32 {
    fn from(id: Id) -> Self {
        id.0
    }
}
