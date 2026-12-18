//! The code as a graph: what is declared (declarations) and what names what (references), whatever
//! language it was read in.
//!
//! What a name refers to is worked out from paths and imports, never from types: a method
//! called on a value is not an edge. A name that cannot be placed is [`Target::Unknown`].

mod coupling;
mod declaration;
mod document;
mod file;
mod graph;
mod link;
mod mention;
mod module;
mod occurrence;
mod package;
mod read;
mod reference;
mod resolve;
mod search;
mod signature;
mod symbol;
mod unit;

pub use coupling::{Tie, Ties};
pub use declaration::{Declaration, ParamType, Types};
pub use document::Document;
pub use file::File;
pub use graph::Graph;
pub use lang::{
    Allow, DeclarationId, Lines, Piece,
    unit::{
        declaration::{Kind, Param},
        piece::Shape,
    },
};
pub use mention::Mention;
pub use packaging::{Package, Packages, Workspace, Workspaces};
pub use reference::{Name, Origin, Outside, Reference, Target};
pub use search::Terms;
