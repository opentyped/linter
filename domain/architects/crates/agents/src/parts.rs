use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use arch::{Arch, located};
use index::Index;
use spec::place;
use store::file;

/// How many directories of a part are named.
const NAMED: usize = 12;

/// A part of a codebase, for one to look at while others look at the rest.
pub(crate) struct Part {
    /// What it is called: the layers it is in, or the directory at the top; `.` for what is in none.
    pub(crate) name: String,
    /// It in words.
    pub(crate) says: String,
    /// The paths of its files.
    pub(crate) files: Vec<String>,
}

impl Part {
    /// The code in `directory`, as one part; none when it has none.
    pub(crate) fn directory(index: &Index, directory: &str) -> Result<Option<Self>> {
        let directory = directory.trim_end_matches('/');
        let files = file::db::under(&index.store, directory)?;
        let files: Vec<String> = files
            .iter()
            .filter(|file| !file.test && file.language.is_some())
            .map(|file| file.path.clone())
            .collect();
        let says = format!("what is in `{directory}`");
        Ok((!files.is_empty()).then(|| Self { name: directory.to_owned(), says, files }))
    }
}

/// The parts of a codebase: the innermost layers of its spec, or, where there is none, the directories at the
/// top.
pub(crate) fn parts(arch: Option<&Arch>, index: &Index) -> Result<Vec<Part>> {
    let Some(arch) = arch else {
        let files = file::db::under(&index.store, "")?;
        let files = files.iter().filter(|file| !file.test && file.language.is_some());
        let mut tops: BTreeMap<Option<&str>, Vec<String>> = BTreeMap::new();
        for file in files {
            let top = file.path.split_once('/').map(|(top, _)| top);
            tops.entry(top).or_default().push(file.path.clone());
        }
        let part = |(top, files): (Option<&str>, Vec<String>)| {
            let name = top.unwrap_or(".").to_owned();
            let says = top.map_or_else(
                || "the files in no directory, at `.`".to_owned(),
                |top| format!("what is in `{top}`"),
            );
            Part { name, says, files }
        };
        return Ok(tops.into_iter().map(part).collect());
    };
    let project = arch.project(&arch.kept.locked()?)?;
    let mut layers: BTreeMap<String, (BTreeSet<String>, Vec<String>)> = BTreeMap::new();
    // What has no code has nothing to be looked at.
    let code = project.graph.files.iter().filter(|file| !file.test && file.language.is_some());
    for file in code {
        let places = place(&project.spec.layers, located(file));
        let names: Vec<&str> = places.iter().map(|place| place.layer.as_str()).collect();
        // What has no layer is somebody's too.
        let at = places.last().map_or(&file.path, |last| &last.instance);
        let (instances, files) = layers.entry(names.join("/")).or_default();
        instances.insert(at.clone());
        files.push(file.path.clone());
    }
    let part = |(name, (at, files)): (String, (BTreeSet<String>, Vec<String>))| {
        let more = at.len().saturating_sub(NAMED);
        let more = if more > 0 { format!(" and {more} more like these") } else { String::new() };
        let at: Vec<String> = at.iter().take(NAMED).map(|at| format!("`{at}`")).collect();
        let what = if name.is_empty() {
            "what `no layer` has".to_owned()
        } else {
            format!("the layer `{name}`")
        };
        let says = format!("{what}, which is {}{more}", at.join(", "));
        Part { name: if name.is_empty() { ".".to_owned() } else { name }, says, files }
    };
    Ok(layers.into_iter().map(part).collect())
}
