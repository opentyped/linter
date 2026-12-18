//! `factory`: a function that makes one thing of its own package, out of nothing else of the
//! project, is how that thing is made: a constructor in it, not a function beside it.
//!
//! ```kdl
//! factory "struct|enum" path="**/*.rs"
//! ```
//!
//! Its argument is the kinds of types that can have constructors. `T`, one or nothing, and one or
//! an error are all one `T`. What takes something of the project turns one thing into another, and
//! which of the two it belongs to is not for a rule to say. Nor is it when a type is not written.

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
        found.extend(makers(repository, path, &kinds).map(|(function, of)| {
            let message = format!(
                "`{}` makes a `{}` out of nothing else here",
                function.symbol.name, of.name
            );
            let hint = format!("make it a constructor of `{}`, in {}", of.name, of.path);
            Finding::at(path, function.span.first, message).hint(hint)
        }));
    }
    Ok(found)
}

/// The functions of the file at `path` that make one thing of its package of `kinds`, each with that.
fn makers<'a>(
    repository: &'a Repository,
    path: &'a Path,
    kinds: &'a Kinds,
) -> impl Iterator<Item = (Declaration, Symbol)> + 'a {
    let functions = repository.code(path).declarations().into_iter();
    let functions = functions.filter(|it| it.symbol.kind == Kind::Function);
    functions.filter_map(move |function| {
        let of = made(&function).filter(|of| kinds.has(of.kind))?.clone();
        (repository.file(path).home() == repository.file(&of.path).home()).then_some((function, of))
    })
}

/// What `function` makes, when it is known to take nothing of the project.
fn made(function: &Declaration) -> Option<&Symbol> {
    let outside = function.signature.params.iter().all(|param| param.outside);
    function.signature.makes.as_ref().filter(|_| outside)
}

sdk::rule!(check);
