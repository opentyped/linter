//! An agent can start with the owner's questions without expanding every graph relationship.
use crate::{
    Author, Note,
    flows::Process,
    link::Owner,
    project::Design,
    view::{Window, with_revision},
};
use anyhow::Result;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

/// Read a page of graph comments with the exact terms or steps under discussion.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteQuery {
    /// Name of the graph. Omit for a flow.
    graph: Option<String>,
    /// Name of the flow. Omit for a graph.
    flow: Option<String>,
    /// Read a named snapshot. Omit for the working graph.
    version: Option<String>,
    /// Restrict to user or agent notes. Omit for both sides of the discussion.
    author: Option<Author>,
    #[serde(flatten)]
    window: Window,
}

impl NoteQuery {
    /// Include enough context to identify a note before reading the surrounding code or claims.
    ///
    /// # Errors
    /// Invalid selection, invalid stored graph or unreadable notes.
    pub fn read(self, root: &Path) -> Result<Value> {
        match (self.graph.as_deref(), self.flow.as_deref(), self.version.as_deref()) {
            (Some(graph), None, version) => {
                let (design, revision) = Design::read(root, graph, version)?;
                let terms = design.validate(root)?;
                let result = self.page(&design.notes, Owner::Graph(&design.graph, &terms))?;
                Ok(with_revision(graph, version, revision, result))
            }
            (None, Some(name), None) => {
                let (flow, revision) = Process::read(root, name)?;
                flow.validate(root, name)?;
                let mut result = self.page(&flow.notes, Owner::Flow(name, &flow.definition))?;
                result["flow"] = name.into();
                result["revision"] = revision.into();
                Ok(result)
            }
            _ => Err(error::Error::invalid_argument(
                "select a graph with an optional version, or a flow",
            )
            .into()),
        }
    }

    fn page(&self, items: &[Note], owner: Owner<'_>) -> Result<Value> {
        let limit = self.window.limit()?;
        let selected = items.iter().filter(|n| self.author.is_none_or(|a| a == n.author));
        let total = selected.clone().count();
        let mut notes = Vec::new();
        let mut budget = 32_000usize;
        for note in selected.skip(self.window.offset).take(limit) {
            let mut item = serde_json::to_value(note)?;
            item["context"] = note.context(owner);
            let bytes = serde_json::to_vec(&item)?.len();
            if !notes.is_empty() && bytes > budget {
                break;
            }
            budget = budget.saturating_sub(bytes);
            notes.push(item);
        }
        let next = self.window.next(notes.len(), total);
        let result = json!({"notes":notes,"total":total,"next":next});
        Ok(result)
    }
}

/// Keep long discussions from crowding the relationship or flow out of its response.
#[derive(Serialize)]
pub(super) struct Discussion<'a> {
    notes: Vec<&'a Note>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    notes_truncated: bool,
}

impl<'a> FromIterator<&'a Note> for Discussion<'a> {
    fn from_iter<I: IntoIterator<Item = &'a Note>>(iter: I) -> Self {
        let mut notes = Vec::new();
        let mut remaining = 8192usize;
        for item in iter {
            let Some(left) = remaining.checked_sub(item.text.len() + 192) else {
                return Self { notes, notes_truncated: true };
            };
            remaining = left;
            notes.push(item);
        }
        Self { notes, notes_truncated: false }
    }
}
