//! Graph names select sibling working files. Revisions live under the graph's own name.
use anyhow::{Result, ensure};
use error::Error;
use hash::Sha256;
use serde::Serialize;
use std::path::Path;
use store::resources::{self, Resource};

/// Project-relative directory shared by all graphs.
pub const FOLDER: &str = ".stopslop/kg";
const SUFFIX: &str = ".yaml";
const SNAPSHOT: &str = ".yaml.gz";

/// One YAML file per local definition or override.
pub const ONTOLOGIES: &str = ".stopslop/ontologies";

/// Project-relative directory of independent processes.
pub const FLOWS: &str = ".stopslop/flows";

pub(super) fn revision(content: Option<&str>) -> String {
    content.map_or_else(|| "new".to_owned(), |body| Sha256::of(body.as_bytes()).to_string())
}

/// Digest of a working file for a guarded restore from a saved revision.
///
/// # Errors
/// Unknown or unreadable graph.
pub fn head_revision(root: &Path, graph: &str) -> Result<String> {
    Ok(revision(working(root, graph)?.current()))
}

pub(super) fn check_revision(expected: &str, current: &str) -> Result<()> {
    ensure!(
        expected == current,
        Error::aborted("The design changed. Read the current revision and try again.")
            .with_reason(resources::STALE_REVISION)
    );
    Ok(())
}

pub(super) fn yaml(value: &impl Serialize) -> Result<String> {
    // Encode enum values as plain mappings for standard YAML readers.
    Ok(serde_saphyr::to_string(&serde_json::to_value(value)?)?)
}

pub(super) fn validate(name: &str) -> Result<()> {
    ensure!(
        name.len() <= 64
            && name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            && !name.ends_with(' ')
            && name.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b' ' | b'-' | b'_')),
        Error::invalid_argument(
            "Use 1–64 letters, digits, spaces, hyphens or underscores. Start with a letter or digit and omit trailing spaces."
        )
    );
    Ok(())
}

/// Exact names keep node references portable across case-sensitive and insensitive filesystems.
pub(super) fn resource<'a>(root: &'a Path, folder: &str, name: &str) -> Result<Resource<'a>> {
    validate(name)?;
    let names = resources::names(root, folder, SUFFIX, false)?;
    if let Some(other) =
        names.iter().find(|other| other.eq_ignore_ascii_case(name) && other.as_str() != name)
    {
        return Err(
            Error::already_exists(format!("Use the existing name {other} in {folder}")).into()
        );
    }
    Resource::open(root, format!("{folder}/{name}{SUFFIX}"))
}

/// Resolve a working graph to its tracked project path.
///
/// # Errors
/// Invalid graph name.
pub fn path(name: &str) -> Result<String> {
    validate(name)?;
    Ok(format!("{FOLDER}/{name}{SUFFIX}"))
}

pub(super) fn names(root: &Path) -> Result<Vec<String>> {
    resources::names(root, FOLDER, SUFFIX, false)
}

pub(super) fn versions(root: &Path, graph: &str) -> Result<Vec<String>> {
    resources::names(root, &format!("{FOLDER}/{graph}"), SNAPSHOT, false)
}

fn snapshot(graph: &str, version: &str) -> Result<String> {
    validate(graph)?;
    validate(version)?;
    Ok(format!("{FOLDER}/{graph}/{version}{SNAPSHOT}"))
}

pub(super) fn working<'a>(root: &'a Path, graph: &str) -> Result<Resource<'a>> {
    let file = Resource::open(root, path(graph)?)?;
    let saved = names(root)?;
    ensure!(
        file.current().is_some() && saved.iter().any(|name| name == graph),
        missing_graph(graph, &saved)
    );
    Ok(file)
}

fn missing_graph(graph: &str, names: &[String]) -> Error {
    let hint = if let Some(name) = names.iter().find(|name| name.eq_ignore_ascii_case(graph)) {
        format!("Use the exact graph name `{name}`.")
    } else if names.is_empty() {
        "This project has no graphs.".to_owned()
    } else {
        let examples = &names[..names.len().min(5)];
        format!("Available graph names include {}.", examples.join(", "))
    };
    Error::not_found(format!("Unknown graph `{graph}`. {hint}"))
}

pub(super) fn open<'a>(root: &'a Path, graph: &str, version: Option<&str>) -> Result<Resource<'a>> {
    let Some(label) = version else { return working(root, graph) };
    let path = snapshot(graph, label)?;
    ensure!(
        names(root)?.iter().any(|name| name == graph)
            && versions(root, graph)?.iter().any(|v| v == label),
        Error::not_found(format!("Unknown revision {label} of {graph}"))
    );
    let file = Resource::open_gzip(root, path)?;
    ensure!(file.current().is_some(), Error::not_found("The selected revision was removed"));
    Ok(file)
}

pub(super) fn create(root: &Path, name: &str, body: &str) -> Result<()> {
    let file = Resource::open(root, path(name)?)?;
    ensure!(
        file.current().is_none() && !names(root)?.iter().any(|n| n.eq_ignore_ascii_case(name)),
        Error::already_exists(format!("Graph {name} already exists"))
    );
    file.save(body)
}

pub(super) fn archive(root: &Path, graph: &str, name: &str, body: &str) -> Result<u64> {
    let path = snapshot(graph, name)?;
    let file = Resource::open_gzip(root, &path)?;
    ensure!(
        file.current().is_none()
            && !versions(root, graph)?.iter().any(|n| n.eq_ignore_ascii_case(name)),
        Error::already_exists(format!("Revision {name} already exists"))
    );
    file.save(body)?;
    Ok(root.join(path).metadata()?.len())
}
