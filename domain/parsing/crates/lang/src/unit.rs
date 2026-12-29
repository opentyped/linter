//! What one file says, in words that are the same for every language: a compiler's unit.

mod comment;
pub mod declaration;
mod exports;
pub mod import;
mod include;
mod links;
pub mod locals;
mod name;
pub mod piece;
pub mod reference;
mod renumber;

pub use self::{
    comment::Comment,
    exports::ExportMap,
    include::Include,
    links::Links,
    locals::LocalMap,
    name::{Location, Name},
    renumber::Renumber,
};
use position::Line;

use crate::{Declaration, Piece};

/// What one file says. A declaration, a piece of code and what is named are known by their
/// place in its lists: the file is its first declaration, 0.
#[derive(Debug, Default)]
pub struct Unit {
    /// What it declares, in the order they start, the file first.
    pub declarations: Vec<Declaration>,
    /// Its code, in the order it starts.
    pub pieces: Vec<Piece>,
    /// What it links to.
    pub links: Links,
    /// The names its declarations give of their own.
    pub locals: LocalMap,
    /// What it exports by another name.
    pub exports: ExportMap,
    /// The namespaces it is in, the outermost first, each whole: where one is in another, both.
    pub namespaces: Vec<String>,
    /// Its modules in files of their own that are test code, by their names.
    pub test_modules: Vec<String>,
    /// Its comments, in the order they start.
    pub comments: Vec<Comment>,
    /// The line of the first part of it that did not parse.
    pub error: Option<Line>,
}

impl Renumber for Unit {
    fn after(self, first: u32) -> Self {
        Self {
            declarations: self.declarations.after(first),
            pieces: self.pieces.after(first),
            links: self.links.after(first),
            locals: self.locals.after(first),
            ..self
        }
    }
}
