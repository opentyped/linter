use graph::{Graph, Mention};

use crate::{code::Fingerprint, search::Document};

/// The code as it was read, given whole: what is declared, what uses what, the texts and the mentions, and
/// which state of the code that is.
pub struct Snapshot<'a> {
    /// Which state of the code it is.
    pub fingerprint: &'a Fingerprint,
    /// What is declared, and what uses what.
    pub graph: &'a Graph,
    /// The text of each declaration that has one.
    pub documents: &'a [Document],
    /// Where names are written, and it is not known of what.
    pub mentions: &'a [Mention],
}
