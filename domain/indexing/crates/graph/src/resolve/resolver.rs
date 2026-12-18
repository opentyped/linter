//! The project as it is linked.

use crate::{border::Borders, file::Files, module::Modules, package::Packages, symbol::Table};

/// The project as it is linked: its files, its symbol table, its modules and packages, and the
/// borders between them, all of it made before a name is looked up and never written after.
pub(crate) struct Resolver<'a> {
    pub(crate) files: Files<'a>,
    pub(crate) table: Table<'a>,
    pub(crate) modules: Modules<'a>,
    pub(crate) packages: Packages<'a>,
    pub(crate) borders: Borders,
}

impl<'a> Resolver<'a> {
    /// What is known of `files`: their `table`, `modules`, `packages` and its `borders`.
    pub(crate) fn new(
        files: Files<'a>,
        table: Table<'a>,
        modules: Modules<'a>,
        packages: Packages<'a>,
        borders: Borders,
    ) -> Self {
        Self { files, table, modules, packages, borders }
    }
}
