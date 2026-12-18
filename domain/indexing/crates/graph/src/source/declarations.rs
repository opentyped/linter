//! What is declared, by its names.

use std::collections::{HashMap, HashSet};

use lang::{Around, Binding, Here, Kind, Language, Names, Node};

use super::Files;

/// The files of a namespace: right in it, and in those inside it.
#[derive(Default)]
pub(crate) struct Namespace {
    pub(crate) own: Vec<u32>,
    pub(crate) inside: Vec<u32>,
}

/// Every declaration, ready to be looked up by its names: a table for each way it is looked for.
pub(crate) struct Declarations<'a> {
    pub(crate) declared: DeclarationMap<'a>,
    pub(crate) wholes: WholeMap<'a>,
    pub(crate) members: MemberMap<'a>,
    pub(crate) namespaces: NamespaceMap<'a>,
    pub(crate) overloads: Overloads,
}

impl<'a> Declarations<'a> {
    pub(crate) fn new(files: Files<'a>, said: &'a [Names]) -> Self {
        Self {
            declared: DeclarationMap::new(files),
            wholes: WholeMap::new(files, said),
            members: MemberMap::new(files),
            namespaces: NamespaceMap::new(files, said),
            overloads: Overloads::new(files),
        }
    }
}

/// What each file declares, by its name and the names around it.
pub(crate) struct DeclarationMap<'a>(HashMap<(u32, Vec<&'a str>), u32>);

impl<'a> DeclarationMap<'a> {
    /// Every node by its file, its name and those around it. What is in an `impl` is in its
    /// type, and so is a method written outside it.
    pub(crate) fn new(files: Files<'a>) -> Self {
        let mut declared = HashMap::new();
        for node in files.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File))
        {
            let mut names = files.names_of(node);
            if let (1, Some(of)) = (names.len(), &node.signature.of) {
                names.insert(0, of);
            }
            declared.entry((node.file, names)).or_insert(node.id);
        }
        Self(declared)
    }

    /// What the file `file` declares by `names`, the outermost first.
    pub(crate) fn get(&self, file: u32, names: &[&'a str]) -> Option<u32> {
        self.0.get(&(file, names.to_vec())).copied()
    }
}

/// Where no file is a module, what is declared, by the language's family and all the names of each.
pub(crate) struct WholeMap<'a>(HashMap<(&'a str, String), Vec<u32>>);

impl<'a> WholeMap<'a> {
    /// Every node by its whole name, in languages where that says what it is.
    pub(crate) fn new(files: Files<'a>, said: &'a [Names]) -> Self {
        let mut known: HashMap<(&'a str, String), Vec<u32>> = HashMap::new();
        for node in files.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File))
        {
            let language = files.all[node.file as usize].language.as_ref();
            let Some(language) = language.filter(|it| it.imports().here == Here::Anywhere) else {
                continue;
            };
            let around: Vec<&Node> =
                files.around(node).filter(|node| node.parent.is_some()).collect();
            // What is written for something is called through that.
            let makes = language.imports().scope.types.makes && node.kind == Kind::Method;
            let made = around.first().filter(|of| makes && of.name == node.name);
            if made.is_some() || around.iter().any(|node| node.kind == Kind::Impl) {
                continue;
            }
            let mut names = files.names_of(node);
            if let Some(space) = said[node.file as usize].namespace.as_deref() {
                names.insert(0, space);
            }
            let name = (language.family(), names.join(&language.imports().separator));
            known.entry(name).or_default().push(node.id);
        }
        Self(known)
    }

    /// Every node that `name` is the whole name of.
    pub(crate) fn named(&self, language: &Language, name: &[String]) -> Vec<u32> {
        let name = name.join(&language.imports().separator);
        self.0.get(&(language.family(), name)).cloned().unwrap_or_default()
    }

    /// The nodes of each whole name.
    pub(crate) fn all(&self) -> impl Iterator<Item = &Vec<u32>> {
        self.0.values()
    }
}

/// What each type has, by its name there.
pub(crate) struct MemberMap<'a>(HashMap<(u32, &'a str), Vec<u32>>);

impl<'a> MemberMap<'a> {
    /// What is right inside each type, by its name there.
    pub(crate) fn new(files: Files<'a>) -> Self {
        let mut members: HashMap<_, Vec<u32>> = HashMap::new();
        for node in files.nodes {
            let parent = node.parent.filter(|parent| files.nodes[*parent as usize].kind.is_type());
            if let Some(parent) = parent {
                members.entry((parent, node.name.as_str())).or_default().push(node.id);
            }
        }
        Self(members)
    }

    /// What the type `of` has by `name` itself.
    pub(crate) fn has<'s>(&'s self, of: u32, name: &'s str) -> &'s [u32] {
        self.0.get(&(of, name)).map_or(&[], Vec::as_slice)
    }
}

/// The namespaces there are, whole and up to each part, by family.
pub(crate) struct NamespaceMap<'a>(HashMap<(&'a str, String), Namespace>);

impl<'a> NamespaceMap<'a> {
    /// The namespaces files say they are in, and each around one, by family: with the files there.
    pub(crate) fn new(files: Files<'a>, said: &'a [Names]) -> Self {
        let mut spaces: HashMap<(&'a str, String), Namespace> = HashMap::new();
        for (at, (file, names)) in files.all.iter().zip(said).enumerate() {
            let Some(language) = &file.language else { continue };
            let separator = &language.imports().separator;
            // One that is written around what is in it says so itself.
            let modules = files.nodes_of(file).iter().filter(|node| {
                language.imports().scope.around == Around::All && node.kind == Kind::Module
            });
            let modules = modules.map(|module| files.names_of(module).join(separator));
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
        Self(spaces)
    }

    /// The files of the namespace `name`, or of one around some.
    pub(crate) fn get<'s>(
        &'s self,
        language: &'s Language,
        name: &[String],
    ) -> Option<&'s Namespace> {
        self.0.get(&(language.family(), name.join(&language.imports().separator)))
    }
}

/// The functions that have another of their name beside them: which is called, the types of what is passed say.
pub(crate) struct Overloads(HashSet<u32>);

impl Overloads {
    /// Of each function, whether another of its name is beside it.
    pub(crate) fn new(files: Files) -> Self {
        let mut by_name: HashMap<(u32, Option<u32>, &str), Vec<u32>> = HashMap::new();
        let called =
            files.nodes.iter().filter(|it| matches!(it.kind, Kind::Function | Kind::Method));
        for node in called {
            by_name.entry((node.file, node.parent, node.name.as_str())).or_default().push(node.id);
        }
        Self(by_name.into_values().filter(|all| all.len() > 1).flatten().collect())
    }

    /// Whether `node` is one of them.
    pub(crate) fn contains(&self, node: u32) -> bool {
        self.0.contains(&node)
    }
}

/// The imports every file of a package has, as C#'s `global using`, and the file each is in.
pub(crate) struct Globals<'a>(pub(crate) Vec<(u32, &'a Binding)>);

impl<'a> Globals<'a> {
    pub(crate) fn new(said: &'a [Names]) -> Self {
        let all = said.iter().enumerate().flat_map(|(at, names)| {
            let shared = names.bindings.iter().filter(|one| one.shared);
            shared.map(move |one| (at as u32, one))
        });
        Self(all.collect())
    }
}
