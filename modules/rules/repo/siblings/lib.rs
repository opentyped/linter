//! `siblings`: when many files of a directory start with the same word, that word is a
//! directory.
//!
//! ```kdl
//! siblings max=2
//! ```

use std::collections::BTreeMap;

use kit::{Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let max: usize = config.prop("max")?;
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
        kit::finding(directory, None, message).hint(format!("make `{word}` a directory"))
    };
    Ok(many.map(tell).collect())
}

kit::rule!(check);
