//! A name a file uses, and how it is looked up.

use strum::VariantArray;

use super::{Location, Name, Renumber};

use crate::DeclarationId;

/// One place where a name is used.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The declaration it is in.
    pub declaration: DeclarationId,
    /// The original source, before resolution.
    pub location: Location,
    /// What is named.
    pub name: Name,
    /// Whether this occurrence is the callee of a direct call.
    pub called: bool,
    /// What it is looked for as.
    pub role: Role,
    /// Where looking it up starts.
    pub start: Start,
    /// For methods and members, the number of captured value arguments, if any.
    /// For other names, the generic argument count where the language distinguishes it.
    pub arity: Option<usize>,
}

impl Renumber for Reference {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}

/// What a name stands for where it is written, and so what it is looked for as. A parameter
/// `wallet` hides no type `wallet`. Where one syntax is captured as two, the one first here
/// counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, VariantArray)]
pub enum Role {
    /// A value: a function, a variable, a constant.
    Value,
    /// A type, or what a path starts with.
    Type,
    /// A member of the type around it: `self.save`, or just `save`.
    Member,
    /// That, or a value when the type has no such member.
    MemberOrValue,
    /// An unqualified method invocation, eligible for static imports.
    Method,
    /// A method invoked through a value, separate from names in the module system.
    Selector,
}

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
