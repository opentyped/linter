//! A language's rules of naming, as far as this crate asks them: what module a file is.

use lang::{Here, Language};
use word::path::parent;

/// What a language says of its names, beside what it holds.
pub(crate) trait Naming {
    /// The module the file at `path` is, in a package of its `namespace`.
    fn module_name(&self, path: &str, namespace: Option<&str>) -> String;

    /// The module the file at `path` is where it has none of its own, as `wallet.d.ts`.
    fn described(&self, path: &str) -> Option<String>;
}

impl Naming for Language {
    fn module_name(&self, path: &str, namespace: Option<&str>) -> String {
        let imports = self.imports();
        if imports.here == Here::Namespace {
            return namespace.unwrap_or_default().replace(&imports.separator, "/");
        }
        let name = path.rfind('/').map_or(0, |at| at + 1);
        let stem = path[name..].rfind('.').map_or(path, |at| &path[..name + at]);
        let index = imports.index.iter().any(|index| index == "*" || *index == stem[name..]);
        if index { parent(stem).to_owned() } else { stem.to_owned() }
    }

    fn described(&self, path: &str) -> Option<String> {
        let (stem, extension) = path.rsplit_once('.')?;
        let stem =
            self.definition.aside.iter().find_map(|aside| stem.strip_suffix(aside.as_str()))?;
        Some(self.module_name(&format!("{stem}.{extension}"), None))
    }
}
