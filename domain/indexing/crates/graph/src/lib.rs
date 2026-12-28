//! Declarations and references across the project's source files.
//!
//! Paths and imports resolve names. Languages that enable parameter methods can also
//! resolve a call when the parameter's declared type identifies a unique method.
//! Unresolved paths can have [`Target::Unknown`] or [`Target::Several`] targets.
//! Selectors without a proven receiver may have no edge. [`Unresolved`] accounts
//! for calls with no edge when a check needs to prove a use is unique.

pub mod contents;
mod declaration;
mod file;
mod graph;
mod linking;
mod mention;
mod module;
mod receiver;
mod reference;
mod resolve;
mod symbol;
mod tie;
mod uncertain;
mod unit;

pub use declaration::{Declaration, ParamType, Types};
pub use file::{File, FileId};
pub use graph::Graph;
pub use lang::{
    Comment, DeclarationId, Piece,
    unit::{
        declaration::{Kind, Param},
        piece::Shape,
    },
};
pub use mention::Mention;
pub use packaging::{Package, Packages, Workspace, Workspaces};
pub use reference::{Name, Origin, Outside, Reference, Target};
pub use source::Revision;
pub use tie::{Tie, Ties};
pub use uncertain::Unresolved;
