//! `siblings`: when many files of a directory start with the same word, that word is a
//! directory.
//!
//! ```kdl
//! siblings max=2
//! ```

use std::collections::BTreeMap;

use sdk::{Config, Finding, Path, Place, Project, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let max: usize = config.prop("max")?;
    let mut families: BTreeMap<(Path, String), Vec<&str>> = BTreeMap::new();
    for path in &place.code {
        let file = project.file(path);
        let (directory, name) = (file.path.parent(), file.path.name());
        let stem = name.split('.').next().unwrap_or_default();
        if let Some(first) = word::split(stem).into_iter().next() {
            families.entry((directory, first)).or_default().push(name);
        }
    }
    let many = families.into_iter().filter(|(_, files)| files.len() > max);
    let tell = |((directory, word), files): ((Path, String), Vec<&str>)| {
        let message = format!("has {} files of `{word}`: {}", files.len(), files.join(", "));
        Finding::at(&directory, None, message).hint(format!("make `{word}` a directory"))
    };
    Ok(many.map(tell).collect())
}

sdk::rule!(check);
