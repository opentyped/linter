//! `external`: the packages from outside that may be used here, and no others.
//!
//! ```kdl
//! external "serde" "toml"
//! ```
//!
//! What no manifest names is not known to be a package: `resolved` finds what is imported so.

use std::collections::BTreeMap;

use sdk::{Area, Finding, Line, Path, Programs, Repository, Setting, Verdict, name::Pattern};

fn check(setting: &Setting, area: &Area, repository: &Repository, _: &Programs) -> Verdict {
    let allowed = Pattern::from(setting.texts()?);
    let lost = area.sources.iter().find(|path| repository.file(path).package.is_none());
    if let Some(lost) = lost {
        return Err(format!("no manifest says what `{lost}` has from outside").into());
    }
    let hint = format!("allowed here: {allowed}");
    let mut found = Vec::new();
    for path in &area.files {
        let outside = outside(repository, path).into_iter();
        let wrong = outside.filter(|(name, _)| allowed.find(name.as_str()).is_none());
        found.extend(wrong.map(|(name, line)| {
            Finding::at(path, line, format!("uses the package `{name}`")).hint(&hint)
        }));
    }
    Ok(found)
}

/// The packages from outside that the file at `path` names, each where it first does.
fn outside(repository: &Repository, path: &Path) -> BTreeMap<String, Line> {
    let mut names = BTreeMap::new();
    for reference in repository.code(path).references() {
        for name in reference.packages() {
            names.entry(name.to_owned()).or_insert(reference.line);
        }
    }
    names
}

sdk::rule!(check);
