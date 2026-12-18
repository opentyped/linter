use crate::{line::Line, location::Location, node::Node, reason::Reason, refusal::Refusal};

/// An architect of the repository's own: where its file is.
#[derive(Clone, Debug)]
pub struct Architect {
    location: Location,
    line: Line,
}

impl Architect {
    /// What `node`, a `architect` line, names.
    ///
    /// # Errors
    ///
    /// When it is not one text, and nothing else.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let [location] = node.texts()?[..] else {
            return Err(node.refuse(Reason::Usage("`architect` takes one name")));
        };
        node.only(&[])?;
        Ok(Self { location: Location::from(location), line: node.line() })
    }

    /// Where its file is.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}
