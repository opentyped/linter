//! `deny`: what may not be named here: a package from outside, or any path, as a glob.
//!
//! ```kdl
//! deny "diesel" "*::db::*" hint="ask a usecase"
//! ```

use std::collections::BTreeSet;

use sdk::{Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let denied = config.words()?;
    let hint: Option<String> = config.prop("hint")?;
    if denied.is_empty() {
        return Err("`deny` denies nothing".to_owned());
    }
    let mut found = Vec::new();
    for file in project.files() {
        let mut told = BTreeSet::new();
        // What the project declares itself is not what is denied by its name.
        for reference in file.references().into_iter().filter(|reference| !reference.is_own()) {
            let Some(glob) = denied.iter().find(|glob| reference.names(glob)) else { continue };
            if !told.insert(reference.name.text.clone()) {
                continue;
            }
            let message = format!("names {}, denied as `{glob}`", reference.said());
            found.push(file.finding(reference.line, message).hinted(hint.clone()));
        }
    }
    Ok(found)
}

sdk::rule!(check);
