use std::slice::Iter;

use path::Glob;

use super::file::File;

/// Files to be placed in layers: all there are, or those below the instances of a layer.
#[derive(Clone, Debug, Default)]
pub struct Files(pub(crate) Vec<File>);

impl Files {
    /// Whether `glob` matches where a layer could hold one of them.
    #[must_use]
    pub(crate) fn matched_by(&self, glob: &Glob) -> bool {
        self.0.iter().any(|file| file.claim(|path| glob.matches(path.as_str())).is_some())
    }

    /// Each, in order.
    pub fn iter(&self) -> Iter<'_, File> {
        self.0.iter()
    }
}

impl FromIterator<File> for Files {
    fn from_iter<T: IntoIterator<Item = File>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<'a> IntoIterator for &'a Files {
    type Item = &'a File;
    type IntoIter = Iter<'a, File>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
