//! `free`: a function that takes one thing of its own package, and nothing else, is that
//! thing's: a method of it, not a function beside it.
//!
//! ```kdl
//! free "struct|enum" path="**/*.rs"
//! ```
//!
//! Its argument is the kinds of types that can have methods. One that takes several things, a
//! list of them, or a type from elsewhere, belongs to none of them.

use sdk::{
    Declaration, Filter, Finding, Path, Place, Programs, Repository, Setting, Verdict,
    declaration::{Kind, Kinds, Symbol},
    filter::Selection,
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let kinds: Kinds = setting.argument()?.parse()?;
    repository.languages().admit(&kinds, place)?;
    let path: Option<String> = setting.property("path")?;
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    for path in &paths {
        found.extend(takers(repository, path, &kinds).map(|(function, of)| {
            let message =
                format!("`{}` takes a `{}` and nothing else", function.symbol.name, of.name);
            let hint = format!("make it a method of `{}`, in {}", of.name, of.path);
            Finding::at(path, function.span.first, message).hint(hint)
        }));
    }
    Ok(found)
}

/// The functions of the file at `path` that take one thing of its package of `kinds`, each with that.
fn takers<'a>(
    repository: &'a Repository,
    path: &'a Path,
    kinds: &'a Kinds,
) -> impl Iterator<Item = (Declaration, Symbol)> + 'a {
    let functions = repository.code(path).declarations().into_iter();
    let functions = functions.filter(|it| it.symbol.kind == Kind::Function);
    functions.filter_map(move |function| {
        let of = taken(&function).filter(|of| kinds.has(of.kind))?.clone();
        (repository.file(path).home() == repository.file(&of.path).home()).then_some((function, of))
    })
}

/// What `function` takes, when that is all.
fn taken(function: &Declaration) -> Option<&Symbol> {
    let [param] = function.signature.params.as_slice() else { return None };
    param.of.as_ref()
}

sdk::rule!(check);
