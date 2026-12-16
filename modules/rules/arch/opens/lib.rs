//! `opens`: what everything may be imported of, as `use a::*` and `from a import *` do. Who reads
//! a name that came so does not see where it is from.
//!
//! ```kdl
//! opens "react"
//! ```

use kit::{Allowed, Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let mut allowed = Allowed::from(config.words()?);
    let mut found = Vec::new();
    for path in &project.sources {
        let all = kit::code::references(path).into_iter().filter(|one| one.imported);
        let of = all.filter_map(|one| Some((one.line, of(&one.name.text)?)));
        let wrong = of.filter(|(_, of)| !allowed.has(|glob| word::matches(glob, of)));
        found.extend(wrong.map(|(line, of)| {
            kit::finding(path, line, format!("imports everything of `{of}`"))
                .hint("name what it uses")
        }));
    }
    found.extend(allowed.idle());
    Ok(found)
}

/// What `text`, as `std::io::*`, is everything of: `.` for `from . import *`.
fn of(text: &str) -> Option<String> {
    let of = text.strip_suffix('*')?;
    let joined = ["::", ".", "/", "\\"].iter().find_map(|joint| of.strip_suffix(joint));
    Some(joined.unwrap_or(of).to_owned())
}

kit::rule!(check);
