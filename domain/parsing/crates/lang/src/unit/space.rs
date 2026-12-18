//! What a name a declaration gives of its own is the name of.

/// What a name a declaration gives of its own is the name of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Space {
    /// A value: a parameter, a variable.
    Value,
    /// A type: a type parameter.
    Type,
}
