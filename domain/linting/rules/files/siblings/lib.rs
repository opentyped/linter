//! `siblings`: when many files of a directory start with the same word, that word is a
//! directory.
//!
//! ```kdl
//! siblings max=2
//! ```

use std::collections::BTreeMap;

use sdk::{Finding, Path, Place, Programs, Repository, Setting, Verdict};

fn check(setting: &Setting, place: &Place, _: &Repository, _: &Programs) -> Verdict {
    let max: usize = setting.property("max")?;
    let mut families: BTreeMap<(Path, String), Vec<&str>> = BTreeMap::new();
    for path in &place.sources {
        let (directory, name) = (path.parent(), path.name());
        let stem = name.split('.').next().unwrap_or_default();
        if let Some(first) = text::words(stem).into_iter().next() {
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
