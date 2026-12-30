//! Search inputs for files, declarations and packages.
//! Each source line belongs to the innermost declaration that contains it.

use std::{collections::BTreeMap, ops::Range, path::Path};

use anyhow::Result;
use graph::{Declaration, DeclarationId, File, Graph, Kind, Package, Shape};
use position::Lines;

/// Searchable text and the declaration it came from.
#[derive(Debug)]
pub struct Document {
    /// Declaration in the current graph.
    pub declaration: DeclarationId,
    /// Owner, declaration name and any entry point label.
    pub title: String,
    /// Path, package, enclosing name, signature and own lines, or the file outline.
    pub text: String,
}

impl Document {
    /// Index file outlines and declarations, excluding tests and local variables.
    ///
    /// # Errors
    ///
    /// A source file could not be read.
    pub fn all(graph: &Graph, root: &Path) -> Result<Vec<Self>> {
        let wanted = |file: &File| !file.test && !file.declarations.is_empty();
        graph::contents::read(graph, root, wanted, |file, text| {
            Outline::new(graph, file).documents(text)
        })
    }
}

/// What has a text of its own: a file, and what is declared in it but not in a function.
fn has_text(graph: &Graph, node: &Declaration) -> bool {
    let part = matches!(node.syntax.kind, Kind::Field | Kind::EnumMember | Kind::Variable);
    let within = |parent: DeclarationId| {
        let parent = &graph.declarations[parent.index()].syntax;
        matches!(parent.kind, Kind::Function | Kind::Method)
    };
    !node.test && !part && !node.syntax.parent.is_some_and(within)
}

/// The declarations with search results in one source file, in nesting order.
struct Outline<'a> {
    graph: &'a Graph,
    file: &'a File,
    declarations: Vec<&'a Declaration>,
}

impl<'a> Outline<'a> {
    fn new(graph: &'a Graph, file: &'a File) -> Self {
        let nodes = graph.declarations_of(file);
        let declarations = nodes.iter().filter(|node| has_text(graph, node)).collect();
        Self { graph, file, declarations }
    }

    fn documents(&self, text: &str) -> Vec<Document> {
        let mut docs = self.headers();
        let lines: Vec<_> = text.lines().collect();
        let owners = self.line_owners(lines.len());
        for (line, owner) in lines.into_iter().zip(owners) {
            if let Some(i) = owner {
                docs[i].text.push_str(line);
                docs[i].text.push('\n');
            }
        }
        docs
    }

    // Later declarations own nested lines, including any immediately preceding attributes and comments.
    fn line_owners(&self, len: usize) -> Vec<Option<usize>> {
        let mut owners = vec![None; len];
        let mut prefix = vec![false; len];
        for piece in self.file.pieces.iter().filter(|p| p.attribute || p.shape == Shape::Comment) {
            prefix[range(piece.lines, len)].fill(true);
        }
        for (i, node) in self.declarations.iter().enumerate() {
            let Range { start, end } = range(node.syntax.lines, len);
            let above = prefix[..start].iter().rev().take_while(|line| **line).count();
            owners[start - above..end].fill(Some(i));
        }
        for node in self.graph.declarations_of(self.file).iter().filter(|node| node.test) {
            owners[range(node.syntax.lines, len)].fill(None);
        }
        owners
    }

    fn origin(&self) -> String {
        let path = &self.file.path;
        let name = self.graph.package(self.file).map(Package::called);
        match name {
            Some(name) if !name.is_empty() => format!("{path}\npackage {name}\n"),
            _ => format!("{path}\n"),
        }
    }

    fn headers(&self) -> Vec<Document> {
        let origin = self.origin();
        let header = |node: &&Declaration| Document::header(self.graph, node, &origin);
        let mut docs: Vec<_> = self.declarations.iter().map(header).collect();
        if let Some((outline, rest)) = docs.split_first_mut()
            && self.declarations[0].syntax.kind == Kind::File
        {
            for child in rest {
                outline.text.push_str(child.title.trim());
                outline.text.push('\n');
            }
        }
        docs
    }
}

impl Document {
    fn header(graph: &Graph, node: &Declaration, origin: &str) -> Self {
        let owner = node
            .syntax
            .parent
            .map(|id| graph.declarations[id.index()].syntax.name.as_str())
            .unwrap_or_default();
        let mut text = origin.to_owned();
        if node.syntax.kind != Kind::File {
            text.push_str(owner);
            text.push(' ');
            text.push_str(&graph.signature(node));
            text.push('\n');
        }
        let mut doc =
            Self { declaration: node.id, title: format!("{owner} {}", node.syntax.name), text };
        if entry(graph, node) {
            doc.title.push_str(" entrypoint");
            doc.text.push_str("Application entry point. Program startup.\n");
        }
        doc
    }
}

/// Where the lines of `span` are among `all` of them.
fn range(span: Lines, all: usize) -> Range<usize> {
    let end = (u32::from(span.last) as usize).min(all);
    span.first.index().min(end)..end
}

/// Group files by resolved package, including nested workspaces and unnamed manifests.
pub(crate) fn packages(graph: &Graph) -> Vec<(&Package, String)> {
    let mut outlines: BTreeMap<_, _> = graph
        .packages
        .iter()
        .map(|package| {
            let header = format!("package {}\n{}\n", package.called(), package.path);
            (&package.path, (package, header))
        })
        .collect();
    for file in graph.files.iter().filter(|file| !file.test) {
        let Some(package) = graph.package(file) else { continue };
        let Some((_, outline)) = outlines.get_mut(&package.path) else { continue };
        outline.push_str(&file.path);
        for node in graph.declarations_of(file) {
            if node.syntax.kind != Kind::File && node.syntax.is_public() && has_text(graph, node) {
                outline.push(' ');
                outline.push_str(&node.syntax.name);
            }
        }
        outline.push('\n');
    }
    outlines.into_values().collect()
}

// A convention for ranking, never proof of runtime reachability. Build scripts also define main.
pub(crate) fn entry(graph: &Graph, node: &Declaration) -> bool {
    if !main_function(node) {
        return false;
    }
    if node.syntax.parent.is_some_and(|id| graph.declarations[id.index()].syntax.kind != Kind::File)
    {
        return false;
    }
    program_file(graph, &graph.files[node.file.index()])
}

fn program_file(graph: &Graph, file: &File) -> bool {
    let path = Path::new(&file.path);
    path.file_stem().is_some_and(|stem| stem == "main")
        || graph.packages.iter().any(|p| p.program(&file.path).is_some())
}

fn main_function(node: &Declaration) -> bool {
    !node.test && node.syntax.kind == Kind::Function && node.syntax.name == "main"
}
