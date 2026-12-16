//! `nesting`: how many branches, matches, loops and closures may be inside each other.
//!
//! ```kdl
//! nesting max=3
//! ```

use kit::{Config, Project, Result, Shape, Syntax};

fn check(config: &Config, project: &Project) -> Result {
    let max: usize = config.prop("max")?;
    let mut found = Vec::new();
    for path in &project.sources {
        let code = kit::code::tree(path);
        // Told where it first goes too deep, not again for all that is inside.
        let deep = code.iter().filter(|piece| nests(piece) && depth(&code, piece) == max + 1);
        found.extend(deep.map(|piece| {
            let found = kit::finding(path, piece.line, format!("nests deeper than {max}"));
            found.hint("return early, or give the inner part a name")
        }));
    }
    Ok(found)
}

fn nests(piece: &Syntax) -> bool {
    matches!(piece.shape, Shape::Branch | Shape::Match | Shape::Loop | Shape::Closure)
}

/// How many pieces that nest `piece` is in, in its own declaration, itself included.
fn depth(code: &[Syntax], piece: &Syntax) -> usize {
    let outer = |piece: &&Syntax| piece.parent.map(|parent| &code[parent as usize]);
    let around = std::iter::successors(Some(piece), outer);
    around.take_while(|outer| outer.node == piece.node).filter(|outer| nests(outer)).count()
}

kit::rule!(check);
