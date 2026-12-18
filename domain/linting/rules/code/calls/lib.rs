//! `calls`: what may not be called here, as it is written, as a glob.
//!
//! ```kdl
//! calls "*.unwrap" "*.db.write" hint="answer an error"
//! ```
//!
//! Where a language has macros, a call inside a macro's arguments is not seen.

use sdk::{
    Finding, Place, Programs, Repository, Setting, Verdict, code::Shape, reference::Pattern,
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let denied = Pattern::from(setting.texts()?);
    let hint: Option<String> = setting.property("hint")?;
    if denied.is_empty() {
        return Err("`calls` denies nothing".into());
    }
    let mut found = Vec::new();
    for path in &place.code {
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
