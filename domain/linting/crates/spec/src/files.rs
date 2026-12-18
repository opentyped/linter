use std::slice::Iter;

use crate::{file::File, pattern::Pattern};

/// All the files there are.
#[derive(Clone, Debug, Default)]
pub struct Files(Vec<File>);

impl Files {
    /// Whether `pattern` matches where a layer could hold one of them.
    #[must_use]
    pub fn matched_by(&self, pattern: &Pattern) -> bool {
        self.0
            .iter()
            .any(|file| file.instances().iter().any(|instance| pattern.matches(&instance.tried)))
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
