//! Terminal access to the same document operations as the editor.
use anyhow::Result;
use std::{
    io::{IsTerminal, Write, stdin, stdout},
    path::Path,
};
use toolbox::Docs;

pub(super) fn run(
    mut action: Docs,
    directory: &Path,
    json: bool,
    link: &mut toolbox::activity::Target,
) -> Result<()> {
    let root = workflow::root(directory)?;
    if let Docs::Save(input) = &mut action {
        input.body = store::docs::read_body(&root, &input.template, stdin().lock())?;
    }
    let answer = action.answer(&root)?;
    link.link(&answer);
    let mut out = stdout().lock();
    if !json && let Some(body) = answer["body"].as_str() {
        io::written(markdown(&mut out, body))?;
    } else {
        io::line(&mut out, &serde_json::to_string_pretty(&answer)?)?;
    }
    Ok(())
}

fn markdown(out: &mut (impl Write + IsTerminal), body: &str) -> std::io::Result<()> {
    out.write_all(body.as_bytes())?;
    if out.is_terminal() && !body.ends_with('\n') {
        writeln!(out)?;
    }
    out.flush()
}
