use crate::{Origin, Target};

/// Where a name leads.
#[derive(Clone)]
pub(crate) struct Found {
    pub(crate) target: Target,
    /// The node, when it is known.
    pub(crate) to: Option<u32>,
    /// What it is outside, when the project only passes it on.
    pub(crate) origins: Vec<Origin>,
}

impl Found {
    pub(crate) const fn at(target: Target, to: Option<u32>) -> Self {
        Self { target, to, origins: Vec::new() }
    }
}
