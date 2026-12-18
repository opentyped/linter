//! `flow`: what is general uses nothing that is more specific, and every layer says which it is.
//!
//! ```kdl
//! flow
//! layer "packages" "packages/*" { describe std "generic" }
//! layer "apps" "apps/*" { describe entrypoint "what people run" }
//! ```
//!
//! The levels, the most general first; each may use itself and those before it:
//!
//! - `std`: it would mean the same in any other project
//! - `external`: another project of a like domain could use it as it is
//! - `domain`: what this project is about
//! - `entrypoint`: where it is started, and all is put together
//!
//! A layer inside another is of its level, unless it has one of its own. Which layers one may use
//! among those is for `uses` to say.

use std::collections::BTreeSet;

use sdk::{Finding, Layer, Place, Programs, Repository, Setting, Verdict};

fn check(_: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let (mut found, mut silent) = (Vec::new(), BTreeSet::new());
    for path in &place.files {
        let instances = repository.file(path).instances;
        let Some(own) = instances.innermost().and_then(|instance| instance.level) else {
            silent.extend(instances.first().map(|instance| instance.layer.clone()));
            continue;
        };
        // A file is told once of each layer it should not use.
        let mut told = BTreeSet::new();
        for reference in repository.code(path).references() {
            // Of all that it may be, the most general.
            let all = reference.target.files().iter().map(|to| repository.file(to).instances);
            let all = all.map(|there| Some((there.innermost()?.level?, there)));
            let Some(all) = all.collect::<Option<Vec<_>>>() else { continue };
            let least = all.into_iter().min_by_key(|(level, _)| *level);
            let Some((level, there)) = least else { continue };
            let there = Layer::from(&there);
            if level > own && told.insert(there.clone()) {
                let name = reference.name.text();
                let message = format!("is {own}, and uses `{name}` of `{there}`, which is {level}");
                let hint = format!("move what both need to where {own} may use it, or pass it in");
                found.push(Finding::at(path, reference.line, message).hint(hint));
            }
        }
    }
    let levels = "`describe std \"…\"`, or external, domain or entrypoint";
    found.extend(silent.iter().map(|layer| {
        let message = format!("`{layer}` does not say how general it is");
        Finding::of_spec(message).hint(levels)
    }));
    Ok(found)
}

sdk::rule!(check);
