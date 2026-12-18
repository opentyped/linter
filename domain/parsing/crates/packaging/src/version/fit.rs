//! Whether a version is one that a requirement takes.

use crate::pack::contract::manifests::Fit;

impl Fit {
    /// Whether both are so: no when either is not, else not known when either is not known.
    pub(crate) const fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::No, _) | (_, Self::No) => Self::No,
            (Self::Yes, Self::Yes) => Self::Yes,
            _ => Self::Unknown,
        }
    }
}
