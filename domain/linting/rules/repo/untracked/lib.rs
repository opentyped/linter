//! `untracked`: how many files may be here that Git does not track: more are work nobody can
//! see, or something a `.gitignore` should have.
//!
//! ```kdl
//! untracked max=20
//! ```

use sdk::{Config, Finding, Path, Project, Verdict};

/// How many files are told by name: enough to know what they are.
const TOLD: usize = 5;

fn check(config: &Config, project: &Project) -> Verdict {
    let max: usize = config.prop("max")?;
    let files = &project.untracked;
    if files.len() <= max {
        return Ok(Vec::new());
    }
    let some = files.iter().take(TOLD).map(Path::text).collect::<Vec<_>>().join(", ");
    let more = if files.len() > TOLD { ", …" } else { "" };
    let message = format!("{} files are not tracked, more than {max}: {some}{more}", files.len());
    let place = project.layer.instances.first().cloned().unwrap_or_default();
    Ok(vec![
        Finding::at(&place, None, message).hint("commit them, or have .gitignore leave them out"),
    ])
}

sdk::rule!(check);
