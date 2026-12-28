//! Where the name of something is written, and it is not known of what: in a call on a value nobody says the type
//! of, in a macro, in a text that is filled in. It is shown to who looks for all uses, and is in no reference:
//! nothing is judged by it.

use std::{
    collections::{BTreeMap, HashSet},
    iter,
    path::Path,
};

use anyhow::Result;
use lang::{DeclarationId, unit::piece::Shape};
use position::Line;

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
        let wanted = |file: &File| file.language.is_some() && !file.declarations.is_empty();
        contents::read(graph, root, wanted, |file, text| within(graph, file, text, &names))
    }
}

/// Those in `file`, which says `text`, of `names`.
fn within(graph: &Graph, file: &File, text: &str, names: &HashSet<&str>) -> Vec<Mention> {
    let known = resolved_names(graph, file);
    let text = uncommented(file, text);
    let lines = text.lines().count() as u32;
    let of = line_owners(graph, file, lines);
    let mut found: BTreeMap<(DeclarationId, &str), Mention> = BTreeMap::new();
    let numbers = iter::successors(Some(Line::from(1)), |line| Some(line.next()));
    for (line, written) in numbers.zip(text.lines()) {
        for (at, name) in text::names(written).filter(|(_, name)| names.contains(name)) {
            let rest = &written[at + name.len()..];
            if known.contains(&(line, name)) {
                continue;
            }
            let called = rest.trim_start_matches('!').trim_start().starts_with('(');
            let from = of[u32::from(line) as usize];
            let one = || Mention { from, line, name: name.to_owned(), called };
            let before = found.entry((from, name)).or_insert_with(one);
            if called && !before.called {
                *before = one();
            }
        }
    }
    found.into_values().collect()
}

/// `text`, where the comments of `file` are blank.
fn uncommented(file: &File, text: &str) -> String {
    let starts: Vec<usize> =
        iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect();
    let mut blank = text.to_owned();
    for comment in file.pieces.iter().filter(|it| it.shape == Shape::Comment) {
        let Some(start) = starts.get(comment.lines.first.index()) else { continue };
        let Some(at) = text[*start..].find(comment.text.as_str()) else { continue };
        let own = start + at..start + at + comment.text.len();
        let spaces = text[own.clone()].bytes().map(|it| if it == b'\n' { '\n' } else { ' ' });
        blank.replace_range(own, &spaces.collect::<String>());
    }
    blank
}

/// Suppress text matches already accounted for by the graph.
fn resolved_names<'a>(graph: &'a Graph, file: &'a File) -> HashSet<(Line, &'a str)> {
    // What is declared on a line, and what is known to be named there.
    let mut known: HashSet<(Line, &str)> = HashSet::new();
    for node in graph.declarations_of(file) {
        known.insert((node.syntax.lines.first, &node.syntax.name));
    }
    for (line, to) in
        graph.references_of(file).iter().filter_map(|it| Some((it.line, it.target.declaration()?)))
    {
        known.insert((line, &graph.declarations[to.index()].syntax.name));
    }
    known
}

fn line_owners(graph: &Graph, file: &File, lines: u32) -> Vec<DeclarationId> {
    // Those inside others come after them: the last that takes a line has it.
    let mut of = vec![DeclarationId::from(file.declarations.start); lines as usize + 1];
    for node in graph.declarations_of(file) {
        let (first, last) = (u32::from(node.syntax.lines.first), u32::from(node.syntax.lines.last));
        of[first.min(lines) as usize..=last.min(lines) as usize].fill(node.id);
    }
    of
}
