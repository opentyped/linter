use std::fmt::{self, Display, Formatter};

use anyhow::{Context as _, Error, Result, ensure};
use host::Finding;
use kdl::KdlNode;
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

/// One is read from its line of `arch.accepted`: its rule, then its path and its message, each quoted, and nothing
/// more.
impl TryFrom<&KdlNode> for Problem {
    type Error = Error;

    fn try_from(line: &KdlNode) -> Result<Self> {
        // A value that is named, or no text, is no word of a problem.
        let entries = line.entries().iter();
        let mut words =
            entries.map(|entry| entry.value().as_string().filter(|_| entry.name().is_none()));
        let path = words.next().flatten().context("arch.accepted: a line names nothing")?;
        let message = words.next().flatten().context("arch.accepted: a problem says nothing")?;
        ensure!(
            words.next().is_none() && line.children().is_none(),
            "arch.accepted: `{}` says more than its rule, path and message",
            line.to_string().trim()
        );
        let rule = line.name().value().to_owned();
        Ok(Self { rule, path: path.to_owned(), message: message.to_owned() })
    }
}

/// Its line of `arch.accepted`, as it is read back: any text reads as it was.
impl Display for Problem {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { rule, path, message } = self;
        write!(f, "{} {} {}", Quoted(rule), Quoted(path), Quoted(message))
    }
}
