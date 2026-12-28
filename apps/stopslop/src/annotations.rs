//! Terminal output for project annotations.
use anyhow::Result;
use std::{
    io::{Write, stdout},
    path::Path,
};
use store::annotations::Annotation;
use toolbox::{AnnotationReply, Annotations};

pub(super) fn run(action: Annotations, directory: &Path, json: bool) -> Result<()> {
    let answer = action.answer(&workflow::root(directory)?)?;
    let mut out = stdout().lock();
    if json {
        io::line(&mut out, &serde_json::to_string_pretty(&answer)?)?;
    } else {
        io::written(show(&mut out, &answer))?;
    }
    Ok(())
}

fn show(out: &mut impl Write, answer: &AnnotationReply) -> std::io::Result<()> {
    match answer {
        AnnotationReply::Page { annotations, next } => {
            if annotations.is_empty() {
                writeln!(out, "No matching annotations.")?;
            }
            for item in annotations {
                note(out, item)?;
            }
            if let Some(next) = next {
                writeln!(out, "Continue with the same filters and --offset {next}.")?;
                writeln!(
                    out,
                    "After edits or deletions, restart without --offset to avoid skipping notes."
                )?;
            }
            Ok(())
        }
        AnnotationReply::Item(item) => note(out, item),
        AnnotationReply::Deleted { id } => writeln!(out, "Deleted annotation #{id}."),
    }
}

fn note(out: &mut impl Write, item: &Annotation) -> std::io::Result<()> {
    let content = &item.content;
    let range = &content.range;
    let stale = if item.stale { " (stale)" } else { "" };
    write!(out, "#{}  {}:{}", content.id, range.path, range.start_line)?;
    if range.start_line != range.end_line {
        write!(out, "-{}", range.end_line)?;
    }
    write!(out, "  [{}]{stale}", content.group)?;
    if let Some(run) = content.workflow_id {
        write!(out, "  workflow #{run}")?;
    }
    writeln!(out, "\n{}", terminal_note(&content.note))?;
    writeln!(out, "Revision {}", item.revision)
}

// Notes may come from another client. Preserve layout without sending terminal commands.
fn terminal_note(note: &str) -> String {
    let mut text = String::with_capacity(note.len());
    for ch in note.chars() {
        if ch.is_control() && !matches!(ch, '\n' | '\t') {
            text.extend(ch.escape_default());
        } else {
            text.push(ch);
        }
    }
    text
}
