//! `nesting`: how many branches, matches, loops and closures may be inside each other.
//!
//! ```kdl
//! nesting max=3
//! ```

use sdk::{
    Config, Finding, Place, Programs, Repository, Verdict,
    code::{Node, Nodes, Shape},
};

fn check(config: &Config, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let max: usize = config.prop("max")?;
    let mut found = Vec::new();
    for path in &place.code {
        let nodes = repository.code(path).nodes();
        // Told where it first goes too deep, not again for all that is inside.
        let deep = nodes.iter().filter(|node| nests(node) && depth(&nodes, node) == max + 1);
        found.extend(deep.map(|node| {
            let found = Finding::at(path, node.line, format!("nests deeper than {max}"));
            found.hint("return early, or give the inner part a name")
        }));
    }
    Ok(found)
}

fn nests(node: &Node) -> bool {
    matches!(node.shape, Shape::Branch | Shape::Match | Shape::Loop | Shape::Closure)
}

/// How many nodes that nest `node` is in, in its own declaration, itself included.
fn depth(nodes: &Nodes, node: &Node) -> usize {
    let outer = std::iter::successors(Some(node), |node| nodes.parent(node));
    outer
        .take_while(|outer| outer.declaration == node.declaration)
        .filter(|outer| nests(outer))
        .count()
}

sdk::rule!(check);
