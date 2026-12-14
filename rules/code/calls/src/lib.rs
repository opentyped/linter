//! `calls`: what may not be called here, as it is written, as a glob.
//!
//! ```kdl
//! calls "*.unwrap" "*.db.write" hint="answer an error"
//! ```
//!
//! Where a language has macros, a call inside a macro's arguments is not seen.

use kit::{Config, Finding, Project, Result, Rule, Shape};
use serde::Deserialize;

struct Calls;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    hint: Option<String>,
}

impl Rule for Calls {
    fn check(config: &Config, project: &Project) -> Result {
        let (denied, Props { hint }) = (config.words()?, config.props()?);
        if denied.is_empty() {
            return Err("`calls` denies nothing".to_owned());
        }
        let mut found = Vec::new();
        for path in &project.sources {
            let code = project.code(path);
            for call in code.iter().filter(|piece| piece.shape == Shape::Call) {
                let Some(glob) = word::find(&denied, &call.text) else {
                    continue;
                };
                let message = format!("calls `{}`, denied as `{glob}`", last(&call.text));
                found
                    .push(Finding { hint: hint.clone(), ..kit::finding(path, call.line, message) });
            }
        }
        Ok(found)
    }
}

/// The end of a long chain: all of it is in the code.
fn last(text: &str) -> &str {
    const ENOUGH: usize = 40;
    let start = text.char_indices().rev().nth(ENOUGH).map_or(0, |(at, _)| at);
    &text[start..]
}

kit::rule!(Calls);
