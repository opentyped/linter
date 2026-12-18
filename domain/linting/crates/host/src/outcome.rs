use crate::{bindings::Finding, permission::Permission};

/// What one check came to.
pub(crate) enum Outcome {
    /// Its rule ran.
    Ran(Ran),
    /// Its rule runs programs, which may not run.
    NotAsked,
    /// Its layer has no file.
    Empty,
    /// It failed: in its configuration, or as a module.
    Failed(anyhow::Error),
}

/// What a check whose rule ran came to.
pub(crate) struct Ran {
    /// What its rule found, as the rule says it.
    pub(crate) found: Vec<Finding>,
    /// The permissions that let a command it asked for.
    pub(crate) used: Vec<Permission>,
}
