use std::ops::Deref;

use crate::{Instance, Layer};

/// The instances a path is in, the outermost first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Instances(Vec<Instance>);

impl Instances {
    /// The layer they are of, named by their layers: `runtime/host`.
    #[must_use]
    pub fn layer(&self) -> Layer {
        self.0.iter().map(|instance| instance.layer.clone()).collect()
    }

    /// The innermost.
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
