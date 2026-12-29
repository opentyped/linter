//! What a dialect's query found in a tree.

use anyhow::{Result, ensure};
use position::{Span, Spans};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

use strum::VariantArray as _;
use tree_sitter::{Node, QueryCursor, StreamingIterator as _, Tree};

use crate::{
    definition::Capture,
    dialect::Dialect,
    text::callee_end,
    unit::{piece::Shape, reference::Role},
};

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

    /// Calls and references read up to `@arguments`, which can be in a later sibling.
    /// Explicit call names need no slice. Methods and members only count arguments.
    pub(crate) fn check_arguments(&self, language: &str) -> Result<()> {
        let Some(arguments) = self.get(Capture::Arguments) else { return Ok(()) };
        let at = arguments.start_byte();
        let end = callee_end(arguments);
        let missing_arguments = arguments.is_missing();
        let name = self.get(Capture::Name);
        for &(capture, node) in &self.captures {
            let (word, callee) = match capture {
                Capture::Shape(Shape::Call) if name.is_none() => ("@call", node),
                Capture::Reference(Role::Method | Role::Member) => continue,
                Capture::Reference(Role::Selector) => ("@reference.selector", name.unwrap_or(node)),
                Capture::Reference(_) => ("@reference", node),
                _ => continue,
            };
            let start = callee.start_byte();
            // Recovery can insert a missing name immediately before the arguments.
            let recovering = start <= at && (callee.has_error() || missing_arguments);
            ensure!(
                start < end || recovering,
                "{language} definition, query pattern {}: `@arguments` at byte {at} \
                 leaves no name for `{word}` at byte {start}",
                self.pattern + 1
            );
        }
        Ok(())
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
        Self(Self::taken_back(all))
    }

    /// `all`, in the order the query writes their patterns, without what an `@not` takes back: what
    /// syntax is, and what is said of it, captured before the `@not` on it. The `@not`s go too.
    fn taken_back(mut all: Vec<Match<'t>>) -> Vec<Match<'t>> {
        // Where the last `@not` of each node is, in the order captures come.
        let mut not = HashMap::new();
        for (at, (capture, node)) in all.iter().flat_map(|one| &one.captures).enumerate() {
            if *capture == Capture::Not {
                not.insert(node.id(), at);
            }
        }
        let mut at = 0;
        for one in &mut all {
            one.captures.retain(|(capture, node)| {
                let taken = not.get(&node.id()).is_some_and(|not| *not > at) && capture.claims();
                at += 1;
                *capture != Capture::Not && !taken
            });
        }
        all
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

    /// What is said of declarations, in the order it is written, each with its match: what a
    /// parameter that is a function takes left out.
    pub(crate) fn said(&self) -> impl Iterator<Item = (&Match<'t>, Capture, Node<'t>)> {
        let mut said: Vec<_> = self.captures().filter(|(_, capture, _)| capture.says()).collect();
        said.sort_by_key(|(.., node)| node.start_byte());
        let mut end = 0;
        said.retain(|(_, capture, node)| {
            let inner = *capture == Capture::Param && node.end_byte() < end;
            end = if *capture == Capture::Param { end.max(node.end_byte()) } else { end };
            !inner
        });
        said.into_iter()
    }

    /// Each name captured as a reference, what it stands for, and its match, in the order they
    /// start: of a syntax that patterns see less and more of, the widest, and of as wide the first
    /// role `Role` declares; and no part of a wider one captured too.
    pub(crate) fn references(&self) -> impl Iterator<Item = (Role, &Match<'t>, Node<'t>)> {
        let each = |&role| {
            self.captured(Capture::Reference(role)).map(move |(one, node)| (role, one, node))
        };
        let mut all: Vec<_> = Role::VARIANTS.iter().flat_map(each).collect();
        let captured: HashSet<usize> = all.iter().map(|(.., node)| node.id()).collect();
        // What holds another comes before it: the same syntax again, or a part of it, is after.
        all.sort_by_key(|(role, one, node)| {
            let bytes = one.bytes(*node);
            (bytes.start, Reverse(bytes.end), *role)
        });
        all.dedup_by_key(|(.., node)| node.id());
        // `a::b` is inside `a::b::c`, and both are captured: the longest counts. Looking up is
        // slow, so only from inside another.
        let mut end = 0;
        all.retain(|(_, one, node)| {
            let bytes = one.bytes(*node);
            let inside = bytes.end <= end;
            end = end.max(bytes.end);
            !inside || !node.parent().is_some_and(|outer| captured.contains(&outer.id()))
        });
        all.into_iter()
    }

    /// The bytes of each node `captured` as `capture`.
    pub(crate) fn spans(&self, capture: Capture) -> Spans {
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
