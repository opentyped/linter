//! A place where a name is written, and it is not known of what: it may be of anything of that name.

use sea_query::Iden;

use super::{Declaration, Line};

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    /// What it is in.
    pub by: Declaration,
    /// On which line.
    pub line: Line,
}

/// The table mentions are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "mention"]
pub(crate) enum MentionColumn {
    Table,
    By,
    Line,
    Name,
    /// Whether it is called there.
    Called,
}
