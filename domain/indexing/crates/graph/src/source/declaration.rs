//! A declaration with the code it is in: what it is in, and what it names its own.

use std::iter::{once, successors};

use lang::{Binding, Gives, Kind, Names, Node, Space};

use crate::{File, source::Code, whole::Whole};

/// A declaration, as it is in the code: what is around it, and the names it has of its own.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a> {
    pub(crate) code: &'a Code<'a>,
    pub(crate) node: &'a Node,
}

impl<'a> Declaration<'a> {
    /// What `node` is in `code`.
    pub(crate) fn of(code: &'a Code<'a>, node: u32) -> Self {
        Self { code, node: &code.graph.nodes[node as usize] }
    }

    /// Where `nodes` of `code` are, all of one name, and that in full.
    pub(crate) fn found(code: &Code, nodes: &[u32]) -> Whole {
        let name =
            nodes.first().map(|node| Declaration::of(code, *node).name()).unwrap_or_default();
        Whole { name, ..code.parts.found(code.graph, nodes) }
    }

    pub(crate) fn file(self) -> &'a File {
        &self.code.graph.files[self.node.file as usize]
    }

    /// What its file names.
    pub(crate) fn names(self) -> &'a Names {
        &self.code.names[self.node.file as usize]
    }

    /// It and those around it, the innermost first.
    pub(crate) fn upward(self) -> impl Iterator<Item = Self> {
        successors(Some(self), |one| one.node.parent.map(|parent| Self::of(one.code, parent)))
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

    /// The imports right in it that give `name`.
    pub(crate) fn given(self, name: &str) -> Vec<&'a Binding> {
        self.code.given.get(&(self.node.id, name)).cloned().unwrap_or_default()
    }

    /// The innermost imports that give `name` its meaning. When one place has several, one of them
    /// does, by what is there when it runs or is built.
    pub(crate) fn bindings(self, name: &str) -> Vec<&'a Binding> {
        self.upward().map(|one| one.given(name)).find(|given| !given.is_empty()).unwrap_or_default()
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

    /// The member `name` of the type it is in, or of one around that.
    pub(crate) fn member(self, name: &str) -> Option<u32> {
        let types = |one: &Self| one.node.kind.is_type() || one.node.kind == Kind::Impl;
        self.upward().filter(types).find_map(|of| {
            let around = of.upward().filter(|one| one.node.parent.is_some());
            let mut names: Vec<&str> =
                once(name).chain(around.map(|one| one.node.name.as_str())).collect();
            names.reverse();
            self.code.declarations.declared.get(self.node.file, &names)
        })
    }

    /// It and what it is in inside its file, by their names, the outermost first; of a file, nothing.
    pub(crate) fn around(self) -> Vec<&'a str> {
        let around = self.upward().filter(|one| one.node.parent.is_some());
        let mut names: Vec<&str> = around.map(|one| one.node.name.as_str()).collect();
        names.reverse();
        names
    }

    /// Its whole name; of a file, that of its namespace.
    pub(crate) fn name(self) -> Vec<String> {
        let own = self.around().into_iter().map(str::to_owned);
        self.names().namespace.clone().into_iter().chain(own).collect()
    }
}
