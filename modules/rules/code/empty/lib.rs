//! `empty`: a type that holds something, or is something: it has a field, a variant, or a trait,
//! an interface or a class it is made for.
//!
//! ```kdl
//! empty "struct|enum" path="*.rs"
//! ```
//!
//! One with neither is a name for its functions, which a module is already. Where it is there for
//! the compiler, as a state another type is in, the code says so: `linter:allow empty -- <why>`.

use kit::{Config, Kind, Node, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let kinds = project.kinds(config.word()?)?;
    let path: Option<String> = config.prop("path")?;
    let (paths, mut found) = kit::inside(&project.sources, path.as_deref());
    for path in paths {
        let nodes = project.nodes(path).into_iter();
        let nodes = nodes.filter(|node| word::matches(&kinds, node.kind.word()));
        let nodes: Vec<Node> = nodes.collect();
        if nodes.is_empty() {
            continue;
        }
        project.tells(path, Kind::Field)?;
        found.extend(nodes.iter().filter(|node| is_empty(project, node)).map(|node| {
            let message = format!("`{}` holds nothing, and is made for nothing", node.name);
            kit::finding(path, node.line, message)
                .hint("make its functions a module's, or remove it")
        }));
    }
    Ok(found)
}

fn is_empty(project: &Project, node: &Node) -> bool {
    let holds = |inner: &Node| matches!(inner.kind, Kind::Field | Kind::EnumMember);
    node.implements.is_empty()
        && project.inside(node).iter().all(|inner| !holds(inner) && inner.implements.is_empty())
}

kit::rule!(check);
