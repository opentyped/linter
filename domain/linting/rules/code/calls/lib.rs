//! `calls`: forbid function and method calls whose names or call chains match a pattern.
//!
//! ```kdl
//! calls "*.unwrap" "*.db.write" hint="answer an error"
//! ```
//!
//! Match the full expression before the argument list as written, without resolving aliases.
//! `*.unwrap` catches `value.unwrap()` and `build().unwrap()` but leaves `value.unwrap_or(0)`
//! alone. The check skips tests and calls inside macro arguments. Use `hint` to suggest a
//! replacement.

use sdk::{Context, Finding, Verdict, code::Shape, name::Pattern};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let denied = Pattern::from(setting.texts()?);
    let hint: Option<String> = setting.property("hint")?;
    if denied.is_empty() {
        return Err("`calls` denies nothing".into());
    }
    let mut found = Vec::new();
    for path in &area.sources {
        let pieces = repository.code(path).pieces();
        for call in pieces.iter().filter(|piece| piece.shape == Shape::Call) {
            let Some(glob) = denied.find(call.text.as_str()) else {
                continue;
            };
            let message = format!("calls `{}`, denied as `{glob}`", last(&call.text));
            found.push(Finding::at(path, call.line, message).hinted(hint.clone()));
        }
    }
    Ok(found)
}

/// The end of a long chain, from one of its calls on: all of it is in the code.
fn last(text: &str) -> String {
    const ENOUGH: usize = 40;
    let Some((start, _)) = text.char_indices().rev().nth(ENOUGH) else { return text.to_owned() };
    let end = &text[start..];
    format!("…{}", end.find('.').map_or(end, |at| &end[at..]))
}

sdk::rule!(check);
