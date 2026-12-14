//! `external`: the packages from outside that may be used here, and no others.
//!
//! ```kdl
//! external "serde" "toml"
//! ```

use std::collections::{BTreeMap, HashSet};

use kit::{Config, Finding, Project, Result, Rule, Target};

struct External;

impl Rule for External {
    fn check(config: &Config, project: &Project) -> Result {
        let allowed = config.words()?;
        let lost = project.sources.iter().find(|path| project.package(path).is_none());
        if let Some(lost) = lost {
            return Err(format!("no manifest says what `{lost}` has from outside"));
        }
        let (mut found, mut needed) = (Vec::new(), HashSet::new());
        for path in &project.files {
            for (name, line) in outside(project, path) {
                if let Some(glob) = word::find(&allowed, &name) {
                    needed.insert(glob);
                    continue;
                }
                let hint = Some(format!("allowed here: {}", allowed.join(", ")));
                let message = format!("uses the package `{name}`");
                found.push(Finding { hint, ..kit::finding(path, line, message) });
            }
        }
        let idle = allowed.iter().filter(|glob| !needed.contains(glob));
        found.extend(idle.map(|glob| kit::idle(glob)));
        Ok(found)
    }
}

/// The packages from outside that `path` names, each where it first does.
fn outside(project: &Project, path: &str) -> BTreeMap<String, u32> {
    let mut names = BTreeMap::new();
    for reference in project.references(path) {
        if let Target::External(name) = reference.target {
            names.entry(name).or_insert(reference.line);
        }
    }
    names
}

kit::rule!(External);
