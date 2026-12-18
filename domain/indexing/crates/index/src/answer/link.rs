use std::fmt::{self, Display, Formatter};

use serde::{Serialize, Serializer};

/// A use of one explored thing by another: `pay uses save at bank.py:8`. Links are in the order of their text.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    /// The name of what uses.
    pub(crate) user: String,
    /// The name of what is used.
    pub(crate) used: String,
    /// Where: a path and a line.
    pub(crate) at: String,
}

impl Serialize for Link {
    /// As it is said.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl Display for Link {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{} uses {} at {}", self.user, self.used, self.at)
    }
}
