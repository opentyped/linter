//! `untracked`: how many files may be here that Git does not track: more are work nobody can
//! see, or something a `.gitignore` should have.
//!
//! ```kdl
//! untracked max=20
//! ```

use kit::{Config, Finding, Project, Result, Rule};
use serde::Deserialize;

/// How many files are told by name: enough to know what they are.
const TOLD: usize = 5;

struct Untracked;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    max: usize,
}

impl Rule for Untracked {
    fn check(config: &Config, project: &Project) -> Result {
        let Props { max } = config.props()?;
        let files = &project.untracked;
        if files.len() <= max {
            return Ok(Vec::new());
        }
        let some = files.iter().take(TOLD).map(String::as_str).collect::<Vec<_>>().join(", ");
        let more = if files.len() > TOLD { ", …" } else { "" };
        let message =
            format!("{} files are not tracked, more than {max}: {some}{more}", files.len());
        let hint = Some("commit them, or have .gitignore leave them out".to_owned());
        let place = project.instances.first().map_or("", String::as_str);
        Ok(vec![Finding { hint, ..kit::finding(place, None, message) }])
    }
}

kit::rule!(Untracked);
