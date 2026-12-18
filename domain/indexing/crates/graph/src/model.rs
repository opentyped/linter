use std::{collections::HashMap, fs, ops::Range, path::Path, sync::Arc};

use anyhow::{Context as _, Result};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};

use lang::{Allow, Language, Node, Syntax};

use crate::{Package, Spelled, Workspace};

/// What a name is outside the project.
#[derive(Clone, Debug)]
pub struct Origin {
    /// Its name there.
    pub name: Spelled,
    /// The package it is in, when that is known.
    pub target: Target,
}

/// One place naming something.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The innermost node it is in.
    pub from: u32,
    /// Its line, from 1.
    pub line: u32,
    /// What is named, an imported alias replaced by its import.
    pub name: Spelled,
    /// What that is outside the project, when a file of it only passes it on: one of these.
    pub origins: Vec<Origin>,
    /// Where that is.
    pub target: Target,
    /// The node named, when it is known.
    pub to: Option<u32>,
    /// Whether it is test code.
    pub test: bool,
    /// Whether an import says it.
    pub imported: bool,
}

/// Where what is named is declared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// In this file, an index into [`Graph::files`].
    File(u32),
    /// All of something that is in these files, as a namespace: which of them, the name does not say.
    Several(Vec<u32>),
    /// In a package from outside the project that its manifest names.
    External(String),
    /// Of what the language has itself: the root of it that is named, as `std`.
    Library(String),
    /// Not known: code that is generated, a mistake.
    Unknown,
}

impl Target {
    /// Where something is that is declared in `files`: none, one, or all of them.
    pub(crate) fn of(files: Vec<u32>) -> Self {
        match files.as_slice() {
            [] => Self::Unknown,
            [file] => Self::File(*file),
            _ => Self::Several(files),
        }
    }
}

/// A file of the project.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Its language; `None` when no language knows it.
    pub language: Option<Arc<Language>>,
    /// Whether all of it is test code.
    pub test: bool,
    /// The line of the first part that did not parse, and is missing from the graph; 0 when all is.
    pub broken: Option<u32>,
    /// Its nodes, itself first; none when nothing is known of it.
    pub nodes: Range<u32>,
    /// Its code, in source order.
    pub syntax: Vec<Syntax>,
    /// What its comments let off.
    pub allows: Vec<Allow>,
    /// Its references; a package's manifest has its dependencies.
    pub references: Range<u32>,
}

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
    pub(crate) owned: HashMap<u32, Vec<u32>>,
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

    /// Adds `file` and its `nodes`, whose ids start at 0: they follow the ones here.
    pub(crate) fn push(&mut self, mut file: File, nodes: Vec<Node>) {
        let (at, first) = (self.files.len() as u32, self.nodes.len() as u32);
        self.nodes.extend(nodes.into_iter().map(|node| Node {
            id: first + node.id,
            parent: node.parent.map(|parent| first + parent),
            file: at,
            test: file.test || node.test,
            ..node
        }));
        file.nodes = first..self.nodes.len() as u32;
        file.syntax.iter_mut().for_each(|syntax| syntax.node += first);
        self.files.push(file);
    }

    /// Says which type each node is a member of: the node, then the type's.
    pub(crate) fn own(&mut self, mut owners: Vec<(u32, u32)>) {
        owners.sort_unstable();
        for (node, owner) in owners {
            let node = &mut self.nodes[node as usize];
            node.signature.owner = Some(owner);
            if node.parent != Some(owner) {
                self.owned.entry(owner).or_default().push(node.id);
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
        let own = own.filter(|inner| inner.parent == Some(node.id));
        let elsewhere = self.owned.get(&node.id).into_iter().flatten();
        own.chain(elsewhere.map(|at| &self.nodes[*at as usize])).collect()
    }

    /// What `node` is in, innermost first.
    pub fn around<'a>(&'a self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        let outer = |node: &&Node| node.parent.map(|parent| &self.nodes[parent as usize]);
        std::iter::successors(outer(&node), outer)
    }

    /// What `each` makes of the text of every file of it that `wanted` says, all read at once from under `root`, as
    /// text even where it is not UTF-8.
    ///
    /// # Errors
    ///
    /// When one cannot be read: the first, the same one every time.
    pub(crate) fn texts<T: Send>(
        &self,
        root: &Path,
        wanted: impl Fn(&File) -> bool + Sync,
        each: impl Fn(&File, &str) -> Vec<T> + Sync,
    ) -> Result<Vec<T>> {
        let read = |file: &File| -> Result<Vec<T>> {
            if !wanted(file) {
                return Ok(Vec::new());
            }
            let text = fs::read(root.join(&file.path)).with_context(|| file.path.clone())?;
            Ok(each(file, &String::from_utf8_lossy(&text)))
        };
        let read: Vec<_> = self.files.par_iter().map(read).collect();
        let mut all = Vec::new();
        for made in read {
            all.extend(made?);
        }
        Ok(all)
    }

    /// The name of `node`, after those of what it is in, the outermost first; not that of its file.
    pub(crate) fn names_of<'a>(&'a self, node: &'a Node) -> Vec<&'a str> {
        let around = self.around(node).filter(|node| node.parent.is_some());
        let mut names: Vec<&str> =
            std::iter::once(node).chain(around).map(|node| node.name.as_str()).collect();
        names.reverse();
        names
    }
}
