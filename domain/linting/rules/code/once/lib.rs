//! `once`: flag long literals repeated across source files.
//!
//! ```kdl
//! once length=12
//! ```
//!
//! Set `length` to the minimum character count, including quotes. The text must match exactly.
//! Repeats within one file, attributes and test code are ignored. Replace duplicate literals with a
//! shared constant or function.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{Context, Finding, Line, Path, Verdict, code::Shape};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let length: usize = setting.property("length")?;
    let mut places: BTreeMap<String, BTreeSet<(&Path, Line)>> = BTreeMap::new();
    for path in &area.sources {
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
