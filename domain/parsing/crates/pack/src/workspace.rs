mod members;
mod pattern;

use crate::{Linking, Members, Offers, Reach, Workspace};

impl Workspace {
    /// Of `members`, each used where its version fits; it offers nothing and replaces nothing,
    /// and what a member replaces is its own.
    #[must_use]
    pub const fn of(members: Members) -> Self {
        Self {
            members,
            linking: Linking::WhenFits,
            offers: Offers::Known(Vec::new()),
            replacements: Vec::new(),
            reach: Reach::Member,
        }
    }
}
