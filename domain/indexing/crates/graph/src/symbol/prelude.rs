//! The imports every file of a package has, as C#'s `global using`.

use std::collections::HashMap;

use lang::Binding as Import;

use crate::file::Files;

/// Of each package, by its directory, the imports every file of it has, each with the file it is
/// written in: files in no package are one.
pub(crate) struct PreludeMap<'a>(HashMap<Option<&'a str>, Vec<(u32, &'a Import)>>);

impl<'a> PreludeMap<'a> {
    /// Those of `files`, each of the package `package` says it is in.
    pub(crate) fn new(files: Files<'a>, package: impl Fn(u32) -> Option<&'a str>) -> Self {
        let mut prelude: HashMap<_, Vec<_>> = HashMap::new();
        for (at, names) in files.names.iter().enumerate() {
            for import in names.bindings.iter().filter(|one| one.shared) {
                prelude.entry(package(at as u32)).or_default().push((at as u32, import));
            }
        }
        Self(prelude)
    }

    /// The imports every file of `package` has, but those written in the file `file`.
    pub(crate) fn of(
        &self,
        package: Option<&'a str>,
        file: u32,
    ) -> impl Iterator<Item = &'a Import> {
        let all = self.0.get(&package).into_iter().flatten();
        all.filter(move |(at, _)| *at != file).map(|(_, import)| *import)
    }
}
