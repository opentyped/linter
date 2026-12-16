//! What is declared, by its names.

use std::{collections::HashMap, iter::once};

use lang::{Around, Binding, Here, Kind, Language, Names, Node};

use crate::Graph;

/// The files of a namespace: right in it, and in those inside it.
#[derive(Default)]
pub(crate) struct Spaced {
    pub(crate) own: Vec<u32>,
    pub(crate) inside: Vec<u32>,
}

/// Every declaration, ready to be looked up by its names.
pub(crate) struct Declared<'a> {
    /// What each file declares, by its name and the names around it.
    pub(crate) by_file: HashMap<(u32, Vec<&'a str>), u32>,
    /// Where no file is a module, by the language's family and all the names of each.
    pub(crate) whole: HashMap<(&'a str, String), Vec<u32>>,
    /// What each type has, by its name there.
    pub(crate) members: HashMap<(u32, &'a str), u32>,
    /// The namespaces there are, whole and up to each part, by family.
    pub(crate) spaces: HashMap<(&'a str, String), Spaced>,
    /// The imports every file of a package has, and the file each is in.
    pub(crate) shared: Vec<(u32, &'a Binding)>,
}

/// The imports every file of a package has, and the file each is in.
fn given_to_all(said: &[Names]) -> Vec<(u32, &Binding)> {
    let all = said.iter().enumerate().flat_map(|(at, names)| {
        let shared = names.bindings.iter().filter(|one| one.shared);
        shared.map(move |one| (at as u32, one))
    });
    all.collect()
}

impl<'a> Declared<'a> {
    pub(crate) fn new(graph: &'a Graph, said: &'a [Names]) -> Self {
        let of = Declaring { graph, said };
        Self {
            by_file: of.declared(),
            whole: of.known(),
            members: of.members(),
            spaces: of.spaces(),
            shared: given_to_all(said),
        }
    }

    /// Every node that `name` is the whole name of, where no file is a module.
    pub(crate) fn named(&self, language: &Language, name: &[String]) -> Vec<u32> {
        let name = name.join(&language.imports().separator);
        self.whole.get(&(language.family(), name)).cloned().unwrap_or_default()
    }

    /// Whether `name` is a namespace some file is in, or one around that.
    pub(crate) fn is_space(&self, language: &Language, name: &[String]) -> bool {
        self.spaces.contains_key(&(language.family(), name.join(&language.imports().separator)))
    }

    /// The files right in the namespace `name`; those in any inside it, when none are.
    pub(crate) fn spaced(&self, language: &Language, name: &str) -> Vec<u32> {
        let spaced = self.spaces.get(&(language.family(), name.to_owned()));
        let Some(Spaced { own, inside }) = spaced else { return Vec::new() };
        if own.is_empty() { inside.clone() } else { own.clone() }
    }

    /// What the type `of` has by `name` itself.
    pub(crate) fn has(&self, of: u32, name: &str) -> Option<u32> {
        self.members.get(&(of, name)).copied()
    }
}

/// Finds what is declared.
struct Declaring<'a> {
    graph: &'a Graph,
    said: &'a [Names],
}

impl<'a> Declaring<'a> {
    /// Every node by its file, its name and those around it. What is in an `impl` is in its
    /// type, and so is a method written outside it.
    fn declared(&self) -> HashMap<(u32, Vec<&'a str>), u32> {
        let mut declared = HashMap::new();
        for node in
            self.graph.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File))
        {
            let around = self.graph.around(node).filter(|node| node.parent.is_some());
            let mut names: Vec<&'a str> =
                once(node).chain(around).map(|node| node.name.as_str()).collect();
            if let (1, Some(of)) = (names.len(), &node.signature.of) {
                names.push(of);
            }
            names.reverse();
            declared.entry((node.file, names)).or_insert(node.id);
        }
        declared
    }

    /// Every node by its whole name, in languages where that says what it is.
    fn known(&self) -> HashMap<(&'a str, String), Vec<u32>> {
        let mut known: HashMap<(&'a str, String), Vec<u32>> = HashMap::new();
        for node in
            self.graph.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File))
        {
            let language = self.graph.files[node.file as usize].language.as_ref();
            let Some(language) = language.filter(|it| it.imports().here == Here::Anywhere) else {
                continue;
            };
            let around: Vec<&Node> =
                self.graph.around(node).filter(|node| node.parent.is_some()).collect();
            // What is written for something is called through that.
            if around.iter().any(|node| node.kind == Kind::Impl) {
                continue;
            }
            let mut names: Vec<&'a str> =
                once(node).chain(around).map(|node| node.name.as_str()).collect();
            names.extend(self.said[node.file as usize].namespace.as_deref());
            names.reverse();
            let name = (language.family(), names.join(&language.imports().separator));
            known.entry(name).or_default().push(node.id);
        }
        known
    }

    /// What is right inside each type, by its name there: the first of one name.
    fn members(&self) -> HashMap<(u32, &'a str), u32> {
        let mut members = HashMap::new();
        for node in &self.graph.nodes {
            let parent =
                node.parent.filter(|parent| self.graph.nodes[*parent as usize].kind.is_type());
            if let Some(parent) = parent {
                members.entry((parent, node.name.as_str())).or_insert(node.id);
            }
        }
        members
    }

    /// The namespaces files say they are in, and each around one, by family: with the files there.
    fn spaces(&self) -> HashMap<(&'a str, String), Spaced> {
        let mut spaces: HashMap<(&'a str, String), Spaced> = HashMap::new();
        for (at, (file, names)) in self.graph.files.iter().zip(self.said).enumerate() {
            let Some(language) = &file.language else { continue };
            let separator = &language.imports().separator;
            // One that is written around what is in it says so itself.
            let modules = self.graph.nodes_of(file).iter().filter(|node| {
                language.imports().scope.around == Around::All && node.kind == Kind::Module
            });
            let modules = modules.map(|module| {
                let around = self.graph.around(module).filter(|node| node.parent.is_some());
                let mut names: Vec<&'a str> =
                    once(module).chain(around).map(|node| node.name.as_str()).collect();
                names.reverse();
                names.join(separator)
            });
            let all: Vec<String> = names.spaces.iter().cloned().chain(modules).collect();
            for space in &all {
                let ends = space.match_indices(separator.as_str()).map(|(at, _)| at);
                for end in ends {
                    let around = (language.family(), space[..end].to_owned());
                    spaces.entry(around).or_default().inside.push(at as u32);
                }
                let own = (language.family(), space.clone());
                spaces.entry(own).or_default().own.push(at as u32);
            }
        }
        spaces
    }
}
