//! What a dialect's query found in a tree.

use std::{cmp::Reverse, collections::HashSet};

use tree_sitter::{Node, QueryCursor, StreamingIterator as _, Tree};

use super::{Capture, Dialect};
use crate::{Sought, Span};

/// One match of the query: what each capture of its pattern captured.
pub(crate) struct Match<'t> {
    /// Its pattern's place in the query: a later one has the last word on the same syntax.
    pattern: usize,
    /// Each capture, and the node it captured.
    pub(crate) captures: Vec<(Capture, Node<'t>)>,
}

impl<'t> Match<'t> {
    /// The first node it captured as `capture`.
    pub(crate) fn get(&self, capture: Capture) -> Option<Node<'t>> {
        let found = self.captures.iter().find(|(one, _)| *one == capture);
        found.map(|(_, node)| *node)
    }

    /// Whether it captured something as `capture`.
    pub(crate) fn has(&self, capture: Capture) -> bool {
        self.captures.iter().any(|(one, _)| *one == capture)
    }

    /// What `node` ends with: itself, or what it captured right after it and of it.
    pub(crate) fn last(&self, node: Node<'t>) -> Node<'t> {
        let rest = self.captures.iter().filter(|(capture, _)| *capture == Capture::Rest);
        let rest = rest.map(|(_, node)| *node);
        rest.chain([node]).max_by_key(Node::end_byte).unwrap_or(node)
    }

    /// The bytes from `node` to the end of what it ends with.
    pub(crate) fn bytes(&self, node: Node) -> Span {
        Span { start: node.start_byte(), end: self.last(node).end_byte() }
    }
}

/// Every match of a dialect's query in a tree, by pattern.
pub(crate) struct Matches<'t>(Vec<Match<'t>>);

impl<'t> Matches<'t> {
    /// Those of `dialect` in `tree`, the syntax of `text`.
    pub(crate) fn of(dialect: &Dialect, tree: &'t Tree, text: &str) -> Self {
        let mut all = Vec::new();
        let mut cursor = QueryCursor::new();
        let mut found = cursor.matches(&dialect.query, tree.root_node(), text.as_bytes());
        while let Some(found) = found.next() {
            let capture = |index: u32| dialect.captures[index as usize];
            let captures = found.captures().iter().map(|one| (capture(one.index), one.node));
            all.push(Match { pattern: found.pattern_index, captures: captures.collect() });
        }
        all.sort_by_key(|one| one.pattern);
        Self(all)
    }

    /// Each match that captured something as `capture`, and the first it captured so.
    pub(crate) fn captured(
        &self,
        capture: Capture,
    ) -> impl Iterator<Item = (&Match<'t>, Node<'t>)> {
        self.0.iter().filter_map(move |one| Some((one, one.get(capture)?)))
    }

    /// Every capture of every match, with its match.
    pub(crate) fn captures(&self) -> impl Iterator<Item = (&Match<'t>, Capture, Node<'t>)> {
        let all = self.0.iter().flat_map(|one| one.captures.iter().map(move |pair| (one, pair)));
        all.map(|(one, &(capture, node))| (one, capture, node))
    }

    /// The nodes captured as `capture` by any match, by their ids.
    pub(crate) fn ids(&self, capture: Capture) -> HashSet<usize> {
        let all = self.captures().filter(|(_, one, _)| *one == capture);
        all.map(|(.., node)| node.id()).collect()
    }

    /// What is said of declarations, in the order it is written, each with its match: what `@not`
    /// takes back left out, and what a parameter that is a function takes.
    pub(crate) fn said(&self) -> Vec<(&Match<'t>, Capture, Node<'t>)> {
        let not: HashSet<usize> = self.captured(Capture::Not).map(|(_, node)| node.id()).collect();
        let said = self
            .captures()
            .filter(|(_, capture, node)| capture.says() && !not.contains(&node.id()));
        let mut said: Vec<_> = said.collect();
        said.sort_by_key(|(.., node)| node.start_byte());
        let mut end = 0;
        said.retain(|(_, capture, node)| {
            let inner = *capture == Capture::Param && node.end_byte() < end;
            end = if *capture == Capture::Param { end.max(node.end_byte()) } else { end };
            !inner
        });
        said
    }

    /// Each name captured as a reference, what it is sought as, and its match: in the order they
    /// start, and of one syntax that patterns see less and more of, the widest.
    pub(crate) fn references(&self) -> Vec<(Sought, &Match<'t>, Node<'t>)> {
        let sought = [Sought::Value, Sought::Type, Sought::Member, Sought::Near].into_iter();
        let captured = |sought| {
            self.captured(Capture::Reference(sought)).map(move |(one, node)| (sought, one, node))
        };
        let mut all: Vec<_> = sought.flat_map(captured).collect();
        all.sort_by_key(|(_, one, node)| {
            let bytes = one.bytes(*node);
            (bytes.start, Reverse(bytes.end))
        });
        all.dedup_by_key(|(.., node)| node.id());
        all
    }

    /// The bytes of each node `captured` as `capture`.
    pub(crate) fn spans(&self, capture: Capture) -> Vec<Span> {
        self.captured(capture).map(|(_, node)| node.byte_range().into()).collect()
    }
}

impl<'a, 't> IntoIterator for &'a Matches<'t> {
    type Item = &'a Match<'t>;
    type IntoIter = std::slice::Iter<'a, Match<'t>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
