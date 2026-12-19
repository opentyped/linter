//! A comment, and what it is about.

use position::{Line, Lines};

/// A comment of a file, and the lines it is about.
#[derive(Clone, Debug)]
pub struct Comment {
    /// The line it starts on.
    pub line: Line,
    /// Its text, without what closes it (`*/`). What opens it is kept: the definition does not say
    /// it.
    pub text: String,
    /// The lines it is about: its own where code is before it on its line, or nothing follows it;
    /// else from it to the end of what follows it, the attributes of what that is left out.
    pub about: Lines,
}
