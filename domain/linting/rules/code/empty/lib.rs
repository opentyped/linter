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
    Declaration, Filter, Finding, Place, Programs, Reference, Repository, Setting, Verdict,
    declaration::{Id, Kind, Kinds},
    filter::Selection,
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let kinds: Kinds = setting.argument()?.parse()?;
    repository.languages().admit(&kinds, place)?;
    let path: Option<String> = setting.property("path")?;
    let own = setting.property::<Option<bool>>("own")?.unwrap_or_default();
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    for path in &paths {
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
        // What is written for one in a function is not known of it.
        let functions =
            all.iter().filter(|one| matches!(one.symbol.kind, Kind::Function | Kind::Method));
        let functions: Vec<Id> = functions.map(|one| one.id).collect();
        let in_function = |declaration: &&Declaration| {
            declaration.parent.is_some_and(|id| functions.contains(&id))
        };
        let empty = declarations
            .iter()
            .filter(|declaration| !in_function(declaration) && is_empty(repository, declaration));
        found.extend(empty.map(|declaration| {
            let message =
                format!("`{}` holds nothing, and is made for nothing", declaration.symbol.name);
            Finding::at(path, declaration.span.first, message)
                .hint("make its functions a module's, or remove it")
        }));
    }
    Ok(found)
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
