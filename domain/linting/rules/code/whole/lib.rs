//! `whole`: a type is written whole in the file that declares it: who reads the type reads all it can do there.
//! An `impl` stands in the file that declares the type it is for, or, of a trait, in the file that declares the
//! trait; a method written outside its type, as Go's with a receiver, stands in the file that declares the type of
//! its receiver. One anywhere else is written apart from its type; one in a file below the directory of its type's
//! declaration, nothing lets off: neither a `linter:allow` comment, nor an `except`, nor what was accepted.
//!
//! ```kdl
//! whole path="**/*.rs"
//! ```
//!
//! A type a macro makes is declared nowhere: its `impl` stands in the file the macro is called in, and names the
//! type as it is made there. Where its name leads to another file, which passes it on or makes it, the `impl` is
//! told apart, and never below: which file makes it, this cannot follow. Of a type whose name leads outside the
//! project, or nowhere known, as a type parameter's does, nothing is said; nor of a method whose receiver's type the
//! project does not declare. In Go a directory is a package, whose files are one module, and a method is written in
//! its type's package: it is never below. A file that grows long by it is no fault: a type too large is several,
//! each in a file of its own.

use sdk::{
    Area, Declaration, Filter, Finding, Path, Programs, Repository, Setting, Verdict,
    declaration::{Kind, Kinds},
    reference::{Resolution, Target},
};

fn check(setting: &Setting, area: &Area, repository: &Repository, _: &Programs) -> Verdict {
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
