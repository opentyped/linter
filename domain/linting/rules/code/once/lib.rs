//! `once`: a literal this long is written in one file, and named elsewhere.
//!
//! ```kdl
//! once length=12
//! ```

use std::collections::{BTreeMap, BTreeSet};

use sdk::{Config, Finding, Line, Path, Place, Project, Shape, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let length: usize = config.prop("length")?;
    let mut places: BTreeMap<String, BTreeSet<(&Path, Line)>> = BTreeMap::new();
    for path in &place.code {
        let file = project.file(path);
        let literals = project.code(file.path).nodes().into_iter().filter(|node| {
            // An attribute takes a literal, and no name for one.
            let is = node.shape == Shape::Literal && !node.attribute;
            is && node.text.chars().count() >= length
        });
        for literal in literals {
            places.entry(literal.text).or_default().insert((file.path, literal.line));
        }
    }
    let mut found = Vec::new();
    for (text, places) in places {
        let files: BTreeSet<&Path> = places.iter().map(|(path, _)| *path).collect();
        let Some((first, _)) = places.first().filter(|_| files.len() > 1) else { continue };
        let mut told = BTreeSet::from([*first]);
        for (path, at) in places.iter().filter(|(path, _)| told.insert(path)) {
            let message = format!("writes {text} again, after {first}");
            found.push(
                Finding::at(path, *at, message)
                    .hint("say it in one place: a constant, or a function"),
            );
        }
    }
    Ok(found)
}

sdk::rule!(check);
