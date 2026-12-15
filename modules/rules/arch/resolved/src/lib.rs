//! `resolved`: every import is of a file of the project, of a package its manifest names, or
//! of one of these: what the language itself has.
//!
//! ```kdl
//! resolved "std::*" "core::*"
//! ```
//!
//! What is not is a mistake, generated code, or a package nobody declared.

use kit::{Allowed, Config, Project, Reference, Result, Target};

fn check(config: &Config, project: &Project) -> Result {
    let mut own = Allowed::from(config.words()?);
    let mut found = Vec::new();
    for path in &project.sources {
        let lost = lost(project, path);
        let lost = lost.filter(|named| !own.has(|glob| word::matches(glob, &named.name.text)));
        found.extend(lost.map(|named| {
            let name = &named.name.text;
            let message = format!("imports `{name}`, which is neither here nor declared");
            let hint = "declare its package by that name, or fix the path";
            kit::finding(path, named.line, message).hint(hint)
        }));
    }
    found.extend(own.idle());
    Ok(found)
}

/// What `path` imports that is of nothing known.
fn lost(project: &Project, path: &str) -> impl Iterator<Item = Reference> {
    let lost = |named: &Reference| named.imported && matches!(named.target, Target::Unknown);
    project.references(path).into_iter().filter(lost)
}

kit::rule!(check);
