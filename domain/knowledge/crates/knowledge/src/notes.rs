//! Discussion belongs to a concrete graph item. Only document citations establish evidence.
use crate::Target;
use anyhow::{Context as _, Result, ensure};
use error::Error;
use ontology::{Concept, Graph};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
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
    /// For a flow step, the assertion it used when this note was written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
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
    /// Working graph name. Defaults to main.
    pub graph: Option<String>,
    /// Latest working graph revision.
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
    pub(super) fn context(&self, graph: &Graph, terms: &BTreeMap<String, Concept>) -> Value {
        let assertion = match &self.target {
            Target::Concept(id) => {
                let term = &terms[id];
                return json!({"name":term.name, "pos":term.pos});
            }
            Target::Assertion(id) => id,
            Target::Step { flow, step } => &graph.flows[flow].definition.steps[step].assertion,
        };
        json!({"assertion":assertion, "triple":graph.assertions[assertion].triple})
    }

    fn new(author: Author, target: Target, text: String, graph: &Graph) -> Result<Self> {
        let id = random_id()?.to_string();
        let operation = target.operation(graph).map(str::to_owned);
        Ok(Self { id, target, operation, author, text })
    }

    fn validate(&self, graph: &Graph, terms: &BTreeMap<String, Concept>) -> Result<()> {
        ensure!(
            !self.text.trim().is_empty() && self.text.len() <= 8192,
            Error::invalid_argument("Write a note between 1 and 8192 bytes")
        );
        ensure!(
            self.target.exists(graph, terms)
                && self.target.operation(graph) == self.operation.as_deref(),
            Error::invalid_argument(format!(
                "Note {} needs its original concept, assertion or flow step. Review the note before removing the item or changing the step's operation.",
                self.id
            ))
        );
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
        graph: &Graph,
    ) -> Result<String> {
        let text = self.text.map(|text| text.trim().to_owned());
        match (self.id, self.target, text, self.delete) {
            (None, Some(target), Some(text), false) => {
                let note = Note::new(author, target, text, graph)?;
                let id = note.id.clone();
                notes.push(note);
                Ok(id)
            }
            (Some(id), None, Some(text), false) => {
                let index = position(notes, &id)?;
                let note = &mut notes[index];
                note.require_author(author)?;
                note.text = text;
                Ok(id)
            }
            (Some(id), None, None, true) => {
                let index = position(notes, &id)?;
                if author == Author::Agent {
                    notes[index].require_author(author)?;
                }
                notes.remove(index);
                Ok(id)
            }
            _ => Err(Error::invalid_argument(
                "Provide target and text to add, id and text to edit, or id and delete to remove a note"
            ).into()),
        }
    }
}

fn position(notes: &[Note], id: &str) -> Result<usize> {
    notes
        .iter()
        .position(|note| note.id == id)
        .with_context(|| Error::not_found(format!("Unknown note {id}")))
}

pub(super) fn validate(
    notes: &[Note],
    graph: &Graph,
    terms: &BTreeMap<String, Concept>,
) -> Result<()> {
    let mut ids = BTreeSet::new();
    for note in notes {
        ensure!(
            !note.id.trim().is_empty() && ids.insert(&note.id),
            Error::invalid_argument("Each note must have a unique ID")
        );
        note.validate(graph, terms)?;
    }
    Ok(())
}
