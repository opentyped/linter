//! Where the name of something is written, and it is not known of what: in a call on a value nobody says the type
//! of, in a macro, in a text that is filled in. It is shown to who looks for all uses, and is in no reference:
//! nothing is judged by it.

use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::Path,
};

use anyhow::{Context as _, Result};
use lang::Shape;
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};

use crate::{File, Graph};

/// One, of a name something in the project has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    /// The innermost node it is in.
    pub from: u32,
    /// Its line, from 1.
    pub line: u32,
    /// The name.
    pub name: String,
    /// Whether it is called there.
    pub called: bool,
}

impl Mention {
    /// Those in the code of `graph` under `root`, each name once from each node; not in comments.
    ///
    /// # Errors
    ///
    /// When a file cannot be read.
    pub fn all(graph: &Graph, root: &Path) -> Result<Vec<Self>> {
        // A file is named by its path.
        let names = graph.nodes.iter().filter(|node| node.parent.is_some());
        let names: HashSet<&str> = names.map(|node| node.name.as_str()).collect();
        let read = |file: &File| -> Result<Vec<Self>> {
            if file.language.is_none() || file.nodes.is_empty() {
                return Ok(Vec::new());
            }
            let text = fs::read(root.join(&file.path)).with_context(|| file.path.clone())?;
            Ok(within(graph, file, &String::from_utf8_lossy(&text), &names))
        };
        // The first that fails is told of, the same one every time.
        let read: Vec<_> = graph.files.par_iter().map(read).collect();
        let mut all = Vec::new();
        for mentions in read {
            all.extend(mentions?);
        }
        Ok(all)
    }
}

/// Those in `file`, which says `text`, of `names`.
fn within(graph: &Graph, file: &File, text: &str, names: &HashSet<&str>) -> Vec<Mention> {
    // What is declared on a line, and what is known to be named there.
    let mut known: HashSet<(u32, &str)> = HashSet::new();
    for node in graph.nodes_of(file) {
        known.insert((node.span.first, &node.name));
    }
    for (line, to) in graph.references_of(file).iter().filter_map(|it| Some((it.line, it.to?))) {
        known.insert((line, &graph.nodes[to as usize].name));
    }
    let text = uncommented(file, text);
    let lines = text.lines().count() as u32;
    // Those inside others come after them: the last that takes a line has it.
    let mut of = vec![file.nodes.start; lines as usize + 1];
    for node in graph.nodes_of(file) {
        of[node.span.first.min(lines) as usize..=node.span.last.min(lines) as usize].fill(node.id);
    }
    let mut found: BTreeMap<(u32, &str), Mention> = BTreeMap::new();
    for (line, text) in (1..).zip(text.lines()) {
        for (name, rest) in words(text).filter(|(name, _)| names.contains(name)) {
            if known.contains(&(line, name)) {
                continue;
            }
            let called = rest.trim_start_matches('!').trim_start().starts_with('(');
            let from = of[line as usize];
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
        std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect();
    let mut blank = text.to_owned();
    for comment in file.syntax.iter().filter(|it| it.shape == Shape::Comment) {
        let Some(start) = starts.get(comment.span.first as usize - 1) else { continue };
        let Some(at) = text[*start..].find(comment.text.as_str()) else { continue };
        let own = start + at..start + at + comment.text.len();
        let spaces = text[own.clone()].bytes().map(|it| if it == b'\n' { '\n' } else { ' ' });
        blank.replace_range(own, &spaces.collect::<String>());
    }
    blank
}

/// Each word of `line` that may be a name, and what comes after it.
fn words(line: &str) -> impl Iterator<Item = (&str, &str)> {
    let is_part = |letter: char| letter.is_alphanumeric() || letter == '_';
    let mut rest = line;
    std::iter::from_fn(move || {
        rest = rest.trim_start_matches(|letter| !is_part(letter));
        let end = rest.find(|letter| !is_part(letter)).unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        rest = after;
        (!word.is_empty()).then_some((word, after))
    })
}
