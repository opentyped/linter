//! `resolved`: every import is of a file of the project, of a package its manifest names, or
//! of one of these: what the language itself has.
//!
//! ```kdl
//! resolved "std::*" "core::*"
//! ```
//!
//! What is not is a mistake, generated code, or a package nobody declared.

use std::collections::HashSet;

use kit::{Config, Finding, Project, Reference, Result, Rule, Target};

struct Resolved;

impl Rule for Resolved {
    fn check(config: &Config, project: &Project) -> Result {
        let own = config.words()?;
        let (mut found, mut needed) = (Vec::new(), HashSet::new());
        for path in &project.sources {
            for named in lost(project, path) {
                if let Some(glob) = word::find(&own, &named.text) {
                    needed.insert(glob);
                    continue;
                }
                let message =
                    format!("imports `{}`, which is neither here nor declared", named.text);
                let hint = Some("declare its package, or fix the path".to_owned());
                found.push(Finding { hint, ..kit::finding(path, named.line, message) });
            }
        }
        found.extend(own.iter().filter(|glob| !needed.contains(glob)).map(|glob| kit::idle(glob)));
        Ok(found)
    }
}

/// What `path` imports that is of nothing known.
fn lost(project: &Project, path: &str) -> impl Iterator<Item = Reference> {
    let lost = |named: &Reference| named.imported && matches!(named.target, Target::Unknown);
    project.references(path).into_iter().filter(lost)
}

kit::rule!(Resolved);
