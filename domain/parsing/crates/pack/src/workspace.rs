mod members;
mod pattern;

pub use crate::guest::bindings::opentyped::packages::manifests::{
    Linking, Offer, Offers, Reach, Workspace,
};
pub use members::Members;
pub use pattern::Pattern;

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
