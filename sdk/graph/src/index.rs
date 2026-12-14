//! Every file, package and declaration, ready to look names up in.

use std::{
    collections::{HashMap, HashSet},
    iter::once,
};

use crate::{
    File, Graph, Kind, Language, Node,
    definition::Here,
    language::Space,
    module::{Modules, Place, module},
    name::{Binding, Gives, Names},
    package::Package,
};

pub(crate) struct Index<'a> {
    pub(crate) graph: &'a Graph,
    /// By file.
    pub(crate) names: &'a [Names],
    pub(crate) packages: &'a [Package],
    /// By family of languages.
    modules: HashMap<&'a str, Modules>,
    /// The module each file is.
    homes: Vec<String>,
    /// What each file declares, by its name and the names around it.
    declared: HashMap<(u32, Vec<&'a str>), u32>,
    /// What an import calls what it imports, when only the imported file says.
    called: HashMap<(u32, usize), &'a str>,
}

/// Where a name is written.
#[derive(Clone, Copy)]
pub(crate) struct Site<'a> {
    pub(crate) file: &'a File,
    pub(crate) language: &'a Language,
    pub(crate) node: u32,
    /// What it is the name of; `None` for an import.
    pub(crate) space: Option<Space>,
}

impl<'a> Index<'a> {
    pub(crate) fn new(graph: &'a Graph, names: &'a [Names], packages: &'a [Package]) -> Self {
        let mut modules: HashMap<&str, Modules> = HashMap::new();
        let mut homes = Vec::with_capacity(graph.files.len());
        for (at, file) in graph.files.iter().enumerate() {
            let home = file.language.as_ref().map(|language| {
                let namespace = names[at].namespace.as_deref();
                let home = module(&language.manifest.imports, &file.path, namespace);
                modules.entry(language.family()).or_default().insert(home.clone(), at as u32);
                home
            });
            homes.push(home.unwrap_or_default());
        }
        let declared = declared(graph);
        let called = HashMap::new();
        let mut index = Self { graph, names, packages, modules, homes, declared, called };
        index.called = index.call();
        index
    }

    /// The names of imports that are called what the imported file says.
    fn call(&self) -> HashMap<(u32, usize), &'a str> {
        let mut called = HashMap::new();
        for (at, file) in self.graph.files.iter().enumerate() {
            let Some(language) = &file.language else { continue };
            let nameless = self.names[at].bindings.iter().enumerate();
            for (of, binding) in
                nameless.filter(|(_, binding)| matches!(binding.gives, Gives::Inside))
            {
                let site = Site { file, language, node: binding.within, space: None };
                let place = self.locate(site, &binding.path, &[]);
                let namespace =
                    place.and_then(|place| self.names[place.files[0] as usize].namespace.as_ref());
                called.extend(namespace.map(|name| ((at as u32, of), name.as_str())));
            }
        }
        called
    }

    /// The modules of `language`'s family.
    pub(crate) fn modules(&self, language: &Language) -> Option<&Modules> {
        self.modules.get(language.family())
    }

    /// The file `node` is in.
    pub(crate) fn file(&self, node: u32) -> u32 {
        self.graph.nodes[node as usize].file
    }

    /// The module `file` is.
    pub(crate) fn home(&self, file: u32) -> &str {
        &self.homes[file as usize]
    }

    /// The file `package` is entered by, or its manifest.
    pub(crate) fn entry(&self, package: &Package) -> Option<u32> {
        let modules = self.modules(&package.language)?;
        let entry = package.sources.iter().find_map(|source| modules.get(source).first());
        let manifest = || self.graph.files.iter().position(|file| file.path == package.manifest);
        entry.copied().or_else(|| manifest().map(|at| at as u32))
    }

    /// The node `place` names in its own files.
    pub(crate) fn within(&self, place: &Place) -> Option<u32> {
        let names: Vec<&str> = place.rest.iter().map(String::as_str).collect();
        place.files.iter().find_map(|file| {
            let mut used = (1..=names.len()).rev();
            used.find_map(|used| self.declared.get(&(*file, names[..used].to_vec())).copied())
        })
    }

    /// The node `place` names in what its files pass on from others, each looked at once.
    pub(crate) fn through(&self, place: &Place) -> Option<u32> {
        self.follow(place, &mut HashSet::new())
    }

    fn follow(&self, place: &Place, seen: &mut HashSet<(u32, Vec<String>)>) -> Option<u32> {
        let first = place.rest.first()?;
        for at in place.files {
            let file = &self.graph.files[*at as usize];
            let (root, language) = (file.nodes.start, file.language.as_ref()?);
            if !language.manifest.imports.passes_on || !seen.insert((*at, place.rest.clone())) {
                continue;
            }
            let mut to = |binding: &Binding, rest: &[String]| {
                let site = Site { file, language, node: binding.within, space: None };
                let place = self.locate(site, &binding.path, rest)?;
                let whole = || self.graph.files[place.files[0] as usize].nodes.start;
                let whole = place.rest.is_empty().then(whole);
                whole.or_else(|| self.within(&place)).or_else(|| self.follow(&place, seen))
            };
            let found = match self.binding(root, first) {
                Some(binding) => to(binding, &place.rest[1..]),
                None => only(self.open(root).filter_map(|binding| to(binding, &place.rest))),
            };
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// The imports at `node` that make everything in a module known.
    pub(crate) fn open(&self, node: u32) -> impl Iterator<Item = &'a Binding> {
        let node = &self.graph.nodes[node as usize];
        let around: Vec<u32> = self.upward(node).map(|node| node.id).collect();
        let bindings = self.names[node.file as usize].bindings.iter();
        bindings.filter(move |one| matches!(one.gives, Gives::All) && around.contains(&one.within))
    }

    /// What `parts` names around `node` in its file, or beside it in its module.
    pub(crate) fn beside(&self, node: u32, parts: &[String]) -> Option<u32> {
        let file = self.graph.nodes[node as usize].file;
        let mut around = self.scope(node);
        loop {
            let names = around.iter().chain(parts).map(String::as_str).collect();
            if let Some(node) = self.declared.get(&(file, names)) {
                return Some(*node);
            }
            if around.pop().is_none() {
                break;
            }
        }
        let language = self.graph.files[file as usize].language.as_ref()?;
        let files = self.modules(language)?.get(self.home(file));
        let nameless =
            language.manifest.imports.here == Here::Namespace && self.home(file).is_empty();
        let place = Place { files, rest: parts.to_vec() };
        if nameless { None } else { self.within(&place) }
    }

    /// Whether `name` is one of `node`'s own, or of what is around it: a parameter, a
    /// variable. It hides what is declared outside.
    pub(crate) fn is_local(&self, node: u32, space: Space, name: &str) -> bool {
        let node = &self.graph.nodes[node as usize];
        let locals = &self.names[node.file as usize].locals;
        self.upward(node).any(|node| {
            let mut params = node.signature.params.iter().filter(|_| space == Space::Value);
            params.any(|param| param.name == name)
                || locals.contains(&(node.id, space, name.to_owned()))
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
            self.declared.get(&(node.file, names)).copied()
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

    /// The import that gives `name` its meaning at `node`: the innermost one.
    pub(crate) fn binding(&self, node: u32, name: &str) -> Option<&'a Binding> {
        let node = &self.graph.nodes[node as usize];
        let bindings = &self.names[node.file as usize].bindings;
        let called = |at: usize, binding: &'a Binding| {
            let inside = || self.called.get(&(node.file, at)).copied();
            match &binding.gives {
                Gives::Name(name) => Some(name.as_str()),
                Gives::Inside => inside(),
                Gives::All => None,
            }
        };
        let is = |at, binding| called(at, binding) == Some(name);
        self.upward(node).find_map(|node| {
            let mut bindings = bindings.iter().enumerate();
            let found = bindings.find(|(at, one)| one.within == node.id && is(*at, one));
            found.map(|(_, binding)| binding)
        })
    }

    /// `node` and what is around it, innermost first.
    fn upward(&self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        once(node).chain(self.graph.around(node))
    }
}

/// The node all of `found` are: when they differ, none is certain.
pub(crate) fn only(mut found: impl Iterator<Item = u32>) -> Option<u32> {
    let first = found.next()?;
    found.all(|node| node == first).then_some(first)
}

/// Every node by its file, its name and those around it. What is in an `impl` is in its
/// type, and so is a method written outside it.
fn declared(graph: &Graph) -> HashMap<(u32, Vec<&str>), u32> {
    let mut declared = HashMap::new();
    for node in graph.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File)) {
        let around = graph.around(node).filter(|node| node.parent.is_some());
        let mut names: Vec<&str> =
            once(node).chain(around).map(|node| node.name.as_str()).collect();
        if let (1, Some(of)) = (names.len(), &node.signature.of) {
            names.push(of);
        }
        names.reverse();
        declared.entry((node.file, names)).or_insert(node.id);
    }
    declared
}
