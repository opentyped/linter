//! `once`: a literal this long is written in one file, and named elsewhere.
//!
//! ```kdl
//! once length=12
//! ```

use std::collections::{BTreeMap, BTreeSet};

use sdk::{Finding, Line, Path, Place, Programs, Repository, Setting, Verdict, code::Shape};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let length: usize = setting.property("length")?;
    let mut places: BTreeMap<String, BTreeSet<(&Path, Line)>> = BTreeMap::new();
    for path in &place.sources {
        let literals = repository.code(path).pieces().into_iter().filter(|piece| {
            // An attribute takes a literal, and no name for one.
            let is = piece.shape == Shape::Literal && !piece.attribute;
            is && piece.text.chars().count() >= length
        });
        for literal in literals {
            places.entry(literal.text).or_default().insert((path, literal.line));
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
