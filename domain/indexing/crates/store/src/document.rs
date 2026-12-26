//! The text of each declaration, as search reads it. Every line is of one, the innermost it is in, with the
//! comment right above it.

use std::{ops::Range, path::Path};

use anyhow::Result;
use graph::{Declaration, DeclarationId, File, Graph, Kind, Shape};
use position::Lines;

/// What is written of one declaration.
#[derive(Debug)]
pub struct Document {
    /// Which.
    pub declaration: DeclarationId,
    /// What it is called, and what it is in.
    pub title: String,
    /// The path of its file, and then its lines but for those of what is in it.
    pub text: String,
}

impl Document {
    /// The text of each declaration of `graph` that is not in a function, of the code under `root`; not of
    /// tests.
    ///
    /// # Errors
    ///
    /// When a file cannot be read.
    pub fn all(graph: &Graph, root: &Path) -> Result<Vec<Self>> {
        let wanted = |file: &File| !file.test && !file.declarations.is_empty();
        graph::contents::read(graph, root, wanted, |file, text| documents(graph, file, text))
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

/// Those of `file`, which says `text`.
fn documents(graph: &Graph, file: &File, text: &str) -> Vec<Document> {
    let nodes = graph.declarations_of(file);
    let lines: Vec<&str> = text.lines().collect();
    let own: Vec<&Declaration> = nodes.iter().filter(|node| has_text(graph, node)).collect();
    // Those inside others come after them: the last that takes a line has it.
    let mut of: Vec<Option<usize>> = vec![None; lines.len()];
    let mut is_above = vec![false; lines.len()];
    for piece in file.pieces.iter().filter(|it| it.attribute || it.shape == Shape::Comment) {
        is_above[range(piece.lines, lines.len())].fill(true);
    }
    for (at, node) in own.iter().enumerate() {
        let Range { start, end } = range(node.syntax.lines, lines.len());
        let above = is_above[..start].iter().rev().take_while(|is| **is).count();
        of[start - above..end].fill(Some(at));
    }
    for node in nodes.iter().filter(|node| node.test) {
        of[range(node.syntax.lines, lines.len())].fill(None);
    }
    let mut documents: Vec<Document> = own.iter().map(|node| header(graph, file, node)).collect();
    for (line, of) in lines.iter().zip(of) {
        if let Some(of) = of {
            documents[of].text.push_str(line);
            documents[of].text.push('\n');
        }
    }
    documents
}

/// Where the lines of `span` are among `all` of them.
fn range(span: Lines, all: usize) -> Range<usize> {
    let end = (u32::from(span.last) as usize).min(all);
    span.first.index().min(end)..end
}

fn header(graph: &Graph, file: &File, node: &Declaration) -> Document {
    let owner = node
        .syntax
        .parent
        .map(|id| graph.declarations[id.index()].syntax.name.as_str())
        .unwrap_or_default();
    let mut doc = Document {
        declaration: node.id,
        title: format!("{owner} {}", node.syntax.name),
        text: format!("{}\n", file.path),
    };
    if entry(graph, node) {
        doc.title.push_str(" entrypoint");
        doc.text.push_str("Application entry point. Program startup.\n");
    }
    doc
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
