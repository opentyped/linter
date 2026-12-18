//! What no language reads, by the endings of its files: `3 .md, 1 Makefile`.

use graph::File;

use super::{counts::CountMap, ending::Ending};

/// The endings of `files` that no language of the spec reads, on one line; none when there is none.
pub(super) fn extensions<'a>(
    files: impl Iterator<Item = &'a File>,
) -> Option<CountMap<Ending<'a>>> {
    let unread = files.filter(|file| file.language.is_none());
    let endings: CountMap<Ending> = unread.map(|file| Ending::from(file.path.as_str())).collect();
    (!endings.is_empty()).then_some(endings)
}
