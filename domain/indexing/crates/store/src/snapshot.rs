use graph::{Graph, Mention};

use crate::{Document, code::Fingerprint};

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

impl Snapshot<'_> {
    // Qualified names walk parent indices before SQLite sees the rows. FTS has no foreign keys.
    pub(crate) fn validate(&self) -> anyhow::Result<()> {
        let nodes = &self.graph.declarations;
        for (index, node) in nodes.iter().enumerate() {
            if node.id.index() != index || node.file.index() >= self.graph.files.len() {
                return Err(
                    error::Error::invalid_argument(format!("invalid declaration {index}")).into()
                );
            }
            if let Some(parent) = node.syntax.parent
                && (parent.index() >= index || nodes[parent.index()].file != node.file)
            {
                return Err(error::Error::invalid_argument(format!(
                    "invalid parent of declaration {index}"
                ))
                .into());
            }
        }
        for document in self.documents {
            let index = document.declaration.index();
            if index >= nodes.len() {
                return Err(error::Error::invalid_argument(format!(
                    "missing declaration {index} for search document"
                ))
                .into());
            }
        }
        Ok(())
    }
}
