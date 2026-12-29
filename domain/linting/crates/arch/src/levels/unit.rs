use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, anyhow};
use graph::FileId;
use host::Repository;
use pathfinding::prelude::{strongly_connected_components, topological_sort_into_groups};
use spec::{
    Layers,
    layer::{Chain, Instance, Level, Places},
};

/// One declared layer or concrete directory matched by a layer pattern.
#[derive(Default)]
pub struct Unit {
    /// Which part of the project this row describes.
    pub boundary: Boundary,
    /// Purpose, if the unit has a description in the spec.
    pub description: Option<String>,
    /// Declared generality, absent for unclassified code.
    pub level: Option<Level>,
    /// Row from the bottom. A cycle occupies a single row.
    pub rank: usize,
    /// Non-test source files in this unit.
    pub files: Vec<FileId>,
    /// Distinct direct dependencies by position in the same list of units.
    pub uses: BTreeSet<usize>,
    /// Folders and files in this unit, with sibling-local ranks and dependencies.
    pub parts: Vec<Self>,
}

impl Unit {
    pub(super) fn part(&self, name: &str, files: &[FileId]) -> Self {
        Self {
            boundary: Boundary {
                name: name.into(),
                chain: self.boundary.chain.clone(),
                instance: None,
            },
            level: self.level,
            files: files.to_vec(),
            ..Self::default()
        }
    }

    pub(super) fn group(repo: &Repository, places: &Places) -> Vec<Self> {
        let layers = repo.spec.layers();
        let mut keys = BTreeMap::new();
        let mut units = Vec::new();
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
        }
        units
    }

    pub(super) fn order(units: &mut [Self]) -> Result<()> {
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
    consumers: Vec<BTreeSet<usize>>,
}

impl Band {
    fn new(units: &[Unit], members: &[usize]) -> Self {
        let peers = |&id: &usize| {
            units[id].uses.iter().copied().filter(move |&to| units[id].level == units[to].level)
        };
        let groups = strongly_connected_components(members, peers);
        let mut consumers = vec![BTreeSet::new(); groups.len()];
        let membership = Self::membership(&groups, units.len());
        for &caller in members {
            let from = membership[caller];
            for target in peers(&caller).map(|id| membership[id]).filter(|&id| id != from) {
                consumers[target].insert(from);
            }
        }
        Self { groups, consumers }
    }

    // Only members of this level have a group. Cross-level edges are filtered before lookup.
    fn membership(groups: &[Vec<usize>], count: usize) -> Vec<usize> {
        let mut membership = vec![usize::MAX; count];
        for (index, group) in groups.iter().enumerate() {
            for &id in group {
                membership[id] = index;
            }
        }
        membership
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

/// A named layer or one of its concrete parts, independent of file order.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Boundary {
    /// Path of layer names in the spec.
    pub chain: Chain,
    /// Concrete wildcard match, when this layer occurs in more than one place.
    pub instance: Option<String>,
    /// Layer name, folder or file shown among siblings.
    pub name: String,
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
        Self {
            chain: unit.chain(),
            instance: (!directory.is_empty()).then(|| directory.to_owned()),
            name: name.to_owned(),
        }
    }

    fn unit(&self, layers: Layers<'_>) -> Unit {
        let layer = layers.get(&self.chain);
        let description = layer.and_then(spec::Layer::description);
        Unit {
            boundary: self.clone(),
            description: description.map(|d| d.what().to_owned()),
            level: layer.and_then(spec::Layer::level),
            ..Unit::default()
        }
    }
}
