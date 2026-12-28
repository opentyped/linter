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
        for (index, node) in self.graph.declarations.iter().enumerate() {
            self.validate_declaration(index, node)?;
        }
        for document in self.documents {
            let index = document.declaration.index();
            error::ensure!(
                index < self.graph.declarations.len(),
                InvalidArgument,
                "missing declaration {index} for search document"
            );
        }
        Ok(())
    }

    fn validate_declaration(&self, index: usize, node: &graph::Declaration) -> anyhow::Result<()> {
        error::ensure!(
            node.id.index() == index && node.file.index() < self.graph.files.len(),
            InvalidArgument,
            "invalid declaration {index}"
        );
        if let Some(parent) = node.syntax.parent {
            error::ensure!(
                parent.index() < index && self.graph.declarations[parent.index()].file == node.file,
                InvalidArgument,
                "invalid parent of declaration {index}"
            );
        }
        Ok(())
    }
}
