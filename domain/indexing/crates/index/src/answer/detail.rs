use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::{Callee, Caller, Declaration, Note, Users};

/// One thing in full: what it is, what was noted on it, its code, what uses it and what it uses.
#[derive(Debug, Serialize)]
pub struct Detail {
    /// What it is.
    #[serde(flatten)]
    pub(crate) declaration: Declaration,
    /// What was noted on it.
    #[serde(serialize_with = "Note::lines")]
    pub(crate) notes: Vec<Note>,
    /// What uses it.
    #[serde(rename = "used_by")]
    pub(crate) users: Users<Caller>,
    /// What it uses.
    pub(crate) uses: Vec<Callee>,
    /// Its code, each line with its number; none for a file.
    pub(crate) code: String,
}

impl Display for Detail {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.declaration)?;
        self.notes.iter().try_for_each(|note| writeln!(f, "note: {}", note.line()))?;
        // What it is comes first: what is around it may be more than there is room for.
        f.write_str(&self.code)?;
        let (certain, maybe) = (self.users.certain(), self.users.maybe());
        list(f, "used by", certain)?;
        list(f, "maybe used by", maybe)?;
        list(f, "uses", &self.uses)
    }
}

/// `all` under `heading`, where there are any.
fn list(f: &mut Formatter, heading: &str, all: &[impl Display]) -> fmt::Result {
    if !all.is_empty() {
        writeln!(f, "{heading}:")?;
    }
    all.iter().try_for_each(|one| writeln!(f, "  {one}"))
}
