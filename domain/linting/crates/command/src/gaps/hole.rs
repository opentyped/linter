use std::{
    cmp::Ordering,
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use graph::File;
use spec::{
    Layers,
    layer::{Chain, Instance},
};

use super::{directories::Directories, section::Section};

/// Where the spec has no layer for a file: outside all layers, or in a layer that has layers inside it, but in
/// none of them.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Hole {
    /// In no layer at all.
    Outside,
    /// In the layer of this chain, and in none inside it.
    Inside(Chain),
}

impl Hole {
    /// Where `layers` have no place for a file in `places`; nothing when they have one.
    fn of(layers: Layers, places: &[Instance]) -> Option<Self> {
        let Some(chain) = places.last().map(Instance::chain) else { return Some(Self::Outside) };
        let layer = layers.get(&chain)?;
        (!layer.inner().is_empty()).then_some(Self::Inside(chain))
    }

    /// A section for each hole in `layers` that some of `files` are in, each with its places, outside first: those
    /// files, a directory standing for its files where every one of `all` in it is in that hole.
    pub(super) fn sections(
        layers: Layers,
        files: &[(&File, &[Instance])],
        all: &[File],
    ) -> Vec<Section> {
        let mut holes: BTreeMap<Self, Vec<&str>> = BTreeMap::new();
        for (file, places) in files {
            if let Some(hole) = Self::of(layers, places) {
                holes.entry(hole).or_default().push(&file.path);
            }
        }
        if holes.is_empty() {
            return Vec::new();
        }
        // Include the spec and lock here so an uncovered note cannot stand for all of .stopslop.
        let directories = Directories::count(all.iter().map(|file| file.path.as_str()));
        holes
            .into_iter()
            .map(|(hole, chosen)| Section::new(hole.to_string(), directories.fold(&chosen)))
            .collect()
    }
}

/// Outside first, and then by the names of the layers as they are written: `apps/page`.
impl Ord for Hole {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Inside(one), Self::Inside(other)) => written(one).cmp(written(other)),
            _ => matches!(self, Self::Inside(_)).cmp(&matches!(other, Self::Inside(_))),
        }
    }
}

impl PartialOrd for Hole {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// As a section of the gaps is titled.
impl Display for Hole {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Outside => f.write_str("in no layer"),
            Self::Inside(chain) => write!(f, "in `{chain}`, and in no layer inside it"),
        }
    }
}

/// The characters of `chain` as it is written, `apps/page`, one at a time: its text, without making one.
fn written(chain: &Chain) -> impl Iterator<Item = char> {
    let names = chain.names().iter().enumerate();
    names.flat_map(|(at, name)| (at > 0).then_some('/').into_iter().chain(name.as_str().chars()))
}

#[cfg(test)]
mod tests {
    use spec::Name;

    use super::Hole;

    #[test]
    fn outside_first_then_by_the_names_as_written() {
        let inside = |names: &[&str]| Hole::Inside(names.iter().copied().map(Name::from).collect());
        let mut holes =
            [inside(&["ui", "x"]), inside(&["ui-kit"]), Hole::Outside, inside(&["api"])];
        holes.sort();
        assert_eq!(
            holes.map(|hole| hole.to_string()),
            [
                "in no layer",
                "in `api`, and in no layer inside it",
                "in `ui-kit`, and in no layer inside it",
                "in `ui/x`, and in no layer inside it",
            ]
        );
    }
}
