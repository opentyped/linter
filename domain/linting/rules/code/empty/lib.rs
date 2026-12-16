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

use sdk::{Config, Kind, Node, Project, Reference, Result};

fn check(config: &Config, project: &Project) -> Result {
    let kinds = project.kinds(config.word()?)?;
    let path: Option<String> = config.prop("path")?;
    let own = config.prop::<Option<bool>>("own")?.unwrap_or_default();
    let (paths, mut found) = sdk::inside(&project.sources, path.as_deref());
    for path in paths {
        let nodes = sdk::code::nodes(path).into_iter();
        let nodes = nodes.filter(|node| word::matches(&kinds, node.kind.word()));
        let nodes: Vec<Node> = nodes.collect();
        if nodes.is_empty() {
            continue;
        }
        sdk::code::tells(path, Kind::Field)?;
        let named = if own { sdk::code::references(path) } else { Vec::new() };
        let borrowed =
            nodes.iter().filter(|_| own).filter_map(|node| Some((node, only(node, &named)?)));
        found.extend(borrowed.map(|(node, other)| {
            let message = format!("`{}` has nothing but a reference to `{other}`", node.name);
            let hint =
                format!("what it does is for `{other}` to do, or give it something of its own");
            sdk::finding(path, node.line, message).hint(hint)
        }));
        found.extend(nodes.iter().filter(|node| is_empty(node)).map(|node| {
            let message = format!("`{}` holds nothing, and is made for nothing", node.name);
            sdk::finding(path, node.line, message)
                .hint("make its functions a module's, or remove it")
        }));
    }
    Ok(found)
}

/// The type of the project that all `node` has is a reference to: one of those `named` in its file.
fn only(node: &Node, named: &[Reference]) -> Option<String> {
    let inside = sdk::code::inside(node);
    let mut fields = inside.iter().filter(|inner| inner.kind == Kind::Field);
    let field = fields.next().filter(|_| fields.next().is_none())?;
    let kind = field.returns.as_deref()?.strip_prefix('&')?;
    // `&'a mut Wallet<'a>` is a reference to a `Wallet`.
    let plain = kind.split('<').next().unwrap_or_default().trim();
    let name = plain.rsplit(|it: char| !it.is_alphanumeric() && it != '_').next()?;
    let is = |one: &&Reference| {
        let parts = one.name.text.rsplit(|it: char| !it.is_alphanumeric() && it != '_').next();
        one.line == field.line && one.declared.is_some() && parts == Some(name)
    };
    named.iter().any(|one| is(&one)).then(|| name.to_owned())
}

fn is_empty(node: &Node) -> bool {
    let holds = |inner: &Node| matches!(inner.kind, Kind::Field | Kind::EnumMember);
    node.implements.is_empty()
        && sdk::code::inside(node).iter().all(|inner| !holds(inner) && inner.implements.is_empty())
}

sdk::rule!(check);
