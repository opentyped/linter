use std::fmt::{self, Display, Formatter};

use crate::{keyword::Keyword, literal::Literal, node::Node};

/// A file of code a spec names by where it is, of one of two kinds.
#[derive(Clone, Copy, Debug)]
pub enum Module<'a> {
    /// A language files are read in: where its file is.
    Language(&'a str),
    /// A rule: the name checks call it by, and where its module is.
    Rule {
        /// The name checks call it by.
        name: &'a str,
        /// Where its module is.
        address: &'a str,
    },
}

impl<'a> Module<'a> {
    /// The keyword of its line.
    pub(crate) fn keyword(self) -> Keyword {
        match self {
            Self::Language(_) => Keyword::Language,
            Self::Rule { .. } => Keyword::Rule,
        }
    }

    /// The texts of its line, in order.
    pub(crate) fn texts(self) -> Vec<&'a str> {
        match self {
            Self::Language(address) => vec![address],
            Self::Rule { name, address } => vec![name, address],
        }
    }

    /// Match the directive and its arguments, ignoring unrelated settings.
    pub(crate) fn matches(self, node: Node) -> bool {
        node.keyword() == Some(self.keyword())
            && node
                .setting(&|_| false)
                .ok()
                .and_then(|setting| setting.texts().ok())
                .is_some_and(|texts| texts == self.texts())
    }

    /// Where its file is.
    #[must_use]
    pub fn address(self) -> &'a str {
        match self {
            Self::Language(address) | Self::Rule { address, .. } => address,
        }
    }

    /// The keywords after whose last line its line goes, the first there is.
    pub(crate) fn anchors(self) -> &'static [Keyword] {
        match self {
            Self::Language(_) => &[Keyword::Language],
            Self::Rule { .. } => &[Keyword::Rule, Keyword::Language],
        }
    }
}

/// Its line: `rule "uses" "<url>"`.
impl Display for Module<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.keyword())?;
        self.texts().into_iter().try_for_each(|text| write!(f, " {}", Literal(text)))
    }
}
