//! `resolved`: every import is of a file of the project, of a package its manifest names, or
//! of one of these: what the language itself has.
//!
//! ```kdl
//! resolved "std::*" "core::*"
//! ```
//!
//! One that is a module is all that is taken from it too: `"fs"` is `import { read } from "fs"`.
//!
//! What is not is a mistake, generated code, or a package nobody declared.

use kit::{Allowed, Config, Project, Reference, Result, Target};

fn check(config: &Config, project: &Project) -> Result {
    let mut own = Allowed::from(config.words()?);
    let mut found = Vec::new();
    for path in &project.sources {
        let lost = lost(project, path);
        let lost = lost.filter(|named| !own.has(|glob| is(glob, named)));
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

/// Whether `named`, or a module it is taken from, is as `glob` has it.
fn is(glob: &str, named: &Reference) -> bool {
    let name = &named.name;
    let parts = name.parts.iter().map(|end| &name.text[..*end as usize]);
    parts.chain([name.text.as_str()]).any(|part| word::matches(glob, part))
}

/// What `path` imports that is of nothing known.
fn lost(project: &Project, path: &str) -> impl Iterator<Item = Reference> {
    let lost = |named: &Reference| named.imported && matches!(named.target, Target::Unknown);
    project.references(path).into_iter().filter(lost)
}

kit::rule!(check);
