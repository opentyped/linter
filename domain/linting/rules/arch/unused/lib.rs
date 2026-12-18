//! `unused`: every dependency a package's manifest names is named by its code too, or written
//! in a text there, as what loads plugins has it. One that is there for another reason, to be
//! linked or turned on, is an `except`. What only tests name is needed for tests, and most
//! manifests have a place for that.
//!
//! ```kdl
//! unused
//! ```
//!
//! A package may call its library something else, and only it says so: give it that name where
//! it is needed, as in `md5 = { package = "md-5" }`.
//!
//! Where code does not call packages what manifests do, as in Python, nothing is said.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{Config, Finding, Line, Path, Place, Project, Reference, Shape, Target, Verdict};

fn check(_: &Config, place: &Place, project: &Project) -> Verdict {
    let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for path in &place.code {
        let file = project.file(path);
        let Some(package) = file.package() else { continue };
        let names = file.references().into_iter();
        let names = names.flat_map(|named| what(project, &named));
        used.entry(package.manifest).or_default().extend(names);
    }
    let mut found = Vec::new();
    for path in &place.files {
        let file = project.file(path);
        let own = file.package().filter(|own| own.called_so && own.manifest == file.path.text());
        if own.is_none() {
            continue;
        }
        let none = BTreeSet::new();
        let used = used.get(file.path.text()).unwrap_or(&none);
        let unused = file
            .references()
            .into_iter()
            .filter(|stated| what(project, stated).iter().any(|what| !used.contains(what)));
        let unused: Vec<Reference> = unused.collect();
        if unused.is_empty() {
            continue;
        }
        let texts = written(place, project, file.path.text());
        let left =
            unused.iter().filter(|one| !texts.iter().any(|text| is_of(text, &one.name.text)));
        found.extend(left.map(|stated| {
            let message =
                format!("needs `{}`, which no code here names, tests aside", stated.name.text);
            Finding::at(file.path, Line::from(stated.line), message)
                .hint("remove it, need it for tests alone, or by the name code uses")
        }));
    }
    Ok(found)
}

/// The texts in the code of the package with this `manifest`, without what is around them.
fn written(place: &Place, project: &Project, manifest: &str) -> Vec<String> {
    let own = place.code.iter().map(|path| project.file(path));
    let own = own.filter(|file| file.package().is_some_and(|it| it.manifest == manifest));
    let pieces = own
        .flat_map(|file| project.code(file.path).nodes())
        .filter(|piece| piece.shape == Shape::Literal);
    pieces.map(|it| it.text.trim_matches(['"', '\'', '`']).to_owned()).collect()
}

/// Whether `text` is `package`, or something in it: `left/preset` is of `left`.
fn is_of(text: &str, package: &str) -> bool {
    text.strip_prefix(package).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The package that is named: one from outside by its name, one of the project by its manifest. Of
/// what is in several, each may be meant.
fn what(project: &Project, reference: &Reference) -> Vec<String> {
    if let Target::External(name) = &reference.target {
        return vec![name.clone()];
    }
    let files = reference.target.files().iter();
    files
        .filter_map(|path| Some(project.file(&Path::from(path.as_str())).package()?.manifest))
        .collect()
}

sdk::rule!(check);
