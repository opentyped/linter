use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::{Code, Place, Remark};

/// One thing that is explored.
#[derive(Debug, Serialize)]
pub struct Piece {
    /// What it is.
    #[serde(flatten)]
    pub(crate) place: Place,
    /// What was noted on it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) notes: Vec<Remark>,
    /// How many are known to use it.
    pub(crate) users: usize,
    /// How many more may, by its name alone.
    pub(crate) maybe: usize,
    /// What is given of its code.
    #[serde(flatten)]
    pub(crate) code: Code,
}

impl Display for Piece {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { place, users, maybe, .. } = self;
        let maybe = if *maybe > 0 { format!(", maybe {maybe} more") } else { String::new() };
        writeln!(f, "{place}  (used in {users} places{maybe})")?;
        self.notes.iter().try_for_each(|note| writeln!(f, "{note}"))?;
        self.code.fmt(f)
    }
}
