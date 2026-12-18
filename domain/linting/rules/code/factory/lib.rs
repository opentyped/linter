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
    Config, Declaration, Declared, Filter, Finding, Kind, Line, Path, Place, Project, Selection,
    Verdict,
};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let kinds = project.kinds(config.word()?, place)?;
    let path: Option<String> = config.prop("path")?;
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    let files = paths.iter().map(|path| project.file(path));
    for file in files {
        for function in file.declarations().iter().filter(|it| it.kind == Kind::Function) {
            let of = made(function).filter(|of| word::matches(&kinds, of.kind.word()));
            let Some(of) = of.filter(|of| project.joins(file.path, &Path::from(of.path.as_str())))
            else {
                continue;
            };
            let message =
                format!("`{}` makes a `{}` out of nothing else here", function.name, of.name);
            let hint = format!("make it a constructor of `{}`, in {}", of.name, of.path);
            found.push(Finding::at(file.path, Line::from(function.line), message).hint(hint));
        }
    }
    Ok(found)
}

/// What `function` makes, when it is known to take nothing of the project.
fn made(function: &Declaration) -> Option<&Declared> {
    function.makes.as_ref().filter(|_| function.params.iter().all(|param| param.outside))
}

sdk::rule!(check);
