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

use sdk::{Config, Finding, Instance, Line, Path, Place, Project, Verdict};

fn check(_: &Config, place: &Place, project: &Project) -> Verdict {
    let (mut found, mut silent) = (Vec::new(), BTreeSet::new());
    for path in &place.files {
        let file = project.file(path);
        let places = file.places();
        let Some(own) = places.last().and_then(|place| place.level) else {
            silent.extend(places.first().map(|place| place.layer.clone()));
            continue;
        };
        // A file is told once of each layer it should not use.
        let mut told = BTreeSet::new();
        for reference in file.references() {
            // Of all that it may be, the most general.
            let all = reference
                .target
                .files()
                .iter()
                .map(|to| project.file(&Path::from(to.as_str())).places());
            let all = all.map(|there| Some((there.last()?.level?, there)));
            let Some(all) = all.collect::<Option<Vec<_>>>() else { continue };
            let least = all.into_iter().min_by_key(|(level, _)| *level);
            let Some((level, there)) = least else { continue };
            if level > own && told.insert(names(&there)) {
                let (name, there) = (&reference.name.text, names(&there));
                let message = format!("is {own}, and uses `{name}` of `{there}`, which is {level}");
                let hint = format!("move what both need to where {own} may use it, or pass it in");
                found.push(Finding::at(file.path, Line::from(reference.line), message).hint(hint));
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

fn names(places: &[Instance]) -> String {
    places.iter().map(|place| place.layer.as_str()).collect::<Vec<_>>().join("/")
}

sdk::rule!(check);
