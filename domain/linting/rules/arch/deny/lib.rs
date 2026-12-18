//! `deny`: what may not be named here: a package from outside, or any path, as a glob.
//!
//! ```kdl
//! deny "diesel" "*::db::*" hint="ask a usecase"
//! ```

use std::collections::BTreeSet;

use sdk::{Config, Finding, Pattern, Place, Project, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let denied = Pattern::from(config.words()?);
    let hint: Option<String> = config.prop("hint")?;
    if denied.is_empty() {
        return Err("`deny` denies nothing".into());
    }
    let mut found = Vec::new();
    for path in &place.files {
        let file = project.file(path);
        let mut told = BTreeSet::new();
        for reference in project.code(file.path).references() {
            let Some(glob) = denied.naming(&reference) else { continue };
            if !told.insert(reference.name.text().to_owned()) {
                continue;
            }
            let message = format!("names {reference}, denied as `{glob}`");
            found.push(Finding::at(file.path, reference.line, message).hinted(hint.clone()));
        }
    }
    Ok(found)
}

sdk::rule!(check);
