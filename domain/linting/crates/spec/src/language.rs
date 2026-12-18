use crate::{
    line::Line, location::Location, module::Module, node::Node, reason::Reason, refusal::Refusal,
};

/// A language files are read in: where its file is.
#[derive(Clone, Debug)]
pub struct Language {
    location: Location,
    line: Line,
}

impl Language {
    /// What `node`, a `language` line, names.
    ///
    /// # Errors
    ///
    /// When it is not one text, and nothing else.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let [location] = node.texts()?[..] else {
            return Err(node.refuse(Reason::Usage("`language` takes one name")));
        };
        node.only(&[])?;
        Ok(Self { location: Location::from(location), line: node.line() })
    }

    /// Where its file is.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// It as a module the spec names.
    #[must_use]
    pub fn module(&self) -> Module<'_> {
        Module::Language(self.location.as_str())
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}
