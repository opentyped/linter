//! `deny`: forbid references to specific packages, modules or symbols in code and manifests.
//!
//! ```kdl
//! deny "diesel" "*::db::*" hint="ask a usecase"
//! ```
//!
//! Use names or globs. `std::fs` also matches `std::fs::read`, while `std::fsync` remains allowed.
//! The check follows aliases and re-exports and flags external wildcard imports that could include
//! a banned name. It skips test code and reports each distinct name once per file. Use `hint` to
//! suggest an alternative.

use std::collections::BTreeSet;

use sdk::{Context, Finding, Verdict, name::Pattern};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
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
