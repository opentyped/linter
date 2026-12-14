//! `siblings`: when many files of a directory start with the same word, that word is a
//! directory.
//!
//! ```kdl
//! siblings max=2
//! ```

use std::collections::BTreeMap;

use kit::{Config, Finding, Project, Result, Rule};
use serde::Deserialize;

struct Siblings;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    max: usize,
}

impl Rule for Siblings {
    fn check(config: &Config, project: &Project) -> Result {
        let Props { max } = config.props()?;
        let mut families: BTreeMap<(&str, String), Vec<&str>> = BTreeMap::new();
        for path in &project.sources {
            let (directory, name) = path.rsplit_once('/').unwrap_or(("", path));
            let stem = name.split('.').next().unwrap_or_default();
            if let Some(first) = word::split(stem).into_iter().next() {
                families.entry((directory, first)).or_default().push(name);
            }
        }
        let many = families.into_iter().filter(|(_, files)| files.len() > max);
        let tell = |((directory, word), files): ((&str, String), Vec<&str>)| {
            let message = format!("has {} files of `{word}`: {}", files.len(), files.join(", "));
            let hint = Some(format!("make `{word}` a directory"));
            Finding { hint, ..kit::finding(directory, None, message) }
        };
        Ok(many.map(tell).collect())
    }
}

kit::rule!(Siblings);
