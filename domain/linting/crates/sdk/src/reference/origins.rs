use std::{fmt, ops::Deref};

use super::Origin;

/// What one name stands for: one of these.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Origins(Vec<Origin>);

impl Origins {
    /// The packages from outside they lead to.
    pub fn packages(&self) -> impl Iterator<Item = &str> {
        self.0.iter().filter_map(|origin| origin.target.package())
    }
}

/// Each name, joined by "or": `` `a` or `b` ``.
impl fmt::Display for Origins {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let names: Vec<String> = self.0.iter().map(|origin| format!("`{}`", origin.name)).collect();
        f.write_str(&names.join(" or "))
    }
}

impl Deref for Origins {
    type Target = [Origin];

    fn deref(&self) -> &[Origin] {
        &self.0
    }
}

impl FromIterator<Origin> for Origins {
    fn from_iter<T: IntoIterator<Item = Origin>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
