//! What is known where a name is written: what is around it, and the names that are given there.

use std::{collections::HashMap, iter::once};

use lang::{Binding, Gives, Kind, Language, Names, Node, Space};

use crate::{File, Graph, declared::Declared, symbols::Symbols};

/// The code, and what its names are given by.
pub(crate) struct Scopes<'a> {
    pub(crate) graph: &'a Graph,
    /// By file.
    pub(crate) names: &'a [Names],
    pub(crate) declared: Declared<'a>,
    /// The imports that give a name at a node.
    pub(crate) given: HashMap<(u32, &'a str), Vec<&'a Binding>>,
    pub(crate) symbols: Symbols<'a>,
}

/// Where a name is written.
#[derive(Clone, Copy)]
pub(crate) struct Site<'a> {
    pub(crate) file: &'a File,
    pub(crate) language: &'a Language,
    pub(crate) node: u32,
    /// Its first byte; 0 is before everything that is known only after something else.
    pub(crate) at: usize,
    /// What it is the name of; `None` for an import.
    pub(crate) space: Option<Space>,
    /// Whether it is meant as outside of its node.
    pub(crate) outside: bool,
    /// Of how many others what is named is, when that is known and counts.
    pub(crate) arity: Option<usize>,
}

impl<'a> Site<'a> {
    /// `node` itself, where something is imported.
    pub(crate) const fn new(file: &'a File, language: &'a Language, node: u32) -> Self {
        Self { file, language, node, at: 0, space: None, outside: false, arity: None }
    }

    /// Whether what is named here can be something of `kind`: where a type is meant, one. A language
    /// without classes means its modules.
    pub(crate) fn fits(&self, kind: Kind) -> bool {
        self.space != Some(Space::Type)
            || kind.is_type()
            || kind == Kind::TypeAlias
            || (kind == Kind::Module && self.language.lacks("class"))
    }
}

impl<'a> Scopes<'a> {
    /// The file `node` is in.
    pub(crate) fn file(&self, node: u32) -> u32 {
        self.graph.nodes[node as usize].file
    }

    /// `rest`, what is named in the file at `at`, by the names used in there: what it exports by
    /// another.
    pub(crate) fn inside(&self, at: u32, rest: &[String]) -> Vec<String> {
        let exports = &self.names[at as usize].exports;
        let own = rest.first().and_then(|first| exports.get(first));
        own.into_iter().chain(&rest[usize::from(own.is_some())..]).cloned().collect()
    }

    /// The imports at `node` that make everything in a module known.
    pub(crate) fn open(&self, node: u32) -> impl Iterator<Item = &'a Binding> {
        let node = &self.graph.nodes[node as usize];
        let around: Vec<u32> = self.upward(node).map(|node| node.id).collect();
        let bindings = self.names[node.file as usize].bindings.iter();
        bindings.filter(move |one| matches!(one.gives, Gives::All) && around.contains(&one.within))
    }

    /// Those of them that may give `name`: what a file exports without a name is not among all it
    /// has.
    pub(crate) fn opening(&self, node: u32, name: &str) -> impl Iterator<Item = &'a Binding> {
        let file = &self.graph.files[self.file(node) as usize];
        let nameless = file.language.as_ref().and_then(|one| one.imports().names.nameless.as_ref());
        let is = nameless.is_none_or(|nameless| nameless != name);
        let name = name.to_owned();
        self.open(node).filter(move |one| is && !one.but.contains(&name))
    }

    /// Whether `name` at `site` is one of its node's own, or of what is around that: a
    /// parameter, a variable. It hides what is declared outside.
    pub(crate) fn is_local(&self, site: Site, space: Space, name: &str) -> bool {
        let node = &self.graph.nodes[site.node as usize];
        let locals = &self.names[node.file as usize].locals;
        self.upward(node).any(|node| {
            let mut params = node.signature.params.iter().filter(|_| space == Space::Value);
            params.any(|param| param.name == name)
                || locals
                    .get(&(node.id, space, name.to_owned()))
                    .is_some_and(|known| known.iter().any(|bytes| bytes.contains(&site.at)))
        })
    }

    /// The member `name` of the type around `node`, or of one around that.
    pub(crate) fn member(&self, node: u32, name: &str) -> Option<u32> {
        let node = &self.graph.nodes[node as usize];
        let types = |node: &&Node| node.kind.is_type() || node.kind == Kind::Impl;
        self.upward(node).filter(types).find_map(|of| {
            let around = self.upward(of).filter(|node| node.parent.is_some());
            let names = once(name).chain(around.map(|node| node.name.as_str()));
            let names: Vec<&str> = names.collect::<Vec<_>>().into_iter().rev().collect();
            self.declared.by_file.get(&(node.file, names)).copied()
        })
    }

    /// The modules written around `node` inside its file, outermost first.
    pub(crate) fn scope(&self, node: u32) -> Vec<String> {
        let around = self.upward(&self.graph.nodes[node as usize]);
        let modules = around.filter(|node| node.kind == Kind::Module);
        let mut names: Vec<String> = modules.map(|node| node.name.clone()).collect();
        names.reverse();
        names
    }

    /// The imports right in `node` that give `name`.
    pub(crate) fn given(&self, node: u32, name: &str) -> Vec<&'a Binding> {
        self.given.get(&(node, name)).cloned().unwrap_or_default()
    }

    /// The import that gives `name` its meaning at `node`: the innermost one.
    pub(crate) fn binding(&self, node: u32, name: &str) -> Option<&'a Binding> {
        self.bindings(node, name).into_iter().next()
    }

    /// The imports that do, when one place has several: one of them does, by what is there when
    /// it runs or is built.
    pub(crate) fn bindings(&self, node: u32, name: &str) -> Vec<&'a Binding> {
        let around = self.upward(&self.graph.nodes[node as usize]);
        let mut here = around.filter_map(|node| self.given.get(&(node.id, name)));
        here.next().cloned().unwrap_or_default()
    }

    /// What is around `site`, innermost first: its node too, unless it is meant as outside of it.
    pub(crate) fn outward(&self, site: Site) -> impl Iterator<Item = &'a Node> {
        let node = &self.graph.nodes[site.node as usize];
        self.upward(node).skip(usize::from(site.outside))
    }

    /// `node` and what is around it, innermost first.
    pub(crate) fn upward(&self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        once(node).chain(self.graph.around(node))
    }
}

/// The node all of `found` are: when they differ, none is certain.
pub(crate) fn only(mut found: impl Iterator<Item = u32>) -> Option<u32> {
    let first = found.next()?;
    found.all(|node| node == first).then_some(first)
}
