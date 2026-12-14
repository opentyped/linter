//! What a query captures in a file, put in order.

use std::collections::HashMap;

use tree_sitter::{Node as Piece, QueryCursor, StreamingIterator as _, Tree};

use crate::{
    Span,
    language::{Dialect, Role},
};

/// One match of the query: the syntax in each role.
pub(crate) struct Match<'t> {
    pattern: usize,
    pub(crate) captures: Vec<(Role, Piece<'t>)>,
}

impl<'t> Match<'t> {
    pub(crate) fn get(&self, role: Role) -> Option<Piece<'t>> {
        self.captures.iter().find(|capture| capture.0 == role).map(|capture| capture.1)
    }
}

/// Every match, by pattern: a later one has the last word on the same syntax.
pub(crate) fn matches<'t>(dialect: &Dialect, tree: &'t Tree, source: &str) -> Vec<Match<'t>> {
    let mut all = Vec::new();
    let mut cursor = QueryCursor::new();
    let mut found = cursor.matches(&dialect.query, tree.root_node(), source.as_bytes());
    while let Some(found) = found.next() {
        let role = |index: u32| dialect.roles[index as usize];
        let captures = found.captures().iter().map(|one| (role(one.index), one.node)).collect();
        all.push(Match { pattern: found.pattern_index, captures });
    }
    all.sort_by_key(|one| one.pattern);
    all
}

/// Syntax a query gave a meaning, and the one around it.
pub(crate) struct Outlined<'t, M> {
    pub(crate) is: M,
    pub(crate) syntax: Piece<'t>,
    pub(crate) name: Option<Piece<'t>>,
    pub(crate) kind: Option<Piece<'t>>,
    pub(crate) arguments: Option<Piece<'t>>,
    /// An index into the same list.
    pub(crate) parent: Option<u32>,
}

/// Every syntax whose role has a `meaning`, in source order, each under the one around it.
/// When patterns disagree on one, the last decides.
pub(crate) fn outline<'t, M: Copy>(
    matches: &[Match<'t>],
    meaning: impl Fn(Role) -> Option<M>,
) -> Vec<Outlined<'t, M>> {
    let mut latest = HashMap::new();
    for one in matches {
        for &(role, syntax) in &one.captures {
            if let Some(is) = meaning(role) {
                let (name, kind) = (one.get(Role::Name), one.get(Role::Type));
                let arguments = one.get(Role::Arguments);
                let outlined = Outlined { is, syntax, name, kind, arguments, parent: None };
                latest.insert(syntax.id(), outlined);
            } else if role == Role::Not {
                latest.remove(&syntax.id());
            }
        }
    }
    let mut outlined: Vec<_> = latest.into_values().collect();
    outlined.sort_by_key(|one| (one.syntax.start_byte(), std::cmp::Reverse(one.syntax.end_byte())));
    let mut around: Vec<(usize, u32)> = Vec::new();
    for (at, one) in outlined.iter_mut().enumerate() {
        around.retain(|(end, _)| *end > one.syntax.start_byte());
        one.parent = around.last().map(|(_, at)| *at);
        around.push((one.syntax.end_byte(), at as u32));
    }
    outlined
}

pub(crate) fn row(syntax: Piece) -> u32 {
    syntax.start_position().row as u32 + 1
}

pub(crate) fn span(syntax: Piece) -> Span {
    // A line comment ends at the start of the next line.
    let end = syntax.end_position();
    let last = if end.column == 0 { end.row } else { end.row + 1 };
    Span { first: row(syntax), last: (last as u32).max(row(syntax)), test: 0 }
}
