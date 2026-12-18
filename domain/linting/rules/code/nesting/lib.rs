//! `nesting`: how many branches, matches, loops and closures may be inside each other.
//!
//! ```kdl
//! nesting max=3
//! ```

use sdk::{Config, Finding, Line, Piece, Place, Project, Shape, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let max: usize = config.prop("max")?;
    let mut found = Vec::new();
    for path in &place.code {
        let file = project.file(path);
        let code = file.pieces();
        // Told where it first goes too deep, not again for all that is inside.
        let deep = code.iter().filter(|piece| nests(piece) && depth(&code, piece) == max + 1);
        found.extend(deep.map(|piece| {
            let found =
                Finding::at(file.path, Line::from(piece.line), format!("nests deeper than {max}"));
            found.hint("return early, or give the inner part a name")
        }));
    }
    Ok(found)
}

fn nests(piece: &Piece) -> bool {
    matches!(piece.shape, Shape::Branch | Shape::Match | Shape::Loop | Shape::Closure)
}

/// How many pieces that nest `piece` is in, in its own declaration, itself included.
fn depth(code: &[Piece], piece: &Piece) -> usize {
    let outer = |piece: &&Piece| piece.parent.map(|parent| &code[parent as usize]);
    let around = std::iter::successors(Some(piece), outer);
    around.take_while(|outer| outer.node == piece.node).filter(|outer| nests(outer)).count()
}

sdk::rule!(check);
