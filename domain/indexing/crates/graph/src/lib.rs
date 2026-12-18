//! The code as a graph: what is declared (nodes) and what names what (references), whatever
//! language it was read in.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod addresses;
mod ancestry;
mod anywhere;
mod arity;
mod borders;
mod cluster;
mod code;
mod declarations;
mod imported;
mod index;
mod link;
mod links;
mod meaning;
mod memo;
mod mention;
mod model;
mod module;
mod outline;
mod packages;
mod parts;
mod scope;
mod sight;
mod spelled;
mod texts;
mod typed;
mod whole;
mod words;

pub use lang::{Allow, Kind, Node, Param, Shape, Signature, Span, Syntax};
pub use links::{Link, Links};
pub use manifest::{Package, Workspace};
pub use mention::Mention;
pub use model::{File, Graph, Origin, Reference, Target};
pub use outline::Outline;
pub use spelled::Spelled;
pub use texts::Text;
pub use words::spoken;
