use crate::{instance::Instance, path::Path};

/// A file to be placed in layers, of one of two kinds.
#[derive(Clone, Debug)]
pub enum File {
    /// One that is only itself.
    Plain(Path),
    /// One that is also the directory of its stem: `api.rs` is what `api/` holds.
    Stem(Path),
}

impl File {
    /// Its path.
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            Self::Plain(path) | Self::Stem(path) => path,
        }
    }

    /// Where a layer may hold it, the shortest first: each directory it is in, then the directory of its stem
    /// when it is one with that, then itself. A file of no path has none.
    pub(crate) fn instances(&self) -> Vec<Instance> {
        let path = self.path();
        if path.is_root() {
            return Vec::new();
        }
        let directory = |directory: Path| Instance {
            below: path.below(&directory),
            tried: directory.clone(),
            path: directory,
        };
        let mut all: Vec<Instance> = path.directories().map(directory).collect();
        let own = match self {
            Self::Plain(_) => path.clone(),
            Self::Stem(_) => {
                let stem = path.stem();
                all.push(Instance { tried: stem.clone(), path: stem.clone(), below: None });
                stem
            }
        };
        all.push(Instance { tried: path.clone(), path: own, below: None });
        all
    }

    /// The same kind of file, at its path below `instance`; nothing when it is the instance itself.
    pub(crate) fn within(&self, instance: &Instance) -> Option<Self> {
        let below = instance.below.clone()?;
        Some(match self {
            Self::Plain(_) => Self::Plain(below),
            Self::Stem(_) => Self::Stem(below),
        })
    }
}
