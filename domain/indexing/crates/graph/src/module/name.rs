//! The name of the module a file is: `src/models/wallet.rs` is the module `src/models/wallet`,
//! `src/models/mod.rs` is `src/models`, and a namespace `App\Models` is `App/Models`.

use lang::{Language, definition::modules::Home};
use word::path::parent;

/// The module the file at `path`, in `language`, is, in a package of its `namespace`.
pub(crate) fn of(language: &Language, path: &str, namespace: Option<&str>) -> String {
    let imports = &language.definition.modules;
    if imports.home == Home::Namespace {
        return namespace.unwrap_or_default().replace(&imports.separator, "/");
    }
    let name = path.rfind('/').map_or(0, |at| at + 1);
    let stem = path[name..].rfind('.').map_or(path, |at| &path[..name + at]);
    let index = imports.index.iter().any(|index| index == "*" || *index == stem[name..]);
    if index { parent(stem).to_owned() } else { stem.to_owned() }
}

/// The module the file at `path`, in `language`, is where it has none of its own but describes
/// another, as `wallet.d.ts`.
pub(crate) fn described(language: &Language, path: &str) -> Option<String> {
    let (stem, extension) = path.rsplit_once('.')?;
    let aside = language.definition.aside.iter();
    let stem = aside.clone().find_map(|aside| stem.strip_suffix(aside.as_str()))?;
    Some(of(language, &format!("{stem}.{extension}"), None))
}
