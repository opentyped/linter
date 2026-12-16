//! The code as a graph: what is declared (nodes) and what names what (references), for
//! every language there is a reader of.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod addresses;
mod alias;
mod ancestry;
mod anywhere;
mod borders;
mod cluster;
mod code;
mod declarations;
mod ecosystem;
mod folder;
mod found;
mod fused;
mod imported;
mod index;
mod installed;
mod maybe;
mod memory;
mod model;
mod module;
mod outline;
mod package;
mod packages;
mod pattern;
mod scan;
mod scope;
mod search;
mod settings;
mod settle;
mod sight;
mod symbols;
mod texts;
mod typed;
mod uses;
mod words;
mod workspace;

pub use cluster::{Cluster, Clusters};
pub use ecosystem::Ecosystem;
pub use lang::{Allow, Kind, Node, Param, Shape, Signature, Span, Syntax};
pub use model::{File, Graph, Origin, Reference, Spelled, Target};
pub use outline::Outline;
pub use package::Package;
pub use scan::{Paths, scan};
pub use search::Search;
pub use texts::Text;
pub use uses::{Link, Uses};
pub use words::{Words, spoken};
pub use workspace::Workspace;
