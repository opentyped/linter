use crate::{bindings, permission::Permission};

/// What one check came to.
pub(crate) enum Outcome {
    /// Its rule ran.
    Ran(Run),
    /// Its rule runs programs, which may not run.
    NotAsked,
    /// Its layer has no file.
    Empty,
    /// It failed: in its configuration, or as a module.
    Failed(anyhow::Error),
}

/// One run of a check's rule.
pub(crate) struct Run {
    /// What it found, as the rule says it.
    pub(crate) found: Vec<bindings::Finding>,
    /// The permissions that let a command it asked for.
    pub(crate) used: Vec<Permission>,
}
