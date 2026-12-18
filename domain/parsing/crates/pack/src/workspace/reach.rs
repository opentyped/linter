/// Whom what a member of a workspace takes instead is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// That member alone.
    Own,
    /// Every member.
    Shared,
}
