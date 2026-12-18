//! What a name is where every name is known by the whole of it.

use super::Lead;
use crate::symbol::{Declaration, Table};

/// A whole name, and where it leads.
#[derive(Clone)]
pub(crate) struct Whole {
    /// What it is called in full, in its parts.
    pub(crate) name: Vec<String>,
    pub(crate) lead: Lead,
}

impl Whole {
    /// What `nodes` of `table` are, all of one name, and that in full.
    pub(crate) fn found(table: &Table, nodes: &[u32]) -> Self {
        let name =
            nodes.first().map(|node| Declaration::of(table, *node).name()).unwrap_or_default();
        Self { name, lead: Lead::declared(table, nodes) }
    }

    /// What is called `name`, and nothing else is known of.
    pub(crate) const fn named(name: Vec<String>) -> Self {
        Self { name, lead: Lead::Unknown }
    }

    /// Something inside it, by the parts `rest`.
    pub(crate) fn inside(mut self, rest: &[String]) -> Self {
        self.name.extend_from_slice(rest);
        self
    }
}
