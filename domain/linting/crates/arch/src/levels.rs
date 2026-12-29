//! Dependency rows for the parts of a project that declare their generality.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, anyhow};
use graph::{FileId, Ties};
use host::Repository;
use pathfinding::prelude::{strongly_connected_components, topological_sort_into_groups};
use spec::{
    Layers,
    layer::{Chain, Instance, Level, Places},
};

/// One declared layer or concrete directory matched by a layer pattern.
pub struct Unit {
    /// Layer name or directory matched by a wildcard.
    pub name: String,
    /// Path in the spec, shared by instances of the same layer.
    pub chain: Chain,
    /// Purpose stated in the spec, empty if unspecified.
    pub description: String,
    /// Declared generality, absent for unclassified code.
    pub level: Option<Level>,
    /// Row from the bottom. A cycle occupies a single row.
    pub rank: usize,
    /// Non-test source files in this unit.
    pub files: Vec<FileId>,
    /// Distinct direct dependencies by position in the same list of units.
    pub uses: BTreeSet<usize>,
}

/// Group non-test source by its nearest explicit level. A nested layer without a
/// level refines its parent's checks without splitting the parent on the map.
///
/// # Errors
/// Returns an error if the condensed dependency graph cannot be ordered.
pub fn units(repo: &Repository, places: &Places, ties: &Ties) -> Result<Vec<Unit>> {
    let (mut units, owners) = Unit::group(repo, places);
    for tie in ties.iter() {
        if let (Some(from), Some(to)) = (owners[tie.from.index()], owners[tie.to.index()])
            && from != to
        {
            units[from].uses.insert(to);
        }
    }
    Unit::order(&mut units)?;
    Ok(units)
}

impl Unit {
    fn group(repo: &Repository, places: &Places) -> (Vec<Self>, Vec<Option<usize>>) {
        let layers = repo.spec.layers();
        let mut keys = BTreeMap::new();
        let mut units = Vec::new();
        let mut owners = vec![None; repo.graph.files.len()];
        for (i, file) in repo.graph.files.iter().enumerate() {
            if file.test || !file.has_code() {
                continue;
            }
            let path = places.get(&file.path).unwrap_or_default();
            let key = Boundary::of(layers, path);
            let owner = *keys.entry(key).or_insert_with_key(|boundary| {
                units.push(boundary.unit(layers));
                units.len() - 1
            });
            units[owner].files.push(FileId::from(i as u32));
            owners[i] = Some(owner);
        }
        (units, owners)
    }

    fn order(units: &mut [Self]) -> Result<()> {
        let mut bands = BTreeMap::<_, Vec<usize>>::new();
        for (id, unit) in units.iter().enumerate() {
            bands.entry(unit.level).or_default().push(id);
        }
        let mut rank = 0;
        for members in bands.values() {
            rank = Band::new(units, members).assign(units, rank)?;
        }
        Ok(())
    }
}

// Dependencies can move a unit within its level. A wrong-way edge to a higher
// level must remain visible, so it never changes the order between levels.
struct Band {
    groups: Vec<Vec<usize>>,
    consumers: Vec<Vec<usize>>,
}

impl Band {
    fn new(units: &[Unit], members: &[usize]) -> Self {
        let peers = |&id: &usize| {
            units[id].uses.iter().copied().filter(move |&to| units[id].level == units[to].level)
        };
        let groups = strongly_connected_components(members, peers);
        let mut group = vec![0; units.len()];
        for (index, cycle) in groups.iter().enumerate() {
            for &id in cycle {
                group[id] = index;
            }
        }
        let mut consumers = vec![Vec::new(); groups.len()];
        for &id in members {
            for to in peers(&id) {
                if group[id] != group[to] {
                    consumers[group[to]].push(group[id]);
                }
            }
        }
        Self { groups, consumers }
    }

    fn assign(self, units: &mut [Unit], mut rank: usize) -> Result<usize> {
        let Self { groups, consumers } = self;
        let ids = (0..groups.len()).collect::<Vec<_>>();
        let rows = topological_sort_into_groups(&ids, |&i| consumers[i].iter().copied()).map_err(
            |(_, blocked)| anyhow!("could not rank {} dependency groups", blocked.len()),
        )?;
        for row in rows {
            for id in row.into_iter().flat_map(|i| &groups[i]) {
                units[*id].rank = rank;
            }
            rank += 1;
        }
        Ok(rank)
    }
}

#[derive(Default, PartialEq, Eq, PartialOrd, Ord)]
struct Boundary {
    chain: Chain,
    directory: String,
    name: String,
}

impl Boundary {
    fn of(layers: Layers<'_>, path: &[Instance]) -> Self {
        let explicit = path.iter().rposition(|instance| {
            layers.get(&instance.chain()).and_then(|layer| layer.description()?.level()).is_some()
        });
        let boundary = explicit.map_or(path, |i| &path[..=i]);
        let Some(unit) = boundary.last() else {
            return Self { name: "Unassigned".to_owned(), ..Self::default() };
        };
        let directory = boundary.iter().rev().find(|i| i.wildcard).map_or("", |i| i.path.as_str());
        let name = if unit.wildcard {
            directory.rsplit('/').next().unwrap_or(directory)
        } else {
            unit.layer.as_str()
        };
        Self { chain: unit.chain(), directory: directory.to_owned(), name: name.to_owned() }
    }

    fn unit(&self, layers: Layers<'_>) -> Unit {
        let layer = layers.get(&self.chain);
        let description = layer.and_then(spec::Layer::description);
        Unit {
            name: self.name.clone(),
            chain: self.chain.clone(),
            description: description.map_or("", |d| d.what()).to_owned(),
            level: layer.and_then(spec::Layer::level),
            files: Vec::new(),
            rank: 0,
            uses: BTreeSet::new(),
        }
    }
}
