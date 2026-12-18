//! The syntax a query gives a meaning, each under the one around it.

use std::{cmp::Reverse, collections::HashMap};

use tree_sitter::Node;

use super::Matches;
use crate::language::Capture;

/// Syntax the query gave a meaning, and what its match captured beside it.
pub(crate) struct Nested<'t, M> {
    /// What the query says it is.
    pub(crate) meaning: M,
    pub(crate) node: Node<'t>,
    /// What it ends with: itself, or what comes right after it and is of it.
    pub(crate) last: Node<'t>,
    pub(crate) name: Option<Node<'t>>,
    pub(crate) kind: Option<Node<'t>>,
    pub(crate) arguments: Option<Node<'t>>,
    /// The one around it, by its place in the same list.
    pub(crate) parent: Option<u32>,
}

impl<'t, M: Copy> Nested<'t, M> {
    /// Every syntax whose capture has a `meaning`, in the order they start, each under the one
    /// around it. When patterns disagree on one, the last decides; `@not` takes it back.
    pub(crate) fn all(matches: &Matches<'t>, meaning: impl Fn(Capture) -> Option<M>) -> Vec<Self> {
        // By where each starts and ends: one syntax may go on to several ends.
        let mut latest: HashMap<usize, HashMap<usize, Self>> = HashMap::new();
        for one in matches {
            for &(capture, node) in &one.captures {
                if let Some(meaning) = meaning(capture) {
                    let (name, kind) = (one.get(Capture::Name), one.get(Capture::Type));
                    let (last, arguments) = (one.last(node), one.get(Capture::Arguments));
                    let nested = Self { meaning, node, last, name, kind, arguments, parent: None };
                    latest.entry(node.id()).or_default().insert(last.id(), nested);
                } else if capture == Capture::Not {
                    latest.remove(&node.id());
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
