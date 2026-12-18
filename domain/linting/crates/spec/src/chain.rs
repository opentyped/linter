use std::fmt::{self, Display, Formatter};

use crate::name::Name;

/// The names of layers one inside the other, the outermost first; the empty chain is the top.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Chain(Vec<Name>);

impl Chain {
    /// The chain of the layer called `name`, inside this one.
    #[must_use]
    pub fn plus(&self, name: &Name) -> Self {
        Self(self.0.iter().chain([name]).cloned().collect())
    }

    /// Its names, the outermost first.
    #[must_use]
    pub fn names(&self) -> &[Name] {
        &self.0
    }
}

impl FromIterator<Name> for Chain {
    fn from_iter<T: IntoIterator<Item = Name>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

/// Its names, apart by `/`: `apps/api`.
impl Display for Chain {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let names: Vec<&str> = self.0.iter().map(Name::as_str).collect();
        f.write_str(&names.join("/"))
    }
}
