//! `opens`: allow wildcard imports only from the listed modules.
//!
//! ```kdl
//! opens "react"
//! ```
//!
//! Patterns match the module path before the wildcard in imports such as `use a::*` and
//! `from a import *`. With no arguments, `opens` forbids all wildcard imports outside tests. Import
//! the names you use explicitly.

use sdk::{Context, Finding, Verdict, name::Pattern};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let allowed = Pattern::from(setting.texts()?);
    let mut found = Vec::new();
    for path in &area.sources {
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
