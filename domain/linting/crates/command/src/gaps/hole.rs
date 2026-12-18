use std::{
    cmp::Ordering,
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use arch::locate;
use graph::File;
use spec::{Chain, Layers};

use super::{entry::Entry, section::Section};

/// Where the spec has no layer for a file: at the top, or in a layer that has layers inside it, but in none of
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Hole {
    /// In no layer.
    Top,
    /// In the layer of this chain, and in none inside it.
    Inside(Chain),
}

impl Hole {
    /// Where `layers` have no place for `file`; nothing when they have one.
    fn of(layers: Layers, file: &File) -> Option<Self> {
        let chain: Chain =
            layers.place(&locate(file)).into_iter().map(|place| place.layer).collect();
        if chain.names().is_empty() {
            return Some(Self::Top);
        }
        let layer = layers.get(&chain)?;
        (!layer.inner().is_empty()).then_some(Self::Inside(chain))
    }

    /// A section for each hole in `layers` that some of `files` are in, the top first: those files, a directory
    /// standing for its files where all of them are in that hole.
    pub(super) fn sections(layers: Layers, files: &[&File]) -> Vec<Section> {
        let mut holes: BTreeMap<Self, Vec<&str>> = BTreeMap::new();
        for file in files {
            if let Some(hole) = Self::of(layers, file) {
                holes.entry(hole).or_default().push(&file.path);
            }
        }
        let all: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
        holes
            .into_iter()
            .map(|(hole, chosen)| Section::new(hole.to_string(), Entry::fold(&chosen, &all)))
            .collect()
    }
}

/// The top first, and then by the names of the layers, as they are written: `apps/page`.
impl Ord for Hole {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Top, Self::Top) => Ordering::Equal,
            (Self::Top, Self::Inside(_)) => Ordering::Less,
            (Self::Inside(_), Self::Top) => Ordering::Greater,
            (Self::Inside(one), Self::Inside(other)) => one.to_string().cmp(&other.to_string()),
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
            Self::Top => f.write_str("in no layer"),
            Self::Inside(chain) => write!(f, "in `{chain}`, and in no layer inside it"),
        }
    }
}
