//! What one file says, in words that are the same for every language: a compiler's unit.

mod binding;
mod declaration;
mod exports;
mod id;
mod import;
mod include;
mod kind;
mod locals;
mod names;
mod numbered;
mod param;
mod piece;
mod reference;
mod shape;
mod signature;
mod sought;
mod space;
mod start;
mod test;
mod written;

pub use self::{
    binding::Binding, declaration::Declaration, exports::ExportMap, id::DeclarationId,
    import::Import, include::Include, kind::Kind, locals::LocalMap, names::Names,
    numbered::Numbered, param::Param, piece::Piece, reference::Reference, shape::Shape,
    signature::Signature, sought::Sought, space::Space, start::Start, test::Test,
    written::WrittenType,
};
use crate::Allow;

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
    /// Its `linter:allow` comments.
    pub allows: Vec<Allow>,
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
