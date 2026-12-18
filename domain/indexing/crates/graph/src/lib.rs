//! The code as a graph: what is declared (nodes) and what names what (references), whatever
//! language it was read in.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod addresses;
mod ancestry;
mod anywhere;
mod imported;
mod index;
mod language;
mod link;
mod links;
mod meaning;
mod memo;
mod mention;
mod model;
mod module;
mod name;
mod outline;
mod package;
mod scope;
mod sight;
mod source;
mod texts;
mod typed;
mod whole;

pub use lang::{Allow, Kind, Node, Param, Shape, Signature, Span, Syntax};
pub use links::{Link, Links};
pub use manifest::{Package, Workspace};
pub use mention::Mention;
pub use model::{Graph, Origin, Reference, Target};
pub use name::{Name, Terms};
pub use outline::Outline;
pub use source::File;
pub use texts::Text;
