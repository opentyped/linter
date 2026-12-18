//! `once`: a literal this long is written in one file, and named elsewhere.
//!
//! ```kdl
//! once length=12
//! ```

use std::collections::{BTreeMap, BTreeSet};

use sdk::{Config, Finding, Line, Path, Project, Shape, Verdict};

fn check(config: &Config, project: &Project) -> Verdict {
    let length: usize = config.prop("length")?;
    let mut places: BTreeMap<String, BTreeSet<(&Path, u32)>> = BTreeMap::new();
    for file in project.code() {
        let literals = file.pieces().into_iter().filter(|piece| {
            // An attribute takes a literal, and no name for one.
            let is = piece.shape == Shape::Literal && !piece.attribute;
            is && piece.text.chars().count() >= length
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
                Finding::at(path, Line::from(*at), message)
                    .hint("say it in one place: a constant, or a function"),
            );
        }
    }
    Ok(found)
}

sdk::rule!(check);
