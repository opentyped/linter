//! A declaration as it is in the program, and its number.

use std::iter::successors;

use crate::Node;
use lang::{Binding as Import, Gives, Names, Space};

use super::Id;
use crate::{File, file::Files};

/// A declaration, as it is in the code: what is around it, and the names it has of its own.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a> {
    pub(crate) files: Files<'a>,
    pub(crate) node: &'a Node,
}

impl<'a> Declaration<'a> {
    /// The declaration `id` of `files`.
    pub(crate) fn of(files: Files<'a>, id: Id) -> Self {
        Self { files, node: files.node(id) }
    }

    /// Its number across the project.
    pub(crate) const fn id(self) -> Id {
        Id::of(self.node)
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
        successors(Some(self), |one| {
            one.node.declaration.parent.map(|parent| Self::of(one.files, parent.into()))
        })
    }

    /// Whether `name`, at the byte `at`, is one of its own, or of what is around it: a parameter, a
    /// variable. It hides what is declared outside.
    pub(crate) fn is_local(self, space: Space, name: &str, at: usize) -> bool {
        let locals = &self.names().locals;
        self.upward().any(|Self { node, .. }| {
            let mut params =
                node.declaration.signature.params.iter().filter(|_| space == Space::Value);
            params.any(|param| param.name == name)
                || locals
                    .get(&(node.id, space, name.to_owned()))
                    .is_some_and(|known| known.iter().any(|bytes| bytes.contains(&at)))
        })
    }

    /// The imports that make everything in a module known here, of those that may give `name`: what
    /// a file exports without a name is not among all it has.
    pub(crate) fn opening(self, name: &str) -> impl Iterator<Item = &'a Import> {
        let language = self.file().language.as_ref();
        let nameless = language.and_then(|one| one.definition.imports.names.nameless.as_ref());
        let is = nameless.is_none_or(|nameless| nameless != name);
        let around: Vec<Id> = self.upward().map(Self::id).collect();
        let name = name.to_owned();
        self.names().bindings.iter().filter(move |one| {
            let opens = matches!(one.gives, Gives::All) && around.contains(&one.within.into());
            opens && is && !one.but.contains(&name)
        })
    }

    /// It and what it is in inside its file, by their names, the outermost first; of a file, nothing.
    pub(crate) fn around(self) -> Vec<&'a str> {
        let around = self.upward().filter(|one| one.node.declaration.parent.is_some());
        let mut names: Vec<&str> = around.map(|one| one.node.declaration.name.as_str()).collect();
        names.reverse();
        names
    }

    /// Its qualified name; of a file, that of its namespace.
    pub(crate) fn name(self) -> Vec<String> {
        let own = self.around().into_iter().map(str::to_owned);
        self.names().namespace.clone().into_iter().chain(own).collect()
    }
}
