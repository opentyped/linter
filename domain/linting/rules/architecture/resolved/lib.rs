//! `resolved`: every import is of a file of the project, of a package its manifest names, of what the
//! language has itself as its definition says, or of one of these: what runs it has too.
//!
//! ```kdl
//! resolved "fs" "path" "node:*"
//! ```
//!
//! One that is a module is all that is taken from it too: `"fs"` is `import { read } from "fs"`.
//!
//! What is not is a mistake, generated code, or a package nobody declared.

use sdk::{
    Area, Finding, Path, Programs, Reference, Repository, Setting, Verdict, name::Pattern,
    reference::Target,
};

fn check(setting: &Setting, area: &Area, repository: &Repository, _: &Programs) -> Verdict {
    let own = Pattern::from(setting.texts()?);
    let mut found = Vec::new();
    for path in &area.sources {
        let lost = lost(repository, path).filter(|named| !is(&own, named));
        found.extend(lost.map(|named| {
            let name = named.name.text();
            let message = format!("imports `{name}`, which is neither here nor declared");
            let hint = "declare its package by that name, or fix the path";
            Finding::at(path, named.line, message).hint(hint)
        }));
    }
    Ok(found)
}

/// Whether `named`, or a module it is taken from, is one of `own`.
fn is(own: &Pattern, named: &Reference) -> bool {
    let name = &named.name;
    name.prefixes().chain([name.text()]).any(|part| own.find(part).is_some())
}

/// What `file` imports that is of nothing known.
fn lost(repository: &Repository, path: &Path) -> impl Iterator<Item = Reference> {
    let lost = |named: &Reference| named.imported && matches!(named.target, Target::Unknown);
    repository.code(path).references().into_iter().filter(lost)
}

sdk::rule!(check);
