//! The text of the files of a project, read all at once for the documents of its declarations and its mentions.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};

use crate::{File, Graph};

/// What `each` makes of the text of every file of `graph` that `wanted` says, all read at once from
/// under `root`, as text even where it is not UTF-8.
///
/// # Errors
///
/// When one cannot be read: the first, the same one every time.
pub(crate) fn read<T: Send>(
    graph: &Graph,
    root: &Path,
    wanted: impl Fn(&File) -> bool + Sync,
    each: impl Fn(&File, &str) -> Vec<T> + Sync,
) -> Result<Vec<T>> {
    let read = |file: &File| -> Result<Vec<T>> {
        if !wanted(file) {
            return Ok(Vec::new());
        }
        let text = fs::read(root.join(&file.path)).with_context(|| file.path.clone())?;
        Ok(each(file, &String::from_utf8_lossy(&text)))
    };
    let read: Vec<_> = graph.files.par_iter().map(read).collect();
    let mut all = Vec::new();
    for made in read {
        all.extend(made?);
    }
    Ok(all)
}
