//! A qualified name, and where it leads.

use super::Lead;
use crate::Target;
use crate::symbol::{Declaration, Table};

/// What a lookup by qualified name finds: the name in full, in its parts, and where it leads.
#[derive(Clone)]
pub(crate) struct Resolution {
    /// What it is called in full, in its parts.
    pub(crate) path: Vec<String>,
    pub(crate) lead: Lead,
}

impl Resolution {
    /// What `nodes` of `table` are, all of one name, and that in full.
    pub(crate) fn found(table: &Table, nodes: &[u32]) -> Self {
        let path =
            nodes.first().map(|node| Declaration::of(table, *node).name()).unwrap_or_default();
        Self { path, lead: Lead::declared(table, nodes) }
    }

    /// What is called `path`, and nothing else is known of.
    pub(crate) const fn named(path: Vec<String>) -> Self {
        Self { path, lead: Lead::Target(Target::Unknown) }
    }

    /// Something inside it, by the parts `rest`.
    pub(crate) fn inside(mut self, rest: &[String]) -> Self {
        self.path.extend_from_slice(rest);
        self
    }
}
