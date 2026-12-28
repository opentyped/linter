use std::fmt::{self, Display, Formatter};

use position::Line;
use serde::Serialize;
use store::{Declaration, Mention, Reference};

use super::User;

/// A declaration that uses something and the location of that use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Caller {
    /// Where the use is written: a path and a line.
    pub(crate) at: String,
    /// The caller's own selector, usable with `search show`.
    pub(crate) target: String,
    /// What uses: its kind and name.
    pub(crate) what: String,
}

impl Caller {
    /// `by`, which uses it on `line`.
    fn of(by: &Declaration, line: Line) -> Self {
        Self {
            at: format!("{}:{line}", by.path),
            target: if by.kind == graph::Kind::File { by.path.clone() } else { by.place() },
            what: format!("{} {}", by.kind, by.name),
        }
    }
}

impl From<&Reference> for Caller {
    fn from(reference: &Reference) -> Self {
        Self::of(&reference.by, reference.line)
    }
}

impl From<&Mention> for Caller {
    fn from(mention: &Mention) -> Self {
        Self::of(&mention.by, mention.line)
    }
}

impl User for Caller {
    const NONE: &str = "nothing";
    const MAYBE: &str = "maybe, by the name alone:";
    const HIDES_NO_MAYBE: bool = true;
}

impl Display for Caller {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.what)?;
        if self.target != self.at {
            write!(f, "  target={}", self.target)?;
        }
        Ok(())
    }
}
