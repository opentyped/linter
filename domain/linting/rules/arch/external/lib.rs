//! `external`: the packages from outside that may be used here, and no others.
//!
//! ```kdl
//! external "serde" "toml"
//! ```
//!
//! What no manifest names is not known to be a package: `resolved` finds what is imported so.

use std::collections::BTreeMap;

use sdk::{Config, File, Finding, Line, Pattern, Place, Project, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let allowed = Pattern::from(config.words()?);
    let lost = place.code.iter().find(|path| project.file(path).package().is_none());
    if let Some(lost) = lost {
        return Err(format!("no manifest says what `{lost}` has from outside").into());
    }
    let hint = format!("allowed here: {allowed}");
    let mut found = Vec::new();
    for path in &place.files {
        let file = project.file(path);
        let outside = outside(project, file).into_iter();
        let wrong = outside.filter(|(name, _)| allowed.find(name).is_none());
        found.extend(wrong.map(|(name, line)| {
            Finding::at(file.path, line, format!("uses the package `{name}`")).hint(&hint)
        }));
    }
    Ok(found)
}

/// The packages from outside that `file` names, each where it first does.
fn outside(project: &Project, file: File) -> BTreeMap<String, Line> {
    let mut names = BTreeMap::new();
    for reference in project.code(file.path).references() {
        for name in reference.packages() {
            names.entry(name.to_owned()).or_insert(reference.line);
        }
    }
    names
}

sdk::rule!(check);
