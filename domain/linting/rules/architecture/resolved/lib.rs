//! `resolved`: flag imports that cannot be traced to project files, declared dependencies or
//! built-in modules.
//!
//! ```kdl
//! resolved "fs" "path" "node:*"
//! ```
//!
//! Fix the path or declare the package under its import name. List runtime or generated modules as
//! names or globs. A module name covers its members, so `"fs"` allows `import { read } from "fs"`.
//! The check skips tests.

use sdk::{
    Context, Finding, Path, Reference, Repository, Verdict, name::Pattern, reference::Target,
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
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
