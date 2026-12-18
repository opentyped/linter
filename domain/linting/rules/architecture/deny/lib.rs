//! `deny`: what may not be named here: a package from outside, or any path, as a glob.
//!
//! ```kdl
//! deny "diesel" "*::db::*" hint="ask a usecase"
//! ```

use std::collections::BTreeSet;

use sdk::{Area, Finding, Programs, Repository, Setting, Verdict, name::Pattern};

fn check(setting: &Setting, area: &Area, repository: &Repository, _: &Programs) -> Verdict {
    let denied = Pattern::from(setting.texts()?);
    let hint: Option<String> = setting.property("hint")?;
    if denied.is_empty() {
        return Err("`deny` denies nothing".into());
    }
    let mut found = Vec::new();
    for path in &area.files {
        let mut told = BTreeSet::new();
        for reference in repository.code(path).references() {
            let Some(glob) = denied.find(&reference) else { continue };
            if !told.insert(reference.name.text().to_owned()) {
                continue;
            }
            let message = format!("names {reference}, denied as `{glob}`");
            found.push(Finding::at(path, reference.line, message).hinted(hint.clone()));
        }
    }
    Ok(found)
}

sdk::rule!(check);
