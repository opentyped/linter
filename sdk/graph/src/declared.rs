//! What is declared, by its names.

use std::{
    collections::{HashMap, HashSet},
    iter::once,
};

use lang::{Here, Kind, Names, Node};

use crate::Graph;

/// Every declaration, ready to be looked up by its names.
pub(crate) struct Declared<'a> {
    /// What each file declares, by its name and the names around it.
    pub(crate) by_file: HashMap<(u32, Vec<&'a str>), u32>,
    /// Where no file is a module, by the language's family and all the names of each.
    pub(crate) whole: HashMap<(&'a str, String), Vec<u32>>,
    /// What each type has, by its name there.
    pub(crate) members: HashMap<(u32, &'a str), u32>,
    /// The namespaces there are, whole and up to each part, by family.
    pub(crate) spaces: HashSet<(&'a str, String)>,
}

impl<'a> Declared<'a> {
    pub(crate) fn new(graph: &'a Graph, said: &'a [Names]) -> Self {
        Self {
            by_file: graph.declared(),
            whole: graph.known(said),
            members: graph.members(),
            spaces: graph.spaces(said),
        }
    }
}

impl Graph {
    /// Every node by its file, its name and those around it. What is in an `impl` is in its
    /// type, and so is a method written outside it.
    fn declared(&self) -> HashMap<(u32, Vec<&str>), u32> {
        let mut declared = HashMap::new();
        for node in self.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File)) {
            let around = self.around(node).filter(|node| node.parent.is_some());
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

    /// Every node by its whole name, in languages where that says what it is.
    fn known(&self, said: &[Names]) -> HashMap<(&str, String), Vec<u32>> {
        let mut known: HashMap<(&str, String), Vec<u32>> = HashMap::new();
        for node in self.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File)) {
            let language = self.files[node.file as usize].language.as_ref();
            let Some(language) = language.filter(|it| it.imports().here == Here::Anywhere) else {
                continue;
            };
            let around: Vec<&Node> =
                self.around(node).filter(|node| node.parent.is_some()).collect();
            // What is written for something is called through that.
            if around.iter().any(|node| node.kind == Kind::Impl) {
                continue;
            }
            let mut names: Vec<&str> =
                once(node).chain(around).map(|node| node.name.as_str()).collect();
            names.extend(said[node.file as usize].namespace.as_deref());
            names.reverse();
            let name = (language.family(), names.join(&language.imports().separator));
            known.entry(name).or_default().push(node.id);
        }
        known
    }

    /// What is right inside each type, by its name there: the first of one name.
    fn members(&self) -> HashMap<(u32, &str), u32> {
        let mut members = HashMap::new();
        for node in &self.nodes {
            let parent = node.parent.filter(|parent| self.nodes[*parent as usize].kind.is_type());
            if let Some(parent) = parent {
                members.entry((parent, node.name.as_str())).or_insert(node.id);
            }
        }
        members
    }

    /// The namespaces files say they are in, and each around one, by family.
    fn spaces(&self, said: &[Names]) -> HashSet<(&str, String)> {
        let mut spaces = HashSet::new();
        for (file, names) in self.files.iter().zip(said) {
            let Some(language) = &file.language else { continue };
            for space in &names.spaces {
                let ends = space.match_indices(&language.imports().separator).map(|(at, _)| at);
                let ends = ends.chain([space.len()]);
                spaces.extend(ends.map(|end| (language.family(), space[..end].to_owned())));
            }
        }
        spaces
    }
}
