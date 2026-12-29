//! A name as code writes it: `a::b`.

/// A name as written, maybe of several parts, and what an import picks out of what it leads to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Name {
    /// As written.
    pub text: String,
    /// What an import picks out of what that leads to.
    pub member: Option<String>,
    /// Whether it is from the root, whatever has its name nearer by.
    pub rooted: bool,
}

/// Where a name or import is written before normalization and alias resolution.
#[derive(Clone, Copy, Debug)]
pub struct Location {
    /// First source line.
    pub line: position::Line,
    /// The spelling in the file, excluding any call arguments.
    pub span: position::Span,
}

impl Location {
    /// From the first byte of a spelling up to its exclusive end.
    pub(crate) fn new(start: position::Point, end: usize) -> Self {
        Self { line: start.line, span: (start.byte..end).into() }
    }
}
