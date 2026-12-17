use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use arch::{Arch, located};
use index::Index;
use spec::place;
use store::file;

/// How many directories of a part are named.
const NAMED: usize = 12;

/// The parts of a codebase, each in words: the innermost layers of its spec, or, where there is none, the
/// directories at the top.
pub(crate) fn parts(arch: Option<&Arch>, index: &Index) -> Result<Vec<String>> {
    let Some(arch) = arch else {
        let files = file::db::under(&index.store, "")?;
        let files = files.iter().filter(|file| !file.test && file.language.is_some());
        let tops: BTreeSet<Option<&str>> =
            files.map(|file| Some(file.path.split_once('/')?.0)).collect();
        let part = |top: Option<&str>| match top {
            Some(top) => format!("what is in `{top}`"),
            None => "the files in no directory, at `.`".to_owned(),
        };
        return Ok(tops.into_iter().map(part).collect());
    };
    let project = arch.project(&arch.kept.locked()?)?;
    let mut layers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // What has no code has nothing to be looked at.
    let code = project.graph.files.iter().filter(|file| !file.test && file.language.is_some());
    for file in code {
        let places = place(&project.spec.layers, located(file));
        let names: Vec<&str> = places.iter().map(|place| place.layer.as_str()).collect();
        // What has no layer is somebody's too.
        let at = places.last().map_or(&file.path, |last| &last.instance);
        layers.entry(names.join("/")).or_default().insert(at.clone());
    }
    let part = |(name, at): (String, BTreeSet<String>)| {
        let more = at.len().saturating_sub(NAMED);
        let more = if more > 0 { format!(" and {more} more like these") } else { String::new() };
        let at: Vec<String> = at.iter().take(NAMED).map(|at| format!("`{at}`")).collect();
        let what = if name.is_empty() {
            "what `no layer` has".to_owned()
        } else {
            format!("the layer `{name}`")
        };
        format!("{what}, which is {}{more}", at.join(", "))
    };
    Ok(layers.into_iter().map(part).collect())
}
