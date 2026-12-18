//! The comments of a file that let findings off.

use tree_sitter::Node as Piece;

use crate::{
    Lines, Shape, Suppression,
    language::Role,
    outline::{Match, row},
    reader::Reader,
};

/// What the file's comments let off. A comment beside code is about its line, one on a line
/// of its own about the declaration or statement after it.
pub(crate) fn suppressions(reader: &Reader, matches: &[Match]) -> Vec<Suppression> {
    let closing = reader.source.language.definition.query.closing.as_deref().unwrap_or_default();
    let comments = matches.iter().filter_map(|one| one.get(Role::Shapes(Shape::Comment)));
    let read = |comment: Piece| {
        let lines = || about(reader, comment, matches).unwrap_or_else(|| Lines::one(row(comment)));
        Suppression::read(reader.source.text(comment), closing, row(comment), lines)
    };
    comments.filter_map(read).collect()
}

/// The lines of what `comment` stands before, when it is on a line of its own.
fn about(reader: &Reader, comment: Piece, matches: &[Match]) -> Option<Lines> {
    let before = &reader.source.all[..comment.start_byte()];
    let beside = before.rsplit('\n').next().is_some_and(|line| !line.trim().is_empty());
    if beside {
        return None;
    }
    let attributes = matches.iter().filter_map(|one| one.get(Role::Attribute));
    let attributes: Vec<_> = attributes.map(|attribute| attribute.byte_range()).collect();
    let is_attribute = |piece: &Piece| {
        let bytes = piece.byte_range();
        let within = |it: &std::ops::Range<usize>| bytes.start <= it.start && it.end <= bytes.end;
        // What is declared has its attributes inside it in some languages.
        attributes.iter().any(within) && reader.around(*piece) == reader.around(comment)
    };
    let mut next = std::iter::successors(comment.next_named_sibling(), Piece::next_named_sibling);
    let next = next.find(|next| !next.is_extra() && !is_attribute(next))?;
    Some(Lines { first: row(comment), last: next.end_position().row as u32 + 1 })
}
