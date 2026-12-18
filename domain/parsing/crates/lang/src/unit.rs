//! What one file says, in words that are the same for every language: a compiler's unit.

mod declaration;
mod exports;
mod given;
mod id;
mod import;
mod include;
mod locals;
mod names;
mod numbered;
mod param;
mod piece;
mod reference;
mod signature;
mod sought;
mod space;
mod start;
mod test;
mod written;

pub use self::{
    declaration::Declaration, exports::ExportMap, given::Given, id::DeclarationId, import::Import,
    include::Include, locals::LocalMap, names::Names, numbered::Numbered, param::Param,
    piece::Piece, reference::Reference, signature::Signature, sought::Sought, space::Space,
    start::Start, test::Test, written::WrittenType,
};
use crate::Suppression;

/// What one file says. A declaration, a piece of code and what is named are known by their
/// place in its lists: the file is its first declaration, 0.
#[derive(Debug, Default)]
pub struct Unit {
    /// What it declares, in the order they start, the file first.
    pub declarations: Vec<Declaration>,
    /// Its code, in the order it starts.
    pub pieces: Vec<Piece>,
    /// What it names, and the names it gives.
    pub names: Names,
    /// What its comments let off.
    pub suppressions: Vec<Suppression>,
    /// The line of the first part of it that did not parse.
    pub broken: Option<u32>,
}

impl Numbered for Unit {
    fn after(self, first: u32) -> Self {
        Self {
            declarations: self.declarations.after(first),
            pieces: self.pieces.after(first),
            names: self.names.after(first),
            ..self
        }
    }
}
