//! Every file, package and declaration, ready to look names up in.

use std::{collections::HashMap, iter::once};

use lang::{Binding, Gives, Here, Kind, Language, Names, Node, Space};

use crate::{
    File, Graph, Origin, Package, Spelled,
    aliases::Aliases,
    declared::{Declared, Spaced},
    memory::{Memory, Seen},
    module::{Modules, Place, aside, module},
};

// linter:allow each -- 74 methods, to be taken apart: by file, by whole name, by package, by type
pub(crate) struct Index<'a> {
    pub(crate) graph: &'a Graph,
    /// By file.
    pub(crate) names: &'a [Names],
    pub(crate) packages: &'a [Package],
    /// By family of languages too.
    aliases: &'a HashMap<&'a str, Aliases>,
    /// By family of languages.
    modules: HashMap<&'a str, Modules>,
    /// The module each file is.
    homes: Vec<String>,
    pub(crate) declared: Declared<'a>,
    /// The imports that give a name at a node.
    given: HashMap<(u32, &'a str), Vec<&'a Binding>>,
    pub(crate) memory: Memory,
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
}

/// Adds the files of `graph` to `modules` that only say what is in another, where that is not there.
fn asides<'a>(graph: &'a Graph, modules: &mut HashMap<&'a str, Modules>) {
    for (at, file) in graph.files.iter().enumerate() {
        let Some(language) = &file.language else { continue };
        let Some(home) = aside(language, &file.path) else { continue };
        let modules = modules.entry(language.family()).or_default();
        if modules.get(&home).is_empty() {
            modules.insert(home, at as u32);
        }
    }
}

impl<'a> Index<'a> {
    pub(crate) fn new(
        graph: &'a Graph,
        names: &'a [Names],
        packages: &'a [Package],
        aliases: &'a HashMap<&'a str, Aliases>,
    ) -> Self {
        let mut modules: HashMap<&str, Modules> = HashMap::new();
        let mut homes = Vec::with_capacity(graph.files.len());
        for (at, file) in graph.files.iter().enumerate() {
            let home = file.language.as_ref().map(|language| {
                let namespace = names[at].namespace.as_deref();
                let home = module(language.imports(), &file.path, namespace);
                modules.entry(language.family()).or_default().insert(home.clone(), at as u32);
                home
            });
            homes.push(home.unwrap_or_default());
        }
        asides(graph, &mut modules);
        let declared = Declared::new(graph, names);
        let given = HashMap::new();
        let memory = Memory::new(graph.files.len());
        let mut index =
            Self { graph, names, packages, aliases, modules, homes, declared, given, memory };
        let called = index.call();
        for (at, names) in names.iter().enumerate() {
            for (of, binding) in names.bindings.iter().enumerate() {
                let name = match &binding.gives {
                    Gives::Name(name) => Some(name.as_str()),
                    Gives::Inside => called.get(&(at as u32, of)).copied(),
                    Gives::All => None,
                };
                let Some(name) = name else { continue };
                index.given.entry((binding.within, name)).or_default().push(binding);
            }
        }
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
                let site = Site { file, language, node: binding.within, at: 0, space: None };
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

    /// What `find` has where `text`, named at `site`, is by a name the project has for it.
    pub(crate) fn aliased<T: PartialEq>(
        &self,
        site: Site,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.aliases.get(site.language.family())?.find(&site.file.path, text, find)
    }

    /// `rest`, what is named in the file at `at`, by the names used in there: what it exports by
    /// another.
    fn inside(&self, at: u32, rest: &[String]) -> Vec<String> {
        let exports = &self.names[at as usize].exports;
        let own = rest.first().and_then(|first| exports.get(first));
        own.into_iter().chain(&rest[usize::from(own.is_some())..]).cloned().collect()
    }

    /// The node `place` names in its own files.
    pub(crate) fn within(&self, place: &Place) -> Option<u32> {
        place.files.iter().find_map(|file| {
            let rest = self.inside(*file, &place.rest);
            let names: Vec<&str> = rest.iter().map(String::as_str).collect();
            let mut used = (1..=names.len()).rev();
            used.find_map(|used| {
                self.declared.by_file.get(&(*file, names[..used].to_vec())).copied()
            })
        })
    }

    /// The node `place` names in what its files pass on from others, each looked at once.
    pub(crate) fn through(&self, place: &Place) -> Option<u32> {
        self.follow(place, &mut Seen::default())
    }

    fn follow(&self, place: &Place, seen: &mut Seen) -> Option<u32> {
        for at in place.files.iter() {
            let file = &self.graph.files[*at as usize];
            let (root, language) = (file.nodes.start, file.language.as_ref()?);
            if !seen.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let names = self.inside(*at, &place.rest);
            let to = |binding: &Binding, rest: &[String], seen: &mut Seen| {
                let site = Site { file, language, node: binding.within, at: 0, space: None };
                let place = self.locate(site, &binding.path, rest)?;
                let whole = || self.graph.files[place.files[0] as usize].nodes.start;
                let whole = place.rest.is_empty().then(whole);
                whole.or_else(|| self.within(&place)).or_else(|| self.follow(&place, seen))
            };
            let mut bindings = self.bindings(root, names.first()?);
            bindings.retain(|binding| binding.passed);
            let found: Vec<u32> = if bindings.is_empty() {
                let opening = self.opening(root, &names[0]).filter(|one| one.passed);
                let opening: Vec<&Binding> = opening.filter(|one| seen.open(one)).collect();
                opening.into_iter().filter_map(|one| to(one, &names, seen)).collect()
            } else {
                bindings.into_iter().filter_map(|one| to(one, &names[1..], seen)).collect()
            };
            let found = only(found.into_iter());
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// What `place` names that its files only pass on, and that is of no file here: as the last
    /// of them imports it, or each, when that is one of several. When several give all they have
    /// and any could have it, none is certain.
    pub(crate) fn passed(&self, place: &Place, seen: &mut Seen) -> Vec<Origin> {
        for at in place.files.iter() {
            let file = &self.graph.files[*at as usize];
            let Some(language) = &file.language else { continue };
            let (imports, rest) = (&language.imports(), self.inside(*at, &place.rest));
            let Some((root, rest)) = self.deepest(*at, &rest) else { continue };
            if !seen.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let from = |binding: &Binding, rest: &[String], seen: &mut Seen| {
                let site = Site { file, language, node: binding.within, at: 0, space: None };
                match self.locate(site, &binding.path, rest) {
                    Some(place) => self.passed(&place, seen),
                    None => vec![Origin {
                        name: Spelled::of(imports, &binding.path, rest),
                        target: self.external(site, &binding.path),
                    }],
                }
            };
            let mut bindings = self.bindings(root, &rest[0]);
            bindings.retain(|binding| binding.passed);
            if !bindings.is_empty() {
                return bindings.into_iter().flat_map(|one| from(one, &rest[1..], seen)).collect();
            }
            let opened = self.opening(root, &rest[0]).filter(|one| one.passed);
            let opened =
                opened.map(|one| if seen.open(one) { from(one, rest, seen) } else { Vec::new() });
            let mut opened = opened.filter(|origins| !origins.is_empty());
            if let (Some(one), None) = (opened.next(), opened.next()) {
                return one;
            }
        }
        Vec::new()
    }

    /// The innermost module written in the file at `at` that `rest` leads into, and what is left
    /// of that; nothing when all of it is declared there.
    fn deepest<'r>(&self, at: u32, rest: &'r [String]) -> Option<(u32, &'r [String])> {
        let names: Vec<&str> = rest.iter().map(String::as_str).collect();
        let mut root = self.graph.files[at as usize].nodes.start;
        for used in 1..=names.len() {
            let Some(node) = self.declared.by_file.get(&(at, names[..used].to_vec())) else {
                return Some((root, &rest[used - 1..]));
            };
            if self.graph.nodes[*node as usize].kind != Kind::Module {
                return None;
            }
            root = *node;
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

    /// Those of them that may give `name`: what a file exports without a name is not among all it
    /// has.
    pub(crate) fn opening(&self, node: u32, name: &str) -> impl Iterator<Item = &'a Binding> {
        let file = &self.graph.files[self.file(node) as usize];
        let nameless = file.language.as_ref().and_then(|one| one.imports().names.nameless.as_ref());
        let is = nameless.is_none_or(|nameless| nameless != name);
        let name = name.to_owned();
        self.open(node).filter(move |one| is && !one.but.contains(&name))
    }

    /// What `parts` names around `node` in its file, or beside it in its module.
    pub(crate) fn beside(&self, node: u32, parts: &[String]) -> Option<u32> {
        let file = self.graph.nodes[node as usize].file;
        let mut around = self.scope(node);
        loop {
            let names = around.iter().chain(parts).map(String::as_str).collect();
            if let Some(node) = self.declared.by_file.get(&(file, names)) {
                return Some(*node);
            }
            if around.pop().is_none() {
                break;
            }
        }
        let language = self.graph.files[file as usize].language.as_ref()?;
        let files = self.modules(language)?.get(self.home(file));
        let nameless = language.imports().here == Here::Namespace && self.home(file).is_empty();
        let place = Place { files: files.into(), rest: parts.to_vec() };
        if nameless { None } else { self.within(&place) }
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

    /// Every node that `name` is the whole name of, where no file is a module.
    pub(crate) fn named(&self, language: &Language, name: &[String]) -> Vec<u32> {
        let name = name.join(&language.imports().separator);
        self.declared.whole.get(&(language.family(), name)).cloned().unwrap_or_default()
    }

    /// Whether `name` is a namespace some file is in, or one around that.
    pub(crate) fn is_space(&self, language: &Language, name: &[String]) -> bool {
        self.declared
            .spaces
            .contains_key(&(language.family(), name.join(&language.imports().separator)))
    }

    /// The files right in the namespace `name`; those in any inside it, when none are.
    pub(crate) fn spaced(&self, language: &Language, name: &str) -> Vec<u32> {
        let spaced = self.declared.spaces.get(&(language.family(), name.to_owned()));
        let Some(Spaced { own, inside }) = spaced else { return Vec::new() };
        if own.is_empty() { inside.clone() } else { own.clone() }
    }

    /// What the type `of` has by `name` itself.
    pub(crate) fn has(&self, of: u32, name: &str) -> Option<u32> {
        self.declared.members.get(&(of, name)).copied()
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
    fn bindings(&self, node: u32, name: &str) -> Vec<&'a Binding> {
        let around = self.upward(&self.graph.nodes[node as usize]);
        let mut here = around.filter_map(|node| self.given.get(&(node.id, name)));
        here.next().cloned().unwrap_or_default()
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
