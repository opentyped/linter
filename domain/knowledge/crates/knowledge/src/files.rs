//! Graph names select sibling working files. Revisions live under the graph's own name.
use anyhow::{Result, ensure};
use error::Error;
use serde::Serialize;
use std::path::Path;
use store::resources::{self, Resource};
use utoipa::ToSchema;

/// Project-relative directory shared by all graphs.
pub const FOLDER: &str = ".stopslop/kg";
/// The initial graph is available before its first edit.
pub const MAIN: &str = "main";
const SUFFIX: &str = ".yaml";
const SNAPSHOT: &str = ".yaml.gz";

/// A working graph and its immutable, compressed revisions.
#[derive(Serialize, ToSchema)]
pub struct GraphEntry {
    /// Name used for graph reads and edits.
    pub name: String,
    /// Names accepted as the version for read-only access.
    pub versions: Vec<String>,
}

fn validate(name: &str) -> Result<()> {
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

/// Resolve a working graph to its tracked project path.
///
/// # Errors
/// Invalid graph name.
pub fn path(name: &str) -> Result<String> {
    validate(name)?;
    Ok(format!("{FOLDER}/{name}{SUFFIX}"))
}

fn names(root: &Path) -> Result<Vec<String>> {
    let mut names = resources::names(root, FOLDER, SUFFIX, false)?;
    names.retain(|name| name != MAIN);
    names.insert(0, MAIN.into());
    Ok(names)
}

fn versions(root: &Path, graph: &str) -> Result<Vec<String>> {
    resources::names(root, &format!("{FOLDER}/{graph}"), SNAPSHOT, false)
}

/// List graph tabs and the saved revisions for each, without decoding their contents.
///
/// # Errors
/// Unsafe or unreadable project resources.
pub fn list(root: &Path) -> Result<Vec<GraphEntry>> {
    names(root)?
        .into_iter()
        .map(|name| {
            validate(&name)?;
            let versions = versions(root, &name)?;
            Ok(GraphEntry { name, versions })
        })
        .collect()
}

fn snapshot(graph: &str, version: &str) -> Result<String> {
    validate(graph)?;
    validate(version)?;
    Ok(format!("{FOLDER}/{graph}/{version}{SNAPSHOT}"))
}

pub(super) fn working<'a>(root: &'a Path, graph: &str) -> Result<Resource<'a>> {
    let file = Resource::open(root, path(graph)?)?;
    ensure!(
        graph == MAIN
            || (file.current().is_some() && names(root)?.iter().any(|name| name == graph)),
        Error::not_found(format!("Unknown graph {graph}"))
    );
    Ok(file)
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
