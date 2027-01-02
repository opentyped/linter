//! Compact run history and on-demand details for one assignment or page.
use crate::cli::render::{Render, inputs};
use anyhow::Result;
use io::terminal_text as text;
use std::io::{IsTerminal, Result as Written, Write, stderr, stdout};
use toolbox::activity::Target;
use workflow::{Brief, Catalog, Page};

pub(super) fn list(catalog: &Catalog, json: bool) -> Result<()> {
    if json {
        io::line(&mut stdout(), &catalog.inspect(Some("workflow"), None)?.to_string())?;
    } else {
        let mut out = stdout().lock();
        io::written(
            catalog
                .workflows
                .iter()
                .try_for_each(|flow| writeln!(out, "{:<18} {}", flow.id, text(&flow.description))),
        )?;
    }
    Ok(())
}

pub(super) fn brief(brief: Brief, json: bool, link: &mut Target) -> Result<()> {
    link.run = Some(brief.run);
    link.position = i64::try_from(brief.current.position).ok();
    if json {
        return brief.display(true);
    }
    brief.for_delegate().display(false)
}

pub(super) fn proposal(out: &mut dyn Write, brief: &Brief, digest: &str) -> Written<()> {
    inputs(out, brief)?;
    writeln!(out, "Approve the reviewed inputs for {} with digest {digest}?", brief.current.task.id)
}

pub(super) fn page(page: &Page, json: bool) -> Result<()> {
    if json {
        io::line(&mut stdout(), &serde_json::to_string_pretty(page)?)?;
        return Ok(());
    }
    let mut out = stdout().lock();
    if out.is_terminal() {
        io::line(&mut out, &text(&page.text))?;
    } else {
        io::written(out.write_all(page.text.as_bytes()))?;
    }
    drop(out);
    if let Some(offset) = page.next {
        io::line(&mut stderr(), &format!("Continue with the same options and --offset {offset}."))?;
    }
    Ok(())
}

pub(super) fn forgotten(run: i64, json: bool) -> Result<()> {
    let message = if json {
        serde_json::json!({"forgotten": run}).to_string()
    } else {
        format!("Discarded run #{run}.")
    };
    io::line(&mut stdout(), &message)?;
    Ok(())
}
