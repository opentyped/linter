//! Discussion belongs to a concrete graph item. Only document citations establish evidence.
use crate::{Target, link::Owner};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use ontology::flow::Node;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use store::resources::random_id;
use utoipa::ToSchema;

/// Where a comment was submitted.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = DesignAuthor)]
pub enum Author {
    /// Added from the project UI.
    User,
    /// Submitted by an MCP client.
    Agent,
}

/// One comment on an individual concept, assertion or step.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = DesignNote)]
pub struct Note {
    /// Stable within the graph, including its copies and revisions.
    pub id: String,
    /// Always a concrete ID, independent of the displayed depth.
    pub target: Target,
    /// For a flow step, the node it referenced when this note was written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<Node>,
    /// Origin assigned by the transport.
    pub author: Author,
    /// Discussion text, kept separate from requirement evidence.
    pub text: String,
}

/// Supply a target and text to add a note. Use its ID to edit or delete it.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = DesignNoteEdit)]
pub struct NoteEdit {
    /// Working graph for a concept or assertion. Omit for a step.
    pub graph: Option<String>,
    /// Flow for a step. Omit for a graph.
    pub flow: Option<String>,
    /// Latest graph or flow revision.
    pub revision: String,
    /// Existing note ID. Omit for a new comment.
    pub id: Option<String>,
    /// A concrete concept, assertion or flow step. Only for a new comment.
    pub target: Option<Target>,
    /// New message, or the replacement text for your own comment.
    pub text: Option<String>,
    /// Remove one note by ID.
    #[serde(default)]
    pub delete: bool,
}

impl Note {
    pub(super) fn context(&self, owner: Owner<'_>) -> Value {
        match (&self.target, owner) {
            (Target::Concept(id), Owner::Graph(_, terms)) => {
                let term = &terms[id];
                json!({"name":term.name, "pos":term.pos})
            }
            (Target::Assertion(id), Owner::Graph(graph, _)) => {
                json!({"assertion":id, "triple":graph.assertions[id].triple})
            }
            _ => json!({"node":self.node}),
        }
    }

    fn new(author: Author, target: Target, text: String, owner: Owner<'_>) -> Result<Self> {
        let id = random_id()?.to_string();
        let node = target.node(owner).cloned();
        Ok(Self { id, target, node, author, text })
    }

    fn validate(&self, owner: Owner<'_>) -> Result<()> {
        ensure!(
            !self.text.trim().is_empty() && self.text.len() <= 8192,
            Error::invalid_argument("Write a note between 1 and 8192 bytes")
        );
        ensure!(
            self.target.exists(owner) && self.target.node(owner) == self.node.as_ref(),
            Error::invalid_argument(format!(
                "Note {} needs its original concept, assertion or flow step. Review the note before removing the item or changing the step's node.",
                self.id
            ))
        );
        Ok(())
    }

    fn edit(&mut self, author: Author, text: String) -> Result<()> {
        self.require_author(author)?;
        self.text = text;
        Ok(())
    }

    fn require_author(&self, author: Author) -> Result<()> {
        ensure!(
            author == self.author,
            Error::permission_denied(
                "Reply with a new note to preserve the original author's comment"
            )
        );
        Ok(())
    }
}

impl NoteEdit {
    pub(super) fn apply(
        self,
        author: Author,
        notes: &mut Vec<Note>,
        owner: Owner<'_>,
    ) -> Result<String> {
        let text = self.text.map(|text| text.trim().to_owned());
        match (self.id, self.target, text, self.delete) {
            (None, Some(target), Some(text), false) => {
                let note = Note::new(author, target, text, owner)?;
                let id = note.id.clone();
                notes.push(note);
                Ok(id)
            }
            (Some(id), None, Some(text), false) => {
                let index = position(notes, &id)?;
                notes[index].edit(author, text)?;
                Ok(id)
            }
            (Some(id), None, None, true) => remove(notes, author, id),
            _ => Err(Error::invalid_argument(
                "Provide target and text to add, id and text to edit, or id and delete to remove a note"
            ).into()),
        }
    }
}

fn remove(notes: &mut Vec<Note>, author: Author, id: String) -> Result<String> {
    let index = position(notes, &id)?;
    if author == Author::Agent {
        notes[index].require_author(author)?;
    }
    notes.remove(index);
    Ok(id)
}

fn position(notes: &[Note], id: &str) -> Result<usize> {
    notes
        .iter()
        .position(|note| note.id == id)
        .with_context(|| Error::not_found(format!("Unknown note {id}")))
}

pub(super) fn validate(notes: &[Note], owner: Owner<'_>) -> Result<()> {
    let mut ids = BTreeSet::new();
    for note in notes {
        ensure!(
            !note.id.trim().is_empty() && ids.insert(&note.id),
            Error::invalid_argument("Each note must have a unique ID")
        );
        note.validate(owner)?;
    }
    Ok(())
}
