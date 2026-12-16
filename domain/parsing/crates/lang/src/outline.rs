//! What a query captures in a file, put in order.

use std::{collections::HashMap, ops::Range};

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

    /// The bytes `syntax` is on, what is right after it and of it included.
    pub(crate) fn bytes(&self, syntax: Piece) -> Range<usize> {
        let rest = self.captures.iter().filter(|capture| capture.0 == Role::Rest);
        let ends = rest.map(|capture| capture.1.end_byte()).chain([syntax.end_byte()]);
        syntax.start_byte()..ends.max().unwrap_or_default()
    }

    /// The last piece of that.
    fn last(&self, syntax: Piece<'t>) -> Piece<'t> {
        let rest = self.captures.iter().filter(|capture| capture.0 == Role::Rest);
        rest.map(|capture| capture.1).chain([syntax]).max_by_key(Piece::end_byte).unwrap_or(syntax)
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
    /// What it ends with: itself, or what comes right after it and is of it.
    pub(crate) last: Piece<'t>,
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
    meaning: impl Fn(Role, Piece) -> Option<M>,
) -> Vec<Outlined<'t, M>> {
    // By where each starts and ends: one syntax may go on to several ends.
    let mut latest: HashMap<usize, HashMap<usize, Outlined<M>>> = HashMap::new();
    for one in matches {
        for &(role, syntax) in &one.captures {
            if let Some(is) = meaning(role, syntax) {
                let (name, kind) = (one.get(Role::Name), one.get(Role::Type));
                let arguments = one.get(Role::Arguments);
                let last = one.last(syntax);
                let outlined = Outlined { is, syntax, last, name, kind, arguments, parent: None };
                latest.entry(syntax.id()).or_default().insert(last.id(), outlined);
            } else if role == Role::Not {
                latest.remove(&syntax.id());
            }
        }
    }
    let mut outlined: Vec<_> = latest.into_values().flat_map(HashMap::into_values).collect();
    outlined.sort_by_key(|one| (one.syntax.start_byte(), std::cmp::Reverse(one.last.end_byte())));
    let mut around: Vec<(usize, u32)> = Vec::new();
    for (at, one) in outlined.iter_mut().enumerate() {
        around.retain(|(end, _)| *end > one.syntax.start_byte());
        one.parent = around.last().map(|(_, at)| *at);
        around.push((one.last.end_byte(), at as u32));
    }
    outlined
}

pub(crate) fn row(syntax: Piece) -> u32 {
    syntax.start_position().row as u32 + 1
}

impl Span {
    /// The lines from `syntax` to the end of `last`.
    pub(crate) fn of(syntax: Piece, last: Piece) -> Self {
        // A line comment ends at the start of the next line.
        let end = last.end_position();
        let last = if end.column == 0 { end.row } else { end.row + 1 };
        Self { first: row(syntax), last: (last as u32).max(row(syntax)), test: 0 }
    }
}
