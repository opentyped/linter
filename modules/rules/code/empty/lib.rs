//! `empty`: a type that holds something, or is something: it has a field, a variant, or a trait,
//! an interface or a class it is made for.
//!
//! ```kdl
//! empty "struct|enum" path="*.rs"
//! ```
//!
//! One with neither is a name for its functions, which a module is already. Where it is there for
//! the compiler, as a state another type is in, the code says so: `linter:allow empty -- <why>`.
//!
//! `own=#true` asks for something of its own: one that has nothing but a reference to another type
//! of the project is functions about that one, and they are its.

use kit::{Config, Kind, Node, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let kinds = project.kinds(config.word()?)?;
    let path: Option<String> = config.prop("path")?;
    let own = config.prop::<Option<bool>>("own")?.unwrap_or_default();
    let (paths, mut found) = kit::inside(&project.sources, path.as_deref());
    for path in paths {
        let nodes = kit::code::nodes(path).into_iter();
        let nodes = nodes.filter(|node| word::matches(&kinds, node.kind.word()));
        let nodes: Vec<Node> = nodes.collect();
        if nodes.is_empty() {
            continue;
        }
        kit::code::tells(path, Kind::Field)?;
        let borrowed = nodes.iter().filter(|_| own).filter_map(|node| Some((node, only(node)?)));
        found.extend(borrowed.map(|(node, other)| {
            let message = format!("`{}` has nothing but a reference to `{other}`", node.name);
            let hint =
                format!("what it does is for `{other}` to do, or give it something of its own");
            kit::finding(path, node.line, message).hint(hint)
        }));
        found.extend(nodes.iter().filter(|node| is_empty(node)).map(|node| {
            let message = format!("`{}` holds nothing, and is made for nothing", node.name);
            kit::finding(path, node.line, message)
                .hint("make its functions a module's, or remove it")
        }));
    }
    Ok(found)
}

/// The type of the project that all `node` has is a reference to.
fn only(node: &Node) -> Option<String> {
    let inside = kit::code::inside(node);
    let mut fields = inside.iter().filter(|inner| inner.kind == Kind::Field);
    let field = fields.next().filter(|_| fields.next().is_none())?;
    let is_borrowed = field.returns.as_ref().is_some_and(|kind| kind.starts_with('&'));
    field.makes.as_ref().filter(|_| is_borrowed).map(|other| other.name.clone())
}

fn is_empty(node: &Node) -> bool {
    let holds = |inner: &Node| matches!(inner.kind, Kind::Field | Kind::EnumMember);
    node.implements.is_empty()
        && kit::code::inside(node).iter().all(|inner| !holds(inner) && inner.implements.is_empty())
}

kit::rule!(check);
