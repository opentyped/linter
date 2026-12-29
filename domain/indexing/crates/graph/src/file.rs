//! A file of the project, as it was read.

use std::{ops::Range, sync::Arc};

use lang::{Comment, Language, Piece};
use position::Line;
use source::Revision;

/// A file of the project.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Digest of the bytes this file was parsed from, if read.
    pub revision: Option<Revision>,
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

impl File {
    /// Whether a parser produced declarations for this file, including its file declaration.
    #[must_use]
    pub fn has_code(&self) -> bool {
        self.language.is_some() && !self.declarations.is_empty()
    }
}

/// A file of the graph, known by its place among the graph's files, which are in path order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileId(u32);

impl FileId {
    /// Find a project-relative path in a graph's path-sorted file list.
    #[must_use]
    pub fn find(files: &[File], path: &str) -> Option<Self> {
        let at = files.binary_search_by(|file| file.path.as_str().cmp(path)).ok()?;
        Some(Self(at as u32))
    }

    /// Its place among the graph's files.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl From<u32> for FileId {
    fn from(number: u32) -> Self {
        Self(number)
    }
}

impl From<FileId> for u32 {
    fn from(id: FileId) -> Self {
        id.0
    }
}
