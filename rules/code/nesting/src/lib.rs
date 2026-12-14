//! `nesting`: how many branches, matches, loops and closures may be inside each other.
//!
//! ```kdl
//! nesting max=3
//! ```

use kit::{Config, Finding, Project, Result, Rule, Shape, Syntax};
use serde::Deserialize;

struct Nesting;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    max: usize,
}

impl Rule for Nesting {
    fn check(config: &Config, project: &Project) -> Result {
        let Props { max } = config.props()?;
        let mut found = Vec::new();
        for path in &project.sources {
            let code = project.code(path);
            // Told where it first goes too deep, not again for all that is inside.
            let deep = code.iter().filter(|piece| nests(piece) && depth(&code, piece) == max + 1);
            found.extend(deep.map(|piece| Finding {
                hint: Some("return early, or give the inner part a name".to_owned()),
                ..kit::finding(path, piece.line, format!("nests deeper than {max}"))
            }));
        }
        Ok(found)
    }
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

kit::rule!(Nesting);
