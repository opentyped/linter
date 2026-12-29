//! `free`: flag standalone functions that take a single value or reference of a local type.
//!
//! ```kdl
//! free "struct|enum" path="**/*.rs"
//! ```
//!
//! List the kinds of types to check. Use `path` to select files containing the functions. The
//! function and parameter type must share a package and innermost layer instance when present. The
//! check skips tests, collections, optional or defaulted parameters and functions with additional
//! parameters. Make the function a method on the parameter’s type.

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
