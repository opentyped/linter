//! A single graph edit validates the whole design before publishing a new working revision.
use crate::{
    Author, Citation, KnowledgeEdit, LinkEdit, Note, NoteEdit, Receipt,
    files::{self, MAIN},
    invalid,
    link::Link,
    notes,
    sources::Sources,
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use ontology::{
    Concept, Graph,
    flow::{Flow, Procedure},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
use store::{docs, resources};

/// Save a named procedure, or explicitly delete one.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlowEdit {
    /// Working graph name. Defaults to main.
    pub graph: Option<String>,
    /// Latest graph revision.
    pub revision: String,
    /// Name used to open the procedure.
    pub name: String,
    /// Quote establishing the order and branches. Required when saving a definition.
    pub source: Option<Citation>,
    /// Complete procedure with existing assertion IDs, named scenarios and integer slots.
    pub definition: Option<Flow>,
    /// Remove the named flow. Omit the definition when deleting.
    #[serde(default)]
    pub delete: bool,
}

/// An atomic edit in the current project or assignment checkout.
pub enum Edit {
    /// Revise claims and open design questions.
    Graph(KnowledgeEdit),
    /// Edit a single procedure.
    Flow(FlowEdit),
    /// Maintain file and declaration links.
    Links(LinkEdit),
    /// Post or review a comment without changing what the graph asserts.
    Note(Author, NoteEdit),
}

pub(super) fn revision(content: Option<&str>) -> String {
    content.map_or_else(|| "new".to_owned(), |body| Sha256::of(body.as_bytes()).to_string())
}

/// Digest of a working file for a guarded restore from a saved revision.
///
/// # Errors
/// Unknown or unreadable graph.
pub fn head_revision(root: &Path, graph: &str) -> Result<String> {
    Ok(revision(files::working(root, graph)?.current()))
}

pub(super) fn check_revision(expected: &str, current: &str) -> Result<()> {
    ensure!(
        expected == current,
        Error::aborted("The design changed. Refresh the graph or flow and try again.")
            .with_reason(resources::STALE_REVISION)
    );
    Ok(())
}

impl Edit {
    fn target(&self) -> (&str, &str) {
        let (graph, expected) = match self {
            Self::Graph(edit) => (&edit.graph, &edit.revision),
            Self::Flow(edit) => (&edit.graph, &edit.revision),
            Self::Links(edit) => (&edit.graph, &edit.revision),
            Self::Note(_, edit) => (&edit.graph, &edit.revision),
        };
        (graph.as_deref().unwrap_or(MAIN), expected)
    }

    fn apply(self, root: &Path, project: &mut Design) -> Result<Receipt> {
        Ok(match self {
            Self::Graph(edit) => edit.apply(root, &mut project.graph)?,
            Self::Flow(edit) => project.edit_flow(root, edit)?,
            Self::Note(author, edit) => Receipt {
                note_id: Some(edit.apply(author, &mut project.notes, &project.graph)?),
                ..Receipt::default()
            },
            Self::Links(edit) => Receipt {
                references: edit.apply(root, &project.graph, &mut project.references)?,
                ..Receipt::default()
            },
        })
    }

    /// Check revision, citations, meanings and all references before atomic publication.
    ///
    /// # Errors
    /// The caller saw an old revision, a requested change is invalid or the file is unwritable.
    pub fn save(self, root: &Path) -> Result<Receipt> {
        let _lock = resources::lock(root, docs::LOCK)?;
        let (graph, expected) = self.target();
        let file = files::working(root, graph)?;
        check_revision(expected, &revision(file.current()))?;
        let mut project = Design::parse(file.current())?;
        let mut receipt = self.apply(root, &mut project)?;
        project.validate()?;
        let content = project.yaml()?;
        receipt.revision = revision(Some(&content));
        file.save(&content)?;
        Ok(receipt)
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Design {
    pub(super) graph: Graph,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) references: BTreeMap<String, Link>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) notes: Vec<Note>,
}

impl Design {
    pub(super) fn flow(&self, name: &str) -> Result<&Procedure> {
        self.graph.flows.get(name).with_context(|| Error::not_found(format!("unknown flow {name}")))
    }

    pub(super) fn ready(&self, root: &Path, flow: &Procedure) -> Result<()> {
        ensure!(
            Sources::new(root).current(&flow.source)?,
            Error::failed_precondition(format!(
                "review the procedure citation in {} before simulation",
                flow.source.document
            ))
        );
        let stale = self.stale(root)?;
        for step in flow.definition.steps.values() {
            let id = &step.assertion;
            ensure!(
                !stale.contains(id),
                Error::failed_precondition(format!(
                    "review the changed citation for assertion {id} before simulation"
                ))
            );
            ensure!(
                !self.graph.disputed(id),
                Error::failed_precondition(format!(
                    "resolve the competing interpretations of assertion {id} before simulation"
                ))
            );
        }
        Ok(())
    }

    pub(super) fn yaml(&self) -> Result<String> {
        // Keep enum values as plain mappings for standard YAML readers.
        Ok(serde_saphyr::to_string(&serde_json::to_value(self)?)?)
    }

    pub(super) fn parse(text: Option<&str>) -> Result<Self> {
        match text {
            None => Ok(Self::default()),
            Some(text) => serde_saphyr::from_str(text).map_err(|error| {
                Error::failed_precondition(format!("Invalid graph YAML. {error}")).into()
            }),
        }
    }

    pub(super) fn read(root: &Path, graph: &str, version: Option<&str>) -> Result<(Self, String)> {
        let file = files::open(root, graph, version)?;
        Ok((Self::parse(file.current())?, revision(file.current())))
    }

    pub(super) fn validate(&self) -> Result<BTreeMap<String, Concept>> {
        let concepts = self.graph.validate().map_err(invalid)?;
        notes::validate(&self.notes, &self.graph, &concepts)?;
        for (id, link) in &self.references {
            ensure!(
                !link.anchor.path.to_ascii_lowercase().starts_with(&format!("{}/", files::FOLDER)),
                Error::invalid_argument("a design file cannot be used as an implementation")
            );
            link.validate(id, &self.graph, &concepts)?;
        }
        Ok(concepts)
    }

    pub(super) fn stale(&self, root: &Path) -> Result<Vec<String>> {
        let mut docs = Sources::new(root);
        let mut stale = Vec::new();
        let candidates = self.graph.pending.iter().map(|(id, p)| (id, &p.assertion));
        for (id, claim) in self.graph.assertions.iter().chain(candidates) {
            for quote in &claim.evidence {
                if !docs.current(quote)? {
                    stale.push(id.clone());
                    break;
                }
            }
        }
        Ok(stale)
    }

    pub(super) fn stale_flows(&self, root: &Path) -> Result<Vec<String>> {
        let mut docs = Sources::new(root);
        let mut stale = Vec::new();
        for (name, procedure) in &self.graph.flows {
            if !docs.current(&procedure.source)? {
                stale.push(name.clone());
            }
        }
        Ok(stale)
    }

    fn edit_flow(&mut self, root: &Path, edit: FlowEdit) -> Result<Receipt> {
        let mut result = Receipt::default();
        ensure!(
            edit.name.trim() == edit.name
                && !edit.name.is_empty()
                && !edit.name.chars().any(char::is_control),
            Error::invalid_argument("give the flow a nonempty name without surrounding spaces")
        );
        match (edit.definition, edit.source, edit.delete) {
            (Some(definition), Some(quote), false) => {
                let source = Sources::new(root).cite(quote)?;
                let flow = Procedure { definition, source };
                self.ready(root, &flow)?;
                self.graph.flows.insert(edit.name.clone(), flow);
                result.flows.push(edit.name);
            }
            (None, None, true) => {
                self.graph
                    .flows
                    .remove(&edit.name)
                    .with_context(|| Error::not_found(format!("unknown flow {}", edit.name)))?;
            }
            _ => {
                return Err(Error::invalid_argument(
                    "provide a definition and source quote, or request deletion",
                )
                .into());
            }
        }
        Ok(result)
    }
}
