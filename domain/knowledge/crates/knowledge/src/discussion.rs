//! An agent can start with the owner's questions without expanding every graph relationship.
use crate::{
    Author, MAIN, Note,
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
    /// Graph name. Defaults to main.
    graph: Option<String>,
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
        let graph = self.graph.as_deref().unwrap_or(MAIN);
        let (design, revision) = Design::read(root, graph, self.version.as_deref())?;
        let terms = design.validate()?;
        let limit = self.window.limit()?;
        let selected = design.notes.iter().filter(|n| self.author.is_none_or(|a| a == n.author));
        let total = selected.clone().count();
        let mut notes = Vec::new();
        let mut budget = 32_000usize;
        for note in selected.skip(self.window.offset).take(limit) {
            let mut item = serde_json::to_value(note)?;
            item["context"] = note.context(&design.graph, &terms);
            let bytes = serde_json::to_vec(&item)?.len();
            if !notes.is_empty() && bytes > budget {
                break;
            }
            budget = budget.saturating_sub(bytes);
            notes.push(item);
        }
        let next = self.window.next(notes.len(), total);
        let result = json!({"notes":notes,"total":total,"next":next});
        Ok(with_revision(graph, self.version.as_deref(), revision, result))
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
