use kdl::KdlDocument;

use crate::{line::Line, node::Node, reason::Reason, refusal::Refusal};

/// A text read as KDL, every byte of it kept.
#[derive(Debug)]
pub(crate) struct Document<'a> {
    kdl: KdlDocument,
    text: &'a str,
}

impl<'a> Document<'a> {
    /// `text` as KDL.
    ///
    /// # Errors
    ///
    /// When it is none, at its first mistake.
    pub(crate) fn read(text: &'a str) -> Result<Self, Refusal> {
        let kdl = KdlDocument::parse(text).map_err(|error| {
            let problem = error.diagnostics.first();
            let line = Line::at(text, problem.map_or(0, |problem| problem.span.offset()));
            let said = problem.map_or_else(|| error.to_string(), ToString::to_string);
            Refusal::new(line, Reason::Kdl(said))
        })?;
        Ok(Self { kdl, text })
    }

    /// It as the KDL library has it.
    pub(crate) fn kdl(&self) -> &KdlDocument {
        &self.kdl
    }

    /// Its lines at the top; what is commented out is none.
    pub(crate) fn nodes(&self) -> Vec<Node<'_>> {
        self.kdl.nodes().iter().map(|kdl| Node::new(kdl, self.text)).collect()
    }
}
