//! The text of each declaration. Every line is of one, the innermost it is in, with the comment
//! right above it.

use std::{ops::Range, path::Path};

use crate::Declaration;
use anyhow::Result;
use lang::{
    DeclarationId, Lines,
    unit::{declaration::Kind, piece::Shape},
};

use super::{Terms, read::read};
use crate::{File, Graph};

/// How often the name of something counts as said in it.
const NAMED: usize = 3;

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
    /// Its words, those of its name as often as that counts.
    #[must_use]
    pub fn terms(&self) -> Terms {
        Terms::of(&self.title).repeated(NAMED, Terms::of(&self.text))
    }

    /// The text of each declaration of `graph` that is not in a function, of the code under `root`; not of
    /// tests.
    ///
    /// # Errors
    ///
    /// When a file cannot be read.
    pub fn all(graph: &Graph, root: &Path) -> Result<Vec<Self>> {
        let wanted = |file: &File| !file.test && !file.declarations.is_empty();
        read(graph, root, wanted, |file, text| documents(graph, file, text))
    }
}

/// What has a text of its own: a file, and what is declared in it but not in a function.
fn has_text(nodes: &[Declaration], first: u32, node: &Declaration) -> bool {
    let part = matches!(node.syntax.kind, Kind::Field | Kind::EnumMember | Kind::Variable);
    let within = |parent: DeclarationId| {
        let parent = &nodes[(u32::from(parent) - first) as usize].syntax;
        matches!(parent.kind, Kind::Function | Kind::Method)
    };
    !node.test && !part && !node.syntax.parent.is_some_and(within)
}

/// Those of `file`, which says `text`.
fn documents(graph: &Graph, file: &File, text: &str) -> Vec<Document> {
    let nodes = graph.declarations_of(file);
    let lines: Vec<&str> = text.lines().collect();
    let first = file.declarations.start;
    let own: Vec<&Declaration> = nodes.iter().filter(|node| has_text(nodes, first, node)).collect();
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
    let title = |node: &&Declaration| {
        let around = node
            .syntax
            .parent
            .map(|parent| &*nodes[(u32::from(parent) - first) as usize].syntax.name);
        format!("{} {}", around.unwrap_or_default(), node.syntax.name)
    };
    let mut documents: Vec<Document> = own
        .iter()
        .map(|node| Document {
            declaration: node.id,
            title: title(node),
            text: format!("{}\n", file.path),
        })
        .collect();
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
    let end = (span.last as usize).min(all);
    (span.first.max(1) as usize - 1).min(end)..end
}
