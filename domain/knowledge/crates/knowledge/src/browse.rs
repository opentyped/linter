//! Answer a design question with a bounded neighborhood of concrete relationships.
use crate::KnowledgeView;
use crate::view::Window;
use anyhow::Result;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

mod filter;
mod page;
use filter::Filter;
pub use filter::Origin;
use page::Page;

/// Select a neighborhood without losing concrete member IDs at broader depths.
#[derive(Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Browse {
    /// Exact graph name returned by the graph list.
    pub graph: String,
    /// Read a named snapshot. Omit for the working graph.
    pub version: Option<String>,
    /// Return a compact inventory. Follow a returned ID with focus and omit summary for details.
    #[serde(default)]
    pub summary: bool,
    #[serde(flatten)]
    filter: Filter,
    /// Word sense depth, zero for all meanings together. Omit for individual meanings.
    pub depth: Option<usize>,
    /// Optional per-concept depth overrides keyed by concrete concept ID.
    #[serde(default)]
    pub pins: BTreeMap<String, usize>,
    #[serde(flatten)]
    window: Window,
}

impl Browse {
    /// Include reverse implementation links, pending interpretations and local uses in flows.
    ///
    /// # Errors
    /// Invalid filters, invalid design, unreadable sources or broken vocabulary.
    pub fn read(&self, root: &Path) -> Result<Value> {
        let limit = self.window.limit()?;
        let graph = self.graph.as_str();
        crate::files::validate(graph)?;
        let version = self.version.as_deref();
        let view = KnowledgeView::read(root, graph, version, self.depth, &self.pins)?;
        let disputed =
            view.graph.pending.values().flat_map(|p| p.conflicts.iter().cloned()).collect();
        let filter = self.filter.resolve(&view);
        let links = filter.links(&view);
        let matches = filter.matches(&view, &links);
        let count = matches.len();
        let ids = matches.into_iter().skip(self.window.offset).take(limit).collect();
        let page =
            Page { view: &view, ids, disputed, focus: filter.focus.as_deref(), graph, version };
        let next = self.window.next(page.ids.len(), count);
        if self.summary {
            page.render(page.summary(), count, next)
        } else {
            page.render(page.neighborhood(links), count, next)
        }
    }
}
