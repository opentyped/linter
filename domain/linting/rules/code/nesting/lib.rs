//! `nesting`: limit how deeply branches, matches, loops and closures can nest within a declaration.
//!
//! ```kdl
//! nesting max=3
//! ```
//!
//! The outermost construct counts as level 1. The check reports each point where the depth first
//! exceeds `max` and skips tests. Return early or extract the inner logic into a function.

use sdk::{
    Context, Finding, Verdict,
    code::{Piece, Pieces, Shape},
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let max: usize = setting.property("max")?;
    let mut found = Vec::new();
    for path in &area.sources {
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
