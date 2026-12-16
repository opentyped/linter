//! `untracked`: how many files may be here that Git does not track: more are work nobody can
//! see, or something a `.gitignore` should have.
//!
//! ```kdl
//! untracked max=20
//! ```

use sdk::{Config, Finding, Project, Result};

/// How many files are told by name: enough to know what they are.
const TOLD: usize = 5;

fn check(config: &Config, project: &Project) -> Result {
    let max: usize = config.prop("max")?;
    let files = &project.untracked;
    if files.len() <= max {
        return Ok(Vec::new());
    }
    let some = files.iter().take(TOLD).map(String::as_str).collect::<Vec<_>>().join(", ");
    let more = if files.len() > TOLD { ", …" } else { "" };
    let message = format!("{} files are not tracked, more than {max}: {some}{more}", files.len());
    let place = project.layer.instances.first().map_or("", String::as_str);
    Ok(vec![
        Finding::new(place, None, message).hint("commit them, or have .gitignore leave them out"),
    ])
}

sdk::rule!(check);
