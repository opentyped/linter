//! What may name something: a call of its name on a value nobody says the type of. It is shown to who
//! looks for all uses, and is in no reference: nothing is judged by it.

use std::collections::HashSet;

use lang::{Kind, Node, Shape};

use crate::{File, Target, uses::Uses};

/// A call on a value, when what it calls is not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsure {
    /// The innermost node it is in.
    pub from: u32,
    /// Its line, from 1.
    pub line: u32,
    /// The name of what is called.
    pub name: String,
}

impl<'a> Uses<'a> {
    /// Those in `file`.
    #[must_use]
    pub fn unsure(&self, file: &File) -> Vec<Unsure> {
        let references = self.0.references_of(file).iter();
        let to = references
            .filter_map(|it| Some((it.line, self.0.nodes[it.to? as usize].name.as_str())));
        let known: HashSet<(u32, &str)> = to.collect();
        let calls = file.syntax.iter().filter(|it| it.shape == Shape::Call && !it.attribute);
        let one = |call: &lang::Syntax| {
            let text = call.text.trim_end_matches(|letter: char| !is_part(letter));
            let start = text.rfind(|letter: char| !is_part(letter));
            // With nothing before it, it is a name like others, and looked up as one.
            let name = &text
                [start.map(|at| at + text[at..].chars().next().map_or(1, char::len_utf8))?..];
            let is_known =
                (call.span.first..=call.span.last).any(|line| known.contains(&(line, name)));
            let line = call.span.first;
            (!is_known && !name.is_empty()).then(|| Unsure {
                from: call.node,
                line,
                name: name.to_owned(),
            })
        };
        calls.filter_map(one).collect()
    }

    /// The nodes that call something by the name of `node` on a value, each with the line, when that
    /// is not known to be `node` or another; those in files that name its file first.
    #[must_use]
    pub fn maybe(&self, node: &Node) -> Vec<(&'a Node, u32)> {
        if !matches!(node.kind, Kind::Function | Kind::Method) {
            return Vec::new();
        }
        let mut found: Vec<(bool, &Node, u32)> = Vec::new();
        for file in self.0.files.iter().filter(|file| !file.test) {
            let calls = self.unsure(file).into_iter().filter(|call| call.name == node.name);
            let calls = calls.map(|call| (&self.0.nodes[call.from as usize], call.line));
            let calls: Vec<_> =
                calls.filter(|(from, _)| !from.test && from.id != node.id).collect();
            if !calls.is_empty() {
                let near = self.knows(file, node);
                found.extend(calls.into_iter().map(|(from, line)| (near, from, line)));
            }
        }
        found.sort_by_key(|(near, from, line)| (!near, from.file, *line));
        found.dedup_by_key(|(_, from, _)| from.id);
        found.into_iter().map(|(_, from, line)| (from, line)).collect()
    }

    /// Whether `file` names the one `node` is in, or is it.
    fn knows(&self, file: &File, node: &Node) -> bool {
        node.file == self.0.nodes[file.nodes.start as usize].file
            || self.0.references_of(file).iter().any(|it| it.target == Target::File(node.file))
    }
}

fn is_part(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}
