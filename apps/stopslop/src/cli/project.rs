//! Initialize a checkout. All bundled definitions are available immediately.
use anyhow::Result;
use std::{io::stdout, path::Path};
use workflow::Project;

pub(super) fn init(directory: &Path, json: bool) -> Result<()> {
    let root = Project::init(directory)?;
    let new = "stopslop workflow start start_new";
    let existing = "stopslop workflow start start_existing";
    let text = if json {
        serde_json::json!({"root":root,"next":{"new":new,"existing":existing}}).to_string()
    } else {
        format!(
            "Initialized {}. Run `{new}` for a new project or `{existing}` for existing code.",
            root.display()
        )
    };
    io::line(&mut stdout(), &text)?;
    Ok(())
}
