//! The project as a graph: its files, what each declares and names, and where each name leads.

use std::{collections::HashMap, sync::Arc};

use lang::{Declaration, Kind, Language, Part};
use source::{Code, Parsed};

use crate::{
    Node, Package, ParamType, Reference, Workspace,
    file::{File, Files},
    link::{self, Typed},
    signature,
    symbol::Id,
};

/// Every file, node and reference; those of one file are beside each other.
#[derive(Debug, Default)]
pub struct Graph {
    /// Sorted by path.
    pub files: Vec<File>,
    /// By file, then in source order.
    pub nodes: Vec<Node>,
    /// By file, then in source order.
    pub references: Vec<Reference>,
    /// The project's packages.
    pub packages: Vec<Package>,
    /// What is read of it, as the spec has them.
    pub languages: Vec<Arc<Language>>,
    /// What says which of them are worked on together.
    pub workspaces: Vec<Workspace>,
    /// The paths that were not looked at, but for what Git ignores.
    pub ignored: Vec<String>,
    /// What is written for a type outside of it, by the type.
    pub(crate) owned: HashMap<Id, Vec<Id>>,
}

impl Graph {
    /// The file at `path`.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<&File> {
        let at = self.files.binary_search_by(|file| file.path.as_str().cmp(path)).ok()?;
        Some(&self.files[at])
    }

    /// What `file` declares, itself first.
    #[must_use]
    pub fn nodes_of(&self, file: &File) -> &[Node] {
        &self.nodes[file.nodes.start as usize..file.nodes.end as usize]
    }

    /// What `file` names.
    #[must_use]
    pub fn references_of(&self, file: &File) -> &[Reference] {
        &self.references[file.references.start as usize..file.references.end as usize]
    }

    /// Adds `file` and its `declarations`, whose ids start at 0: they follow the ones here.
    pub(crate) fn push(&mut self, mut file: File, declarations: Vec<Declaration>) {
        let (at, first) = (self.files.len() as u32, self.nodes.len() as u32);
        let placed = declarations.into_iter().map(|declaration| Declaration {
            id: first + declaration.id,
            parent: declaration.parent.map(|parent| first + parent),
            ..declaration
        });
        self.nodes.extend(placed.map(|declaration| Node::new(declaration, at, file.test)));
        file.nodes = first..self.nodes.len() as u32;
        file.syntax.iter_mut().for_each(|syntax| syntax.node += first);
        self.files.push(file);
    }

    /// Writes what `typed` says of the types of one file's declarations.
    fn sign(&mut self, typed: Typed) {
        let Typed { types, mut owners, outside } = typed;
        for (node, part, of) in types {
            let found = &mut self.nodes[node.index()].types;
            match part {
                Part::Param(param) => found.params[param] = ParamType::Of(of.into()),
                Part::Returns => found.makes = Some(of.into()),
            }
        }
        for (node, param) in outside {
            self.nodes[node.index()].types.params[param] = ParamType::Outside;
        }
        owners.sort_unstable();
        for (id, owner) in owners {
            let node = &mut self.nodes[id.index()];
            node.types.owner = Some(owner.into());
            if node.declaration.parent != Some(owner.into()) {
                self.owned.entry(owner).or_default().push(id);
            }
        }
    }

    /// The package `file` is in: the nearest manifest of its language above it.
    #[must_use]
    pub fn package(&self, file: &File) -> Option<&Package> {
        let holds = |one: &&Package| {
            let speaks = file.language.as_ref().is_some_and(|language| one.speaks(language));
            one.path == file.path || speaks && one.holds(&file.path)
        };
        self.packages.iter().filter(holds).max_by_key(|one| one.directory().len())
    }

    /// The path of the file `node` is in.
    #[must_use]
    pub fn path(&self, node: &Node) -> &str {
        &self.files[node.file as usize].path
    }

    /// What is directly in `node`, and, of a type, what is written for it elsewhere: an `impl`
    /// and its methods, a method with a receiver.
    #[must_use]
    pub fn inside(&self, node: &Node) -> Vec<&Node> {
        let own = self.nodes_of(&self.files[node.file as usize]).iter();
        let own = own.filter(|inner| inner.declaration.parent == Some(node.id));
        let elsewhere = self.owned.get(&Id::of(node)).into_iter().flatten();
        own.chain(elsewhere.map(|at| &self.nodes[at.index()])).collect()
    }

    /// What `node` is in one line: its kind and name, what it takes and returns, and its fields or
    /// members: `pub method save(conn: &Conn, count: u32): u32`.
    #[must_use]
    pub fn line(&self, node: &Node) -> String {
        let nodes = self.nodes_of(&self.files[node.file as usize]).iter();
        let parts = nodes.map(|part| &part.declaration).filter(|part| part.parent == Some(node.id));
        let parts = parts.filter(|part| matches!(part.kind, Kind::Field | Kind::EnumMember));
        signature::line(&node.declaration, parts)
    }

    /// What `node` is in, innermost first.
    pub fn around<'a>(&'a self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        let outer =
            |node: &&Node| node.declaration.parent.map(|parent| &self.nodes[parent as usize]);
        std::iter::successors(outer(&node), outer)
    }
}

impl From<Code> for Graph {
    /// Finds out what each name in `code` is, on every core.
    fn from(code: Code) -> Self {
        let Code { files, packages, languages, ignored } = code;
        let mut graph = Self { languages, ignored, ..Self::default() };
        let (mut names, mut types) = (Vec::with_capacity(files.len()), Vec::new());
        for Parsed { path, language, test, extract } in files {
            let first = graph.nodes.len() as u32;
            names.push(extract.names.after(first));
            types.push(extract.types.after(first));
            let file = File { path, language, test, broken: extract.broken, ..File::default() };
            graph.push(
                File { syntax: extract.code, suppressions: extract.suppressions, ..file },
                extract.nodes,
            );
        }
        link::test(&mut graph.files, &mut graph.nodes, &names);
        let files = Files { all: &graph.files, nodes: &graph.nodes, names: &names };
        let found = link::link(files, &packages.all, &packages.settings, &types);
        for (at, (references, known)) in found.into_iter().enumerate() {
            let first = graph.references.len() as u32;
            graph.references.extend(references);
            graph.files[at].references = first..graph.references.len() as u32;
            graph.sign(known);
        }
        graph.packages = packages.all;
        graph.workspaces = packages.workspaces;
        graph
    }
}
