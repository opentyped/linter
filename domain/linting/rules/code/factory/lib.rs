//! `factory`: flag standalone functions that could be constructors of the type they return.
//!
//! ```kdl
//! factory "struct|enum" path="**/*.rs"
//! ```
//!
//! List the kinds of types to check. Use `path` to select files containing the functions. The
//! function and type must share a package and innermost layer instance when present.
//!
//! The check treats `T`, `Option<T>` and `Result<T, E>` as returning one `T`. It skips tests and
//! functions that return collections, take any project type as input or lack enough type
//! information. Move the function onto the returned type as a constructor.

use sdk::{
    Context, Declaration, Filter, Finding, Path, Repository, Symbol, Verdict,
    declaration::{Kind, Kinds},
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let kinds = ctx.kinds()?;
    let path: Option<String> = setting.property("path")?;
    let filter = Filter::from(path);
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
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
