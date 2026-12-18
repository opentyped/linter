//! `nesting`: how many branches, matches, loops and closures may be inside each other.
//!
//! ```kdl
//! nesting max=3
//! ```

use sdk::{Config, Finding, Node, Nodes, Place, Project, Shape, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let max: usize = config.prop("max")?;
    let mut found = Vec::new();
    for path in &place.code {
        let file = project.file(path);
        let code = project.code(file.path).nodes();
        // Told where it first goes too deep, not again for all that is inside.
        let deep = code.iter().filter(|node| nests(node) && depth(&code, node) == max + 1);
        found.extend(deep.map(|node| {
            let found = Finding::at(file.path, node.line, format!("nests deeper than {max}"));
            found.hint("return early, or give the inner part a name")
        }));
    }
    Ok(found)
}

fn nests(node: &Node) -> bool {
    matches!(node.shape, Shape::Branch | Shape::Match | Shape::Loop | Shape::Closure)
}

/// How many nodes that nest `node` is in, in its own declaration, itself included.
fn depth(code: &Nodes, node: &Node) -> usize {
    let around = std::iter::successors(Some(node), |node| code.around(node));
    around
        .take_while(|outer| outer.declaration == node.declaration)
        .filter(|outer| nests(outer))
        .count()
}

sdk::rule!(check);
