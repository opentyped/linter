//! Terminal commands for explicit project setup.
use anyhow::Result;
use std::{io::stdout, path::Path};
use workflow::Project;

pub(crate) const SEED: &str = "stopslop seed";

pub(super) fn init(directory: &Path, json: bool) -> Result<()> {
    let root = Project::init(directory)?;
    let text = if json {
        serde_json::json!({"root":root,"next":SEED}).to_string()
    } else {
        format!("Initialized {}. Next run `{SEED}`.", root.display())
    };
    io::line(&mut stdout(), &text)?;
    Ok(())
}

pub(super) fn seed(directory: &Path, json: bool) -> Result<()> {
    let added = Project::seed(directory)?;
    let text = if json {
        serde_json::json!({"added_templates": added}).to_string()
    } else {
        format!(
            "Refreshed bundled skills, tasks and unchanged default workflows and templates. Added {} document templates.{}\nNext run `stopslop workflow start start_new` for an empty project or `stopslop workflow start start_existing` for existing code.",
            added.len(),
            if added.is_empty() { String::new() } else { format!(" {}", added.join(", ")) }
        )
    };
    io::line(&mut stdout(), text.trim_end())?;
    Ok(())
}
