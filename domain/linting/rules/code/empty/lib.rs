//! `empty`: flag fieldless structs and other empty types of the selected kinds.
//!
//! ```kdl
//! empty "struct|enum" path="**/*.rs"
//! ```
//!
//! Every selected struct needs a field, including tuple structs, local structs and structs that
//! implement traits. Other selected types can also define a variant, extend a base class or
//! implement an interface or trait. The check skips those other types directly inside functions or
//! methods.
//!
//! Use `path` to select files where the language identifies all fields. `own=#true` also flags
//! types whose only field borrows another project type. Move stateless functions into the module or
//! onto the borrowed type.

use sdk::{
    Context, Declaration, Filter, Finding, Reference, Repository, Verdict,
    declaration::{Id, Kind},
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let kinds = ctx.kinds()?;
    let path: Option<String> = setting.property("path")?;
    let own = setting.property::<Option<bool>>("own")?.unwrap_or_default();
    let filter = Filter::from(path);
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        let all = repository.code(path).declarations();
        let declarations =
            all.iter().filter(|declaration| kinds.has(declaration.symbol.kind)).cloned();
        let declarations: Vec<Declaration> = declarations.collect();
        if declarations.is_empty() {
            continue;
        }
        repository.code(path).says_each(Kind::Field)?;
        let named = if own { repository.code(path).references() } else { Vec::new() };
        let borrowed = declarations
            .iter()
            .filter(|_| own)
            .filter_map(|declaration| Some((declaration, only(repository, declaration, &named)?)));
        found.extend(borrowed.map(|(declaration, other)| {
            let message =
                format!("`{}` has nothing but a reference to `{other}`", declaration.symbol.name);
            let hint =
                format!("what it does is for `{other}` to do, or give it something of its own");
            Finding::at(path, declaration.span.first, message).hint(hint)
        }));
        let structs = declarations.iter().filter(|d| d.symbol.kind == Kind::Struct);
        found.extend(structs.filter_map(|d| empty_struct(repository, d)));
        // A local type's implementations may be unavailable. Its fields are known.
        let functions =
            all.iter().filter(|one| matches!(one.symbol.kind, Kind::Function | Kind::Method));
        let functions: Vec<Id> = functions.map(|one| one.id).collect();
        let in_function = |declaration: &&Declaration| {
            declaration.parent.is_some_and(|id| functions.contains(&id))
        };
        let empty = declarations.iter().filter(|d| {
            d.symbol.kind != Kind::Struct && !in_function(d) && is_empty(repository, d)
        });
        found.extend(empty.map(|declaration| {
            let message =
                format!("`{}` holds nothing, and is made for nothing", declaration.symbol.name);
            Finding::at(path, declaration.span.first, message)
                .hint("make its functions a module's, or remove it")
        }));
    }
    Ok(found)
}

fn empty_struct(repository: &Repository, declaration: &Declaration) -> Option<Finding> {
    if repository.members(declaration).iter().any(|d| d.symbol.kind == Kind::Field) {
        return None;
    }
    let message = format!("`{}` has no fields", declaration.symbol.name);
    Some(
        Finding::at(&declaration.symbol.path, declaration.span.first, message)
            .hint("move stateless functions to the module or remove the struct"),
    )
}

/// The type of the project that all `declaration` has is a reference to: one of those `named` in its file.
fn only(repository: &Repository, declaration: &Declaration, named: &[Reference]) -> Option<String> {
    let inside = repository.members(declaration);
    let mut fields = inside.iter().filter(|inner| inner.symbol.kind == Kind::Field);
    let field = fields.next().filter(|_| fields.next().is_none())?;
    let kind = field.signature.returns.as_deref()?.strip_prefix('&')?;
    // `&'a mut Wallet<'a>` is a reference to a `Wallet`.
    let plain = kind.split('<').next().unwrap_or_default().trim();
    let name = plain.rsplit(|it: char| !it.is_alphanumeric() && it != '_').next()?;
    let is = |one: &&Reference| {
        let parts = one.name.text().rsplit(|it: char| !it.is_alphanumeric() && it != '_').next();
        one.line == field.span.first && one.declared.is_some() && parts == Some(name)
    };
    named.iter().any(|one| is(&one)).then(|| name.to_owned())
}

fn is_empty(repository: &Repository, declaration: &Declaration) -> bool {
    let holds = |inner: &Declaration| matches!(inner.symbol.kind, Kind::Field | Kind::EnumMember);
    declaration.signature.implements.is_empty()
        && repository
            .members(declaration)
            .iter()
            .all(|inner| !holds(inner) && inner.signature.implements.is_empty())
}

sdk::rule!(check);
