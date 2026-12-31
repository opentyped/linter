//! Connect project decisions to documents, declarations and simulated procedures.
//! Ontologies, graphs and flows live in independent, reviewable project files.

mod browse;
mod catalog;
mod changes;
mod discussion;
mod edit;
mod files;
mod flows;
mod link;
mod manage;
mod notes;
mod ontologies;
mod project;
mod questions;
pub mod references;
mod sources;
mod syntax;
mod verify;
mod view;

pub use browse::{Browse, Origin};
pub use changes::Edit;
pub use discussion::NoteQuery;
use edit::invalid;
pub use edit::{Claim, KnowledgeEdit, Receipt, Support};
pub use files::{FLOWS, FOLDER, ONTOLOGIES, head_revision, path};
pub use flows::{FlowEdit, FlowLibrary, FlowLink, FlowQuery, FlowSummary, FlowView, verify_flow};
pub use link::{Attachment, CodeReference, LinkEdit, Target};
pub use manage::{GraphAction, GraphRequest, GraphResult};
pub use notes::{Author, Note, NoteEdit};
pub use ontologies::{OntologyEdit, OntologyQuery, verify_ontology};
pub use ontology::flow::Trace;
pub use project::{GraphEntry, graph_ontology, list};
pub use questions::{Term, evaluate, meanings};

pub use sources::{Citation, CitationEdit};
pub use verify::verify;
pub use view::{DocumentReview, KnowledgeView, Simulation};
