//! `unused`: every dependency a package's manifest names is named by its code too. One that
//! is there for another reason, to be linked or turned on, is an `except`.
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

use kit::{Config, Project, Reference, Result, Target};

fn check(_: &Config, project: &Project) -> Result {
    let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for path in &project.sources {
        let Some(package) = project.packages.of(path) else { continue };
        let names = kit::code::references(path).into_iter();
        let names = names.flat_map(|named| what(project, &named));
        used.entry(package.manifest).or_default().extend(names);
    }
    let mut found = Vec::new();
    for path in &project.files {
        let own = project.packages.of(path).filter(|own| own.called_so && own.manifest == *path);
        if own.is_none() {
            continue;
        }
        let none = BTreeSet::new();
        let used = used.get(path).unwrap_or(&none);
        let unused = kit::code::references(path)
            .into_iter()
            .filter(|stated| what(project, stated).iter().any(|what| !used.contains(what)));
        found.extend(unused.map(|stated| {
            let message = format!("needs `{}`, which no code here names", stated.name.text);
            kit::finding(path, stated.line, message)
                .hint("remove it, or need it by the name code uses")
        }));
    }
    Ok(found)
}

/// The package that is named: one from outside by its name, one of the project by its manifest. Of
/// what is in several, each may be meant.
fn what(project: &Project, reference: &Reference) -> Vec<String> {
    if let Target::External(name) = &reference.target {
        return vec![name.clone()];
    }
    let files = reference.target.files().iter();
    files.filter_map(|path| Some(project.packages.of(path)?.manifest)).collect()
}

kit::rule!(check);
