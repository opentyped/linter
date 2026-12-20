//! What names are looked up in.

use super::Borders;
use crate::{module::Modules, symbol::Table, unit::Units};

/// What names are looked up in: the project as it is linked, its units, its symbol table, its modules, and what the code of
/// each file may reach of its packages, all of it made before a name is looked up and never
/// written after.
pub(crate) struct Environment<'a> {
    pub(crate) units: Units<'a>,
    pub(crate) table: Table<'a>,
    pub(crate) modules: Modules,
    pub(crate) borders: Borders<'a>,
}

impl<'a> Environment<'a> {
    /// What is known of `units`: their `table`, `modules` and `borders`.
    pub(crate) fn new(
        units: Units<'a>,
        table: Table<'a>,
        modules: Modules,
        borders: Borders<'a>,
    ) -> Self {
        Self { units, table, modules, borders }
    }
}
