//! What a name stands for where it is written.

/// What a name stands for where it is written, and so what it is looked for as. A parameter
/// `wallet` hides no type `wallet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// A value: a function, a variable, a constant.
    Value,
    /// A type, or what a path starts with.
    Type,
    /// A member of the type around it: `self.save`, or just `save`.
    Member,
    /// That, or a value when the type has no such member.
    Near,
}
