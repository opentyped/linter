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

use sdk::{Allowed, Config, File, Finding, Line, Place, Project, Reference, Target, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let own = Allowed::from(config.words()?);
    let mut found = Vec::new();
    for path in &place.code {
        let file = project.file(path);
        let lost = lost(file);
        let lost = lost.filter(|named| !own.has(|glob| is(glob, named)));
        found.extend(lost.map(|named| {
            let name = &named.name.text;
            let message = format!("imports `{name}`, which is neither here nor declared");
            let hint = "declare its package by that name, or fix the path";
            Finding::at(file.path, Line::from(named.line), message).hint(hint)
        }));
    }
    Ok(found)
}

/// Whether `named`, or a module it is taken from, is as `glob` has it.
fn is(glob: &str, named: &Reference) -> bool {
    let name = &named.name;
    let parts = name.parts.iter().map(|end| &name.text[..*end as usize]);
    parts.chain([name.text.as_str()]).any(|part| word::matches(glob, part))
}

/// What `file` imports that is of nothing known.
fn lost(file: File) -> impl Iterator<Item = Reference> {
    let lost = |named: &Reference| named.imported && matches!(named.target, Target::Unknown);
    file.references().into_iter().filter(lost)
}

sdk::rule!(check);
