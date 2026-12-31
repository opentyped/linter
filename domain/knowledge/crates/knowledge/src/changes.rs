//! Project edits choose exactly one file under a common writer lock.
use crate::{
    Author, KnowledgeEdit, LinkEdit, Note, NoteEdit, Receipt,
    files::{self, check_revision},
    flows::{self, Process},
    link::{Link, Owner},
    project::{Design, check_targets},
};
use anyhow::Result;
use error::Error;
use std::{collections::BTreeMap, path::Path};
use store::{docs, resources};

/// An atomic edit in the current project or assignment checkout.
pub enum Edit {
    /// Revise claims and open design questions.
    Graph(KnowledgeEdit),
    /// Maintain file and declaration links.
    Links(LinkEdit),
    /// Post or review a comment without changing what the graph asserts.
    Note(Author, NoteEdit),
}

impl Edit {
    /// Check revision, citations, meanings and all references before atomic publication.
    ///
    /// # Errors
    /// The caller saw an old revision, a requested change is invalid or the file is unwritable.
    pub fn save(self, root: &Path) -> Result<Receipt> {
        let _lock = resources::lock(root, docs::LOCK)?;
        match self {
            Self::Graph(edit) => {
                let name = edit.graph.clone();
                let (file, mut design) = Design::working(root, &name, &edit.revision)?;
                let receipt = edit.apply(root, &mut design.graph)?;
                design.validate(root)?;
                flows::check_references(root, &name, &design.graph)?;
                design.save(file, receipt)
            }
            Self::Note(author, edit) => Annotation::Note(author, edit).save(root),
            Self::Links(edit) => Annotation::Links(edit).save(root),
        }
    }
}

/// Only notes and source links are shared by graphs and processes.
enum Annotation {
    Links(LinkEdit),
    Note(Author, NoteEdit),
}

impl Annotation {
    fn save(self, root: &Path) -> Result<Receipt> {
        let (graph, flow, expected) = match &self {
            Self::Links(edit) => (&edit.graph, &edit.flow, &edit.revision),
            Self::Note(_, edit) => (&edit.graph, &edit.flow, &edit.revision),
        };
        match (graph, flow) {
            (Some(name), None) => {
                let (file, mut design) = Design::working(root, name, expected)?;
                let concepts = design.validate(root)?;
                let owner = Owner::Graph(&design.graph, &concepts);
                let receipt = self.apply(root, owner, &mut design.notes, &mut design.references)?;
                check_targets(owner, &design.notes, &design.references)?;
                design.save(file, receipt)
            }
            (None, Some(name)) => {
                let file = files::resource(root, files::FLOWS, name)?;
                check_revision(expected, &files::revision(file.current()))?;
                let name = name.clone();
                let mut flow = Process::parse(&name, file.current())?;
                let owner = Owner::Flow(&name, &flow.definition);
                let receipt = self.apply(root, owner, &mut flow.notes, &mut flow.references)?;
                flow.save(root, &name, file, receipt)
            }
            _ => Err(Error::invalid_argument("select exactly one graph or flow").into()),
        }
    }

    fn apply(
        self,
        root: &Path,
        owner: Owner<'_>,
        notes: &mut Vec<Note>,
        links: &mut BTreeMap<String, Link>,
    ) -> Result<Receipt> {
        Ok(match self {
            Self::Note(author, edit) => {
                Receipt { note_id: Some(edit.apply(author, notes, owner)?), ..Receipt::default() }
            }
            Self::Links(edit) => {
                Receipt { references: edit.apply(root, owner, links)?, ..Receipt::default() }
            }
        })
    }
}
