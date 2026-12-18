//! What somebody said of a place in the code. It stays when the code is read again.

use rusqlite::Row;
use sea_query::Iden;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The path of the file it is of.
    pub path: String,
    /// What in that file, by its qualified name, as `Wallet.save`; empty for the file itself.
    pub qualified: String,
    /// Who said it: a person, an architect.
    pub author: String,
    /// What.
    pub text: String,
}

impl Note {
    /// The columns it is read from, as [`Note::read`] takes them.
    pub(crate) const COLUMNS: [NoteColumn; 4] =
        [NoteColumn::Path, NoteColumn::Qualified, NoteColumn::Author, NoteColumn::Text];

    /// What it is of: the path, and what in that file, as `bank.py:Wallet.save`.
    #[must_use]
    pub fn anchor(&self) -> String {
        let Self { path, qualified, .. } = self;
        if qualified.is_empty() { path.clone() } else { format!("{path}:{qualified}") }
    }

    /// The one whose [`Note::COLUMNS`] are `row`.
    pub(crate) fn read(row: &Row) -> rusqlite::Result<Self> {
        let (path, qualified) = (row.get(0)?, row.get(1)?);
        Ok(Self { path, qualified, author: row.get(2)?, text: row.get(3)? })
    }
}

/// The table notes are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "note"]
pub(crate) enum NoteColumn {
    Table,
    /// The order they were noted in.
    Id,
    Path,
    /// Called as it was before it was called so, for the notes of then to come along.
    #[iden = "symbol"]
    Qualified,
    Author,
    Text,
}
