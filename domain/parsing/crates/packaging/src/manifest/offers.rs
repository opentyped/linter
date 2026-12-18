//! What a workspace has for its members to inherit.

use std::slice;

use crate::{Offer, Offers};

impl Offers {
    /// Whether these are all it has: some may be said elsewhere.
    pub(crate) const fn is_whole(&self) -> bool {
        matches!(self, Self::Known(_))
    }

    /// Each of them, as said.
    pub fn iter(&self) -> slice::Iter<'_, Offer> {
        match self {
            Self::Known(all) | Self::Partial(all) => all.iter(),
        }
    }

    /// Each of them, to be made whole.
    pub(crate) fn iter_mut(&mut self) -> slice::IterMut<'_, Offer> {
        match self {
            Self::Known(all) | Self::Partial(all) => all.iter_mut(),
        }
    }
}

impl<'a> IntoIterator for &'a Offers {
    type Item = &'a Offer;
    type IntoIter = slice::Iter<'a, Offer>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Offers {
    type Item = &'a mut Offer;
    type IntoIter = slice::IterMut<'a, Offer>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
