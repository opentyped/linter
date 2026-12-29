//! `untracked`: limit the total number of untracked Git files in the repository or selected layer.
//!
//! ```kdl
//! untracked max=20
//! ```
//!
//! The check counts all layer instances together. If the total exceeds `max`, it lists up to five
//! paths. Add source files to Git and ignore generated files in `.gitignore`.

use sdk::{Context, Finding, Path, Verdict};

/// How many files are told by name: enough to know what they are.
const TOLD: usize = 5;

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, .. } = ctx;
    let max: usize = setting.property("max")?;
    let files = &area.untracked;
    if files.len() <= max {
        return Ok(Vec::new());
    }
    let some = files.iter().take(TOLD).map(Path::text).collect::<Vec<_>>().join(", ");
    let more = if files.len() > TOLD { ", …" } else { "" };
    let message = format!("{} files are not tracked, more than {max}: {some}{more}", files.len());
    let place = area.instances.first().cloned().unwrap_or_default();
    Ok(vec![
        Finding::at(&place, None, message).hint("commit them, or have .gitignore leave them out"),
    ])
}

sdk::rule!(check);
