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
