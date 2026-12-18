use spec::rule::Permission;

use crate::bindings::Finding;

/// What a check's rule answered to its request.
pub(crate) struct Answer {
    /// What it found, as the rule says it.
    pub(crate) found: Vec<Finding>,
    /// The permissions that let a command it asked for.
    pub(crate) used: Vec<Permission>,
}
