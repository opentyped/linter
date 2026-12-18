//! The code as a graph: what is declared (nodes) and what names what (references), whatever
//! language it was read in.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod border;
mod coupling;
mod file;
mod graph;
mod link;
mod module;
mod name;
mod named;
mod node;
mod package;
mod reference;
mod resolve;
mod search;
mod signature;
mod symbol;
mod target;

pub use coupling::{Link, Links};
pub use file::File;
pub use graph::Graph;
pub use lang::{
    Declaration, DeclarationId, Kind, Lines, Param, Piece, Reach, Shape, Signature, Suppression,
    Test, WrittenType,
};
pub use manifest::{Package, Workspace};
pub use name::Name;
pub use node::{Node, ParamType, Types};
pub use reference::Reference;
pub use search::{Document, Mention, Terms};
pub use target::{Origin, Target};
