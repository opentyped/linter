use std::{ops::Range, sync::Arc};

use serde::Serialize;

use crate::{
    Kind, Language, Shape,
    module::{parent, within},
};

/// Something declared.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Node {
    /// Its index in [`Graph::nodes`].
    pub id: u32,
    /// What it is declared in; `None` for a file.
    pub parent: Option<u32>,
    /// The file it is in, an index into [`Graph::files`].
    #[serde(skip)]
    pub file: u32,
    /// What it is.
    pub kind: Kind,
    /// Its name; a file's is without its extension.
    pub name: String,
    /// The lines it is on.
    pub span: Span,
    /// Whether it can be named from outside.
    pub public: bool,
    /// Whether it is test code.
    pub test: bool,
    /// How it is declared.
    pub signature: Signature,
}

/// The lines of a file something is on, from 1.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Span {
    /// The first.
    pub first: u32,
    /// The last.
    pub last: u32,
    /// How many of them are test code inside something that is not.
    pub test: u32,
}

/// What a declaration says beside its name, as written.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Signature {
    /// What it takes, the receiver excluded.
    pub params: Vec<Param>,
    /// What it returns, or the type of a field.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// The type it is a member of, wherever it is written.
    pub of: Option<String>,
    /// Its attributes, decorators or annotations.
    pub attributes: Vec<String>,
}

/// One piece of code inside a declaration.
#[derive(Clone, Debug)]
pub struct Syntax {
    /// What it is.
    pub shape: Shape,
    /// The piece around it, an index into its file's.
    pub parent: Option<u32>,
    /// The node it is in.
    pub node: u32,
    /// The lines it is on.
    pub span: Span,
    /// What is called, or a literal or comment, as written.
    pub text: String,
}

/// A parameter.
#[derive(Clone, Debug, Serialize)]
pub struct Param {
    /// Its name or pattern.
    pub name: String,
    /// Its type, as written.
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

impl Node {
    /// A `kind` called `name`, of which nothing else is known yet.
    pub(crate) fn new(kind: Kind, name: &str, span: Span) -> Self {
        Self { kind, name: name.to_owned(), span, ..Self::default() }
    }
}

impl Span {
    /// How many lines it has, test code excluded.
    #[must_use]
    pub fn lines(self) -> u32 {
        (self.last + 1).saturating_sub(self.first + self.test)
    }
}

/// One place naming something.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The innermost node it is in.
    pub from: u32,
    /// Its line, from 1.
    pub line: u32,
    /// What is named, an imported alias replaced by its import.
    pub text: String,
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
    /// In a package from outside the project that its manifest names.
    External(String),
    /// Not known: the language's own library, code that is generated, a mistake.
    Unknown,
}

/// A comment that says some rules do not count in one place.
#[derive(Clone, Debug)]
pub struct Allow {
    /// The line it is on.
    pub line: u32,
    /// The rules, by the names the spec gives them.
    pub rules: Vec<String>,
    /// Why; empty when it does not say.
    pub reason: String,
    /// The lines it is about; `None` is the whole file.
    pub lines: Option<(u32, u32)>,
}

impl Allow {
    /// Whether it is about `line`; what is about no line is about the file.
    #[must_use]
    pub fn covers(&self, line: Option<u32>) -> bool {
        let Some((first, last)) = self.lines else { return true };
        line.is_some_and(|line| (first..=last).contains(&line))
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
    /// Whether part of it did not parse: that part is missing from the graph.
    pub broken: bool,
    /// Its nodes, itself first; none when nothing is known of it.
    pub nodes: Range<u32>,
    /// Its code, in source order.
    pub syntax: Vec<Syntax>,
    /// What its comments let off.
    pub allows: Vec<Allow>,
    /// Its references; a package's manifest has its dependencies.
    pub references: Range<u32>,
}

/// A package of the project, by its manifest.
#[derive(Clone, Debug)]
pub struct Manifest {
    /// Its path, an index into [`Graph::files`].
    pub file: u32,
    /// The language it is of.
    pub language: Arc<Language>,
    /// Whether code calls packages what manifests do.
    pub called_so: bool,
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
    pub packages: Vec<Manifest>,
    /// The paths that were not looked at, but for what Git ignores.
    pub ignored: Vec<String>,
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

    /// The package `file` is in: the nearest manifest of its language above it.
    #[must_use]
    pub fn package(&self, file: &File) -> Option<&Manifest> {
        let path = |one: &Manifest| self.files[one.file as usize].path.as_str();
        let holds = |one: &&Manifest| {
            let speaks = |language: &Arc<Language>| language.family() == one.language.family();
            let own = path(one) == file.path;
            own || file.language.as_ref().is_some_and(speaks)
                && within(parent(path(one)), &file.path)
        };
        self.packages.iter().filter(holds).max_by_key(|one| parent(path(one)).len())
    }

    /// The path of the file `node` is in.
    #[must_use]
    pub fn path(&self, node: &Node) -> &str {
        &self.files[node.file as usize].path
    }

    /// What `node` is in, innermost first.
    pub fn around<'a>(&'a self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        let outer = |node: &&Node| node.parent.map(|parent| &self.nodes[parent as usize]);
        std::iter::successors(outer(&node), outer)
    }
}
