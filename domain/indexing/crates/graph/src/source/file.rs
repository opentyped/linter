//! A file as it was read.

use std::{ops::Range, sync::Arc};

use lang::{Allow, Language, Syntax};

/// A file of the project.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Its language; `None` when no language knows it.
    pub language: Option<Arc<Language>>,
    /// Whether all of it is test code.
    pub test: bool,
    /// The line of the first part that did not parse, and is missing from the graph; 0 when all is.
    pub broken: Option<u32>,
    /// Its nodes, itself first; none when nothing is known of it.
    pub nodes: Range<u32>,
    /// Its code, in source order.
    pub syntax: Vec<Syntax>,
    /// What its comments let off.
    pub allows: Vec<Allow>,
    /// Its references; a package's manifest has its dependencies.
    pub references: Range<u32>,
}
