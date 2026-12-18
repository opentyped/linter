//! The code as a graph: what is declared (nodes) and what names what (references), whatever
//! language it was read in.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod ancestry;
mod anywhere;
mod coupling;
mod file;
mod imported;
mod index;
mod language;
mod memo;
mod mention;
mod module;
mod name;
mod outline;
mod package;
mod project;
mod reference;
mod scope;
mod sight;
mod signature;
mod symbol;
mod target;
mod terms;
mod text;

pub use coupling::{Link, Links};
pub use file::File;
pub use lang::{Allow, Kind, Node, Param, Shape, Signature, Span, Syntax};
pub use manifest::{Package, Workspace};
pub use mention::Mention;
pub use name::Name;
pub use outline::Outline;
pub use project::Graph;
pub use reference::Reference;
pub use target::{Origin, Target};
pub use terms::Terms;
pub use text::Text;
