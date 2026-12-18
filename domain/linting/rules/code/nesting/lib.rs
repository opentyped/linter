//! `nesting`: how many branches, matches, loops and closures may be inside each other.
//!
//! ```kdl
//! nesting max=3
//! ```

use sdk::{
    Finding, Place, Programs, Repository, Setting, Verdict,
    code::{Piece, Pieces, Shape},
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let max: usize = setting.property("max")?;
    let mut found = Vec::new();
    for path in &place.sources {
        let pieces = repository.code(path).pieces();
        // Told where it first goes too deep, not again for all that is inside.
        let deep = pieces.iter().filter(|piece| nests(piece) && depth(&pieces, piece) == max + 1);
        found.extend(deep.map(|piece| {
            let found = Finding::at(path, piece.line, format!("nests deeper than {max}"));
            found.hint("return early, or give the inner part a name")
        }));
    }
    Ok(found)
}

fn nests(piece: &Piece) -> bool {
    matches!(piece.shape, Shape::Branch | Shape::Match | Shape::Loop | Shape::Closure)
}

/// How many pieces that nest `piece` is in, in its own declaration, itself included.
fn depth(pieces: &Pieces, piece: &Piece) -> usize {
    let outer = std::iter::successors(Some(piece), |piece| pieces.parent(piece));
    outer
        .take_while(|outer| outer.declaration == piece.declaration)
        .filter(|outer| nests(outer))
        .count()
}

sdk::rule!(check);
