//! Where the name of something is written, and it is not known of what: in a call on a value nobody says the type
//! of, in a macro, in a text that is filled in. It is shown to who looks for all uses, and is in no reference:
//! nothing is judged by it.

use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

use anyhow::Result;
use lang::{DeclarationId, unit::piece::Shape};
use position::{Line, Span};

use crate::{File, Graph, contents};

/// One, of a name something in the project has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    /// The innermost declaration it is in.
    pub from: DeclarationId,
    /// Its line.
    pub line: Line,
    /// The name.
    pub name: String,
    /// Whether it is called there.
    pub called: bool,
}

impl Mention {
    /// Those in the code of `graph` under `root`, each name once from each declaration; not in comments.
    ///
    /// # Errors
    ///
    /// When a file cannot be read.
    pub fn all(graph: &Graph, root: &Path) -> Result<Vec<Self>> {
        // A file is named by its path.
        let names = graph.declarations.iter().filter(|node| node.syntax.parent.is_some());
        let names: HashSet<&str> = names.map(|node| node.syntax.name.as_str()).collect();
        contents::read(graph, root, File::has_code, |file, text| within(graph, file, text, &names))
    }
}

/// Those in `file`, which says `text`, of `names`.
fn within(graph: &Graph, file: &File, text: &str, names: &HashSet<&str>) -> Vec<Mention> {
    let text = uncommented(file, text);
    let known = resolved_names(graph, file, &text);
    let mut offset = 0;
    let mut found: BTreeMap<(DeclarationId, &str), Mention> = BTreeMap::new();
    for (number, written) in (1_u32..).zip(text.split_inclusive('\n')) {
        let line = Line::from(number);
        for (at, name) in text::names(written).filter(|(_, name)| names.contains(name)) {
            let rest = &written[at + name.len()..];
            if known.contains(&(offset + at)) {
                continue;
            }
            let called = rest.trim_start_matches('!').trim_start().starts_with('(');
            let from = owner(graph, file, offset + at);
            let one = || Mention { from, line, name: name.to_owned(), called };
            let before = found.entry((from, name)).or_insert_with(one);
            if called && !before.called {
                *before = one();
            }
        }
        offset += written.len();
    }
    found.into_values().collect()
}

/// `text`, where the comments of `file` are blank.
fn uncommented(file: &File, text: &str) -> String {
    let mut blank = text.to_owned();
    for comment in file.pieces.iter().filter(|it| it.shape == Shape::Comment) {
        let bytes = comment.span.start..comment.span.end;
        let Some(written) = text.get(bytes.clone()) else { continue };
        let spaces = written.bytes().map(|it| if it == b'\n' { '\n' } else { ' ' });
        blank.replace_range(bytes, &spaces.collect::<String>());
    }
    blank
}

/// Skip the exact identifier already explained by a declaration or link. Its other
/// occurrences on the same line may name an unrelated method.
fn resolved_names(graph: &Graph, file: &File, text: &str) -> HashSet<usize> {
    let written = |span: Span, name: &str, suffix: usize| {
        let mut source = text.get(span.start..span.end)?;
        // For task.task(), a link to the base must leave the selector unexplained.
        if suffix > 0 {
            let tokens: Vec<_> = text::names(source).collect();
            let (at, _) = tokens.get(tokens.len().checked_sub(suffix)?)?;
            source = &source[..*at];
        }
        if source == name {
            return Some(span.start);
        }
        let (at, _) = text::names(source).filter(|(_, token)| *token == name).last()?;
        Some(span.start + at)
    };
    let declared = graph
        .declarations_of(file)
        .iter()
        .filter_map(|node| written(node.syntax.source.name?, &node.syntax.name, 0));
    let linked = graph.references_of(file).iter().filter_map(|reference| {
        let id = reference.target.declaration()?;
        written(reference.span?, &graph.declarations[id.index()].syntax.name, reference.name.suffix)
    });
    declared.chain(linked).collect()
}

/// Declarations are sorted by start byte, with enclosing declarations first.
fn owner(graph: &Graph, file: &File, byte: usize) -> DeclarationId {
    let nodes = graph.declarations_of(file);
    let after = nodes.partition_point(|node| node.syntax.source.span.start <= byte);
    let mut node = &nodes[after - 1];
    while !node.syntax.source.span.holds(byte) {
        let Some(parent) = node.syntax.parent else { break };
        node = &graph.declarations[parent.index()];
    }
    node.id
}
