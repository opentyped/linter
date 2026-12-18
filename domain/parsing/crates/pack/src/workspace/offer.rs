use crate::Dependency;

/// What a workspace has for its members to inherit, by the name they ask for it with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// What members ask for it with.
    pub name: String,
    /// What they then need.
    pub dependency: Dependency,
}
