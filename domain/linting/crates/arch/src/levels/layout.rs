use std::collections::HashMap;

use anyhow::Result;
use graph::{FileId, Graph, Ties};
use host::{Call, Connections, Repository};
use spec::layer::Places;

use super::unit::Unit;

/// The same dependency order for the architecture map and agent reports.
pub struct Layout<'a> {
    /// Units grouped by explicit level, each with its own local breakdown.
    pub units: Vec<Unit>,
    /// Runtime calls contribute to the order but stay separate from imports.
    pub calls: Vec<Call<'a>>,
}

impl<'a> Layout<'a> {
    /// Rank direct dependencies within their declared levels, then within each folder.
    ///
    /// # Errors
    /// If cycle condensation leaves an unordered group.
    pub fn new(repo: &'a Repository, places: &Places, ties: &Ties) -> Result<Self> {
        let calls = Connections::resolve(repo).calls;
        let mut targets = vec![Vec::new(); repo.graph.files.len()];
        for tie in ties.iter() {
            targets[tie.from.index()].push(tie.to);
        }
        for call in &calls {
            targets[call.from.index()].push(call.to);
        }
        let mut units = Unit::group(repo, places);
        let source = Source { graph: &repo.graph, targets };
        source.arrange(&mut units)?;
        Ok(Self { units, calls })
    }
}

/// Each file contributes its outgoing edges once per visible depth.
struct Source<'a> {
    graph: &'a Graph,
    targets: Vec<Vec<FileId>>,
}

impl Source<'_> {
    fn arrange(&self, units: &mut [Unit]) -> Result<()> {
        let owner: HashMap<_, _> = units
            .iter()
            .enumerate()
            .flat_map(|(i, unit)| unit.files.iter().map(move |&file| (file, i)))
            .collect();
        for (index, unit) in units.iter_mut().enumerate() {
            let targets = unit.files.iter().flat_map(|file| &self.targets[file.index()]);
            let local = targets.filter_map(|file| owner.get(file).copied());
            unit.uses.extend(local.filter(|&to| to != index));
            if unit.files.len() > 1 {
                unit.parts = self.parts(unit);
                self.arrange(&mut unit.parts)?;
            }
        }
        Unit::order(units)
    }

    // File IDs follow path order. Skip directories shared by the entire unit.
    fn parts(&self, unit: &Unit) -> Vec<Unit> {
        let path = |id: FileId| self.graph.files[id.index()].path.as_str();
        let offset =
            directory_prefix_len(path(unit.files[0]), path(unit.files[unit.files.len() - 1]));
        let name = |id| path(id)[offset..].split('/').next().unwrap_or_default();
        let groups = unit.files.chunk_by(|&left, &right| name(left) == name(right));
        groups
            .map(|files| {
                let first = files[0];
                let label = if files.len() == 1 { &path(first)[offset..] } else { name(first) };
                unit.part(label, files)
            })
            .collect()
    }
}

// Only whole directory components count. A shared stem such as "auth" is part of the name.
fn directory_prefix_len(first: &str, last: &str) -> usize {
    first
        .split('/')
        .zip(last.split('/'))
        .take_while(|(a, b)| a == b)
        .map(|(part, _)| part.len() + 1)
        .sum()
}
