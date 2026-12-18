//! The tables, as a query names them: `schema.sql` makes them.

use sea_query::Iden;

#[derive(Clone, Copy, Iden)]
#[iden = "stamp"]
pub(crate) enum StampColumn {
    Table,
    Text,
}

#[derive(Clone, Copy, Iden)]
#[iden = "word"]
pub(crate) enum WordColumn {
    Table,
    /// The symbol.
    Rowid,
    Text,
    /// How good a hit is, the least the best.
    Rank,
    /// The table itself, as it is told what to do.
    #[iden = "word"]
    Itself,
}

#[derive(Clone, Copy, Iden)]
#[iden = "meaning"]
pub(crate) enum MeaningColumn {
    Table,
    Text,
    Model,
    Vector,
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
