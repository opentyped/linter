//! `opens`: what everything may be imported of, as `use a::*` and `from a import *` do. Who reads
//! a name that came so does not see where it is from.
//!
//! ```kdl
//! opens "react"
//! ```

use sdk::{Finding, Place, Programs, Repository, Setting, Verdict, reference::Pattern};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let allowed = Pattern::from(setting.texts()?);
    let mut found = Vec::new();
    for path in &place.code {
        let all = repository.code(path).references().into_iter().filter(|one| one.imported);
        let of = all.filter_map(|one| Some((one.line, of(one.name.text())?)));
        let wrong = of.filter(|(_, of)| allowed.find(of.as_str()).is_none());
        found.extend(wrong.map(|(line, of)| {
            Finding::at(path, line, format!("imports everything of `{of}`"))
                .hint("name what it uses")
        }));
    }
    Ok(found)
}

/// What `text`, as `std::io::*`, is everything of: `.` for `from . import *`.
fn of(text: &str) -> Option<String> {
    let of = text.strip_suffix('*')?;
    let joined = ["::", ".", "/", "\\"].iter().find_map(|joint| of.strip_suffix(joint));
    Some(joined.unwrap_or(of).to_owned())
}

sdk::rule!(check);
