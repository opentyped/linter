//! What may name something: a call of its name on a value nobody says the type of. It is shown to who
//! looks for all uses, and is in no reference: nothing is judged by it.

use std::collections::HashSet;

use lang::{Kind, Node, Shape};

use crate::{File, Target, uses::Uses};

impl<'a> Uses<'a> {
    /// The nodes that call something by the name of `node` on a value, each with the line, when that
    /// is not known to be `node` or another; those in files that name its file first.
    #[must_use]
    pub fn maybe(&self, node: &Node) -> Vec<(&'a Node, u32)> {
        if !matches!(node.kind, Kind::Function | Kind::Method) {
            return Vec::new();
        }
        let files = self.0.files.iter().filter(|file| !file.test);
        let mut found: Vec<(bool, &Node, u32)> =
            files.flat_map(|file| self.calls(file, node)).collect();
        found.sort_by_key(|(near, from, line)| (!near, from.file, *line));
        found.dedup_by_key(|(_, from, _)| from.id);
        found.into_iter().map(|(_, from, line)| (from, line)).collect()
    }

    /// Those in `file`, and whether it names the file of `node`.
    fn calls(&self, file: &File, node: &Node) -> Vec<(bool, &'a Node, u32)> {
        let calls = file.syntax.iter().filter(|it| it.shape == Shape::Call && !it.attribute);
        let on_value = calls.filter(|call| {
            let name = call.text.trim_end_matches(|letter: char| !is_part(letter));
            let before = name.strip_suffix(node.name.as_str());
            // With nothing before it, it is a name like others, and looked up as one.
            before.is_some_and(|before| before.ends_with(|letter| !is_part(letter)))
        });
        let calls: Vec<_> = on_value.map(|call| (call.node, call.span)).collect();
        if calls.is_empty() {
            return Vec::new();
        }
        let references = self.0.references_of(file);
        let near = node.file == self.0.nodes[file.nodes.start as usize].file
            || references.iter().any(|it| it.target == Target::File(node.file));
        let known: HashSet<u32> = references
            .iter()
            .filter(|it| it.to.is_some_and(|to| self.0.nodes[to as usize].name == node.name))
            .map(|it| it.line)
            .collect();
        let calls = calls.into_iter().filter_map(|(from, span)| {
            let from = &self.0.nodes[from as usize];
            let line = (span.first..=span.last).find(|line| known.contains(line));
            (line.is_none() && !from.test && from.id != node.id).then_some((near, from, span.first))
        });
        calls.collect()
    }
}

fn is_part(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}
