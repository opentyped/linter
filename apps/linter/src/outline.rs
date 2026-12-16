//! A folder or layer in signatures.

use std::{cmp::Reverse, collections::BTreeMap};

use anyhow::{Result, ensure};
use graph::{File, Outline};
use host::located;
use repo::{Project, Repo};
use spec::place;

/// Whether what is at a path is to be shown.
pub(crate) type Sees<'a> = &'a dyn Fn(&str) -> bool;

/// What says how much there is that is not shown to who asks.
pub(crate) const HIDDEN: &str = "not for you to see";

/// Refuses what is called `name`, at `path`, to who is not to see it.
pub(crate) fn may_see(sees: Sees, path: &str, name: &str) -> Result<()> {
    ensure!(sees(path), "`{name}` is {HIDDEN}");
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
    let project = repo.project(&repo.kept.locked()?)?;
    let files = match at.map(str::trim).filter(|at| !at.is_empty()) {
        Some(at) => within(repo, &project, at)?,
        None => project.graph.files.iter().collect(),
    };
    let outlines =
        files.into_iter().filter(|file| !file.test && sees(&file.path)).filter_map(|file| {
            Some((file.path.as_str(), Outline(&project.graph).outline(file, public)?))
        });
    let outlines: Vec<(&str, String)> = outlines.collect();
    ensure!(!outlines.is_empty(), "nothing is declared there");
    let size = outlines.iter().map(|(_, text)| text.len()).sum();
    ensure!(most.is_none_or(|most| size <= most), "{}", too_much(&outlines, size, public));
    Ok(outlines.into_iter().map(|(_, text)| text).collect())
}

/// The files at `at`: in that directory, or else in the layer of that name.
fn within<'a>(repo: &Repo, project: &'a Project, at: &str) -> Result<Vec<&'a File>> {
    let files = project.graph.files.iter();
    if let Ok(path) = repo.folder.existing(at) {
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

/// Each of `counts`, the most first, and then by name.
pub(crate) fn most<T: Ord>(counts: BTreeMap<T, usize>) -> Vec<(T, usize)> {
    let mut counts: Vec<(T, usize)> = counts.into_iter().collect();
    // As they are by name already, those that are as many stay so.
    counts.sort_by_key(|(_, count)| Reverse(*count));
    counts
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
    let parts = most(parts);
    let parts = parts.iter().map(|(part, size)| format!("  {part}: {size}"));
    let less = if public { "" } else { ", or only what is public" };
    format!(
        "that is {size} letters, too many to read at once: ask for a part of it{less}\n{}",
        parts.collect::<Vec<_>>().join("\n")
    )
}
