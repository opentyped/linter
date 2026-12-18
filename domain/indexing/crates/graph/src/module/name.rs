//! The name of the module a file is: `src/models/wallet.rs` is the module `src/models/wallet`,
//! `src/models/mod.rs` is `src/models`, and a namespace `App\Models` is `App/Models`.

use lang::{Language, definition::modules::Home};
use relative_path::RelativePath;

/// The module the file at `path`, in `language`, is, in a package of its `namespace`.
pub(crate) fn of(language: &Language, path: &str, namespace: Option<&str>) -> String {
    let system = &language.definition.modules;
    if system.home == Home::Namespace {
        return namespace.unwrap_or_default().replace(&system.separator, "/");
    }
    let name = path.rfind('/').map_or(0, |at| at + 1);
    let stem = path[name..].rfind('.').map_or(path, |at| &path[..name + at]);
    let index = system.index.iter().any(|index| index == "*" || *index == stem[name..]);
    let directory =
        || RelativePath::new(stem).parent().map_or(String::new(), RelativePath::to_string);
    if index { directory() } else { stem.to_owned() }
}

/// The module the file at `path`, in `language`, is where it has none of its own but describes
/// another, as `wallet.d.ts`.
pub(crate) fn described(language: &Language, path: &str) -> Option<String> {
    let (stem, extension) = path.rsplit_once('.')?;
    let aside = language.definition.aside.iter();
    let stem = aside.clone().find_map(|aside| stem.strip_suffix(aside.as_str()))?;
    Some(of(language, &format!("{stem}.{extension}"), None))
}
