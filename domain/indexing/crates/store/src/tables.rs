//! The tables, as a query names them: `schema.sql` makes them.

use sea_query::Iden;

#[derive(Clone, Copy, Iden)]
#[iden = "stamp"]
pub(crate) enum StampColumn {
    Table,
    Text,
}

#[derive(Clone, Copy, Iden)]
#[iden = "note"]
pub(crate) enum NoteColumn {
    Table,
    Id,
    Path,
    Symbol,
    Author,
    Text,
}
