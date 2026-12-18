//! `empty`: a type that holds something, or is something: it has a field, a variant, or a trait,
//! an interface or a class it is made for.
//!
//! ```kdl
//! empty "struct|enum" path="**/*.rs"
//! ```
//!
//! One with neither is a name for its functions, which a module is already. Where it is there for
//! the compiler, as a state another type is in, the code says so: `linter:allow empty -- <why>`.
//!
//! `own=#true` asks for something of its own: one that has nothing but a reference to another type
//! of the project is functions about that one, and they are its.

use sdk::{
    Config, Declaration, Filter, Finding, Kind, Line, Place, Project, Reference, Selection, Verdict,
};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let kinds = project.kinds(config.word()?, place)?;
    let path: Option<String> = config.prop("path")?;
    let own = config.prop::<Option<bool>>("own")?.unwrap_or_default();
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    let paths = paths.iter().map(|path| project.file(path));
    for file in paths {
        let all = file.declarations();
        let nodes = all.iter().filter(|node| word::matches(&kinds, node.kind.word())).cloned();
        let nodes: Vec<Declaration> = nodes.collect();
        if nodes.is_empty() {
            continue;
        }
        file.tells(Kind::Field)?;
        let named = if own { file.references() } else { Vec::new() };
        let borrowed =
            nodes.iter().filter(|_| own).filter_map(|node| Some((node, only(node, &named)?)));
        found.extend(borrowed.map(|(node, other)| {
            let message = format!("`{}` has nothing but a reference to `{other}`", node.name);
            let hint =
                format!("what it does is for `{other}` to do, or give it something of its own");
            Finding::at(file.path, Line::from(node.line), message).hint(hint)
        }));
        // What is written for one in a function is not known of it.
        let functions = all.iter().filter(|one| matches!(one.kind, Kind::Function | Kind::Method));
        let functions: Vec<u32> = functions.map(|one| one.id).collect();
        let in_function =
            |node: &&Declaration| node.parent.is_some_and(|id| functions.contains(&id));
        let empty = nodes.iter().filter(|node| !in_function(node) && is_empty(node));
        found.extend(empty.map(|node| {
            let message = format!("`{}` holds nothing, and is made for nothing", node.name);
            Finding::at(file.path, Line::from(node.line), message)
                .hint("make its functions a module's, or remove it")
        }));
    }
    Ok(found)
}

/// The type of the project that all `node` has is a reference to: one of those `named` in its file.
fn only(node: &Declaration, named: &[Reference]) -> Option<String> {
    let inside = node.members();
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

fn is_empty(node: &Declaration) -> bool {
    let holds = |inner: &Declaration| matches!(inner.kind, Kind::Field | Kind::EnumMember);
    node.implements.is_empty()
        && node.members().iter().all(|inner| !holds(inner) && inner.implements.is_empty())
}

sdk::rule!(check);
