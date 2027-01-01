//! The comments of a file, and what each is about.

use std::{
    cell::LazyCell,
    collections::{HashMap, HashSet},
};

use position::Lines;
use tree_sitter::{Node, TreeCursor};

use super::{Declarations, Matches, siblings};
use crate::{
    Definition,
    definition::Capture,
    text::{Text, lines, point},
    unit::{Comment, piece::Shape},
};

/// Keep comments in query order. A comment that starts a line can cover the following
/// statement or declaration. A comment after code covers only its starting line.
pub(crate) fn comments(
    definition: &Definition,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Comment> {
    let closing = definition.query.closing.as_deref().unwrap_or_default();
    let mut targets = CommentTargets {
        attributes: matches.captured(Capture::Attribute).map(|(_, node)| node.id()).collect(),
        declarations,
        following: HashMap::new(),
    };
    let comments: Vec<_> = matches.captured(Capture::Shape(Shape::Comment)).collect();
    let mut result = Vec::with_capacity(comments.len());
    // All comments in an `@of` chain share its final target. Each keeps its own start line.
    for run in comments.chunk_by(|(found, _), (_, next)| found.get(Capture::Of) == Some(*next)) {
        let target = LazyCell::new(|| {
            let &(found, last) = run.last()?;
            found.get(Capture::Of).or_else(|| targets.fallback(last))
        });
        for &(_, node) in run {
            let line = point(node).line;
            let written = text.text(node).trim();
            let about = if text.starts_line(node)
                && let Some(last) = *target
            {
                lines(node, last)
            } else {
                Lines::one(line)
            };
            result.push(Comment {
                line,
                text: written.strip_suffix(closing).unwrap_or(written).to_owned(),
                about,
            });
        }
    }
    result
}

/// One syntax tree's default targets for comments without an explicit `@of`.
struct CommentTargets<'tree, 'decl> {
    attributes: HashSet<usize>,
    declarations: &'decl Declarations,
    /// Next named sibling excluding extras. A stored `None` ends the search.
    following: HashMap<usize, Option<Node<'tree>>>,
}

impl<'t> CommentTargets<'t, '_> {
    /// Find a statement in the same block, skipping attributes of the following declaration.
    fn fallback(&mut self, comment: Node<'t>) -> Option<Node<'t>> {
        let known = self.following.get(&comment.id()).copied();
        let mut next = known.unwrap_or_else(|| comment.next_named_sibling())?;
        while next.is_extra() || self.skip_attribute(next, comment) {
            next = self.after_skipped(next)?;
        }
        Some(next)
    }

    /// A statement wrapping one attribute can be skipped. A statement containing
    /// an annotated declaration can itself be the target.
    fn skip_attribute(&self, node: Node, comment: Node) -> bool {
        let wraps_attribute = node.named_child_count() == 1
            && node.named_child(0).is_some_and(|child| self.attributes.contains(&child.id()));
        (self.attributes.contains(&node.id()) || wraps_attribute)
            && self.declarations.around(node) == self.declarations.around(comment)
    }

    /// Only nodes skipped by another search need a saved answer.
    fn after_skipped(&mut self, node: Node<'t>) -> Option<Node<'t>> {
        if let Some(&known) = self.following.get(&node.id()) {
            return known;
        }
        let mut skipped = Vec::new();
        let next = self.skip_extras(node.next_named_sibling(), &mut skipped);
        self.following.insert(node.id(), next);
        self.following.extend(skipped.into_iter().map(|id| (id, next)));
        next
    }

    /// Keep the first non-extra for each skipped node. Whether an attribute is
    /// eligible still depends on the original comment.
    fn skip_extras(
        &self,
        mut next: Option<Node<'t>>,
        skipped: &mut Vec<usize>,
    ) -> Option<Node<'t>> {
        while let Some(extra) = next.filter(Node::is_extra) {
            if let Some(&known) = self.following.get(&extra.id()) {
                return known;
            }
            skipped.push(extra.id());
            next = Self::after_extra_block(extra, skipped);
        }
        next
    }

    /// Walk adjacent named extras, then ask the grammar what follows the block.
    fn after_extra_block(first: Node<'t>, skipped: &mut Vec<usize>) -> Option<Node<'t>> {
        let Some(mut cursor) = Self::cursor_at(first) else {
            return siblings(first).next();
        };
        let mut last = first;
        while cursor.goto_next_sibling() {
            let node = cursor.node();
            if !node.is_named() || !node.is_extra() || node.byte_range().is_empty() {
                break;
            }
            last = node;
            skipped.push(node.id());
        }
        last.next_named_sibling()
    }

    /// During error recovery a cursor can see different children at the same byte.
    fn cursor_at(node: Node<'t>) -> Option<TreeCursor<'t>> {
        if node.byte_range().is_empty() {
            return None;
        }
        let mut cursor = node.parent()?.walk();
        cursor.goto_first_child_for_byte(node.start_byte())?;
        (cursor.node() == node).then_some(cursor)
    }
}
