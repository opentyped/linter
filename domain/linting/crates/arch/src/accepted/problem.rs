use std::fmt::{self, Display, Formatter};

use anyhow::{Context as _, Error, Result};
use host::Finding;
use kdl::{KdlEntry, KdlNode, KdlValue};
use spec::Quoted;

/// A finding without its line: the same one after the code around it moved.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Problem {
    /// The rule that says so.
    pub(crate) rule: String,
    /// Where.
    pub(crate) path: String,
    /// What is wrong.
    pub(crate) message: String,
}

impl From<&Finding> for Problem {
    fn from(found: &Finding) -> Self {
        let Finding { rule, path, message, .. } = found.clone();
        Self { rule, path, message }
    }
}

/// One is read from its line of `arch.accepted`: its rule, then its path and its message, each quoted.
impl TryFrom<&KdlNode> for Problem {
    type Error = Error;

    fn try_from(line: &KdlNode) -> Result<Self> {
        let text = line.entries().iter().map(KdlEntry::value);
        let mut words = text.filter_map(KdlValue::as_string).map(str::to_owned);
        Ok(Self {
            rule: line.name().value().to_owned(),
            path: words.next().context("arch.accepted: a line names nothing")?,
            message: words.next().context("arch.accepted: a problem says nothing")?,
        })
    }
}

/// Its line of `arch.accepted`, as it is read back: any text reads as it was.
impl Display for Problem {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { rule, path, message } = self;
        write!(f, "{} {} {}", Quoted(rule), Quoted(path), Quoted(message))
    }
}
