//! Authorize new source annotation links against the frozen run.
use crate::{Run, definition::identifier, design};
use anyhow::{Result, ensure};
use error::Error;
use std::path::Path;
use store::annotations::{self, Annotation, Draft, Scope};

/// Save a source note, preserving existing links even after the run has moved on.
///
/// # Errors
/// Invalid or stale annotations, storage failures or a run that cannot accept the link.
pub fn save(root: &Path, input: &Draft) -> Result<Annotation> {
    annotations::save_checked(root, input, |id, content| {
        let run: Run = serde_json::from_str(content)?;
        ensure!(run.id == id, Error::internal("annotation workflow id mismatch"));
        ensure!(
            run.mode == "full",
            Error::failed_precondition("a read-only workflow cannot accept new annotations")
                .with("run", id.to_string())
        );
        if design::annotates(&run.name) && run.links.document_id.is_some() {
            check_link(&run, input)?;
        }
        Ok(())
    })
}

fn check_link(run: &Run, input: &Draft) -> Result<()> {
    // This task has its own sequential stage. Only handoff responses populate run.ready.
    ensure!(
        run.current().is_some_and(|item| {
            item.task.id == design::ANNOTATIONS
                && matches!(item.status.as_str(), "pending" | "active")
        }),
        Error::failed_precondition(
            "link annotations only while change/annotations is ready and unblocked"
        )
        .with("run", run.id.to_string())
    );
    check_evidence(&run.name, input)
}

fn check_evidence(name: &str, input: &Draft) -> Result<()> {
    ensure!(
        name != design::PACKAGES || input.range.scope == Scope::Lines,
        Error::invalid_argument("select exact source lines for package annotations").at("scope")
    );
    input.require_source_revision()?;
    check_group(name, input.feedback.group.trim())
}

fn check_group(name: &str, group: &str) -> Result<()> {
    let (valid, expected) = if name == design::DISCOVERY {
        (group.starts_with("review/"), "review/<concept>")
    } else {
        let package = group.starts_with("std/") || group.starts_with("external/");
        (package, "std/<concept> or external/<domain>")
    };
    ensure!(
        valid && identifier("group", group, 2).is_ok(),
        Error::invalid_argument(format!("use {expected} for {name} annotations")).at("group")
    );
    Ok(())
}
