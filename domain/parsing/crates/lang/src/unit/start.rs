//! Where looking a name up starts.

/// Where looking a name up starts, from the declaration it is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Start {
    /// In it.
    #[default]
    Inside,
    /// In something given there, whose members come first: only a type says which those are.
    Given,
    /// Around it: in what it extends, it is meant as outside of it.
    Outside,
}
