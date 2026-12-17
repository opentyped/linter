//! What is declared, by its names.

use std::{
    collections::{HashMap, HashSet},
    iter::once,
};

use lang::{Around, Binding, Here, Kind, Language, Names, Node};

use crate::Graph;

/// The files of a namespace: right in it, and in those inside it.
#[derive(Default)]
pub(crate) struct Namespace {
    pub(crate) own: Vec<u32>,
    pub(crate) inside: Vec<u32>,
}

/// Every declaration, ready to be looked up by its names.
pub(crate) struct Declarations<'a> {
    /// What each file declares, by its name and the names around it.
    pub(crate) by_file: HashMap<(u32, Vec<&'a str>), u32>,
    /// Where no file is a module, by the language's family and all the names of each.
    pub(crate) whole: HashMap<(&'a str, String), Vec<u32>>,
    /// What each type has, by its name there.
    pub(crate) members: HashMap<(u32, &'a str), Vec<u32>>,
    /// The namespaces there are, whole and up to each part, by family.
    pub(crate) spaces: HashMap<(&'a str, String), Namespace>,
    /// The imports every file of a package has, and the file each is in.
    pub(crate) shared: Vec<(u32, &'a Binding)>,
    /// The functions that have another of their name beside them: which is called, the types of what is
    /// passed say.
    pub(crate) overloaded: HashSet<u32>,
}

/// The imports every file of a package has, and the file each is in.
fn given_to_all(said: &[Names]) -> Vec<(u32, &Binding)> {
    let all = said.iter().enumerate().flat_map(|(at, names)| {
        let shared = names.bindings.iter().filter(|one| one.shared);
        shared.map(move |one| (at as u32, one))
    });
    all.collect()
}

impl<'a> Declarations<'a> {
    pub(crate) fn new(graph: &'a Graph, said: &'a [Names]) -> Self {
        Self {
            by_file: Self::declared(graph),
            whole: Self::known(graph, said),
            members: Self::members(graph),
            spaces: Self::spaces(graph, said),
            shared: given_to_all(said),
            overloaded: Self::overloaded(graph),
        }
    }

    fn overloaded(graph: &Graph) -> HashSet<u32> {
        let mut by_name: HashMap<(u32, Option<u32>, &str), Vec<u32>> = HashMap::new();
        let called =
            graph.nodes.iter().filter(|it| matches!(it.kind, Kind::Function | Kind::Method));
        for node in called {
            by_name.entry((node.file, node.parent, node.name.as_str())).or_default().push(node.id);
        }
        by_name.into_values().filter(|all| all.len() > 1).flatten().collect()
    }

    /// Every node that `name` is the whole name of, where no file is a module.
    pub(crate) fn named(&self, language: &Language, name: &[String]) -> Vec<u32> {
        let name = name.join(&language.imports().separator);
        self.whole.get(&(language.family(), name)).cloned().unwrap_or_default()
    }

    /// The files of the namespace `name`, or of one around some.
    pub(crate) fn space<'s>(
        &'s self,
        language: &'s Language,
        name: &[String],
    ) -> Option<&'s Namespace> {
        self.spaces.get(&(language.family(), name.join(&language.imports().separator)))
    }

    /// What the type `of` has by `name` itself.
    pub(crate) fn has<'s>(&'s self, of: u32, name: &'s str) -> &'s [u32] {
        self.members.get(&(of, name)).map_or(&[], Vec::as_slice)
    }

    /// Every node by its file, its name and those around it. What is in an `impl` is in its
    /// type, and so is a method written outside it.
    fn declared(graph: &'a Graph) -> HashMap<(u32, Vec<&'a str>), u32> {
        let mut declared = HashMap::new();
        for node in graph.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File))
        {
            let around = graph.around(node).filter(|node| node.parent.is_some());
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
    fn known(graph: &'a Graph, said: &'a [Names]) -> HashMap<(&'a str, String), Vec<u32>> {
        let mut known: HashMap<(&'a str, String), Vec<u32>> = HashMap::new();
        for node in graph.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File))
        {
            let language = graph.files[node.file as usize].language.as_ref();
            let Some(language) = language.filter(|it| it.imports().here == Here::Anywhere) else {
                continue;
            };
            let around: Vec<&Node> =
                graph.around(node).filter(|node| node.parent.is_some()).collect();
            // What is written for something is called through that.
            let makes = language.imports().scope.types.makes && node.kind == Kind::Method;
            let made = around.first().filter(|of| makes && of.name == node.name);
            if made.is_some() || around.iter().any(|node| node.kind == Kind::Impl) {
                continue;
            }
            let mut names: Vec<&'a str> =
                once(node).chain(around).map(|node| node.name.as_str()).collect();
            names.extend(said[node.file as usize].namespace.as_deref());
            names.reverse();
            let name = (language.family(), names.join(&language.imports().separator));
            known.entry(name).or_default().push(node.id);
        }
        known
    }

    /// What is right inside each type, by its name there.
    fn members(graph: &'a Graph) -> HashMap<(u32, &'a str), Vec<u32>> {
        let mut members: HashMap<_, Vec<u32>> = HashMap::new();
        for node in &graph.nodes {
            let parent = node.parent.filter(|parent| graph.nodes[*parent as usize].kind.is_type());
            if let Some(parent) = parent {
                members.entry((parent, node.name.as_str())).or_default().push(node.id);
            }
        }
        members
    }

    /// The namespaces files say they are in, and each around one, by family: with the files there.
    fn spaces(graph: &'a Graph, said: &'a [Names]) -> HashMap<(&'a str, String), Namespace> {
        let mut spaces: HashMap<(&'a str, String), Namespace> = HashMap::new();
        for (at, (file, names)) in graph.files.iter().zip(said).enumerate() {
            let Some(language) = &file.language else { continue };
            let separator = &language.imports().separator;
            // One that is written around what is in it says so itself.
            let modules = graph.nodes_of(file).iter().filter(|node| {
                language.imports().scope.around == Around::All && node.kind == Kind::Module
            });
            let modules = modules.map(|module| {
                let around = graph.around(module).filter(|node| node.parent.is_some());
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
