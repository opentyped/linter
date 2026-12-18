use spec::Permission;

use crate::bindings::Finding;

/// What a check's rule gave back when it ran.
pub(crate) struct Run {
    /// What it found, as the rule says it.
    pub(crate) found: Vec<Finding>,
    /// The permissions that let a command it asked for.
    pub(crate) used: Vec<Permission>,
}
