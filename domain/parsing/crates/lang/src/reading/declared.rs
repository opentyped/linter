//! A declaration being read, and where it is written.

use crate::{Declaration, Span};

/// A declaration being read, and the bytes it is on: what it holds is in them.
pub(crate) struct Declared {
    pub(crate) declaration: Declaration,
    pub(crate) span: Span,
}
