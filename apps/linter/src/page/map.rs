//! The map of a repository, which the page reads once a load. `ui/src/repo/map.ts` is written
//! from its types.

use std::collections::HashMap;

use anyhow::Result;
use arch::{Arch, Linter};
use graph::Ties;
use host::{Layout, Repository};
use serde::Serialize;
use spec::{Layers, layer::Chain};
use ts_rs::TS;

/// The map of a repository: its files, where they belong and what they use.
#[derive(Serialize, TS)]
pub(crate) struct Map {
    name: String,
    /// As the spec has them, the most generic first.
    layers: Vec<String>,
    files: Vec<File>,
    /// From, to, how often, whether it is that very file: flat, for there are many.
    links: Vec<usize>,
}

/// A file with code.
#[derive(Serialize, TS)]
struct File {
    path: String,
    lines: u32,
    test: bool,
    /// Each layer it is in, outermost first, and which of its directories.
    places: Vec<(String, String)>,
    cluster: Option<usize>,
}

impl Map {
    /// The map of the repository of `arch`.
    pub(crate) fn of(arch: &Arch) -> Result<Self> {
        let Repository { root, spec, graph, .. } = Linter::locked(arch)?.repository()?;
        let ties = Ties::of(&graph);
        let clusters = ties.clusters(&graph)?;
        let mut cluster_of = HashMap::new();
        for (at, cluster) in clusters.iter().enumerate() {
            cluster_of.extend(cluster.iter().map(|path| (*path, at)));
        }
        // The page counts files from 0: only those with code.
        let code = |at: &usize| {
            let file = &graph.files[*at];
            file.language.is_some() && !file.declarations.is_empty()
        };
        let shown: Vec<usize> = (0..graph.files.len()).filter(code).collect();
        let number: HashMap<u32, usize> =
            shown.iter().enumerate().map(|(at, file)| (*file as u32, at)).collect();
        let layout = Layout::new(&spec, &graph);
        let file = |at: &usize| {
            let file = &graph.files[*at];
            let places = layout.of(*at as u32).iter();
            File {
                path: file.path.clone(),
                lines: graph.declarations_of(file)[0].syntax.size(),
                test: file.test,
                places: places
                    .map(|place| (place.layer.to_string(), place.path.to_string()))
                    .collect(),
                cluster: cluster_of.get(file.path.as_str()).copied(),
            }
        };
        let links = ties.iter().filter_map(|tie| {
            let (from, to) = (*number.get(&tie.from)?, *number.get(&tie.to)?);
            Some([from, to, tie.count as usize, usize::from(tie.sure)])
        });
        let name = root.file_name().map(|name| name.to_string_lossy().into_owned());
        Ok(Self {
            name: name.unwrap_or_default(),
            layers: names(spec.layers()),
            files: shown.iter().map(file).collect(),
            links: links.flatten().collect(),
        })
    }
}

/// The names of `layers` and those inside them, as the spec has them, each with those around it.
fn names(layers: Layers) -> Vec<String> {
    let name = |(chain, _): (Chain, _)| {
        chain.names().iter().map(ToString::to_string).collect::<Vec<_>>().join(" / ")
    };
    layers.all().into_iter().map(name).collect()
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use host::{Finding, Report};
    use ts_rs::{Config, TS as _};

    use super::{File, Map};

    /// Writes `types` to the page's `repo/{name}.ts`, and says whether they were so already.
    fn written(name: &str, types: &[String]) -> anyhow::Result<bool> {
        let types: Vec<String> = types.iter().map(|one| format!("\nexport {one}\n")).collect();
        let text = format!(
            "// Written by the tests of `linter`, from its Rust types.\n{}",
            types.concat()
        );
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("ui/src/repo/{name}.ts"));
        let before = fs::read_to_string(&path).unwrap_or_default();
        fs::write(&path, &text)?;
        Ok(before == text)
    }

    #[test]
    fn the_page_knows_what_it_reads() -> anyhow::Result<()> {
        let config = Config::new().with_large_int("number");
        let map = written("map", &[File::decl(&config), Map::decl(&config)])?;
        let report = written("report", &[Finding::decl(&config), Report::decl(&config)])?;
        assert!(map && report, "they were old, and are written anew: build the page again");
        Ok(())
    }
}
