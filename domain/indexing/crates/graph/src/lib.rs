//! The code as a graph: what is declared (nodes) and what names what (references), whatever
//! language it was read in.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod addresses;
mod ancestry;
mod anywhere;
mod borders;
mod cluster;
mod code;
mod declarations;
mod found;
mod fused;
mod imported;
mod index;
mod link;
mod maybe;
mod memory;
mod model;
mod module;
mod outline;
mod packages;
mod scope;
mod search;
mod sight;
mod symbols;
mod texts;
mod typed;
mod uses;
mod words;

pub use cluster::{Cluster, Clusters};
pub use lang::{Allow, Kind, Node, Param, Shape, Signature, Span, Syntax};
pub use manifest::{Package, Workspace};
pub use maybe::Unsure;
pub use model::{File, Graph, Origin, Reference, Spelled, Target};
pub use outline::Outline;
pub use search::Search;
pub use texts::Text;
pub use uses::{Link, Uses};
pub use words::{Words, spoken};
