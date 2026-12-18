use std::collections::BTreeSet;

use spec::Path;

use super::size::Size;

/// How much there is of a layer: how large its files are, and the instances of it they are in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Extent {
    /// How large its files are, those of the layers inside it too.
    size: Size,
    /// The instances its files are in.
    instances: BTreeSet<Path>,
}

impl Extent {
    /// The same, with one file more, of `lines`, in `instance`.
    pub(super) fn add(&mut self, instance: &Path, lines: usize) {
        self.size.add(lines);
        self.instances.insert(instance.clone());
    }

    /// How large its files are.
    pub(super) const fn size(&self) -> Size {
        self.size
    }

    /// How many instances its files are in.
    pub(super) fn instances(&self) -> usize {
        self.instances.len()
    }
}
