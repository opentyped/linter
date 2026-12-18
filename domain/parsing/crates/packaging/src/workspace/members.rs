//! Which packages a workspace says are its.

use anyhow::Result;
use relative_path::RelativePath;

use crate::glob::Glob;
use crate::pack::contract;

/// The globs a workspace takes its packages by, in order: the last that matches one decides.
#[derive(Clone, Debug)]
pub(crate) struct Members(Vec<Clause>);

/// One of them, which takes in what it matches, or leaves it out.
#[derive(Clone, Debug)]
enum Clause {
    Include(Glob),
    Exclude(Glob),
}

impl Members {
    /// What `members`, said in `directory`, are: its own directory first, when it is one.
    pub(crate) fn new(directory: &str, members: &contract::manifests::Members) -> Result<Self> {
        let root = members.root.then(|| contract::manifests::Pattern::Include(".".to_owned()));
        let clause = |pattern: &contract::manifests::Pattern| {
            Ok(match pattern {
                contract::manifests::Pattern::Include(glob) => Clause::Include(
                    RelativePath::new(directory).join_normalized(glob).as_str().parse()?,
                ),
                contract::manifests::Pattern::Exclude(glob) => Clause::Exclude(
                    RelativePath::new(directory).join_normalized(glob).as_str().parse()?,
                ),
            })
        };
        let all = root.iter().chain(&members.patterns);
        all.map(clause).collect::<Result<_>>().map(Self)
    }

    /// Whether the package whose manifest is at `path`, in `directory`, is one. A manifest is
    /// matched only by its own path, written as it is.
    pub(crate) fn takes(&self, path: &str, directory: &str) -> bool {
        let matches = |glob: &Glob| glob.text() == path || glob.matches(directory);
        let last = self.0.iter().rev().find(|one| matches(one.glob()));
        matches!(last, Some(Clause::Include(_)))
    }
}

impl Clause {
    const fn glob(&self) -> &Glob {
        match self {
            Self::Include(glob) | Self::Exclude(glob) => glob,
        }
    }
}
