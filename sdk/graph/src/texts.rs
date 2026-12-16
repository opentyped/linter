//! The text of each declaration. Every line is of one, the innermost it is in, with the comment
//! right above it.

use std::{fs, ops::Range, path::Path};

use anyhow::{Context as _, Result};
use lang::{Kind, Node, Shape, Span};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};

use crate::{File, Graph, search::Search};

/// What is written of one declaration.
#[derive(Debug)]
pub struct Text {
    /// Its node.
    pub node: u32,
    /// What it is called, and what it is in.
    pub name: String,
    /// The path of its file, and then its lines but for those of what is in it.
    pub text: String,
}

impl Search<'_> {
    /// The text of each declaration that is not in a function, of the code under `root`; not of
    /// tests.
    ///
    /// # Errors
    ///
    /// When a file cannot be read.
    pub fn texts(&self, root: &Path) -> Result<Vec<Text>> {
        let files = self.0.files.iter().filter(|file| !file.test && !file.nodes.is_empty());
        let files: Vec<&File> = files.collect();
        let read = |file: &&File| -> Result<Vec<Text>> {
            let text = fs::read(root.join(&file.path)).with_context(|| file.path.clone())?;
            Ok(texts(self.0, file, &String::from_utf8_lossy(&text)))
        };
        // The first that fails is told of, the same one every time.
        let read: Vec<_> = files.par_iter().map(read).collect();
        let mut all = Vec::new();
        for texts in read {
            all.extend(texts?);
        }
        Ok(all)
    }
}

/// What has a text of its own: a file, and what is declared in it but not in a function.
fn has_text(nodes: &[Node], first: u32, node: &Node) -> bool {
    let part = matches!(node.kind, Kind::Field | Kind::EnumMember | Kind::Variable);
    let within = |parent: u32| {
        matches!(nodes[(parent - first) as usize].kind, Kind::Function | Kind::Method)
    };
    !node.test && !part && !node.parent.is_some_and(within)
}

/// Those of `file`, which says `text`.
fn texts(graph: &Graph, file: &File, text: &str) -> Vec<Text> {
    let nodes = graph.nodes_of(file);
    let lines: Vec<&str> = text.lines().collect();
    let first = file.nodes.start;
    let own: Vec<&Node> = nodes.iter().filter(|node| has_text(nodes, first, node)).collect();
    // Those inside others come after them: the last that takes a line has it.
    let mut of: Vec<Option<usize>> = vec![None; lines.len()];
    let mut is_above = vec![false; lines.len()];
    for piece in file.syntax.iter().filter(|it| it.attribute || it.shape == Shape::Comment) {
        is_above[range(piece.span, lines.len())].fill(true);
    }
    for (at, node) in own.iter().enumerate() {
        let Range { start, end } = range(node.span, lines.len());
        let above = is_above[..start].iter().rev().take_while(|is| **is).count();
        of[start - above..end].fill(Some(at));
    }
    for node in nodes.iter().filter(|node| node.test) {
        of[range(node.span, lines.len())].fill(None);
    }
    let name = |node: &&Node| {
        let around = node.parent.map(|parent| &*nodes[(parent - first) as usize].name);
        format!("{} {}", around.unwrap_or_default(), node.name)
    };
    let mut texts: Vec<Text> = own
        .iter()
        .map(|node| Text { node: node.id, name: name(node), text: format!("{}\n", file.path) })
        .collect();
    for (line, of) in lines.iter().zip(of) {
        if let Some(of) = of {
            texts[of].text.push_str(line);
            texts[of].text.push('\n');
        }
    }
    texts
}

/// Where the lines of `span` are among `all` of them.
fn range(span: Span, all: usize) -> Range<usize> {
    let end = (span.last as usize).min(all);
    (span.first.max(1) as usize - 1).min(end)..end
}
