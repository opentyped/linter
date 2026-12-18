//! Where looking a name up starts.

/// Where looking a name up starts, from the declaration it is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Start {
    /// In it.
    #[default]
    Inside,
    /// In the receiver of the code it is in, whose members come first: only a type says which those
    /// are.
    Receiver,
    /// Around it: in what it extends, it is meant as outside of it.
    Outside,
}
