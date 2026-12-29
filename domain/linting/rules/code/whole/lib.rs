//! `whole`: keep implementations and receiver methods in the file that declares their type.
//!
//! ```kdl
//! whole path="**/*.rs"
//! ```
//!
//! A Rust trait `impl` may also live in the trait’s file. Otherwise, an implementation in a
//! subdirectory of the type’s directory is a firm finding. Neither `stopslop:allow` nor `except`
//! can waive it. Go methods belong in the receiver type’s file. A different file in the same
//! package triggers a regular finding.
//!
//! For a macro-generated type, put the `impl` beside the macro invocation and use the generated
//! name. If the name resolves only to another file, possibly through a re-export, the finding is
//! never firm. The check skips external or unresolved types and methods without a known project
//! receiver. `path` selects implementation files.
//!
//! If the file grows too large, split the type into smaller types and keep each with its methods.

use sdk::{
    Context, Declaration, Filter, Finding, Path, Verdict,
    declaration::{Kind, Kinds},
    reference::{Resolution, Target},
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let methods: Kinds = "method".parse()?;
    repository.languages().admit(&methods, area)?;
    let path: Option<String> = setting.property("path")?;
    let filter = Filter::from(path);
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        let declarations = repository.code(path).declarations();
        found.extend(declarations.iter().filter_map(|it| apart(path, it)));
    }
    Ok(found)
}

/// That `of`, an `impl` or a method with a receiver in the file at `path`, is written apart from the type it is
/// for, when it is.
fn apart(path: &Path, of: &Declaration) -> Option<Finding> {
    let (receiver, line) = (of.signature.receiver.as_ref()?, of.span.first);
    if is_in(receiver, path) || of.signature.implemented.iter().any(|it| is_in(it, path)) {
        return None;
    }
    let is_impl = of.symbol.kind == Kind::Impl;
    // What a method is written for is told by its name only where the project declares it.
    let name = match &receiver.declared {
        Some(declared) => &declared.name,
        None if is_impl => &of.symbol.name,
        None => return None,
    };
    let what = if is_impl { "an `impl`".to_owned() } else { format!("`{}`", of.symbol.name) };
    let message = format!("{what} of `{name}` is written apart from it");
    let hint = match (&receiver.declared, &receiver.target) {
        (Some(declared), _) if below(path, &declared.path) => {
            let message = format!("{what} of `{name}` is written below its directory");
            let hint =
                format!("write it in {}, beside `{name}`: nothing lets this off", declared.path);
            return Some(Finding::at(path, line, message).hint(hint).firm());
        }
        (Some(declared), _) => format!("write it in {}, beside `{name}`", declared.path),
        (None, Target::File(file)) => {
            format!(
                "write it where `{name}` is made, named as it is made there: here it leads to {file}"
            )
        }
        (None, Target::Namespace(files)) if !files.contains(path) => {
            let files: Vec<&str> = files.iter().map(Path::text).collect();
            format!("write it beside `{name}`, in one of {}", files.join(", "))
        }
        (None, _) => return None,
    };
    Some(Finding::at(path, line, message).hint(hint))
}

/// Whether `resolution` is what the file at `path` declares or makes.
fn is_in(resolution: &Resolution, path: &Path) -> bool {
    match (&resolution.declared, &resolution.target) {
        (Some(declared), _) => declared.path == *path,
        (None, Target::File(file)) => file == path,
        (None, _) => false,
    }
}

/// Whether the file at `path` is below the directory of the file at `declared`.
fn below(path: &Path, declared: &Path) -> bool {
    path.parent().inside(&declared.parent()).is_some_and(|rest| !rest.is_empty())
}

sdk::rule!(check);
