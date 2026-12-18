//! A stretch of syntax the query says is something, under the one around it.

use std::{cmp::Reverse, collections::HashMap};

use tree_sitter::Node;

use super::{Match, Matches};
use crate::definition::Capture;

/// A stretch of syntax the query says is something, a declaration or a piece of code, from the
/// node captured so to what it ends with.
pub(crate) struct Region<'m, 't, M> {
    /// What the query says it is.
    pub(crate) meaning: M,
    /// The syntax captured so.
    pub(crate) node: Node<'t>,
    /// What it ends with: the node, or what comes right after it and is of it.
    pub(crate) last: Node<'t>,
    /// The match that captured it, which says more of it.
    pub(crate) found: &'m Match<'t>,
    /// The one around it, by its place in the same list.
    pub(crate) parent: Option<u32>,
}

impl<'m, 't, M: Copy> Region<'m, 't, M> {
    /// Every syntax whose capture has a `meaning`, in the order they start, each under the one
    /// around it. When patterns disagree on one, the last decides.
    pub(crate) fn all(
        matches: &'m Matches<'t>,
        meaning: impl Fn(Capture) -> Option<M>,
    ) -> Vec<Self> {
        // By where each starts and ends: one syntax may go on to several ends.
        let mut latest: HashMap<usize, HashMap<usize, Self>> = HashMap::new();
        for found in matches {
            for &(capture, node) in &found.captures {
                if let Some(meaning) = meaning(capture) {
                    let last = found.last(node);
                    let region = Self { meaning, node, last, found, parent: None };
                    latest.entry(node.id()).or_default().insert(last.id(), region);
                }
            }
        }
        let mut all: Vec<Self> = latest.into_values().flat_map(HashMap::into_values).collect();
        all.sort_by_key(|one| (one.node.start_byte(), Reverse(one.last.end_byte())));
        Self::nest(&mut all);
        all
    }

    /// Puts each of `all`, in the order they start, under the innermost that holds it.
    fn nest(all: &mut [Self]) {
        let mut around: Vec<(usize, u32)> = Vec::new();
        for (at, one) in all.iter_mut().enumerate() {
            around.retain(|(end, _)| *end > one.node.start_byte());
            one.parent = around.last().map(|(_, at)| *at);
            around.push((one.last.end_byte(), at as u32));
        }
    }
}
