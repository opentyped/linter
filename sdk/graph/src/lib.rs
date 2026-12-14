//! The code as a graph: what is declared (nodes) and what names what (references), for
//! every language described by a file in `languages/`.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod allow;
mod cluster;
mod definition;
mod extract;
mod import;
mod index;
mod kind;
mod language;
mod manifest;
mod model;
mod module;
mod name;
mod outline;
mod package;
mod reader;
mod resolve;
mod scan;
mod search;

pub use cluster::Cluster;
pub use definition::Definition;
pub use kind::{Kind, Shape};
pub use language::Language;
pub use model::{
    Allow, File, Graph, Manifest, Node, Param, Reference, Signature, Span, Syntax, Target,
};
pub use scan::{Paths, scan};
pub use search::Link;
