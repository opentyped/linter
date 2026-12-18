use std::ops::Deref;

use super::Instance;

/// The instances of layers a path is in, the outermost first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Instances(Vec<Instance>);

impl Instances {
    /// The one nearest the path, the last; none where it is in no layer.
    #[must_use]
    pub fn innermost(&self) -> Option<&Instance> {
        self.0.last()
    }
}

impl Deref for Instances {
    type Target = [Instance];

    fn deref(&self) -> &[Instance] {
        &self.0
    }
}

impl FromIterator<Instance> for Instances {
    fn from_iter<T: IntoIterator<Item = Instance>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
