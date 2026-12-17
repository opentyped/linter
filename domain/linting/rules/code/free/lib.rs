//! `free`: a function that takes one thing of its own package, and nothing else, is that
//! thing's: a method of it, not a function beside it.
//!
//! ```kdl
//! free "struct|enum" path="**/*.rs"
//! ```
//!
//! Its argument is the kinds of types that can have methods. One that takes several things, a
//! list of them, or a type from elsewhere, belongs to none of them.

use sdk::{Config, Declaration, Declared, Kind, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let kinds = project.kinds(config.word()?)?;
    let path: Option<String> = config.prop("path")?;
    let (files, mut found) = project.matching(project.code(), path.as_deref());
    for file in files {
        for function in file.declarations().iter().filter(|it| it.kind == Kind::Function) {
            let of = taken(function).filter(|of| word::matches(&kinds, of.kind.word()));
            let Some(of) = of.filter(|of| project.joins(file.path, &of.path)) else { continue };
            let message = format!("`{}` takes a `{}` and nothing else", function.name, of.name);
            let hint = format!("make it a method of `{}`, in {}", of.name, of.path);
            found.push(file.finding(function.line, message).hint(hint));
        }
    }
    Ok(found)
}

/// What `function` takes, when that is all.
fn taken(function: &Declaration) -> Option<&Declared> {
    let [param] = function.params.as_slice() else { return None };
    param.of.as_ref()
}

sdk::rule!(check);
