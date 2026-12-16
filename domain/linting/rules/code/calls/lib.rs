//! `calls`: what may not be called here, as it is written, as a glob.
//!
//! ```kdl
//! calls "*.unwrap" "*.db.write" hint="answer an error"
//! ```
//!
//! Where a language has macros, a call inside a macro's arguments is not seen.

use sdk::{Config, Project, Result, Shape};

fn check(config: &Config, project: &Project) -> Result {
    let denied = config.words()?;
    let hint: Option<String> = config.prop("hint")?;
    if denied.is_empty() {
        return Err("`calls` denies nothing".to_owned());
    }
    let mut found = Vec::new();
    for path in &project.sources {
        let code = sdk::code::tree(path);
        for call in code.iter().filter(|piece| piece.shape == Shape::Call) {
            let Some(glob) = denied.iter().find(|glob| word::matches(glob, &call.text)) else {
                continue;
            };
            let message = format!("calls `{}`, denied as `{glob}`", last(&call.text));
            found.push(sdk::finding(path, call.line, message).hinted(hint.clone()));
        }
    }
    Ok(found)
}

/// The end of a long chain: all of it is in the code.
fn last(text: &str) -> &str {
    const ENOUGH: usize = 40;
    let start = text.char_indices().rev().nth(ENOUGH).map_or(0, |(at, _)| at);
    &text[start..]
}

sdk::rule!(check);
