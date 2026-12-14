//! `once`: a literal this long is written in one file, and named elsewhere.
//!
//! ```kdl
//! once length=12
//! ```

use std::collections::{BTreeMap, BTreeSet};

use kit::{Config, Finding, Project, Result, Rule, Shape};
use serde::Deserialize;

struct Once;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    /// The shortest literal that counts, its quotes included.
    length: usize,
}

impl Rule for Once {
    fn check(config: &Config, project: &Project) -> Result {
        let Props { length } = config.props()?;
        let mut places: BTreeMap<String, BTreeSet<(&String, u32)>> = BTreeMap::new();
        for path in &project.sources {
            let literals = project.code(path).into_iter().filter(|piece| {
                piece.shape == Shape::Literal && piece.text.chars().count() >= length
            });
            for literal in literals {
                places.entry(literal.text).or_default().insert((path, literal.line));
            }
        }
        let mut found = Vec::new();
        for (text, places) in places {
            let files: BTreeSet<&String> = places.iter().map(|(path, _)| *path).collect();
            let Some((first, _)) = places.first().filter(|_| files.len() > 1) else { continue };
            let mut told = BTreeSet::from([*first]);
            for (path, at) in places.iter().filter(|(path, _)| told.insert(path)) {
                let message = format!("writes {text} again, after {first}");
                let hint = Some("give it a name in one place".to_owned());
                found.push(Finding { hint, ..kit::finding(path, *at, message) });
            }
        }
        Ok(found)
    }
}

kit::rule!(Once);
