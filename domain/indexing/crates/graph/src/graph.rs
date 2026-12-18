//! The project as a graph: its files, what each declares and names, and where each name leads.

use std::{collections::HashMap, sync::Arc};

use lang::{Declaration, DeclarationId, Kind, Language, Numbered as _, Unit};
use packaging::Project;
use source::{Code, Parsed};

use crate::{
    Node, Package, Packages, ParamType, Reference, Workspaces,
    file::{File, Files},
    link::{self, Part, Typed},
    signature,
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
    pub packages: Packages,
    /// What is read of it, as the spec has them.
    pub languages: Vec<Arc<Language>>,
    /// What says which of them are worked on together.
    pub workspaces: Workspaces,
    /// The paths that were not looked at, but for what Git ignores.
    pub ignored: Vec<String>,
    /// What is written for a type outside of it, by the type.
    pub(crate) owned: HashMap<DeclarationId, Vec<DeclarationId>>,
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

    /// Adds `file` and its `declarations`, whose numbers follow the ones here.
    pub(crate) fn push(&mut self, mut file: File, declarations: Vec<Declaration>) {
        let (at, first) = (self.files.len() as u32, self.nodes.len() as u32);
        let ids = (first..).map(DeclarationId::from);
        let nodes = ids.zip(declarations).map(|(id, one)| Node::new(one, id, at, file.test));
        self.nodes.extend(nodes);
        file.nodes = first..self.nodes.len() as u32;
        self.files.push(file);
    }

    /// Writes what `typed` says of the types of one file's declarations.
    fn sign(&mut self, typed: Typed) {
        let Typed { types, mut owners, outside } = typed;
        for (node, part, of) in types {
            let found = &mut self.nodes[node.index()].types;
            match part {
                Part::Param(param) => found.params[param] = ParamType::Of(of),
                Part::Returns => found.makes = Some(of),
            }
        }
        for (node, param) in outside {
            self.nodes[node.index()].types.params[param] = ParamType::Outside;
        }
        owners.sort_unstable();
        for (id, owner) in owners {
            let node = &mut self.nodes[id.index()];
            node.types.owner = Some(owner);
            if node.declaration.parent != Some(owner) {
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
        let elsewhere = self.owned.get(&node.id).into_iter().flatten();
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
            |node: &&Node| node.declaration.parent.map(|parent| &self.nodes[parent.index()]);
        std::iter::successors(outer(&node), outer)
    }
}

impl From<Code> for Graph {
    /// Finds out what each name in `code` is, on every core.
    fn from(code: Code) -> Self {
        let Code { files, project, languages, ignored } = code;
        let Project { packages, workspaces, aliases } = project;
        let mut graph = Self { languages, ignored, ..Self::default() };
        let mut names = Vec::with_capacity(files.len());
        for Parsed { path, language, test, unit } in files {
            let Unit { declarations, pieces, names: written, suppressions, broken } =
                unit.after(graph.nodes.len() as u32);
            names.push(written);
            let file =
                File { path, language, test, broken, pieces, suppressions, ..File::default() };
            graph.push(file, declarations);
        }
        link::test(&mut graph.files, &mut graph.nodes, &names);
        let files = Files { all: &graph.files, nodes: &graph.nodes, names: &names };
        let found = link::link(files, &packages, &aliases);
        for (at, (references, known)) in found.into_iter().enumerate() {
            let first = graph.references.len() as u32;
            graph.references.extend(references);
            graph.files[at].references = first..graph.references.len() as u32;
            graph.sign(known);
        }
        graph.packages = packages;
        graph.workspaces = workspaces;
        graph
    }
}
