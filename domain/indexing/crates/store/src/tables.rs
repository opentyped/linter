//! The tables, as a query names them: `init.sql` makes them.

use sea_query::Iden;

#[derive(Clone, Copy, Iden)]
#[iden = "file"]
pub(crate) enum FileColumn {
    Table,
    Id,
    Path,
    Language,
    Test,
}

#[derive(Clone, Copy, Iden)]
#[iden = "origin"]
pub(crate) enum OriginColumn {
    Table,
    Name,
    Value,
}

#[derive(Clone, Copy, Iden)]
#[iden = "symbol"]
pub(crate) enum SymbolColumn {
    Table,
    Id,
    File,
    Parent,
    Kind,
    Name,
    Lower,
    Says,
    First,
    Last,
    Lead,
    Public,
    Test,
    /// Whether it is there as its type implements something, and is asked for by that.
    Given,
    Text,
}

#[derive(Clone, Copy, Iden)]
#[iden = "used"]
pub(crate) enum UsedColumn {
    Table,
    By,
    Line,
    Name,
    Symbol,
    File,
    Package,
    Library,
}

#[derive(Clone, Copy, Iden)]
#[iden = "mention"]
pub(crate) enum MentionColumn {
    Table,
    By,
    Line,
    Name,
    Called,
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
