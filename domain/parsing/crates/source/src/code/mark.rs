//! What marks a directory as installed.

use std::path::Path;

/// What marks a directory as installed, as a language writes it: `deps` is one of that name,
/// `deps/list.txt` one of that name with that file in it, `*/deps.txt` any with that file.
pub(super) struct Mark<'a> {
    /// The name of the directory; none for any.
    name: Option<&'a str>,
    /// The file in it; none when it needs none.
    file: Option<&'a str>,
}

impl<'a> Mark<'a> {
    /// The one `text` writes.
    pub(super) fn parse(text: &'a str) -> Self {
        let (name, file) =
            text.split_once('/').map_or((text, None), |(name, file)| (name, Some(file)));
        Self { name: Some(name).filter(|name| *name != "*"), file }
    }

    /// Whether it marks `directory`, from `root`. The file is looked for on disk: Git may ignore
    /// it.
    pub(super) fn marks(&self, root: &Path, directory: &str) -> bool {
        let named = self.name.is_none_or(|name| directory.rsplit('/').next() == Some(name));
        named && self.file.is_none_or(|file| root.join(directory).join(file).is_file())
    }
}
