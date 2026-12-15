//! A folder or layer in signatures.

use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use graph::File;
use host::located;
use repo::{Project, Repo};
use spec::place;

/// Whether what is at a path is to be shown.
pub(crate) type Sees<'a> = &'a dyn Fn(&str) -> bool;

/// Refuses what is called `name`, at `path`, to who is not to see it.
pub(crate) fn may_see(sees: Sees, path: &str, name: &str) -> Result<()> {
    ensure!(sees(path), "`{name}` is not for you to see");
    Ok(())
}

/// The most an agent is answered: of more at once it would be given a part, and not know.
pub(crate) const MOST: usize = 80_000;

/// What the files at `at` declare: a file, a directory, a layer by its name, or all. More than
/// `most` letters are refused, with how much there is of each part.
pub(crate) fn answer(
    repo: &Repo,
    at: Option<&str>,
    public: bool,
    most: Option<usize>,
    sees: Sees,
) -> Result<String> {
    let project = repo.project(&repo.locked()?)?;
    let files = match at.map(str::trim).filter(|at| !at.is_empty()) {
        Some(at) => within(repo, &project, at)?,
        None => project.graph.files.iter().collect(),
    };
    let outlines = files
        .into_iter()
        .filter(|file| !file.test && sees(&file.path))
        .filter_map(|file| Some((file.path.as_str(), project.graph.outline(file, public)?)));
    let outlines: Vec<(&str, String)> = outlines.collect();
    ensure!(!outlines.is_empty(), "nothing is declared there");
    let size = outlines.iter().map(|(_, text)| text.len()).sum();
    ensure!(most.is_none_or(|most| size <= most), "{}", too_much(&outlines, size, public));
    Ok(outlines.into_iter().map(|(_, text)| text).collect())
}

/// The files at `at`: in that directory, or else in the layer of that name.
fn within<'a>(repo: &Repo, project: &'a Project, at: &str) -> Result<Vec<&'a File>> {
    let files = project.graph.files.iter();
    if let Ok(path) = repo.existing(at) {
        let below = if path.is_empty() { String::new() } else { format!("{path}/") };
        let is = |file: &&File| file.path == path || file.path.starts_with(&below);
        return Ok(files.filter(is).collect());
    }
    let wanted: Vec<&str> = at.split('/').collect();
    let is = |file: &&File| {
        let places = place(&project.spec.layers, located(file));
        let names: Vec<&str> = places.iter().map(|place| place.layer.as_str()).collect();
        names.starts_with(&wanted)
    };
    let files: Vec<&File> = files.filter(is).collect();
    ensure!(!files.is_empty(), "`{at}` is no path here, and no layer");
    Ok(files)
}

/// How much there is of each directory below what all of `outlines` are in, the most first.
fn too_much(outlines: &[(&str, String)], size: usize, public: bool) -> String {
    let first: Vec<&str> = outlines[0].0.split('/').collect();
    let shared = |depth: &usize| {
        let same = |(path, _): &(&str, String)| path.split('/').nth(*depth) == Some(first[*depth]);
        outlines.iter().all(same)
    };
    let depth = (0..first.len()).take_while(shared).count() + 1;
    let mut parts: BTreeMap<String, usize> = BTreeMap::new();
    for (path, text) in outlines {
        let part = path.split('/').take(depth).collect::<Vec<_>>().join("/");
        *parts.entry(part).or_default() += text.len();
    }
    let mut parts: Vec<(String, usize)> = parts.into_iter().collect();
    parts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let parts = parts.iter().map(|(part, size)| format!("  {part}: {size}"));
    let less = if public { "" } else { ", or only what is public" };
    format!(
        "that is {size} letters, too many to read at once: ask for a part of it{less}\n{}",
        parts.collect::<Vec<_>>().join("\n")
    )
}
