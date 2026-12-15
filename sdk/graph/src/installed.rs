//! Code that was installed or built, not written here: scanning it would take the time of all
//! of it, to say what is wrong with somebody else's.

use std::{collections::BTreeSet, path::Path, sync::Arc};

use anyhow::{Result, bail};

use lang::Language;

use crate::module::within;

/// Refuses `paths`, under `root`, that have installed code among them.
pub(crate) fn refuse(root: &Path, paths: &[String], languages: &[Arc<Language>]) -> Result<()> {
    let marks: BTreeSet<&str> = languages
        .iter()
        .flat_map(|language| language.installed().iter().map(String::as_str))
        .collect();
    let above =
        |path: &'_ String| -> Vec<usize> { path.match_indices('/').map(|it| it.0).collect() };
    let directories: BTreeSet<&str> =
        paths.iter().flat_map(|path| above(path).into_iter().map(|end| &path[..end])).collect();
    // The mark itself may be one Git ignores: it is looked for on disk.
    let is = |directory: &&str| marks.iter().any(|mark| is_marked(root, directory, mark));
    let mut found: Vec<&str> = Vec::new();
    for directory in directories.into_iter().filter(is) {
        // One inside another goes with it.
        if !found.iter().any(|outer| within(outer, directory)) {
            found.push(directory);
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let tell = |directory: &&str| {
        let count = paths.iter().filter(|path| within(directory, path)).count();
        format!("  {directory}: {count} files")
    };
    let more = found.len().saturating_sub(TOLD);
    let more = if more > 0 { format!("\n  and {more} more") } else { String::new() };
    bail!(
        "this is installed or built, not written here, so nothing was checked:\n{}{more}\n\
         have .gitignore leave it out, or where it is committed, arch.spec: \
         ignore \"<directory>/**\" reason=\"<why>\"",
        found.iter().take(TOLD).map(tell).collect::<Vec<_>>().join("\n")
    )
}

/// How many directories are told: a vendored dependency may be one each.
const TOLD: usize = 10;

/// Whether `directory` is what `mark` is about: `deps` is one of that name, `deps/list.txt` one
/// of that name with that file in it, `*/deps.txt` any with it.
fn is_marked(root: &Path, directory: &str, mark: &str) -> bool {
    let (name, file) = mark.split_once('/').map_or((mark, None), |(name, file)| (name, Some(file)));
    let is = name == "*" || directory.rsplit('/').next() == Some(name);
    is && file.is_none_or(|file| root.join(directory).join(file).is_file())
}
