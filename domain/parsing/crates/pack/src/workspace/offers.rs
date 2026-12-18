use super::Offer;

/// All that a workspace has for its members to inherit, or what of it is said here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offers {
    /// These are all.
    Known(Vec<Offer>),
    /// These, and maybe more that are said elsewhere.
    Partial(Vec<Offer>),
}
