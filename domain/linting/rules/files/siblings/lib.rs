//! `siblings`: limit how many source files in one directory can share the same first word.
//!
//! ```kdl
//! siblings max=2
//! ```
//!
//! The check skips test files and reads names up to the first dot. `user.rs`, `user_key.rs` and
//! `UserRole.rs` all count toward `user`. If the count exceeds `max`, move related files into a
//! directory named for that word and drop the repeated prefix.

use std::collections::BTreeMap;

use sdk::{Context, Finding, Path, Verdict};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, .. } = ctx;
    let max: usize = setting.property("max")?;
    let mut families: BTreeMap<(Path, String), Vec<&str>> = BTreeMap::new();
    for path in &area.sources {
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
