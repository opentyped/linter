//! What the page shows.

use std::collections::HashMap;

use anyhow::Result;
use repo::{Finding, Project, Repo};
use serde_json::{Value, json};
use spec::{Layer, place};

/// The files of `repo`, where they belong and what they use.
pub(crate) fn map(repo: &Repo) -> Result<Value> {
    let Project { root, spec, graph, .. } = repo.project(&repo.locked()?)?;
    let clusters = graph.clusters();
    let mut cluster_of = HashMap::new();
    for (at, cluster) in clusters.iter().enumerate() {
        cluster_of.extend(cluster.files.iter().map(|path| (*path, at)));
    }
    // The page counts files from 0: only those with code.
    let shown = (0..graph.files.len()).filter(|at| graph.files[*at].language.is_some());
    let shown: Vec<usize> = shown.filter(|at| !graph.files[*at].nodes.is_empty()).collect();
    let number: HashMap<u32, usize> =
        shown.iter().enumerate().map(|(at, file)| (*file as u32, at)).collect();
    let file = |file: &usize| {
        let file = &graph.files[*file];
        let places = place(&spec.layers, &file.path).into_iter();
        json!({
            "path": file.path,
            "lines": graph.nodes_of(file)[0].span.lines(),
            "test": file.test,
            "places": places.map(|place| [place.layer, place.instance]).collect::<Vec<_>>(),
            "cluster": cluster_of.get(file.path.as_str()),
        })
    };
    // Flat, for there are many: from, to, how often, whether it is that very file.
    let links = graph.links().into_iter().filter_map(|link| {
        let (from, to) = (*number.get(&link.from)?, *number.get(&link.to)?);
        Some([from, to, link.count as usize, usize::from(link.sure)])
    });
    Ok(json!({
        "name": root.file_name().map(|name| name.to_string_lossy()),
        "layers": names(&spec.layers, ""),
        "files": shown.iter().map(file).collect::<Vec<_>>(),
        "links": links.flatten().collect::<Vec<_>>(),
    }))
}

/// What is wrong in `repo`, what is new first.
pub(crate) fn problems(repo: &Repo) -> Result<Value> {
    let mut findings = repo.check(&repo.locked()?)?.findings;
    if let Some(seen) = repo.seen()? {
        seen.know(&mut findings);
    }
    let new = findings.findings.iter().map(|found| (found, true));
    let known = findings.known.iter().map(|found| (found, false));
    let problem = |(found, new): (&Finding, bool)| {
        json!({
            "path": found.path, "line": found.line, "rule": found.rule,
            "message": found.message, "hint": found.hint, "new": new,
        })
    };
    Ok(new.chain(known).map(problem).collect())
}

/// The names of `layers` and those inside them, as the spec has them, under `around`.
fn names(layers: &[Layer], around: &str) -> Vec<String> {
    let of = |layer: &Layer| {
        let name = format!("{around}{}", layer.name);
        let inside = names(&layer.layers, &format!("{name} / "));
        std::iter::once(name).chain(inside).collect::<Vec<_>>()
    };
    layers.iter().flat_map(of).collect()
}
