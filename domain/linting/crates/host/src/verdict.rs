use spec::rule::Permission;

use crate::bindings::Finding;

/// What a check's rule found on its request, and the commands it asked for.
pub(crate) struct Verdict {
    /// What it found, as the rule says it.
    pub(crate) found: Vec<Finding>,
    /// The permissions that let a command it asked for.
    pub(crate) used: Vec<Permission>,
}
