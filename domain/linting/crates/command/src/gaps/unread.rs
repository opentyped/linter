//! What no language reads, by the extensions of its files: `3 .md, 1 Makefile`.

use graph::File;

use super::{counts::CountMap, extension::Extension};

/// The extensions of `files` that no language of the spec reads, on one line; none when there is none.
pub(super) fn extensions<'a>(
    files: impl Iterator<Item = &'a File>,
) -> Option<CountMap<Extension<'a>>> {
    let unread = files.filter(|file| file.language.is_none());
    let extensions: CountMap<Extension> =
        unread.map(|file| Extension::from(file.path.as_str())).collect();
    (!extensions.is_empty()).then_some(extensions)
}
