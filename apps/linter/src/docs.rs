//! Terminal access to the same document operations as the editor.
use anyhow::Result;
use std::{
    io::{Read as _, stdin, stdout},
    path::Path,
};
use toolbox::Docs;

pub(super) fn run(mut action: Docs, directory: &Path, json: bool) -> Result<()> {
    if let Docs::Save(input) = &mut action {
        stdin().take(400_001).read_to_string(&mut input.body)?;
    }
    let answer = action.answer(directory)?;
    let mut out = stdout();
    if !json && let Some(body) = answer["body"].as_str() {
        io::line(&mut out, body.trim_end_matches('\n'))?;
    } else {
        io::line(&mut out, &serde_json::to_string_pretty(&answer)?)?;
    }
    Ok(())
}

pub(super) fn seed(directory: &Path, json: bool) -> Result<()> {
    let added = workflow::Project::seed(directory)?;
    let text = if json {
        serde_json::json!({"added_templates": added}).to_string()
    } else {
        format!(
            "Workflow catalog ready. Added {} document templates. {}",
            added.len(),
            added.join(", ")
        )
    };
    io::line(&mut stdout(), text.trim_end())?;
    Ok(())
}
