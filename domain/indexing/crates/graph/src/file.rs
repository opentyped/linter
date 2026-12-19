//! A file of the project, as it was read.

use std::{ops::Range, sync::Arc};

use lang::{Comment, Language, Piece};
use position::Line;

/// A file of the project.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Its language; `None` when no language knows it.
    pub language: Option<Arc<Language>>,
    /// Whether all of it is test code.
    pub test: bool,
    /// The line of the first part that did not parse, and is missing from the graph; none when all
    /// did.
    pub broken: Option<Line>,
    /// Its declarations, itself first; none when nothing is known of it.
    pub declarations: Range<u32>,
    /// Its code, in source order.
    pub pieces: Vec<Piece>,
    /// Its comments, each with the lines it is about.
    pub comments: Vec<Comment>,
    /// Its references; a package's manifest has its dependencies.
    pub references: Range<u32>,
}
