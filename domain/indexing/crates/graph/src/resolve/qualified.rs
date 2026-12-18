//! A qualified name, and where it leads.

use lang::DeclarationId;

use super::Resolution;
use crate::{
    symbol::{PartialMap, QualifiedMap},
    unit::Units,
};

/// What a lookup by qualified name finds: the name in full, in its parts, and where it leads.
#[derive(Clone)]
pub(crate) struct Qualified {
    /// What it is called in full, in its parts.
    pub(crate) path: Vec<String>,
    pub(crate) resolution: Resolution,
}

impl Qualified {
    /// What `nodes` of `units` are, all of one name, and that in full; types in parts are as
    /// `partial` has them.
    pub(crate) fn found(units: Units, partial: &PartialMap, nodes: &[DeclarationId]) -> Self {
        let path = nodes.first().map(|node| QualifiedMap::name(units, *node)).unwrap_or_default();
        Self { path, resolution: Resolution::declared(units, partial, nodes) }
    }

    /// What is called `path`, and nothing else is known of.
    pub(crate) const fn named(path: Vec<String>) -> Self {
        Self { path, resolution: Resolution::UNKNOWN }
    }

    /// Something inside it, by the parts `rest`.
    pub(crate) fn inside(mut self, rest: &[String]) -> Self {
        self.path.extend_from_slice(rest);
        self
    }
}
