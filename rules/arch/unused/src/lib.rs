//! `unused`: every dependency a package's manifest names is named by its code too. One that
//! is there for another reason, to be linked or turned on, is an `except`.
//!
//! Where code does not call packages what manifests do, as in Python, nothing is said.

use std::collections::{BTreeMap, BTreeSet};

use kit::{Config, Finding, Project, Reference, Result, Rule, Target};

struct Unused;

impl Rule for Unused {
    fn check(_: &Config, project: &Project) -> Result {
        let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for path in &project.sources {
            let Some(package) = project.package(path) else { continue };
            let names = project.references(path).into_iter();
            let names = names.filter_map(|named| what(project, &named));
            used.entry(package.manifest).or_default().extend(names);
        }
        let mut found = Vec::new();
        for path in &project.files {
            let own = project.package(path).filter(|own| own.called_so && own.manifest == *path);
            if own.is_none() {
                continue;
            }
            let none = BTreeSet::new();
            let used = used.get(path).unwrap_or(&none);
            let unused = project
                .references(path)
                .into_iter()
                .filter(|stated| what(project, stated).is_some_and(|what| !used.contains(&what)));
            found.extend(unused.map(|stated| {
                let message = format!("names `{}`, which no code here does", stated.text);
                let hint = Some("remove it".to_owned());
                Finding { hint, ..kit::finding(path, stated.line, message) }
            }));
        }
        Ok(found)
    }
}

/// The package that is named: one from outside by its name, one of the project by its
/// manifest.
fn what(project: &Project, reference: &Reference) -> Option<String> {
    match &reference.target {
        Target::External(name) => Some(name.clone()),
        Target::File(path) => project.package(path).map(|package| package.manifest),
        Target::Unknown => None,
    }
}

kit::rule!(Unused);
