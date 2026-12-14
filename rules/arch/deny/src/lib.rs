//! `deny`: what may not be named here: a package from outside, or any path, as a glob.
//!
//! ```kdl
//! deny "diesel" "*::db::*" hint="ask a usecase"
//! ```

use std::collections::HashSet;

use kit::{Config, Finding, Project, Result, Rule, Target};
use serde::Deserialize;

struct Deny;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    hint: Option<String>,
}

impl Rule for Deny {
    fn check(config: &Config, project: &Project) -> Result {
        let (denied, Props { hint }) = (config.words()?, config.props()?);
        if denied.is_empty() {
            return Err("`deny` denies nothing".to_owned());
        }
        let mut found = Vec::new();
        for path in &project.files {
            let mut told = HashSet::new();
            for reference in project.references(path) {
                let package = match &reference.target {
                    Target::External(name) => name.as_str(),
                    _ => "",
                };
                let is = |glob: &&String| {
                    word::matches(glob, &reference.text) || word::matches(glob, package)
                };
                let Some(glob) =
                    denied.iter().find(is).filter(|_| told.insert(reference.text.clone()))
                else {
                    continue;
                };
                let message = format!("names `{}`, denied as `{glob}`", reference.text);
                found.push(Finding {
                    hint: hint.clone(),
                    ..kit::finding(path, reference.line, message)
                });
            }
        }
        Ok(found)
    }
}

kit::rule!(Deny);
