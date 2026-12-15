//! `external`: the packages from outside that may be used here, and no others.
//!
//! ```kdl
//! external "serde" "toml"
//! ```
//!
//! What no manifest names is not known to be a package: `resolved` finds what is imported so.

use std::collections::BTreeMap;

use kit::{Allowed, Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let mut allowed = Allowed::from(config.words()?);
    let lost = project.sources.iter().find(|path| project.package(path).is_none());
    if let Some(lost) = lost {
        return Err(format!("no manifest says what `{lost}` has from outside"));
    }
    let hint = format!("allowed here: {}", allowed.listed());
    let mut found = Vec::new();
    for path in &project.files {
        let outside = outside(project, path).into_iter();
        let wrong = outside.filter(|(name, _)| !allowed.has(|glob| word::matches(glob, name)));
        found.extend(wrong.map(|(name, line)| {
            kit::finding(path, line, format!("uses the package `{name}`")).hint(&hint)
        }));
    }
    found.extend(allowed.idle());
    Ok(found)
}

/// The packages from outside that `path` names, each where it first does.
fn outside(project: &Project, path: &str) -> BTreeMap<String, u32> {
    let mut names = BTreeMap::new();
    for reference in project.references(path) {
        for name in reference.packages() {
            names.entry(name.clone()).or_insert(reference.line);
        }
    }
    names
}

kit::rule!(check);
