//! Connect project decisions to documents, declarations and simulated procedures.
//! Each graph owns its flows, discussion and source links in one versioned YAML file.

mod browse;
mod discussion;
mod edit;
mod files;
mod link;
mod manage;
mod notes;
mod project;
mod questions;
pub mod references;
mod sources;
mod syntax;
mod verify;
mod view;

pub use browse::{Browse, Origin};
pub use discussion::NoteQuery;
use edit::invalid;
pub use edit::{Claim, KnowledgeEdit, Receipt, Support};
pub use files::{FOLDER, GraphEntry, MAIN, list, path};
pub use link::{Attachment, CodeReference, LinkEdit, Target};
pub use manage::{GraphAction, GraphRequest, GraphResult};
pub use notes::{Author, Note, NoteEdit};
pub use ontology::flow::Trace;
pub use project::{Edit, FlowEdit, head_revision};
pub use questions::{Term, evaluate, meanings, procedures};
pub use sources::{Citation, CitationEdit};
pub use verify::verify;
pub use view::{KnowledgeView, Simulation};
