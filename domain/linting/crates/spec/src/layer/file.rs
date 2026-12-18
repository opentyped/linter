use super::claim::Claim;
use crate::path::Path;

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

    /// The directory it is one with besides itself, when it is: its stem.
    #[must_use]
    pub fn stem(&self) -> Option<Path> {
        match self {
            Self::Plain(_) => None,
            Self::Stem(path) => Some(path.stem()),
        }
    }

    /// The first of what a layer may claim of it whose path to try `matches`.
    pub(crate) fn claim(&self, matches: impl Fn(&Path) -> bool) -> Option<Claim> {
        self.claims().into_iter().find(|claim| matches(&claim.tried))
    }

    /// What a layer may claim of it, the shortest first: each directory it is in, then the directory of its stem
    /// when it is one with that, then itself. A file of no path has none.
    fn claims(&self) -> Vec<Claim> {
        let path = self.path();
        if path.is_root() {
            return Vec::new();
        }
        let directory = |directory: Path| Claim {
            below: path.below(&directory),
            tried: directory.clone(),
            path: directory,
        };
        let mut all: Vec<Claim> = path.directories().map(directory).collect();
        let own = match self {
            Self::Plain(_) => path.clone(),
            Self::Stem(_) => {
                let stem = path.stem();
                all.push(Claim { tried: stem.clone(), path: stem.clone(), below: None });
                stem
            }
        };
        all.push(Claim { tried: path.clone(), path: own, below: None });
        all
    }

    /// The same kind of file, at its path below the instance of `claim`; nothing when it is the instance itself.
    pub(crate) fn within(&self, claim: &Claim) -> Option<Self> {
        let below = claim.below.clone()?;
        Some(match self {
            Self::Plain(_) => Self::Plain(below),
            Self::Stem(_) => Self::Stem(below),
        })
    }
}
