//! Which packages a workspace says are its.

use anyhow::Result;
use word::path::along;

use crate::glob::Glob;

/// The globs a workspace takes its packages by, in order: the last that matches one decides.
#[derive(Clone, Debug)]
pub(crate) struct Members(Vec<Clause>);

/// One of them, which takes in what it matches, or after `!` leaves it out.
#[derive(Clone, Debug)]
enum Clause {
    Include(Glob),
    Exclude(Glob),
}

impl Members {
    /// What `texts`, written in `directory`, say.
    pub(crate) fn new(directory: &str, texts: &[String]) -> Result<Self> {
        let clause = |text: &String| {
            Ok(match text.strip_prefix('!') {
                Some(text) => Clause::Exclude(along(directory, text).parse()?),
                None => Clause::Include(along(directory, text).parse()?),
            })
        };
        texts.iter().map(clause).collect::<Result<_>>().map(Self)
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
