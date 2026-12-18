//! What a file exports by another name.

use std::collections::HashMap;

/// What a file calls things itself that it exports by another name, or by none: by that name.
#[derive(Clone, Debug, Default)]
pub struct ExportMap(HashMap<String, String>);

impl ExportMap {
    /// What the file calls itself what it exports as `name`.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&String> {
        self.0.get(name)
    }
}

impl FromIterator<(String, String)> for ExportMap {
    fn from_iter<T: IntoIterator<Item = (String, String)>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
