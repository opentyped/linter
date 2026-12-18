//! The project as it is linked.

use crate::{module::Modules, package::Borders, symbol::Table, unit::Units};

/// The project as it is linked: its units, its symbol table, its modules, and what the code of
/// each file may reach of its packages, all of it made before a name is looked up and never
/// written after.
pub(crate) struct Resolver<'a> {
    pub(crate) units: Units<'a>,
    pub(crate) table: Table<'a>,
    pub(crate) modules: Modules<'a>,
    pub(crate) borders: Borders<'a>,
}

impl<'a> Resolver<'a> {
    /// What is known of `units`: their `table`, `modules` and `borders`.
    pub(crate) fn new(
        units: Units<'a>,
        table: Table<'a>,
        modules: Modules<'a>,
        borders: Borders<'a>,
    ) -> Self {
        Self { units, table, modules, borders }
    }
}
