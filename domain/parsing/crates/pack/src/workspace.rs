mod linking;
mod members;
mod offer;
mod offers;
mod reach;

pub use linking::Linking;
pub use members::Members;
pub use offer::Offer;
pub use offers::Offers;
pub use reach::Reach;

use crate::Replacement;

/// Packages worked on together: said by a file of its own, or by a manifest that is its root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    /// Its packages.
    pub members: Members,
    /// When a member is taken for what another needs.
    pub linking: Linking,
    /// What its members may inherit.
    pub offers: Offers,
    /// What is taken instead, for every member.
    pub replacements: Vec<Replacement>,
    /// Whom what a member takes instead is for.
    pub reach: Reach,
}

impl Workspace {
    /// Of `members`, each used where its version fits; it offers nothing and replaces nothing.
    #[must_use]
    pub const fn of(members: Members) -> Self {
        Self {
            members,
            linking: Linking::WhenFits,
            offers: Offers::Known(Vec::new()),
            replacements: Vec::new(),
            reach: Reach::Own,
        }
    }
}
