//! What is known of the project when its names are looked up.

use super::{Memo, Resolution};
use crate::{border::Borders, file::Files, module::Modules, package::Packages, symbol::Table};

/// The imports of everything that may give a name, by where they are kept, and the name.
pub(crate) type GlobKey = (Vec<usize>, Vec<String>);

/// What is known of the project, all of it made before a name is looked up, and what was worked
/// out of it already.
pub(crate) struct Resolver<'a> {
    pub(crate) files: Files<'a>,
    pub(crate) table: Table<'a>,
    pub(crate) modules: Modules<'a>,
    pub(crate) packages: Packages<'a>,
    pub(crate) borders: Borders,
    /// What names came to with everything of something.
    pub(crate) opened: Memo<GlobKey, Option<Resolution>>,
    /// What imports of everything are of, by where each is kept.
    pub(crate) sources: Memo<usize, Vec<String>>,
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
        let count = files.all.len();
        let (opened, sources) = (Memo::new(count), Memo::new(count));
        Self { files, table, modules, packages, borders, opened, sources }
    }
}
