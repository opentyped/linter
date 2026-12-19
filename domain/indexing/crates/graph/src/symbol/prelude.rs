//! The imports every file of a package has, as C#'s `global using`.

use std::collections::HashMap;

use super::Import;

use crate::{FileId, unit::Units};

/// Of each package, by its directory, the imports every file of it has, each with the file it is
/// written in: files in no package are one.
pub(crate) struct PreludeMap<'a>(HashMap<Option<&'a str>, Vec<Import<'a>>>);

impl<'a> PreludeMap<'a> {
    /// Those of `units`, each of the package `package` says it is in.
    pub(crate) fn new(units: Units<'a>, package: impl Fn(FileId) -> Option<&'a str>) -> Self {
        let mut prelude: HashMap<_, Vec<_>> = HashMap::new();
        for file in (0..units.files.len() as u32).map(FileId::from) {
            for import in Import::of(units, file).filter(|one| one.shared) {
                prelude.entry(package(file)).or_default().push(import);
            }
        }
        Self(prelude)
    }

    /// The imports every file of `package` has, but those written in the file `file`.
    pub(crate) fn of(
        &self,
        package: Option<&'a str>,
        file: FileId,
    ) -> impl Iterator<Item = Import<'a>> {
        let all = self.0.get(&package).into_iter().flatten();
        all.filter(move |import| import.file != file).copied()
    }
}
