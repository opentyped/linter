use graph::{Document, Graph, Mention};

use super::Stamp;

/// The code as it was read, given whole: what is declared, what uses what, the texts and the mentions, and
/// which state of the code that is.
pub struct Reading<'a> {
    /// Which state of the code it is, in the words of who read it.
    pub stamp: Stamp<'a>,
    /// What is declared, and what uses what.
    pub graph: &'a Graph,
    /// The text of each declaration that has one.
    pub documents: &'a [Document],
    /// Where names are written, and it is not known of what.
    pub mentions: &'a [Mention],
}
