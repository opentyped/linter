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

use sdk::{Finding, Path, Place, Programs, Reference, Repository, Setting, Verdict, code::Shape};

fn check(_: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let mut used: BTreeMap<Path, BTreeSet<String>> = BTreeMap::new();
    for path in &place.sources {
        let Some(package) = repository.file(path).package else { continue };
        let names = repository.code(path).references().into_iter();
        let names = names.flat_map(|named| what(repository, &named));
        used.entry(package.manifest).or_default().extend(names);
    }
    let mut found = Vec::new();
    for path in &place.files {
        let own = repository.file(path).package;
        let own = own.filter(|own| own.says_import_names && own.manifest == *path);
        if own.is_none() {
            continue;
        }
        let none = BTreeSet::new();
        let used = used.get(path).unwrap_or(&none);
        let unused = repository
            .code(path)
            .references()
            .into_iter()
            .filter(|stated| what(repository, stated).iter().any(|what| !used.contains(what)));
        let unused: Vec<Reference> = unused.collect();
        if unused.is_empty() {
            continue;
        }
        let texts = written(place, repository, path);
        let left =
            unused.iter().filter(|one| !texts.iter().any(|text| is_of(text, one.name.text())));
        found.extend(left.map(|stated| {
            let message =
                format!("needs `{}`, which no code here names, tests aside", stated.name.text());
            Finding::at(path, stated.line, message)
                .hint("remove it, need it for tests alone, or by the name code uses")
        }));
    }
    Ok(found)
}

/// The texts in the code of the package with this `manifest`, without what is around them.
fn written(place: &Place, repository: &Repository, manifest: &Path) -> Vec<String> {
    let of =
        |path: &&Path| repository.file(path).package.is_some_and(|it| it.manifest == *manifest);
    let pieces = place.sources.iter().filter(of).flat_map(|path| repository.code(path).pieces());
    let literals = pieces.filter(|piece| piece.shape == Shape::Literal);
    literals.map(|it| it.text.trim_matches(['"', '\'', '`']).to_owned()).collect()
}

/// Whether `text` is `package`, or something in it: `left/preset` is of `left`.
fn is_of(text: &str, package: &str) -> bool {
    text.strip_prefix(package).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The package that is named: one from outside by its name, one of the project by its manifest. Of
/// what is in several, each may be meant.
fn what(repository: &Repository, reference: &Reference) -> Vec<String> {
    if let Some(name) = reference.target.package() {
        return vec![name.to_owned()];
    }
    let files = reference.target.files().iter();
    files.filter_map(|path| Some(repository.file(path).package?.manifest.to_string())).collect()
}

sdk::rule!(check);
